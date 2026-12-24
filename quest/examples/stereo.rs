//! Draws what the headset app draws, without a headset: the scripted playthrough of one zone
//! or ride, with both eyes side by side in a PNG at each of its screenshots. With the `direct` finish both eyes are drawn in one
//! pass, as on the headset, if this computer can: then the draws and triangles are the headset's.
//!
//! usage: cargo run --release --manifest-path quest/Cargo.toml --example stereo -- ASSETS_DIR OUT_DIR PLACE [FINISH] [PRESET] [FILM] [then] [list] [whole]
//!   [every] [follow] [ride=LINK] [lamps=N] [reels=N] [eye=WxH]
//!   ASSETS_DIR is the folder `quest/run.sh` packs (`out/quest/assets`); PLACE is a zone or a link
//!   by name (`pier`, `film-house-pier`); FINISH is `direct`,
//!   `low`, `balanced` or `high`; PRESET is `raw`, `performance`, `balanced`, `fidelity` or
//!   `crisp`; FILM is what the app's `film` setting takes (see [`FilmTrial`]), or `-` for the film as
//!   it is; `then` starts with the goggles on, as the rides of the third lap are ridden;
//!   `list` tells for each picture what its triangles are spent on; `ride` loads a room together with
//!   that ride and the room at its other end, whose tubes are joined; `whole` leaves the rooms of the
//!   third lap all their triangles, and `alive` leaves them the lamps of 1936, to compare with; `every`
//!   writes a small picture of the left eye for each sixtieth of a second instead, to look for flashes, and
//!   says what each of these frames draws;
//!   `follow` sets the lamps in each frame, as the app does, and not only for each picture: to see a room
//!   while its lamps go down;
//!   `occlusion` lets the GPU leave out what lies behind something, `moves` compares each picture with
//!   one where it leaves out nothing, during sudden movements of the head (see `head_moves`);
//!   `lamps` leaves on at most so many lamps beside the baked light, like the app's setting;
//!   `reels` comes back to a room of the third lap with so many reels already found;
//!   `eye` is the size of the picture for each eye, `1075x1126` on the headset by itself;
//!   `release` lets go of the pixels of all textures after the first picture, as the headset does.

mod both_eyes;
mod head_moves;

use std::path::Path;

use relic::prelude::{Scene, TextureId, Vec3};
use relic_xr::{HeadlessXrBackend, XrBackend, XrConfig, XrReferenceSpace};
use slidepark::app::playthrough::{Playthrough, Route, TICK};
use slidepark::assets::shrink::MOBILE_TEXELS;
use slidepark::bake::{BakeQuality, SecondLight};
use slidepark::files::Bytes;
use slidepark::game::Stage;
use slidepark::quality::QualityPreset;
use slidepark::render::write_png;
use slidepark::route::Later;
use slidepark::vr::lamps::Dimmer;
use slidepark::vr::{VrFinish, VrPreset};
use slidepark::world::{LoadOptions, World, link_index, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::draw::{Canvas, Finish, Painter};
use slidepark_quest::pack;
use slidepark_quest::rig::{Head, Rig};
use slidepark_quest::trial::FilmTrial;
use slidepark_quest::weigh;

use both_eyes::OnePass;

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, out, place, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: stereo ASSETS_DIR OUT_DIR PLACE [FINISH] [PRESET] [FILM] [then] [list]".into(),
        );
    };
    let (zone, link) = (zone_index(place), link_index(place));
    let route = (zone.map(Route::Zone))
        .or(link.map(Route::Link))
        .ok_or_else(|| format!("unknown zone or link '{place}'"))?;
    let preset = match rest.get(1).map(String::as_str) {
        None | Some("raw") => None,
        Some(name) => {
            Some(VrPreset::parse(name).ok_or_else(|| format!("unknown preset '{name}'"))?)
        }
    };
    let mut vr = preset.map(VrPreset::config);
    if let Some(cfg) = vr
        .as_mut()
        .filter(|_| rest.iter().any(|given| given == "whole"))
    {
        cfg.thin = false;
    }
    let finish = match rest.first().map(String::as_str) {
        None => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some("auto") => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some(name) => VrFinish::parse(name).ok_or_else(|| format!("unknown finish '{name}'"))?,
    };
    let film = (rest.get(2).filter(|text| *text != "-"))
        .map(|text| FilmTrial::parse(text))
        .transpose()?;
    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let second_light = match rest.iter().any(|given| given == "alive") {
        true => SecondLight::Off,
        false => SecondLight::On,
    };
    let mut opts = LoadOptions {
        quality: BakeQuality::Shipped,
        only_zone: zone,
        only_link: link,
        files,
        max_texels: Some(MOBILE_TEXELS),
        second_light,
        ..LoadOptions::default()
    };
    if let Some(cfg) = &vr {
        cfg.apply_to_load_options(&mut opts);
    }
    // The tube of a ride reaches into the rooms at both its ends.
    let ride = rest.iter().find_map(|given| given.strip_prefix("ride="));
    let mut world = match ride.map(|name| link_index(name).ok_or(name)) {
        Some(Ok(ride)) => World::load_ride(&opts, ride)?,
        Some(Err(name)) => return Err(format!("unknown ride '{name}'").into()),
        None => World::load(&opts)?,
    };
    if let Some(cfg) = &vr {
        let began = std::time::Instant::now();
        cfg.apply_to_world(&mut world);
        println!("adapted in {:.2} s", began.elapsed().as_secs_f32());
    }
    let samples = vr.map_or(4, |c| c.msaa_samples);
    let size = match rest.iter().find_map(|given| given.strip_prefix("eye=")) {
        Some(text) => (text.split_once('x'))
            .and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]))
            .ok_or_else(|| format!("eye={text}: expected WIDTHxHEIGHT"))?,
        None => [840, 880],
    };
    let mut xr = HeadlessXrBackend::new(
        XrConfig::new()
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(samples)
            .with_eye_resolution(size[0], size[1]),
    )?;
    let one_pass = match finish {
        Finish::Direct if vr.is_some_and(|c| c.multiview) => OnePass::new(size, samples)?,
        _ => None,
    };
    let mut painter = Painter::new(finish)?;
    if let Some(cfg) = &vr {
        painter = painter
            .with_prepass(cfg.depth_prepass)
            .with_shadow_quality(cfg.shadow_quality)
            .with_shadow_atlas_size(cfg.shadow_atlas_size)
            .with_water_scene_capture(cfg.water == slidepark::vr::WaterMode::Planar);
    }
    let said = |word: &str| rest.iter().skip(3).any(|given| given == word);
    let occlusion = said("occlusion").then_some(true);
    painter = painter.with_occlusion(occlusion);
    let reels = (rest.iter().find_map(|given| given.strip_prefix("reels=")))
        .map(str::parse)
        .transpose()?;
    let mut run = Playthrough::new(world, route)?.at_later(reels.map(Later::Summer));
    let mut moves = said("moves")
        .then(|| head_moves::Moves::new(finish, vr.as_ref(), occlusion))
        .transpose()?;
    let listing = said("list");
    let every = said("every");
    let follow = said("follow");
    if said("then") {
        run.game = run.game.with_goggles_settled();
    }
    let lamps = (rest.iter().find_map(|given| given.strip_prefix("lamps=")))
        .map(str::parse)
        .transpose()?;
    let mut dimmer = Dimmer::default().with_limit(lamps);
    let mut rig = None;
    let mut shots = 0;
    // Of the shadows, how many were drawn, and how many of those were as in the frame before.
    let mut shadows = [0_u32; 2];
    loop {
        let tick = run.advance()?;
        // Also without a picture: what moves in a scene goes by the frame before.
        run.game.prepare_frame();
        // The light and the lamps go by the frame before as well.
        if let (true, None, Some(cfg)) = (follow, &tick.shot, &vr)
            && let Some(eye) = run.game.view(1.0).map(|view| view.camera.eye)
        {
            cfg.clamp_stage_lights(&mut run.game, eye, dimmer.after(TICK));
        }
        let due = if every {
            Some(run.scene_name().to_owned())
        } else {
            tick.shot
        };
        if let Some(name) = due {
            let Some(frame) = xr.begin_frame()? else {
                return Err("the simulated headset gave no frame".into());
            };
            let (eye, look) = (run.game.view(1.0))
                .map(|view| (view.camera.eye, view.camera.target - view.camera.eye))
                .ok_or("the scene on screen is not loaded")?;
            let look = look.normalize_or(Vec3::NEG_Z);
            // What the headset does to a scene before each frame.
            let scene = match &vr {
                Some(cfg) => {
                    // Between two pictures there is time enough for all light to settle.
                    let dt = if every || follow { TICK } else { 60.0 };
                    cfg.clamp_stage_lights(&mut run.game, eye, dimmer.after(dt))
                }
                None => match run.game.stage() {
                    Stage::Zone(at) => (run.game.world.zones.get_mut(at))
                        .and_then(Option::as_mut)
                        .map(|loaded| &mut loaded.zone.scene),
                    Stage::Link(at) => (run.game.world.links.get_mut(at))
                        .and_then(Option::as_mut)
                        .map(|loaded| &mut loaded.link.scene),
                },
            };
            if let (Some(scene), Some(film)) = (scene, film) {
                film.apply(scene, eye, look);
            }
            let view = run
                .game
                .view(1.0)
                .ok_or("the scene on screen is not loaded")?;
            let forward = view.camera.target - view.camera.eye;
            let origin = rig
                .get_or_insert_with(|| Rig::along(forward, Head::default()))
                .origin(
                    view.camera.eye,
                    forward,
                    true,
                    if every { TICK } else { 10.0 },
                );
            let eyes = frame.views.transformed_by(origin);
            shots += 1;
            if let (Some(moves), Some(pass)) = (&mut moves, &one_pass) {
                let path = Path::new(out).join(format!("{shots:02}-{name}"));
                let found = moves.compare(pass, &view, &eyes, &path)?;
                println!("{shots:02}-{name}: {found}");
                if tick.done {
                    return Ok(());
                }
                continue;
            }
            let drawn = match &one_pass {
                Some(pass) => pass.draw(&mut painter, &view, &eyes)?,
                None => None,
            };
            let single = drawn.is_some();
            let (left, right) = if let Some(both) = drawn {
                both
            } else {
                xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
                    let canvas = Canvas {
                        device,
                        queue,
                        encoder,
                        eyes: targets,
                    };
                    painter.draw(canvas, &view, &eyes);
                })?;
                xr.read_stereo_rgba()?
            };
            let [w, h] = xr.eye_extent();
            if every {
                let path = Path::new(out).join(format!("{shots:05}-{name}.png"));
                let (small, size) = quarter(&left, w as usize, h as usize);
                write_png(&path, size[0], size[1], &small)?;
                let stats = painter.stats();
                shadows[0] += stats.shadow_tiles;
                shadows[1] += stats.cached_shadow_tiles;
                println!(
                    "{shots:05}-{name}: {} draws, {} k triangles, {} of {} shadows drawn again",
                    stats.draw_calls,
                    stats.triangles / 1000,
                    stats.shadow_tiles - stats.cached_shadow_tiles,
                    stats.shadow_tiles,
                );
                if shots % 30 == 0 {
                    print!("{}", weigh::lit(view.scene, eye));
                }
                if tick.done {
                    let [all, kept] = shadows;
                    println!("{shots} pictures, {kept} of {all} shadows kept from the one before");
                    return Ok(());
                }
                continue;
            }
            let path = Path::new(out).join(format!("{shots:02}-{name}.png"));
            write_png(
                &path,
                w * 2,
                h,
                &side_by_side(&left, &right, w as usize * 4),
            )?;
            let stats = painter.stats();
            println!(
                "{}: {} draws, {} k triangles, {}",
                path.display(),
                stats.draw_calls,
                stats.triangles / 1000,
                if single { "one pass" } else { "two passes" }
            );
            if listing {
                if shots == 1 {
                    print!("{}", weigh::memory(view.scene));
                }
                print!("{}", weigh::list(view.scene, &eyes.left_camera()));
            }
            if said("release")
                && let Stage::Zone(at) = run.game.stage()
                && let Some(loaded) = run.game.world.zones.get_mut(at).and_then(Option::as_mut)
            {
                let released = release(&mut painter, &mut loaded.zone.scene);
                let missing = painter.stats().missing_textures;
                println!("  {released} textures released, {missing} missing");
            }
        }
        if tick.done {
            return Ok(());
        }
    }
}

/// Lets go of the pixels of all textures of `scene` that are on the GPU, as the headset does.
fn release(painter: &mut Painter, scene: &mut Scene) -> usize {
    let mut released = 0;
    for at in 0..scene.textures().len() {
        let mut texture = scene.textures()[at].clone();
        if texture.has_pixels() && painter.keep_texture(&mut texture) {
            scene.replace_texture(TextureId::from_raw(at as u32), texture);
            released += 1;
        }
    }
    released
}

/// Two images of `row` bytes a row as one, the first on the left.
fn side_by_side(left: &[u8], right: &[u8], row: usize) -> Vec<u8> {
    left.chunks(row)
        .zip(right.chunks(row))
        .flat_map(|(l, r)| [l, r].concat())
        .collect()
}

/// An image of `w` by `h` pixels at a quarter of its size each way, and that size.
fn quarter(image: &[u8], w: usize, h: usize) -> (Vec<u8>, [u32; 2]) {
    let (across, down) = (w / 4, h / 4);
    let mut small = Vec::with_capacity(across * down * 4);
    for y in 0..down {
        for x in 0..across {
            for channel in 0..4 {
                let sum: u32 = (0..16)
                    .filter_map(|n| {
                        let (px, py) = (x * 4 + n % 4, y * 4 + n / 4);
                        image.get((py * w + px) * 4 + channel)
                    })
                    .map(|&value| u32::from(value))
                    .sum();
                small.push((sum / 16) as u8);
            }
        }
    }
    (small, [across as u32, down as u32])
}
