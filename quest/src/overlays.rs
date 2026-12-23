//! OpenXR `XrCompositionLayerQuad` manager driving [`VrHud`], [`VrBanner`], [`VrPins`], and
//! [`VrMenu`] in-headset, plus live runtime dispatch for [`MenuCommand`] settings, Left-`X` puzzle
//! hints toggling, and room jumps.

use std::sync::Arc;

use relic::render::normalize_multiview_samples;
use relic_xr::{
    OpenXrBackend, XrBackend, XrButtons, XrFrame, XrHand, XrPose, XrQuadLayer, XrQuadLayerId,
};
use slidepark::audio::Audio;
use slidepark::game::{Game, Mode, Stage};
use slidepark::hud::model::MARKERS;
use slidepark::links::LINKS;
use slidepark::streaming::{StreamEvent, ZoneStreamer};
use slidepark::zone::BuildResult;
use slidepark::zones::OBSERVATORY;

use crate::draw::Painter;
use crate::drs::DrsGovernor;
use crate::hands::{HapticQueue, Told};
use crate::hud::banner::{BANNER_HEIGHT_PX, BANNER_WIDTH_PX, VrBanner};
use crate::hud::pins::{
    EXIT_PIN_HEIGHT_PX, EXIT_PIN_WIDTH_PX, HINT_PIN_HEIGHT_PX, HINT_PIN_WIDTH_PX, VrPins,
};
use crate::hud::tracker::{TrackedHud, VrHudTracker, VrStatsSnapshot};
use crate::hud::{HUD_HEIGHT_PX, HUD_WIDTH_PX, UiFont, VrHud};
use crate::menu::{MENU_HEIGHT_PX, MENU_WIDTH_PX, MenuCommand, MenuValues, VrMenu};
use crate::play::Player;
use crate::settings::Settings;

/// Pairs [`VrHud`], [`VrBanner`], [`VrPins`], and [`VrMenu`] with their OpenXR
/// `XrCompositionLayerQuad` swapchains (`7 <= 8` stack-allocated quad slots).
pub struct VrOverlays {
    tracker: VrHudTracker,
    hud: VrHud,
    banner: VrBanner,
    pins: VrPins,
    menu: VrMenu,
    exit_pin_layer: Option<XrQuadLayerId>,
    hint_pin_layers: [Option<XrQuadLayerId>; MARKERS],
    hud_layer: Option<XrQuadLayerId>,
    banner_layer: Option<XrQuadLayerId>,
    menu_layer: Option<XrQuadLayerId>,
    hints_enabled: bool,
    stats_enabled: bool,
    left_x_was_down: bool,
    alloc_scale: f32,
    last_active_zone: usize,
}

impl VrOverlays {
    /// Builds the embedded `Inter-SemiBold.ttf` SDF [`UiFont`] and allocates the OpenXR quad
    /// swapchains on `xr` (ordered back-to-front: 3D world pins, peripheral HUD, horizon banner,
    /// and Settings Menu).
    pub fn new(settings: &Settings, xr: &mut OpenXrBackend) -> BuildResult<Self> {
        let font = UiFont::try_embedded()?;
        let mut alloc_quad = |name: &str, w: u32, h: u32| match xr.create_quad_layer(w, h) {
            Ok(id) => Some(id),
            Err(e) => {
                eprintln!("slidepark: {name} XrQuadLayer unavailable: {e}");
                None
            }
        };
        let exit_pin_layer = alloc_quad("ExitPin", EXIT_PIN_WIDTH_PX, EXIT_PIN_HEIGHT_PX);
        let hint_pin_layers =
            std::array::from_fn(|_| alloc_quad("HintPin", HINT_PIN_WIDTH_PX, HINT_PIN_HEIGHT_PX));
        let hud_layer = alloc_quad("HUD", HUD_WIDTH_PX, HUD_HEIGHT_PX);
        let banner_layer = alloc_quad("Banner", BANNER_WIDTH_PX, BANNER_HEIGHT_PX);
        let menu_layer = alloc_quad("Menu", MENU_WIDTH_PX, MENU_HEIGHT_PX);

        Ok(Self {
            tracker: VrHudTracker::default(),
            hud: VrHud::new(Arc::clone(&font)),
            banner: VrBanner::new(Arc::clone(&font)),
            pins: VrPins::new(Arc::clone(&font)),
            menu: VrMenu::new(font),
            exit_pin_layer,
            hint_pin_layers,
            hud_layer,
            banner_layer,
            menu_layer,
            hints_enabled: false,
            stats_enabled: false,
            left_x_was_down: false,
            alloc_scale: settings.vr.render_scale.max(0.25),
            last_active_zone: settings.zone.unwrap_or(0),
        })
    }

    /// Whether the floating VR Settings Menu is currently open.
    pub const fn is_menu_open(&self) -> bool {
        self.menu.is_open()
    }

    /// Steps the Left-Menu VR Settings panel and Left-`X` puzzle hints shortcut, triggers Touch
    /// Plus haptics, and applies any clicked [`MenuCommand`] before gameplay steps for `frame`.
    #[expect(
        clippy::too_many_arguments,
        reason = "coordinates live settings, player, audio, DRS, painter, XR backend, and streamer"
    )]
    pub fn step_menu(
        &mut self,
        frame: &XrFrame,
        telemetry: VrStatsSnapshot,
        settings: &mut Settings,
        player: &mut Player,
        audio: &mut Option<Box<Audio>>,
        drs: &mut DrsGovernor,
        painter: &mut Painter,
        xr: &mut OpenXrBackend,
        streamer: &mut Option<ZoneStreamer>,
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
            hints: self.hints_enabled,
            stats: self.stats_enabled,
            telemetry,
            active_zone: self.last_active_zone,
        };
        let mut haptics = HapticQueue::default();
        let cmd = self
            .menu
            .step(&frame.views, &frame.actions, values, &mut haptics);

        // Left `X` (`XrButtons::PRIMARY`) toggles 3D diegetic puzzle hints while walking with the
        // menu closed (matching desktop `H` / `D-Pad Up`).
        let x_down = frame.actions.left.buttons.contains(XrButtons::PRIMARY);
        let x_edge = x_down && !self.left_x_was_down;
        self.left_x_was_down = x_down;
        if x_edge
            && !self.menu.is_open()
            && matches!(player.game_mut().mode(), Mode::Walk { .. })
        {
            self.hints_enabled = !self.hints_enabled;
            haptics.push(XrHand::Left, 0.26, 0.028, 145.0);
            let msg = if self.hints_enabled {
                "Puzzle hints on"
            } else {
                "Puzzle hints off"
            };
            player.game_mut().play_mut().hud_mut().push_toast(msg);
        }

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
                cmd, settings, player, audio, drs, painter, xr, streamer,
            )?;
        }
        Ok(())
    }

    /// Updates [`VrHudTracker`], [`VrPins`], [`VrHud`], [`VrBanner`], and [`VrMenu`] from `game`,
    /// uploads dirty RGBA8 buffers, and refreshes all OpenXR `XrQuadLayer` placements for `frame`.
    #[expect(
        clippy::too_many_arguments,
        reason = "one caller, which has every part of the frame apart"
    )]
    pub fn sync_layers(
        &mut self,
        dt: f32,
        frame: &XrFrame,
        stage_origin: XrPose,
        telemetry: VrStatsSnapshot,
        told: Told,
        game: &Game,
        xr: &mut OpenXrBackend,
    ) {
        let suppressed = self.menu.is_open();
        let tracked = TrackedHud {
            told,
            ..self.tracker.step(dt, game.hud())
        };
        let ride_progress = game.ride_progress().unwrap_or(0.0);

        self.pins.step(
            &frame.views,
            stage_origin,
            game,
            &tracked,
            self.hints_enabled,
            suppressed,
        );
        self.hud.step(
            dt,
            &frame.views,
            game.hud(),
            &tracked,
            ride_progress,
            suppressed,
        );
        self.banner.step(
            dt,
            &frame.views,
            game.hud(),
            &tracked,
            self.stats_enabled.then_some(telemetry),
            suppressed,
        );

        if let Some(id) = self.exit_pin_layer {
            if let Some(rgba) = self.pins.take_dirty_exit_pixels() {
                let _ = xr.update_quad_layer_rgba(id, rgba);
            }
            let p = self.pins.exit_placement();
            let _ = xr.set_quad_layer(
                id,
                XrQuadLayer::new(p.pose, p.size_meters).with_visible(p.visible),
            );
        }
        for (slot, layer_opt) in self.hint_pin_layers.iter().enumerate() {
            if let Some(id) = *layer_opt {
                if let Some(rgba) = self.pins.take_dirty_hint_pixels(slot) {
                    let _ = xr.update_quad_layer_rgba(id, rgba);
                }
                let p = self.pins.hint_placement(slot);
                let _ = xr.set_quad_layer(
                    id,
                    XrQuadLayer::new(p.pose, p.size_meters).with_visible(p.visible),
                );
            }
        }

        if let Some(id) = self.hud_layer {
            if let Some(rgba) = self.hud.take_dirty_pixels() {
                let _ = xr.update_quad_layer_rgba(id, rgba);
            }
            let layer = XrQuadLayer::new(self.hud.pose(), self.hud.size_meters())
                .with_visible(self.hud.is_visible());
            let _ = xr.set_quad_layer(id, layer);
        }

        if let Some(id) = self.banner_layer {
            if let Some(rgba) = self.banner.take_dirty_pixels() {
                let _ = xr.update_quad_layer_rgba(id, rgba);
            }
            let layer = XrQuadLayer::new(self.banner.pose(), self.banner.size_meters())
                .with_visible(self.banner.is_visible());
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
            MenuCommand::SetHints(on) => {
                self.hints_enabled = on;
            }
            MenuCommand::SetStats(on) => {
                self.stats_enabled = on;
            }
            MenuCommand::JumpZone(zone) => {
                make_ready(player, streamer.as_mut(), zone)?;
                if player.jump_to_zone(zone) {
                    self.arrive(zone);
                }
            }
            MenuCommand::ResetPosition => {
                if player.reset_position() {
                    self.hud.snap_to_head();
                    self.banner.snap_to_head();
                }
            }
            MenuCommand::Close => {}
        }
        Ok(())
    }

    /// The film is over, and the picture opens again on the observatory.
    pub fn open_again(
        &mut self,
        player: &mut Player,
        streamer: Option<&mut ZoneStreamer>,
    ) -> BuildResult<()> {
        player.game_mut().rewind();
        make_ready(player, streamer, OBSERVATORY)?;
        if player.open_again() {
            self.arrive(OBSERVATORY);
        }
        Ok(())
    }

    /// The player is in `zone` all of a sudden, and the panels are in front of them there.
    fn arrive(&mut self, zone: usize) {
        self.last_active_zone = zone;
        self.hud.snap_to_head();
        self.banner.snap_to_head();
    }
}

/// Loads `zone` and what leads out of it, where rooms are streamed.
fn make_ready(
    player: &mut Player,
    streamer: Option<&mut ZoneStreamer>,
    zone: usize,
) -> BuildResult<()> {
    if let Some(streamer) = streamer {
        let events = streamer.ensure_zone_ready(zone, player.game_mut())?.to_vec();
        install_stream_events(player, &events);
    }
    Ok(())
}

/// Installs VR hand, toolbelt, and comfort-vignette overlay nodes onto newly streamed-in scenes
/// and forgets those of evicted ones.
pub fn install_stream_events(player: &mut Player, events: &[StreamEvent]) {
    for &ev in events {
        match ev {
            StreamEvent::ZoneInstalled(z) => player.install_streamed_zone_visuals(z),
            StreamEvent::LinkInstalled(l) => player.install_streamed_link_visuals(l),
            StreamEvent::ZoneEvicted(z) => player.evict_streamed_visuals(Some(z), None),
            StreamEvent::LinkEvicted(l) => player.evict_streamed_visuals(None, Some(l)),
        }
    }
}
