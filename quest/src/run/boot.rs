//! Incremental world/streaming loading, transition into [`super::Stage::Playing`], and background
//! GPU scene warming helpers.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

use relic::prelude::Scene;
use relic::render::{TargetFormats, WarmBudget, normalize_multiview_samples};
use relic_xr::{OpenXrBackend, XrBackend, XrPerformanceLevel};
use slidepark::audio::{Audio, Bank};
use slidepark::files::Files;
use slidepark::streaming::{StreamingBoot, ZoneStreamer};
use slidepark::world::{Builder, Part, World};
use slidepark::zone::BuildResult;

use super::{PlayingState, Stage};
use crate::draw::Painter;
use crate::loading::LoadingScreen;
use crate::overlays::VrOverlays;
use crate::play::Player;
use crate::settings::Settings;
use crate::trial;

pub(super) type DecodedBank = Result<Bank, String>;

/// What warming a resident scene may upload or compile in one frame of play, for newly streamed
/// scenes and keepalive pings alike: little enough that no frame hitches on Adreno pipeline
/// creation or ASTC uploads. What is resident already is stamped for free.
const PLAY_WARM_BUDGET: WarmBudget = WarmBudget::new()
    .with_max_textures(2)
    .with_max_meshes(4)
    .with_max_pipelines(1);

/// How often the scene on screen lets go of the pixels that are on the GPU.
const RELEASE_FRAMES: u64 = 240;

pub(super) enum BootPlan {
    Full(Box<Builder>),
    Streamed(Box<StreamingBoot>),
}

/// Incremental main-thread world builder paired with parallel background audio decoding.
pub(super) struct LoadingState {
    pub(super) plan: Option<BootPlan>,
    pub(super) built: Option<(World, Option<ZoneStreamer>)>,
    pub(super) bank_rx: Receiver<DecodedBank>,
    pub(super) done_steps: u32,
    pub(super) total_steps: u32,
    pub(super) first_frame_drawn: bool,
    pub(super) last_frame_index: u64,
    pub(super) screen: LoadingScreen,
}

pub(super) fn multiview_formats(xr: &OpenXrBackend, requested_samples: u32) -> TargetFormats {
    TargetFormats {
        samples: normalize_multiview_samples(xr.device(), requested_samples),
        ..xr.target_formats()
    }
}

pub(super) fn step_boot_plan(
    load: &mut LoadingState,
    settings: &Settings,
    files: &Files,
) -> BuildResult<()> {
    match load.plan.take() {
        Some(BootPlan::Full(mut builder)) => {
            if builder.step()?.is_some() {
                load.done_steps += 1;
                load.plan = Some(BootPlan::Full(builder));
            } else {
                let mut world = builder.finish();
                if settings.apply_vr_scene {
                    settings.vr.apply_to_world_with_files(&mut world, files);
                }
                trial::leave_out(&mut world, &settings.without);
                files.evict(|path| !path.starts_with("audio/") && !path.starts_with("vr/"));
                load.done_steps += 1;
                load.built = Some((world, None));
            }
        }
        Some(BootPlan::Streamed(mut boot)) => {
            if boot.step()?.is_some() {
                load.done_steps += 1;
                load.plan = Some(BootPlan::Streamed(boot));
            } else {
                let (mut world, streamer) = boot.finish();
                trial::leave_out(&mut world, &settings.without);
                load.done_steps += 1;
                load.built = Some((world, Some(streamer)));
            }
        }
        None => {}
    }
    Ok(())
}

pub(super) fn try_finish_loading(
    mut load: Box<LoadingState>,
    started: &Instant,
    files: &Files,
    settings: &Settings,
    xr: &mut OpenXrBackend,
    painter: &mut Painter,
) -> BuildResult<Stage> {
    let audio = match load.bank_rx.try_recv() {
        Ok(bank_res) => bank_res
            .and_then(|bank| Audio::open(bank, settings.mute))
            .map_err(|e| eprintln!("slidepark: playing without sound: {e}"))
            .ok()
            .map(Box::new),
        Err(TryRecvError::Empty) => return Ok(Stage::Loading(load)),
        Err(TryRecvError::Disconnected) => None,
    };
    let (world, streamer) = load
        .built
        .take()
        .ok_or("world missing after builder finish")?;
    println!(
        "slidepark: loaded {:.1} s (resident scenes={})",
        started.elapsed().as_secs_f32(),
        ZoneStreamer::resident_count(&world),
    );
    let last_frame_index = load.last_frame_index;
    let next = enter_playing(
        world,
        streamer,
        audio,
        files,
        settings,
        xr,
        painter,
        last_frame_index,
    )?;
    if settings.streaming {
        files.evict(|path| path.starts_with("audio/"));
    } else {
        files.evict(|_| true);
    }
    Ok(next)
}

#[expect(
    clippy::too_many_arguments,
    reason = "transitions loaded world, streamer, audio, files, XR session, and painter into Playing"
)]
fn enter_playing(
    world: World,
    mut streamer: Option<ZoneStreamer>,
    audio: Option<Box<Audio>>,
    files: &Files,
    settings: &Settings,
    xr: &mut OpenXrBackend,
    painter: &mut Painter,
    last_frame_index: u64,
) -> BuildResult<Stage> {
    let overlays = VrOverlays::new(settings, xr)?;
    let mut player = if settings.script {
        Player::script(world, settings.zone, settings.later, settings.then)?
    } else {
        Player::wearer(
            world,
            files,
            settings.start_zone(),
            settings.link,
            settings.later,
            settings.then,
            settings.locomotion,
        )?
    };
    let mv_formats = multiview_formats(xr, settings.vr.msaa_samples);
    {
        let game = player.game_mut();
        game.prepare_frame();
        if let Some(view) = game.view(1.0) {
            painter.warm_scene(
                xr.device(),
                xr.queue(),
                mv_formats,
                &view,
                settings.vr.multiview,
            );
        }
        // Every other resident scene of the streaming window goes up now, while the CPU is
        // still boosted, rather than during the first seconds of play.
        if let Some(streamer) = streamer.as_mut() {
            let parts = game
                .world
                .zones
                .iter()
                .enumerate()
                .filter(|(_, z)| z.is_some())
                .map(|(i, _)| Part::Zone(i))
                .chain(
                    game.world
                        .links
                        .iter()
                        .enumerate()
                        .filter(|(_, l)| l.is_some())
                        .map(|(i, _)| Part::Link(i)),
                )
                .collect::<Vec<_>>();
            let warming = Warming {
                formats: mv_formats,
                multiview: settings.vr.multiview,
                budget: WarmBudget::unlimited(),
            };
            for part in parts {
                if warming.part(painter, xr, &game.world, part) {
                    streamer.mark_gpu_warmed(part, last_frame_index);
                    streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
                }
            }
        }
    }
    xr.set_domain_performance_levels(XrPerformanceLevel::SustainedHigh, XrPerformanceLevel::Boost);
    Ok(Stage::Playing(Box::new(PlayingState {
        player,
        audio,
        overlays,
        streamer,
    })))
}

/// How scenes are put on the GPU ahead of their first frame.
struct Warming {
    formats: TargetFormats,
    multiview: bool,
    budget: WarmBudget,
}

impl Warming {
    /// Warms all that `part` of `world` can show. Whether it is all there.
    fn part(&self, painter: &mut Painter, xr: &OpenXrBackend, world: &World, part: Part) -> bool {
        match part {
            Part::Zone(z) => world.zone(z).is_some_and(|zone| {
                let exposure = zone.zone.post.exposure;
                self.scenes(painter, xr, zone.scenes(), exposure)
            }),
            Part::Link(l) => world.link(l).is_some_and(|link| {
                let exposure = link.link.post.exposure;
                self.scenes(painter, xr, std::iter::once(&link.link.scene), exposure)
            }),
        }
    }

    fn scenes<'a>(
        &self,
        painter: &mut Painter,
        xr: &OpenXrBackend,
        scenes: impl Iterator<Item = &'a Scene>,
        exposure: f32,
    ) -> bool {
        let mut complete = true;
        for scene in scenes {
            complete &= painter.warm_scene_raw(
                xr.device(),
                xr.queue(),
                self.formats,
                scene,
                exposure,
                self.multiview,
                self.budget,
            );
        }
        complete
    }
}

/// Warms, a little in each frame, what the player will see next, and the light of the other year in
/// the room they are in: the renderer drops what it has not drawn for a while.
pub(super) fn warm_streamed_resident(
    streamer: &mut ZoneStreamer,
    game: &mut slidepark::game::Game,
    painter: &mut Painter,
    xr: &OpenXrBackend,
    formats: TargetFormats,
    multiview: bool,
    frame_index: u64,
) {
    let warming = Warming {
        formats,
        multiview,
        budget: PLAY_WARM_BUDGET,
    };
    if let slidepark::game::Stage::Zone(z) = game.stage()
        && let Some(zone) = game.world.zone(z)
        && let Some(light) = &zone.film_light
    {
        let exposure = zone.zone.post.exposure;
        let _ = warming.scenes(painter, xr, light.hidden(), exposure);
    }
    if let Some((part, _)) = streamer.next_gpu_warm_part(frame_index, game.stage())
        && warming.part(painter, xr, &game.world, part)
    {
        streamer.mark_gpu_warmed(part, frame_index);
        streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
    }
    // The part on screen is not warmed ahead: what it has on the GPU by now is enough.
    if frame_index.is_multiple_of(RELEASE_FRAMES) {
        let part = match game.stage() {
            slidepark::game::Stage::Zone(zone) => Part::Zone(zone),
            slidepark::game::Stage::Link(link) => Part::Link(link),
        };
        streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
    }
}
