//! OpenXR `XrCompositionLayerQuad` manager driving [`VrHud`] and [`VrMenu`] in-headset, plus live
//! runtime dispatch for all [`MenuCommand`] settings and zone jumps.

use std::sync::Arc;

use relic::render::normalize_multiview_samples;
use relic_xr::{OpenXrBackend, XrBackend, XrFrame, XrQuadLayer, XrQuadLayerId};
use slidepark::audio::Audio;
use slidepark::files::Files;
use slidepark::game::{Game, Stage};
use slidepark::links::LINKS;
use slidepark::streaming::{StreamEvent, ZoneStreamer};
use slidepark::zone::BuildResult;

use crate::draw::Painter;
use crate::drs::DrsGovernor;
use crate::hands::HapticQueue;
use crate::hud::{HUD_HEIGHT_PX, HUD_WIDTH_PX, UiFont, VrHud};
use crate::menu::{MENU_HEIGHT_PX, MENU_WIDTH_PX, MenuCommand, MenuValues, VrMenu};
use crate::play::Player;
use crate::settings::Settings;

/// Pairs [`VrHud`] and [`VrMenu`] with their OpenXR `XrCompositionLayerQuad` swapchains.
pub struct VrOverlays {
    hud: VrHud,
    menu: VrMenu,
    hud_layer: Option<XrQuadLayerId>,
    menu_layer: Option<XrQuadLayerId>,
    alloc_scale: f32,
    last_active_zone: usize,
}

impl VrOverlays {
    /// Loads `Inter-SemiBold.ttf` into a shared [`UiFont`] SDF atlas and allocates the HUD and
    /// Settings Menu OpenXR quad swapchains on `xr`.
    pub fn new(files: &Files, settings: &Settings, xr: &mut OpenXrBackend) -> BuildResult<Self> {
        let font = UiFont::load(files);
        let hud_layer = match xr.create_quad_layer(HUD_WIDTH_PX, HUD_HEIGHT_PX) {
            Ok(id) => Some(id),
            Err(e) => {
                eprintln!("slidepark: HUD XrQuadLayer unavailable: {e}");
                None
            }
        };
        let menu_layer = match xr.create_quad_layer(MENU_WIDTH_PX, MENU_HEIGHT_PX) {
            Ok(id) => Some(id),
            Err(e) => {
                eprintln!("slidepark: Menu XrQuadLayer unavailable: {e}");
                None
            }
        };
        Ok(Self {
            hud: VrHud::new(Arc::clone(&font)),
            menu: VrMenu::new(font),
            hud_layer,
            menu_layer,
            alloc_scale: settings.vr.render_scale.max(0.25),
            last_active_zone: settings.zone.unwrap_or(0),
        })
    }

    /// Whether the floating VR Settings Menu is currently open.
    pub const fn is_menu_open(&self) -> bool {
        self.menu.is_open()
    }

    /// Steps the Left-Menu VR Settings panel, triggers Touch Plus haptics, and applies any clicked
    /// [`MenuCommand`] before gameplay steps for `frame`.
    #[expect(
        clippy::too_many_arguments,
        reason = "coordinates live settings, player, audio, DRS, painter, XR backend, and streamer"
    )]
    pub fn step_menu(
        &mut self,
        frame: &XrFrame,
        settings: &mut Settings,
        player: &mut Player,
        audio: &mut Option<Box<Audio>>,
        drs: &mut DrsGovernor,
        painter: &mut Painter,
        xr: &mut OpenXrBackend,
        streamer: &mut Option<ZoneStreamer>,
        files: &Files,
    ) -> BuildResult<()> {
        match player.game_mut().stage() {
            Stage::Zone(z) => self.last_active_zone = z,
            Stage::Link(l) => self.last_active_zone = LINKS[l].to,
        }
        let values = MenuValues {
            preset: settings.preset,
            msaa_samples: normalize_multiview_samples(xr.device(), settings.vr.msaa_samples),
            render_scale: settings.vr.render_scale,
            locomotion: player.locomotion_config(),
            muted: audio.as_ref().map_or(settings.mute, |a| a.muted()),
            active_zone: self.last_active_zone,
        };
        let mut haptics = HapticQueue::default();
        let cmd = self
            .menu
            .step(&frame.views, &frame.actions, values, &mut haptics);
        for pulse in haptics.iter() {
            let _ = xr.trigger_haptic_hz(
                pulse.hand,
                pulse.amplitude,
                pulse.duration,
                pulse.frequency_hz,
            );
        }
        if let Some(cmd) = cmd {
            self.apply_command(
                cmd, settings, player, audio, drs, painter, xr, streamer, files,
            )?;
        }
        Ok(())
    }

    /// Updates [`VrHud`] from `game.hud()`, uploads any dirty RGBA8 pixels, and refreshes both
    /// OpenXR `XrQuadLayer` placements for `frame`.
    pub fn sync_layers(&mut self, dt: f32, frame: &XrFrame, game: &Game, xr: &mut OpenXrBackend) {
        self.hud
            .step(dt, &frame.views, game.hud(), self.menu.is_open());

        if let Some(id) = self.hud_layer {
            if let Some(rgba) = self.hud.take_dirty_pixels() {
                let _ = xr.update_quad_layer_rgba(id, rgba);
            }
            let layer = XrQuadLayer::new(self.hud.pose(), self.hud.size_meters())
                .with_visible(self.hud.is_visible());
            let _ = xr.set_quad_layer(id, layer);
        }

        if let Some(id) = self.menu_layer {
            if let Some(rgba) = self.menu.take_dirty_pixels() {
                let _ = xr.update_quad_layer_rgba(id, rgba);
            }
            let layer = match self.menu.pose() {
                Some(pose) => XrQuadLayer::new(pose, self.menu.size_meters()).with_visible(true),
                None => XrQuadLayer::default().with_visible(false),
            };
            let _ = xr.set_quad_layer(id, layer);
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "live menu command mutates the targeted runtime subsystem directly"
    )]
    fn apply_command(
        &mut self,
        cmd: MenuCommand,
        settings: &mut Settings,
        player: &mut Player,
        audio: &mut Option<Box<Audio>>,
        drs: &mut DrsGovernor,
        painter: &mut Painter,
        xr: &mut OpenXrBackend,
        streamer: &mut Option<ZoneStreamer>,
        files: &Files,
    ) -> BuildResult<()> {
        match cmd {
            MenuCommand::SetPreset(preset) => {
                let mut cfg = preset.config();
                if settings.streaming {
                    cfg = cfg.with_streaming_texture_budget();
                }
                let clamped_scale = cfg.render_scale.min(self.alloc_scale);
                cfg.render_scale = clamped_scale;
                cfg.msaa_samples = normalize_multiview_samples(xr.device(), cfg.msaa_samples);
                drs.reconfigure(cfg.drs, cfg.foveation);
                drs.set_manual_ceiling((clamped_scale / self.alloc_scale).clamp(0.65, 1.0));
                painter.update_quality(
                    cfg.shadow_quality,
                    cfg.shadow_atlas_size,
                    cfg.texture_lod_bias,
                );
                settings.preset = Some(preset);
                settings.apply_vr_scene = true;
                settings.vr = cfg;
                if let Some(streamer) = streamer {
                    streamer.set_vr_config(Some(settings.vr));
                }
            }
            MenuCommand::SetMsaa(samples) => {
                let actual = normalize_multiview_samples(xr.device(), samples);
                settings.vr.msaa_samples = actual;
                if samples > 1 && actual != samples {
                    player
                        .game_mut()
                        .play_mut()
                        .hud_mut()
                        .push_toast("MSAA normalized to hardware multiview tier");
                }
            }
            MenuCommand::SetScale(scale) => {
                let clamped = scale.min(self.alloc_scale);
                settings.vr.render_scale = clamped;
                drs.set_manual_ceiling((clamped / self.alloc_scale).clamp(0.65, 1.0));
                if scale > self.alloc_scale + 0.01 {
                    player
                        .game_mut()
                        .play_mut()
                        .hud_mut()
                        .push_toast("Render scale capped at startup swapchain size");
                }
            }
            MenuCommand::SetTurn(turn) => {
                settings.locomotion.turn = turn;
                player.set_locomotion_config(settings.locomotion);
            }
            MenuCommand::SetMove(movement) => {
                settings.locomotion.movement = movement;
                player.set_locomotion_config(settings.locomotion);
            }
            MenuCommand::SetComfort(comfort) => {
                settings.locomotion.comfort_vignette = comfort;
                player.set_locomotion_config(settings.locomotion);
            }
            MenuCommand::SetMute(muted) => {
                settings.mute = muted;
                if let Some(audio) = audio
                    && audio.muted() != muted
                {
                    audio.toggle_mute();
                }
            }
            MenuCommand::JumpZone(zone) => {
                if let Some(streamer) = streamer {
                    let events = streamer.ensure_zone_ready(zone, player.game_mut())?.to_vec();
                    install_stream_events(player, &events, files);
                }
                if player.jump_to_zone(zone) {
                    self.last_active_zone = zone;
                }
            }
            MenuCommand::ResetPosition => {
                let _ = player.reset_position();
            }
            MenuCommand::Close => {}
        }
        Ok(())
    }
}

/// Installs VR hand, toolbelt, and comfort-vignette overlay nodes onto newly streamed-in scenes.
pub fn install_stream_events(player: &mut Player, events: &[StreamEvent], files: &Files) {
    for &ev in events {
        match ev {
            StreamEvent::ZoneInstalled(z) => player.install_streamed_zone_visuals(z, files),
            StreamEvent::LinkInstalled(l) => player.install_streamed_link_visuals(l),
        }
    }
}
