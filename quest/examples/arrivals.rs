//! Plays the script, or rides a slide, as the headset app does, with scenes that are loaded and put on
//! the GPU as one goes along, and names every frame that takes long: to find what stands still on an
//! arrival.
//!
//! usage: cargo run --release --manifest-path quest/Cargo.toml --example arrivals -- ASSETS_DIR
//!   [PLACE] [reels=N] [seconds=N] [over=MS] [missing]
//!   ASSETS_DIR is the folder `quest/run.sh` packs (`out/quest/assets`). Without a PLACE the script goes
//!   on from room to room, from where `reels` starts; on a link by name somebody with a headset on rides,
//!   and then keeps still. A frame is named if one part of it takes longer than `over` (12 ms). `missing`
//!   asks, whenever another scene is on screen, what it needs and is not on the GPU, and puts it there.
//!   The times are this computer's, not the headset's; what is made for a frame is the same there:
//!   pipelines, shaders, textures, their views and samplers.

#[allow(dead_code, reason = "the pictures are for other examples")]
mod both_eyes;

use std::path::Path;
use std::time::Instant;

use relic::prelude::WarmBudget;
use relic::render::{GpuContext, GpuContextOptions, wgpu};
use relic_xr::{HeadlessXrBackend, XrBackend, XrConfig, XrReferenceSpace};
use slidepark::app::playthrough::TICK;
use slidepark::bake::{BakeQuality, SecondLight};
use slidepark::files::Bytes;
use slidepark::game::Stage;
use slidepark::route::Later;
use slidepark::streaming::StreamingBoot;
use slidepark::vr::VrPreset;
use slidepark::vr::lamps::Dimmer;
use slidepark::world::{LoadOptions, link_index, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::draw::Painter;
use slidepark_quest::locomotion::LocomotionConfig;
use slidepark_quest::pack;
use slidepark_quest::play::Player;
use slidepark_quest::warm::Warming;

use both_eyes::OnePass;

/// How many pipelines to draw with, to compute with, shaders, textures, views, samplers and layouts there
/// have been.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Made([usize; 7]);

impl Made {
    fn on(instance: &wgpu::Instance) -> Self {
        Self(instance.generate_report().map_or([0; 7], |report| {
            let all = report.hub_report();
            [
                &all.render_pipelines,
                &all.compute_pipelines,
                &all.shader_modules,
                &all.textures,
                &all.texture_views,
                &all.samplers,
                &all.bind_group_layouts,
            ]
            .map(|kind| kind.num_allocated)
        }))
    }
}

impl std::fmt::Display for Made {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [draw, compute, shaders, textures, views, samplers, layouts] = self.0;
        write!(
            f,
            "{draw} pipelines, {compute} to compute, {shaders} shaders, {textures} textures, {views} views, \
             {samplers} samplers, {layouts} layouts"
        )
    }
}

/// What a GPU is asked for here is there at once.
fn now<T>(asked: impl Future<Output = T>) -> T {
    let mut asked = std::pin::pin!(asked);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(there) = asked.as_mut().poll(&mut cx) {
            return there;
        }
        std::thread::yield_now();
    }
}

/// A GPU as the other examples have it, and what knows all that is made on it.
fn counted() -> BuildResult<(wgpu::Instance, GpuContext)> {
    let options = GpuContextOptions::new()
        .with_multiview(true)
        .with_texture_compression(true);
    let like = GpuContext::headless_with(options)?.device;
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = now(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))?;
    let (device, queue) = now(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: like.features(),
        required_limits: like.limits(),
        ..Default::default()
    }))?;
    let gpu = GpuContext {
        adapter,
        device,
        queue,
    };
    Ok((instance, gpu))
}

/// Small enough that nothing but the work before a picture counts.
const EYE: [u32; 2] = [128, 128];

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: arrivals ASSETS_DIR [PLACE] [reels=N] [seconds=N] [over=MS] [missing]".into(),
        );
    };
    let value = |key: &str| rest.iter().find_map(|given| given.strip_prefix(key));
    let place = rest
        .first()
        .filter(|given| !given.contains('=') && *given != "missing");
    let (zone, link) = place.map_or((None, None), |name| (zone_index(name), link_index(name)));
    if let (Some(name), None, None) = (place, zone, link) {
        return Err(format!("unknown zone or link '{name}'").into());
    }
    let later = value("reels=")
        .map(str::parse)
        .transpose()?
        .map(Later::Summer);
    let seconds: f32 = value("seconds=").map_or(Ok(60.0), str::parse)?;
    let over: f32 = value("over=").map_or(Ok(12.0), str::parse)?;
    let missing = rest.iter().any(|given| given == "missing");

    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let vr = VrPreset::Quest3Crisp.config();
    let mut options = LoadOptions {
        quality: BakeQuality::Shipped,
        files: files.clone(),
        second_light: SecondLight::On,
        ..LoadOptions::default()
    };
    vr.apply_to_load_options(&mut options);
    let mut boot = StreamingBoot::new(options, Some(vr), zone, link, later);
    while boot.step()?.is_some() {}
    let (world, mut streamer) = boot.finish();
    // A ride by itself is somebody with a headset on who keeps still, as in the app.
    let mut player = if link.is_some() {
        let start = later.map_or(slidepark::zones::OBSERVATORY, Later::starts_in);
        Player::wearer(
            world,
            &files,
            start,
            link,
            later,
            false,
            LocomotionConfig::default(),
        )?
    } else {
        Player::script(world, zone, later, false)?
    };

    let mut xr = HeadlessXrBackend::new(
        XrConfig::new()
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_eye_resolution(EYE[0], EYE[1]),
    )?;
    let still = xr
        .begin_frame()?
        .ok_or("the simulated headset gave no frame")?;
    let (instance, gpu) = counted()?;
    let pass = OnePass::on(gpu, EYE, vr.msaa_samples)?
        .ok_or("this computer cannot draw both eyes at once")?;
    let mut painter = Painter::new(vr.finish)?
        .with_prepass(vr.depth_prepass)
        .with_shadow_quality(vr.shadow_quality)
        .with_shadow_atlas_size(vr.shadow_atlas_size);
    let warming = Warming {
        device: &pass.gpu.device,
        queue: &pass.gpu.queue,
        formats: pass.formats,
        multiview: true,
    };
    warming.all(&mut painter, player.game_mut(), Some(&mut streamer), 0);
    let mut made = Made::on(&instance);
    println!("ready with {made}");
    let mut dimmer = Dimmer::default();
    let mut scene = "";
    for frame in 1_u64.. {
        let mut clock = Instant::now();
        let mut lap = || {
            let ms = clock.elapsed().as_secs_f32() * 1000.0;
            clock = Instant::now();
            ms
        };
        let events = streamer.step(player.game_mut())?.to_vec();
        player.install_streamed(&events);
        let load = lap();
        let (origin, _) = player.step(&still, TICK)?;
        let game = player.game_mut();
        game.prepare_frame();
        let eye = (game.view(1.0)).map_or(game.player().eye(), |view| view.camera.eye);
        let _ = vr.clamp_stage_lights(game, eye, dimmer.after(TICK));
        let step = lap();
        warming.a_little(&mut painter, game, &mut streamer, frame);
        let warm = lap();
        let at = frame as f32 * TICK;
        let view = game.view(1.0).ok_or("the scene on screen is not loaded")?;
        let now = match game.stage() {
            Stage::Zone(at) => game.world.zone(at).map_or("nowhere", |z| z.name),
            Stage::Link(at) => game.world.link(at).map_or("nowhere", |l| l.name),
        };
        let new = std::mem::replace(&mut scene, now) != now;
        if new && missing {
            let exposure = view.post.exposure;
            let had = painter.warm_scene(warming, view.scene, exposure, WarmBudget::unlimited());
            println!("{at:7.2} s {now}: it lacked {had:?}, {:.1} ms", lap());
        }
        let eyes = still.views.transformed_by(origin);
        let one = pass.draw(&mut painter, &view, &eyes)?.is_some();
        let draw = lap();
        let had = std::mem::replace(&mut made, Made::on(&instance));
        // A texture and its views come and go; what draws with them does not.
        let more = had.0[..3] != made.0[..3] || made.0[3] > had.0[3] + 2;
        if more || new {
            println!("{at:7.2} s {now}: from {had} to {made}");
        }
        if new || more || [load, step, warm, draw].into_iter().any(|ms| ms > over) {
            println!(
                "{at:7.2} s {now}: loading {load:.1} ms, game {step:.1}, warming {warm:.1}, drawing {draw:.1}{}{}",
                if new { ", first picture" } else { "" },
                if one { "" } else { ", needs two passes" }
            );
        }
        if at > seconds {
            break;
        }
    }
    Ok(())
}
