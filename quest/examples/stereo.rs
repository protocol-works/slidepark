//! Draws what the headset app draws, without a headset: the scripted playthrough of one zone,
//! with both eyes side by side in a PNG at each of its screenshots.
//!
//! usage: cargo run --release --example stereo -- ASSETS_DIR OUT_DIR ZONE [FINISH] [PRESET]
//!   ASSETS_DIR is the folder `quest/run.sh` packs (`out/quest/assets`); FINISH is `direct`,
//!   `low`, `balanced` or `high`; PRESET is `raw`, `performance`, `balanced` or `fidelity`.

use std::path::Path;

use relic_xr::{HeadlessXrBackend, XrBackend, XrConfig, XrReferenceSpace};
use slidepark::app::playthrough::{Playthrough, Route};
use slidepark::assets::shrink::MOBILE_TEXELS;
use slidepark::bake::BakeQuality;
use slidepark::files::Bytes;
use slidepark::quality::QualityPreset;
use slidepark::render::write_png;
use slidepark::vr::{VrFinish, VrPreset};
use slidepark::world::{LoadOptions, World, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::draw::{Canvas, Finish, Painter};
use slidepark_quest::pack;
use slidepark_quest::rig::{Head, Rig};

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, out, zone, rest @ ..] = args.as_slice() else {
        return Err("usage: stereo ASSETS_DIR OUT_DIR ZONE [FINISH] [PRESET]".into());
    };
    let zone = zone_index(zone).ok_or_else(|| format!("unknown zone '{zone}'"))?;
    let preset = match rest.get(1).map(String::as_str) {
        None | Some("raw") => None,
        Some(name) => Some(VrPreset::parse(name).ok_or_else(|| format!("unknown preset '{name}'"))?),
    };
    let vr = preset.map(VrPreset::config);
    let finish = match rest.first().map(String::as_str) {
        None => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some("auto") => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some(name) => VrFinish::parse(name).ok_or_else(|| format!("unknown finish '{name}'"))?,
    };
    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let mut opts = LoadOptions {
        quality: BakeQuality::Shipped,
        only_zone: Some(zone),
        files,
        max_texels: Some(MOBILE_TEXELS),
        ..LoadOptions::default()
    };
    if let Some(cfg) = &vr {
        cfg.apply_to_load_options(&mut opts);
    }
    let mut world = World::load(&opts)?;
    if let Some(cfg) = &vr {
        cfg.apply_to_world(&mut world);
    }
    let samples = vr.map_or(4, |c| c.msaa_samples);
    let mut xr = HeadlessXrBackend::new(
        XrConfig::new()
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(samples)
            .with_eye_resolution(840, 880),
    )?;
    let mut painter = Painter::new(finish);
    if let Some(cfg) = &vr {
        painter = painter
            .with_prepass(cfg.depth_prepass)
            .with_shadow_quality(cfg.shadow_quality)
            .with_shadow_atlas_size(cfg.shadow_atlas_size)
            .with_water_scene_capture(cfg.water == slidepark::vr::WaterMode::Planar);
    }
    let mut run = Playthrough::new(world, Route::Zone(zone))?;
    let mut rig = None;
    let mut shots = 0;
    loop {
        let tick = run.advance()?;
        if let Some(name) = tick.shot {
            let Some(frame) = xr.begin_frame()? else {
                return Err("the simulated headset gave no frame".into());
            };
            run.game.prepare_frame();
            let view = run
                .game
                .view(1.0)
                .ok_or("the scene on screen is not loaded")?;
            let forward = view.camera.target - view.camera.eye;
            let origin = rig
                .get_or_insert_with(|| Rig::along(forward, Head::default()))
                .origin(view.camera.eye, forward, true);
            let eyes = frame.views.transformed_by(origin);
            xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
                let canvas = Canvas {
                    device,
                    queue,
                    encoder,
                    eyes: targets,
                };
                painter.draw(canvas, &view, &eyes);
            })?;
            shots += 1;
            let (left, right) = xr.read_stereo_rgba()?;
            let [w, h] = xr.eye_extent();
            let path = Path::new(out).join(format!("{shots:02}-{name}.png"));
            write_png(
                &path,
                w * 2,
                h,
                &side_by_side(&left, &right, w as usize * 4),
            )?;
            let stats = painter.stats();
            println!(
                "{}: {} draws, {} k triangles",
                path.display(),
                stats.draw_calls,
                stats.triangles / 1000
            );
        }
        if tick.done {
            return Ok(());
        }
    }
}

/// Two images of `row` bytes a row as one, the first on the left.
fn side_by_side(left: &[u8], right: &[u8], row: usize) -> Vec<u8> {
    left.chunks(row)
        .zip(right.chunks(row))
        .flat_map(|(l, r)| [l, r].concat())
        .collect()
}
