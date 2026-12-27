//! Incremental world/streaming loading, transition into [`super::Stage::Playing`], and background
//! GPU scene warming helpers.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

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
        Player::script(world, settings.zone, settings.lap_two, settings.then)?
    } else {
        Player::wearer(
            world,
            files,
            settings.zone,
            settings.link,
            settings.lap_two,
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
            for part in parts {
                let target = match part {
                    Part::Zone(z) => game
                        .world
                        .zone(z)
                        .map(|l| (&l.zone.scene, l.zone.post.exposure)),
                    Part::Link(l) => game
                        .world
                        .link(l)
                        .map(|l| (&l.link.scene, l.link.post.exposure)),
                };
                if let Some((scene, exposure)) = target
                    && painter.warm_scene_raw(
                        xr.device(),
                        xr.queue(),
                        mv_formats,
                        scene,
                        exposure,
                        settings.vr.multiview,
                        WarmBudget::unlimited(),
                    )
                {
                    streamer.mark_gpu_warmed(part, last_frame_index);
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

pub(super) fn warm_streamed_resident(
    streamer: &mut ZoneStreamer,
    game: &slidepark::game::Game,
    painter: &mut Painter,
    xr: &OpenXrBackend,
    formats: TargetFormats,
    multiview: bool,
    frame_index: u64,
) {
    let Some((part, _)) = streamer.next_gpu_warm_part(frame_index, game.stage()) else {
        return;
    };
    let target = match part {
        Part::Zone(z) => game
            .world
            .zone(z)
            .map(|l| (&l.zone.scene, l.zone.post.exposure)),
        Part::Link(l) => game
            .world
            .link(l)
            .zip(game.scene(slidepark::game::Stage::Link(l)))
            .map(|(l, scene)| (scene, l.link.post.exposure)),
    };
    let Some((scene, exposure)) = target else {
        return;
    };
    if painter.warm_scene_raw(
        xr.device(),
        xr.queue(),
        formats,
        scene,
        exposure,
        multiview,
        PLAY_WARM_BUDGET,
    ) {
        streamer.mark_gpu_warmed(part, frame_index);
    }
}
