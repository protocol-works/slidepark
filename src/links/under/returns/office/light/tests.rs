use std::path::Path;

use relic::core::{BakeSettings, bake_irradiance_volume, bake_lightmaps};

use super::super::lamps::{FLICKERS, lamp_at};
use super::super::shell::{CEILING, DEEP, DOOR, WINDOW, at};
use super::super::{ROUNDS, Round, furnish};
use super::*;
use crate::assets::Assets;
use crate::zone::blank_scene;

/// A panel shining from `from` along `way`, `wide` along `x` or, if it faces that way, along `z`.
fn panel(scene: &mut Scene, from: Vec3, way: Vec3, hex: u32, gain: f32, size: Vec2) {
    let mut light = RectAreaLight::new(from, hex, gain, size.x, size.y);
    light.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, way.normalize());
    scene.add_rect_area_light(light);
}

/// The lights of the `k`th round.
fn lamps(scene: &mut Scene, round: &Round) {
    let lamp = lamp_at(round.lamp) - Vec3::Y * 0.02;
    panel(
        scene,
        lamp,
        Vec3::NEG_Y,
        0xf2fff0,
        20.0,
        Vec2::new(1.1, 0.52),
    );
    // What the flickering one gives between flickers.
    let lamp = lamp_at(FLICKERS) - Vec3::Y * 0.02;
    panel(
        scene,
        lamp,
        Vec3::NEG_Y,
        0xeaffea,
        1.1,
        Vec2::new(1.1, 0.52),
    );
    // The corridor, through the blinds and the panes of the doors.
    let (low, high) = WINDOW;
    let middle = (low + high) * 0.5;
    let out = Vec3::new(0.0, -0.35, 1.0);
    let from = at(middle.x, middle.y, DEEP.1 - 0.06);
    panel(scene, from, out, 0xffb05c, 2.0, (high - low) * 0.94);
    let from = at((DOOR.0 + DOOR.1) * 0.5, 1.45, DEEP.1 - 0.01);
    panel(scene, from, out, 0xffa850, 7.0, Vec2::new(0.28, 0.66));
    let from = at(7.49, 1.45, 5.14);
    panel(
        scene,
        from,
        Vec3::new(-1.0, -0.3, 0.0),
        0xffa850,
        8.0,
        Vec2::new(0.28, 0.66),
    );
    // The slide glows too, and through its door when that is open.
    if round.called {
        let from = at(3.55, 1.20, -0.64);
        let size = Vec2::new(0.70, 1.30);
        panel(
            scene,
            from,
            Vec3::new(0.40, -0.15, -0.92),
            0xe6cf62,
            7.0,
            size,
        );
    }
    let from = at(0.3, 0.85, -0.05);
    panel(
        scene,
        from,
        Vec3::new(0.0, -0.1, -1.0),
        0xd9c65a,
        1.0,
        Vec2::new(5.0, 0.9),
    );
}

/// Traces the light of every round into `out/look/light/`, from where `office_light.py` packs the
/// maps, and writes the grid to `assets/`.
#[test]
#[ignore = "minutes of work: run it after a change to the office"]
fn trace_the_light() {
    let number = |name: &str, or: u32| {
        let value = std::env::var(name).ok();
        value.and_then(|v| v.parse().ok()).unwrap_or(or)
    };
    let samples = number("OFFICE_SAMPLES", 220);
    let out = Path::new("out/look/light");
    std::fs::create_dir_all(out).expect("a folder for the maps");
    let mut file = Vec::new();
    for (k, round) in ROUNDS.iter().enumerate() {
        let mut assets = Assets::new();
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut scene = blank_scene(0x000000);
        let nodes = furnish(&mut scene, &mut ctx, round, Mat4::IDENTITY, None).expect("a room");
        lamps(&mut scene, round);
        scene.ambient_light = AmbientLight::new(0xe8ffe8, 0.018);
        let settings = BakeSettings::default()
            .with_texels_per_unit(DENSITY)
            .with_max_atlas_size(1024)
            .with_padding(PADDING)
            .with_samples(samples)
            .with_bounces(4)
            .with_receivers(nodes.iter().filter(|n| n.0.mapped()).map(|n| n.1));
        let baked = bake_lightmaps(&scene, &settings);
        let mut lit: Vec<f32> = (baked.texels().iter())
            .map(|t| t.iter().fold(0.0, |m: f32, v| m.max(*v)))
            .filter(|v| *v > 0.0)
            .collect();
        lit.sort_by(f32::total_cmp);
        let share = |s: f32| lit[((lit.len() - 1) as f32 * s) as usize];
        let white = share(0.9995).max(1.0);
        println!(
            "round {k}: {} x {}, median {:.3}, 90% {:.3}, 99% {:.3}, white {white:.3}",
            baked.width(),
            baked.height(),
            share(0.5),
            share(0.9),
            share(0.99),
        );
        let encode = |v: f32| {
            let v = relic::core::color::linear_channel_to_srgb((v / white).clamp(0.0, 1.0));
            (v * 255.0).round() as u8
        };
        let rgb: Vec<u8> = baked
            .texels()
            .iter()
            .flatten()
            .map(|v| encode(*v))
            .collect();
        let path = out.join(format!("{}.png", ["a", "b", "c"][k]));
        let writer = std::fs::File::create(&path).expect("a file for the map");
        let mut png = png::Encoder::new(writer, baked.width(), baked.height());
        png.set_color(png::ColorType::Rgb);
        png.write_header()
            .and_then(|mut w| w.write_image_data(&rgb))
            .expect("the map is written");

        let counts = GRID.map(|n| n as u32);
        let volume = bake_irradiance_volume(&scene, FROM, TO, counts, &settings);
        let mut cells: Vec<[[f32; 3]; 6]> = Vec::with_capacity(CELLS);
        for z in 0..counts[2] {
            for y in 0..counts[1] {
                for x in 0..counts[0] {
                    cells.push(volume.probe([x, y, z]).expect("a probe").faces);
                }
            }
        }
        heal(&mut cells);
        let most = cells
            .iter()
            .flatten()
            .flatten()
            .fold(0.0_f32, |m, v| m.max(*v));
        file.extend(white.to_le_bytes());
        file.extend(most.to_le_bytes());
        for stuff in Stuff::ALL.into_iter().filter(|s| s.mapped()) {
            let node = nodes
                .iter()
                .find(|n| n.0 == stuff)
                .expect("every stuff is there")
                .1;
            let place = (baked.placements().iter())
                .find(|p| p.node == node)
                .expect("it is baked");
            for v in place.uv_scale.into_iter().chain(place.uv_offset) {
                file.extend(v.to_le_bytes());
            }
            file.extend(corners(&scene, node).to_le_bytes());
        }
        for value in cells.iter().flatten().flatten() {
            file.push(((value / most).sqrt() * 255.0).round() as u8);
        }
    }
    assert_eq!(file.len(), ROUND * ROUNDS.len());
    std::fs::write("assets/links/office_light.bin", file).expect("the grid is written");
}

/// Places of the grid inside something solid are dark: they take the light of those round them.
fn heal(cells: &mut [[[f32; 3]; 6]]) {
    let [nx, ny, nz] = GRID.map(|n| n as i32);
    let mean = |c: &[[f32; 3]; 6]| c.iter().flatten().sum::<f32>() / 18.0;
    let old = cells.to_vec();
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let index = |x: i32, y: i32, z: i32| ((z * ny + y) * nx + x) as usize;
                let near: Vec<&[[f32; 3]; 6]> = [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ]
                .into_iter()
                .map(|(a, b, c)| (x + a, y + b, z + c))
                .filter(|(a, b, c)| {
                    (0..nx).contains(a) && (0..ny).contains(b) && (0..nz).contains(c)
                })
                .map(|(a, b, c)| &old[index(a, b, c)])
                .collect();
                let mut levels: Vec<f32> = near.iter().map(|c| mean(c)).collect();
                levels.sort_by(f32::total_cmp);
                let usual = levels[levels.len() / 2];
                let here = index(x, y, z);
                if mean(&old[here]) > 0.3 * usual {
                    continue;
                }
                let good: Vec<_> = near
                    .into_iter()
                    .filter(|c| mean(c) >= 0.5 * usual)
                    .collect();
                for face in 0..6 {
                    for c in 0..3 {
                        let sum: f32 = good.iter().map(|g| g[face][c]).sum();
                        cells[here][face][c] = sum / good.len().max(1) as f32;
                    }
                }
            }
        }
    }
}

fn corners(scene: &Scene, node: NodeId) -> u32 {
    let mesh = scene
        .meshes()
        .iter()
        .find(|m| m.node == node)
        .expect("a mesh");
    mesh.geometry.to_mesh_data().vertices.len() as u32
}

/// What was traced is what stands there now: if this fails, trace the light again (see above).
#[test]
fn the_light_fits_the_room() {
    for (k, round) in ROUNDS.iter().enumerate() {
        let mut assets = Assets::new();
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut scene = blank_scene(0x000000);
        let light = Light::load(&mut ctx, &mut scene, k).expect("the light of this round");
        let nodes = furnish(&mut scene, &mut ctx, round, Mat4::IDENTITY, Some(&light));
        for (stuff, node) in nodes.expect("a room") {
            if let Some(slot) = slot(stuff) {
                assert_eq!(
                    corners(&scene, node),
                    light.places[slot].1,
                    "{stuff:?} of round {k}"
                );
            }
        }
        // Under the lamp it is brighter than in the corner behind the cabinets.
        let under = lamp_at(round.lamp) - Vec3::Y * (CEILING - 0.6);
        let sum = |c: [f32; 3]| c.iter().sum::<f32>();
        let dark = sum(light.at(at(-4.6, 0.3, 7.0), Vec3::Y));
        assert!(sum(light.at(under, Vec3::Y)) > 3.0 * dark, "round {k}");
    }
}
