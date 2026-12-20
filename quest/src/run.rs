//! The app's loop: the Android activity's events, the headset's frames, and the game between
//! them.

use std::ffi::CString;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use android_activity::ndk::asset::AssetManager;
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use relic::prelude::*;
use relic::render::{
    HDR_COMPACT_FEATURES, MULTIVIEW_FEATURES, SHADER_F16_FEATURES, SUBGROUP_FEATURES,
    SpaceWarpMotionTarget, TEXTURE_COMPRESSION_FEATURES,
};
use relic_xr::{
    OpenXrBackend, XrBackend, XrConfig, XrFrame, XrPerformanceLevel, XrPose, XrReferenceSpace,
};
use slidepark::audio::Audio;
use slidepark::bake::BakeQuality;
use slidepark::files::Bytes;
use slidepark::game::Game;
use slidepark::world::{Builder, LoadOptions, World};
use slidepark::zone::BuildResult;

use crate::draw::{Canvas, Painter};
use crate::pack;
use crate::play::Player;
use crate::settings::Settings;
use crate::trial;

/// A gap over this (the headset was taken off) is not game time.
const LONGEST_FRAME: f32 = 0.1;
/// Seconds between two lines of statistics.
const REPORT_SECONDS: f32 = 2.0;

type Loaded = Result<(World, Option<Box<Audio>>), String>;

/// What the app is doing.
enum Stage {
    Loading(Receiver<Loaded>),
    Playing {
        player: Player,
        audio: Option<Box<Audio>>,
    },
}

/// Runs until the headset or Android ends the app.
pub fn run(app: &AndroidApp) -> BuildResult<()> {
    let started = Instant::now();
    let settings = Settings::read()?;
    let preset_name = settings
        .preset
        .map_or("raw", slidepark::vr::VrPreset::label);
    println!("slidepark: preset={preset_name}, {settings:?}");
    let assets = app.asset_manager();
    let files = pack::load(|name| read(&assets, name))?;
    println!(
        "slidepark: files read {:.1} s",
        started.elapsed().as_secs_f32()
    );

    // Wait until Android attaches NativeActivity's window (DisplayId 0) before xrCreateSession,
    // otherwise Horizon OS registers the OpenXR client with DisplayId -1 and keeps TransitionsFlow up.
    if !wait_for_window(app) {
        return Ok(());
    }

    let mut xr = OpenXrBackend::new(
        XrConfig::new()
            .with_app_name("slidepark")
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(settings.vr.msaa_samples)
            .with_render_scale(settings.vr.render_scale)
            .with_refresh_rate(settings.vr.refresh_rate)
            .with_space_warp(settings.vr.space_warp)
            .with_layer_sharpening(true)
            .with_performance_level(XrPerformanceLevel::Boost)
            .with_optional_features(
                HDR_COMPACT_FEATURES
                    | MULTIVIEW_FEATURES
                    | SHADER_F16_FEATURES
                    | SUBGROUP_FEATURES
                    | TEXTURE_COMPRESSION_FEATURES,
            ),
    )?;
    println!(
        "slidepark: headset session open, {}x{} per eye, {:?}",
        xr.eye_extent()[0],
        xr.eye_extent()[1],
        xr.device().features(),
    );

    let mut options = LoadOptions {
        quality: BakeQuality::Shipped,
        cache_dir: app.internal_data_path().unwrap_or_default(),
        only_zone: settings.zone,
        files: files.clone(),
        ..LoadOptions::default()
    };
    settings.vr.apply_to_load_options(&mut options);
    let (tx, rx) = mpsc::channel();
    let vr_cfg = settings.vr;
    let apply_vr = settings.apply_vr_scene;
    let without = settings.without.clone();
    let mute = settings.mute;
    let loader_files = files.clone();
    thread::spawn(move || {
        let result = Builder::new(options, None)
            .run()
            .map(|mut world| {
                if apply_vr {
                    vr_cfg.apply_to_world(&mut world);
                }
                trial::leave_out(&mut world, &without);
                loader_files.evict(|path| !path.starts_with("audio/"));
                let audio = Audio::load_and_open(&loader_files, mute)
                    .map_err(|e| eprintln!("slidepark: playing without sound: {e}"))
                    .ok()
                    .map(Box::new);
                loader_files.evict(|_| true);
                (world, audio)
            })
            .map_err(|e| e.to_string());
        let _ = tx.send(result);
    });
    let mut stage = Stage::Loading(rx);
    let mut painter = Painter::new(settings.vr.finish)
        .with_prepass(settings.vr.depth_prepass)
        .with_shadow_quality(settings.vr.shadow_quality)
        .with_shadow_atlas_size(settings.vr.shadow_atlas_size)
        .with_water_scene_capture(settings.vr.water == slidepark::vr::WaterMode::Planar);
    painter.set_hidden_area_masks(
        xr.hidden_area_mask(0)
            .map(|m| (m.vertices.as_slice(), m.indices.as_slice())),
        xr.hidden_area_mask(1)
            .map(|m| (m.vertices.as_slice(), m.indices.as_slice())),
    );
    let loading_scene = Scene::new().with_background(0x0c1f20);
    let mut loading_renderer: Option<relic_xr::Renderer> = None;
    let mut prev_origin: Option<XrPose> = None;
    let mut report = Report::new();
    loop {
        let wait = if xr.state().is_running() {
            Duration::ZERO
        } else {
            Duration::from_millis(20)
        };
        if !pump(app, wait) || xr.poll_events()?.is_exiting() {
            return Ok(());
        }
        stage = match stage {
            Stage::Loading(rx) => match rx.try_recv() {
                Err(TryRecvError::Empty) => Stage::Loading(rx),
                Err(TryRecvError::Disconnected) => {
                    return Err("world loader thread exited unexpectedly".into());
                }
                Ok(Err(err)) => return Err(err.into()),
                Ok(Ok((world, audio))) => {
                    println!("slidepark: loaded {:.1} s", started.elapsed().as_secs_f32());
                    play(world, audio, &settings)?
                }
            },
            playing => playing,
        };
        let Some(mut frame) = xr.begin_frame()? else {
            continue;
        };
        if settings.still {
            trial::hold_still(&mut frame.views);
        }
        match &mut stage {
            Stage::Loading(_) => {
                // Submit an empty 0-layer OpenXR frame while the background thread loads so
                // Horizon OS keeps its clean loading screen until Stage::Playing renders.
                xr.end_empty_frame(&frame)?;
            }
            Stage::Playing { player, audio } => {
                let began = Instant::now();
                let dt = report.frame(&frame);
                let origin = player.step(&frame, dt)?;
                let game = player.game_mut();
                game.prepare_frame();
                if let Some(audio) = audio {
                    audio.update(game);
                }
                let stepped = began.elapsed();
                if let Some(view) = game.view(1.0) {
                    let eyes = frame.views.transformed_by(origin);
                    let formats = xr.target_formats();
                    let extent = xr.eye_extent();
                    let delta_pose = prev_origin.replace(origin).map_or(XrPose::IDENTITY, |prev| {
                        let inv_rot = prev.orientation.conjugate();
                        XrPose::new(
                            inv_rot * (origin.position - prev.position),
                            inv_rot * origin.orientation,
                        )
                    });
                    let use_multiview = settings.vr.multiview
                        && xr.is_array_swapchain()
                        && painter.can_draw_multiview(xr.device(), formats, &view);
                    let use_space_warp = settings.vr.space_warp && xr.supports_space_warp();
                    let slot = view.slot;
                    match (use_multiview, use_space_warp) {
                        (true, true) => {
                            xr.render_multiview_frame_with_space_warp(
                                &frame,
                                delta_pose,
                                &mut |device, queue, encoder, color_array, sw| {
                                    painter.draw_multiview(
                                        device,
                                        queue,
                                        encoder,
                                        color_array,
                                        extent,
                                        formats,
                                        &view,
                                        &eyes,
                                    );
                                    painter.draw_space_warp_motion(
                                        device,
                                        queue,
                                        encoder,
                                        slot,
                                        &eyes,
                                        SpaceWarpMotionTarget::Multiview {
                                            motion_array: sw.array_motion,
                                            depth_array: sw.array_depth,
                                        },
                                    );
                                },
                            )?;
                        }
                        (true, false) => {
                            xr.render_multiview_frame_with(
                                &frame,
                                &mut |device, queue, encoder, color_array| {
                                    painter.draw_multiview(
                                        device,
                                        queue,
                                        encoder,
                                        color_array,
                                        extent,
                                        formats,
                                        &view,
                                        &eyes,
                                    );
                                },
                            )?;
                        }
                        (false, true) => {
                            xr.render_frame_with_space_warp(
                                &frame,
                                delta_pose,
                                &mut |device, queue, encoder, targets, sw| {
                                    let canvas = Canvas {
                                        device,
                                        queue,
                                        encoder,
                                        eyes: targets,
                                    };
                                    painter.draw(canvas, &view, &eyes);
                                    painter.draw_space_warp_motion(
                                        device,
                                        queue,
                                        encoder,
                                        slot,
                                        &eyes,
                                        SpaceWarpMotionTarget::Stereo {
                                            left_motion: sw.left_motion,
                                            right_motion: sw.right_motion,
                                            left_depth: sw.left_depth,
                                            right_depth: sw.right_depth,
                                        },
                                    );
                                },
                            )?;
                        }
                        (false, false) => {
                            xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
                                let canvas = Canvas {
                                    device,
                                    queue,
                                    encoder,
                                    eyes: targets,
                                };
                                painter.draw(canvas, &view, &eyes);
                            })?;
                        }
                    }
                } else {
                    // Always pair xrBeginFrame with xrEndFrame even if no scene view is ready.
                    xr.render_frame_with(&frame, &mut |device, queue, encoder, eyes| {
                        let renderer = loading_renderer
                            .get_or_insert_with(|| relic_xr::Renderer::new(device, eyes.formats()));
                        renderer.encode_stereo_into(
                            device,
                            queue,
                            encoder,
                            &loading_scene,
                            &frame.views,
                            eyes,
                        );
                    })?;
                }
                report.add(stepped, began.elapsed() - stepped, &painter, game);
            }
        }
    }
}

/// Starts the game in a loaded world.
fn play(world: World, audio: Option<Box<Audio>>, settings: &Settings) -> BuildResult<Stage> {
    let player = if settings.script {
        Player::script(world, settings.zone)?
    } else {
        Player::wearer(world, settings.zone)?
    };
    Ok(Stage::Playing { player, audio })
}

/// Reads a file from the APK.
fn read(assets: &AssetManager, name: &str) -> BuildResult<Bytes> {
    let path = CString::new(name)?;
    let mut asset = assets
        .open(&path)
        .ok_or_else(|| format!("{name} is not in the APK"))?;
    let bytes = asset
        .buffer()
        .map_err(|e| format!("{name} could not be read from the APK: {e}"))?;
    Ok(Bytes::from(bytes))
}

/// Waits for Android to attach the activity's native window before creating the OpenXR session.
/// Returns `false` if the activity is destroyed before a window appears.
fn wait_for_window(app: &AndroidApp) -> bool {
    let mut ready = app.native_window().is_some();
    let mut going = true;
    while going && !ready {
        app.poll_events(Some(Duration::from_millis(16)), |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) => ready = true,
            PollEvent::Main(MainEvent::Destroy) => going = false,
            _ => {}
        });
        if app.native_window().is_some() {
            ready = true;
        }
    }
    going
}

/// Handles Android's events. Returns whether the app goes on.
fn pump(app: &AndroidApp, wait: Duration) -> bool {
    let mut going = true;
    app.poll_events(Some(wait), |event| match event {
        PollEvent::Main(MainEvent::Destroy) => going = false,
        // The controllers come through OpenXR; Android's own queue must still be emptied.
        PollEvent::Main(MainEvent::InputAvailable) => {
            if let Ok(mut events) = app.input_events_iter() {
                while events.next(|_| InputStatus::Unhandled) {}
            }
        }
        _ => {}
    });
    going
}

/// Frame statistics, printed to the log.
struct Report {
    last: Option<i64>,
    frames: u32,
    seconds: f32,
    late: u32,
    game: Duration,
    draw: Duration,
}

impl Report {
    fn new() -> Self {
        Self {
            last: None,
            frames: 0,
            seconds: 0.0,
            late: 0,
            game: Duration::ZERO,
            draw: Duration::ZERO,
        }
    }

    /// The time from the frame before to `frame`, as the headset will show them.
    fn frame(&mut self, frame: &XrFrame) -> f32 {
        let now = frame.predicted_display_time_nanos;
        let nanos = now
            - self
                .last
                .replace(now)
                .unwrap_or(now - frame.predicted_display_period_nanos);
        let dt = nanos as f32 * 1e-9;
        self.frames += 1;
        self.seconds += dt;
        if nanos > frame.predicted_display_period_nanos * 3 / 2 {
            self.late += 1;
        }
        dt.clamp(1e-4, LONGEST_FRAME)
    }

    fn add(&mut self, game: Duration, draw: Duration, painter: &Painter, now: &Game) {
        self.game += game;
        self.draw += draw;
        if self.seconds < REPORT_SECONDS {
            return;
        }
        let per_frame = |time: Duration| time.as_secs_f32() * 1000.0 / self.frames as f32;
        let stats = painter.stats();
        println!(
            "slidepark: {:.1} fps, {} late of {}, cpu game {:.1} ms draw {:.1} ms, {} draws, {} k triangles, {:?}",
            self.frames as f32 / self.seconds,
            self.late,
            self.frames,
            per_frame(self.game),
            per_frame(self.draw),
            stats.draw_calls,
            stats.triangles / 1000,
            now.stage(),
        );
        *self = Self {
            last: self.last,
            ..Self::new()
        };
    }
}
