//! The app's loop: the Android activity's events, the headset's frames, and the game between
//! them.

mod boot;
mod host;

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use android_activity::AndroidApp;
use relic::prelude::Vec3;
use relic::render::{
    HDR_COMPACT_FEATURES, MULTIVIEW_FEATURES, SHADER_F16_FEATURES, SUBGROUP_FEATURES,
    SpaceWarpMotionTarget, TEXTURE_COMPRESSION_FEATURES,
};
use relic_xr::{
    OpenXrBackend, XrBackend, XrConfig, XrPerformanceLevel, XrPose, XrReferenceSpace,
};
use slidepark::audio::{Audio, Bank};
use slidepark::bake::{BakeQuality, SecondLight};
use slidepark::streaming::{StreamingBoot, ZoneStreamer};
use slidepark::vr::lamps::Dimmer;
use slidepark::world::{Builder, LoadOptions};
use slidepark::zone::BuildResult;

use boot::{
    BootPlan, LoadingState, multiview_formats, step_boot_plan, try_finish_loading,
};
use crate::draw::{Canvas, Painter};
use crate::drs::{DrsGovernor, to_xr_foveation};
use crate::loading::LoadingScreen;
use crate::overlays::VrOverlays;
use crate::pack;
use crate::play::Player;
use crate::settings::Settings;
use crate::trial;
use crate::warm::Warming;
use host::{Laps, Report, pump, read, wait_for_window};

/// Active runtime state during gameplay.
struct PlayingState {
    player: Player,
    audio: Option<Box<Audio>>,
    overlays: VrOverlays,
    streamer: Option<ZoneStreamer>,
}

/// What the app is doing.
enum Stage {
    Loading(Box<LoadingState>),
    Playing(Box<PlayingState>),
}

/// Runs until the headset or Android ends the app.
pub fn run(app: &AndroidApp) -> BuildResult<()> {
    let started = Instant::now();
    let mut settings = Settings::read()?;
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

    let swapchain_samples = if settings.vr.multiview {
        1
    } else {
        settings.vr.msaa_samples
    };
    let mut xr = OpenXrBackend::new(
        XrConfig::new()
            .with_app_name("slidepark")
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(swapchain_samples)
            .with_render_scale(settings.vr.render_scale)
            .with_refresh_rate(settings.vr.refresh_rate)
            .with_space_warp(settings.vr.space_warp)
            .with_foveation_level(to_xr_foveation(settings.vr.foveation))
            .with_layer_sharpening_mode(settings.sharpen)
            .with_domain_performance_levels(
                XrPerformanceLevel::Boost,
                XrPerformanceLevel::SustainedLow,
            )
            .with_optional_features(
                HDR_COMPACT_FEATURES
                    | MULTIVIEW_FEATURES
                    | SHADER_F16_FEATURES
                    | SUBGROUP_FEATURES
                    | TEXTURE_COMPRESSION_FEATURES,
            ),
    )?;
    println!(
        "slidepark: headset session open, {}x{} per eye, foveated={} ({:?}), {:?}",
        xr.eye_extent()[0],
        xr.eye_extent()[1],
        xr.is_foveated(),
        xr.foveation_level(),
        xr.device().features(),
    );

    let mut options = LoadOptions {
        quality: BakeQuality::Shipped,
        cache_dir: app.internal_data_path().unwrap_or_default(),
        only_zone: if settings.link.is_some() {
            None
        } else {
            settings.zone
        },
        files: files.clone(),
        second_light: SecondLight::On,
        ..LoadOptions::default()
    };
    settings.vr.apply_to_load_options(&mut options);
    let (plan, total_steps) = if settings.streaming {
        let vr_opt = settings.apply_vr_scene.then_some(settings.vr);
        let boot = StreamingBoot::new(
            options,
            vr_opt,
            settings.zone,
            settings.link,
            settings.later,
        );
        let steps = (boot.total_steps() + 1).max(1);
        (BootPlan::Streamed(Box::new(boot)), steps)
    } else {
        let builder = Builder::new(options, settings.link);
        let steps = (builder.remaining().count() as u32 + 1).max(1);
        (BootPlan::Full(Box::new(builder)), steps)
    };
    let (bank_tx, bank_rx) = mpsc::channel();
    let audio_files = files.clone();
    thread::spawn(move || {
        let _ = bank_tx.send(Bank::load(&audio_files));
    });
    let mut stage = Stage::Loading(Box::new(LoadingState {
        plan: Some(plan),
        built: None,
        bank_rx,
        done_steps: 0,
        total_steps,
        first_frame_drawn: false,
        last_frame_index: 0,
        screen: LoadingScreen::new(),
    }));
    let mut dimmer = Dimmer::default().with_limit(settings.lamps);
    let mut painter = Painter::new(settings.vr.finish)?
        .with_prepass(settings.vr.depth_prepass)
        .with_clusters(settings.clusters)
        .with_occlusion(settings.occlusion)
        .with_shadow_quality(settings.vr.shadow_quality)
        .with_shadow_atlas_size(settings.vr.shadow_atlas_size)
        .with_water_scene_capture(settings.vr.water == slidepark::vr::WaterMode::Planar)
        .with_texture_lod_bias(settings.vr.texture_lod_bias);
    painter.set_hidden_area_masks(
        xr.hidden_area_mask(0)
            .map(|m| (m.vertices.as_slice(), m.indices.as_slice())),
        xr.hidden_area_mask(1)
            .map(|m| (m.vertices.as_slice(), m.indices.as_slice())),
    );
    let mut prev_origin: Option<XrPose> = None;
    let mut drs = DrsGovernor::new(
        settings.vr.drs,
        settings.vr.foveation,
        settings.vr.refresh_rate,
        settings.vr.space_warp,
    );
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
            Stage::Loading(mut load) => {
                if load.first_frame_drawn {
                    step_boot_plan(&mut load, &settings, &files)?;
                    if load.built.is_some() {
                        try_finish_loading(
                            load,
                            &started,
                            &files,
                            &settings,
                            &mut xr,
                            &mut painter,
                        )?
                    } else {
                        Stage::Loading(load)
                    }
                } else {
                    Stage::Loading(load)
                }
            }
            playing => playing,
        };
        let Some(mut frame) = xr.begin_frame()? else {
            continue;
        };
        if settings.still {
            trial::hold_still(&mut frame.views);
        }
        if let Some(every) = settings.flip {
            trial::press_goggles(&mut frame.actions, started.elapsed().as_secs_f32(), every);
        }
        match &mut stage {
            Stage::Loading(load) => {
                load.first_frame_drawn = true;
                load.last_frame_index = frame.frame_index;
                let dt = (frame.predicted_display_period_nanos as f32 * 1e-9).clamp(1e-3, 0.05);
                let fraction = (load.done_steps as f32 / load.total_steps as f32).clamp(0.0, 1.0);
                let screen = &mut load.screen;
                screen.step(dt, &frame.views, fraction);
                xr.set_sub_extent(None);
                let formats = xr.target_formats();
                let extent = xr.eye_extent();
                let use_space_warp = settings.vr.space_warp && xr.supports_space_warp();
                if xr.is_array_swapchain() {
                    if use_space_warp {
                        xr.render_multiview_frame_with_space_warp(
                            &frame,
                            XrPose::IDENTITY,
                            &mut |device, queue, encoder, color_array, sw| {
                                screen.draw_multiview(
                                    device,
                                    queue,
                                    encoder,
                                    color_array,
                                    extent,
                                    formats,
                                    &frame.views,
                                );
                                screen.draw_space_warp(
                                    device,
                                    queue,
                                    encoder,
                                    &frame.views,
                                    SpaceWarpMotionTarget::Multiview {
                                        motion_array: sw.array_motion,
                                        depth_array: sw.array_depth,
                                    },
                                );
                            },
                        )?;
                    } else {
                        xr.render_multiview_frame_with(
                            &frame,
                            &mut |device, queue, encoder, color_array| {
                                screen.draw_multiview(
                                    device,
                                    queue,
                                    encoder,
                                    color_array,
                                    extent,
                                    formats,
                                    &frame.views,
                                );
                            },
                        )?;
                    }
                } else {
                    xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
                        screen.draw_stereo(device, queue, encoder, &frame.views, targets);
                    })?;
                }
            }
            Stage::Playing(playing) => {
                let PlayingState {
                    player,
                    audio,
                    overlays,
                    streamer,
                } = playing.as_mut();
                let began = Instant::now();
                let laps = Laps::since(began);
                let dt = report.frame(&frame);
                let telemetry = report.snapshot();
                // The pull that closes the menu is the menu's, too.
                let menu_was_open = overlays.is_menu_open();
                overlays.step_menu(
                    &frame,
                    telemetry,
                    &mut settings,
                    player,
                    audio,
                    &mut drs,
                    &mut painter,
                    &mut xr,
                    streamer,
                )?;
                if player.take_ended() {
                    overlays.open_again(player, streamer.as_mut())?;
                }
                if let Some(streamer) = streamer {
                    let events = streamer.step(player.game_mut())?;
                    if !events.is_empty() {
                        let events = events.to_vec();
                        player.install_streamed(&events);
                    }
                }
                let menu_open = menu_was_open || overlays.is_menu_open();
                let (origin, haptics) = player.step_with_menu(&frame, dt, menu_open)?;
                for pulse in haptics.iter() {
                    let _ = xr.trigger_haptic_hz(
                        pulse.hand,
                        pulse.amplitude,
                        pulse.duration,
                        pulse.frequency_hz,
                    );
                }
                let told = player.told();
                let game = player.game_mut();
                game.prepare_frame();
                // On a ride the eyes are not where the player got on.
                let (eye, look) = game.view(1.0).map_or_else(
                    || (game.player().eye(), game.player().look_dir()),
                    |view| {
                        let way = view.camera.target - view.camera.eye;
                        (view.camera.eye, way.normalize_or(Vec3::NEG_Z))
                    },
                );
                if settings.apply_vr_scene
                    && let Some(scene) = settings.vr.clamp_stage_lights(game, eye, dimmer.after(dt))
                {
                    if settings.without.contains(&trial::Part::Spots) {
                        trial::round_lamps(scene);
                    }
                    if let Some(film) = settings.film {
                        film.apply(scene, eye, look);
                    }
                }
                if let Some(audio) = audio {
                    audio.update(game);
                }
                overlays.sync_layers(dt, &frame, origin, telemetry, told, game, &mut xr);
                let mv_formats = multiview_formats(&xr, settings.vr.msaa_samples);
                let prepared = began.elapsed();
                if let Some(streamer) = streamer {
                    let warming = Warming {
                        device: xr.device(),
                        queue: xr.queue(),
                        formats: mv_formats,
                        multiview: settings.vr.multiview,
                    };
                    warming.a_little(&mut painter, game, streamer, frame.frame_index);
                }
                let share = if settings.apply_vr_scene {
                    settings.vr.share_of_width(game)
                } else {
                    1.0
                };
                let stepped = began.elapsed();
                if let Some(view) = game.view(1.0) {
                    let eyes = frame.views.transformed_by(origin);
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
                        && painter.can_draw_multiview(xr.device(), mv_formats, &view);
                    let use_space_warp = settings.vr.space_warp && xr.supports_space_warp();
                    let slot = view.slot;
                    drs.set_scene_share(share);
                    let sub = drs.sub_extent(extent);
                    xr.set_sub_extent(sub);
                    let viewport = sub.map(|_| xr.active_sub_extent());
                    if xr.is_foveated() {
                        let desired = drs.desired_foveation();
                        if xr.foveation_level() != desired {
                            let _ = xr.set_foveation_level(desired);
                        }
                    }
                    match (use_multiview, use_space_warp) {
                        (true, true) => {
                            xr.render_multiview_frame_with_space_warp(
                                &frame,
                                delta_pose,
                                &mut |device, queue, encoder, color_array, sw| {
                                    laps.lap(0);
                                    painter.draw_multiview(
                                        device,
                                        queue,
                                        encoder,
                                        color_array,
                                        extent,
                                        viewport,
                                        mv_formats,
                                        &view,
                                        &eyes,
                                    );
                                    laps.lap(1);
                                    painter.draw_space_warp_motion(
                                        device,
                                        queue,
                                        encoder,
                                        &eyes,
                                        SpaceWarpMotionTarget::Multiview {
                                            motion_array: sw.array_motion,
                                            depth_array: sw.array_depth,
                                        },
                                    );
                                    laps.lap(2);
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
                                        viewport,
                                        mv_formats,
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
                                    painter.draw_with_viewport(canvas, viewport, &view, &eyes);
                                    painter.draw_space_warp_motion(
                                        device,
                                        queue,
                                        encoder,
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
                                painter.draw_with_viewport(canvas, viewport, &view, &eyes);
                            })?;
                        }
                    }
                    let cpu_ms = began.elapsed().as_secs_f32() * 1000.0;
                    if drs.observe(dt, cpu_ms, slot) {
                        println!(
                            "slidepark: drs scale={:.2} ({:?}), ffr={:?}",
                            drs.scale(),
                            xr.active_sub_extent(),
                            xr.foveation_level(),
                        );
                    }
                } else {
                    // Always pair xrBeginFrame with xrEndFrame even if no scene view is ready.
                    xr.end_empty_frame(&frame)?;
                }
                report.add(stepped, began.elapsed() - stepped, &painter, game);
                laps.tell([prepared, stepped, began.elapsed()], &painter, game);
            }
        }
    }
}
