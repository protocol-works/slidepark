//! Times a frame for both eyes on this machine's GPU with parts of the scene left out, one at a
//! time, to see what a frame's time goes on. A desktop GPU only ranks the parts: the numbers
//! that count are the headset's (`quest/run.sh without=shadows`).
//!
//! usage: cargo run --release --example cost -- ASSETS_DIR ZONE [PARTS...]
//!
//! Each of PARTS is a list as `without=` takes it, such as `mesh:sunbeam` or `lamps,shadows`;
//! with none given every part is tried.

use std::path::Path;
use std::time::Instant;

use relic_xr::{HeadlessXrBackend, XrBackend, XrConfig, XrReferenceSpace, wgpu};
use slidepark::assets::shrink::MOBILE_TEXELS;
use slidepark::bake::BakeQuality;
use slidepark::files::{Bytes, Files};
use slidepark::game::Game;
use slidepark::quality::QualityPreset;
use slidepark::world::{LoadOptions, World, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::draw::{Canvas, Finish, Painter};
use slidepark_quest::pack;
use slidepark_quest::rig::{Head, Rig};
use slidepark_quest::trial::{self, Part};

/// Frames drawn before timing starts: pipelines, textures and shadows are then in place.
const WARM: usize = 40;
/// Pixels per eye the headset asks for.
const EYE: [u32; 2] = [1680, 1760];
/// Frames timed.
const TIMED: usize = 120;

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, zone, chosen @ ..] = args.as_slice() else {
        return Err("usage: cost ASSETS_DIR ZONE [PARTS...]".into());
    };
    let zone = zone_index(zone).ok_or_else(|| format!("unknown zone '{zone}'"))?;
    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let everything = measure(&files, zone, &[], EYE)?;
    println!("{:<14} {everything:6.2} ms", "everything");
    let tiny = measure(&files, zone, &[], [64, 64])?;
    println!(
        "{:<14} {tiny:6.2} ms  what does not depend on pixels",
        "64 x 64"
    );
    let every: Vec<String> = Part::ALL.iter().map(|(name, _)| (*name).into()).collect();
    for name in if chosen.is_empty() { &every } else { chosen } {
        let ms = measure(&files, zone, &trial::parse(name)?, EYE)?;
        let saved = (1.0 - ms / everything) * 100.0;
        println!(
            "{:<14} {ms:6.2} ms  saves {saved:4.0} %",
            format!("no {name}")
        );
    }
    let bare = measure(&files, zone, &trial::parse("all")?, EYE)?;
    println!(
        "{:<14} {bare:6.2} ms  saves {:4.0} %",
        "none of them",
        (1.0 - bare / everything) * 100.0
    );
    println!(
        "{:<14} {:6.2} ms",
        "again",
        measure(&files, zone, &[], EYE)?
    );
    Ok(())
}

/// Median milliseconds of a frame with `eye` pixels per eye, from where the player starts.
fn measure(files: &Files, zone: usize, without: &[Part], eye: [u32; 2]) -> BuildResult<f64> {
    let mut world = World::load(&LoadOptions {
        quality: BakeQuality::Shipped,
        only_zone: Some(zone),
        files: files.clone(),
        max_texels: Some(MOBILE_TEXELS),
        ..LoadOptions::default()
    })?;
    if without.is_empty() && eye == EYE {
        describe(&world, zone);
    }
    trial::leave_out(&mut world, without);
    let mut game = Game::start_in_zone(world, zone).ok_or("the zone is not loaded")?;
    let mut xr = HeadlessXrBackend::new(
        XrConfig::new()
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(4)
            .with_eye_resolution(eye[0], eye[1]),
    )?;
    let mut painter = Painter::new(Finish::Graded(QualityPreset::Low))?
        .with_prepass(!without.contains(&Part::Prepass));
    let mut times = Vec::with_capacity(TIMED);
    for index in 0..WARM + TIMED {
        let frame = xr
            .begin_frame()?
            .ok_or("the simulated headset gave no frame")?;
        game.prepare_frame();
        let view = game.view(1.0).ok_or("the scene on screen is not loaded")?;
        let forward = view.camera.target - view.camera.eye;
        let origin = Rig::along(forward, Head::default()).origin(view.camera.eye, forward, false, 0.0);
        let eyes = frame.views.transformed_by(origin);
        let began = Instant::now();
        xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
            let canvas = Canvas {
                device,
                queue,
                encoder,
                eyes: targets,
            };
            painter.draw(canvas, &view, &eyes);
        })?;
        xr.gpu().device.poll(wgpu::PollType::wait_indefinitely())?;
        if index >= WARM {
            times.push(began.elapsed().as_secs_f64() * 1000.0);
        }
    }
    times.sort_by(f64::total_cmp);
    Ok(times[times.len() / 2])
}

/// Prints what a zone's scene is made of.
fn describe(world: &World, zone: usize) {
    use relic::prelude::BlendMode;
    let Some(zone) = world.zone(zone) else {
        return;
    };
    let scene = &zone.zone.scene;
    let count = |which: &dyn Fn(&relic::prelude::MeshEntry) -> bool| {
        scene.meshes().iter().filter(|m| which(m)).count()
    };
    println!(
        "{} meshes: {} let light through, {} with a shader, {} coated or wet, {} parallax, {} lightmapped; {} instanced; lamps: {} point, {} spot; {} mirrors",
        scene.meshes().len(),
        count(&|m| m.shader.is_none() && m.material.blend_mode != BlendMode::Opaque),
        count(&|m| m.shader.is_some()),
        count(&|m| m.material.clearcoat > 0.0 || m.material.wetness > 0.0),
        count(&|m| m.material.parallax.is_some()),
        count(&|m| m.lightmap.is_some()),
        scene.instanced_meshes().len(),
        scene.point_lights().len(),
        scene.spot_lights().len(),
        scene.reflectors().len(),
    );
    for m in scene
        .meshes()
        .iter()
        .filter(|m| m.shader.is_some() || m.material.blend_mode != BlendMode::Opaque)
    {
        println!(
            "  {}: {}",
            scene.graph().node(m.node).map_or("?", |n| n.name.as_str()),
            if m.shader.is_some() {
                "shader"
            } else {
                "see-through"
            }
        );
    }
}
