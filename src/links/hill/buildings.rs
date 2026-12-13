//! The four buildings as they look from outside: the domed stone observatory, the iron and
//! glass greenhouse, the Art Deco cinema and the brick tram depot. The rides only ever see
//! them from the hillside, so each is a shell with a real silhouette and textured faces.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::shapes::{card, dome, ivy_run};
use super::weather::Weather;
use super::{CINEMA, Hour, OBSERVATORY};
use crate::assets::uv;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// Radius of the observatory drum's outer face.
pub(in super::super) const DRUM_RADIUS: f32 = 6.5;

fn observatory(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    ivy: &mut Batch,
    weather: &mut Weather,
) -> BuildResult<()> {
    let o = OBSERVATORY;
    weather.drum(o + Vec3::Y * 1.1, DRUM_RADIUS, 7.8);
    let stone = ctx.material(scene, "stone_wall", 3.0)?;
    let metal = ctx
        .material(scene, "dome_metal", 3.0)?
        .with_metallic(0.55)
        .with_normal_scale(0.7);
    let dark = StandardMaterial::from_hex(0x101010).with_roughness(0.9);

    let wall_height = 9.4;
    let mut drum = uv::cylinder_m(DRUM_RADIUS, wall_height, 56, (0.0, TAU), false);
    for v in &mut drum.vertices {
        v.pos[1] += wall_height * 0.5;
    }
    let mut stones = Batch::new();
    stones.append(&drum, Mat4::from_translation(o));
    // Plinth, string course and cornice.
    for (y, radius, height) in [
        (0.0, 6.95, 1.1),
        (4.6, 6.62, 0.28),
        (wall_height - 0.5, 6.85, 0.6),
    ] {
        let mut ring = uv::cylinder_m(radius, height, 56, (0.0, TAU), false);
        ring.vertices
            .iter_mut()
            .for_each(|v| v.pos[1] += height * 0.5);
        stones.append(&ring, Mat4::from_translation(o + Vec3::Y * y));
        let mut cap = uv::disc_m(radius, 56);
        cap.vertices.iter_mut().for_each(|v| v.pos[1] = height);
        stones.append(&cap, Mat4::from_translation(o + Vec3::Y * y));
    }

    let dome_base = o + Vec3::Y * (wall_height + 0.1);
    scene.add(
        Mesh::new(Geometry::custom(dome(6.3, 0.0, FRAC_PI_2)), metal)
            .with_name("observatory-dome")
            .with_position(dome_base),
    );
    // The shutter: two raised rails over the dome with the dark slit between them.
    let mut rails = Batch::new();
    let mut slit = Batch::new();
    // The slit is turned to where the sun is going down.
    let slit_yaw = hour.sun_dir.z.atan2(hour.sun_dir.x);
    let across = Vec3::new(-slit_yaw.sin(), 0.0, slit_yaw.cos());
    let along = Vec3::new(slit_yaw.cos(), 0.0, slit_yaw.sin());
    for i in 0..14 {
        let e = |j: i32| 0.12 + (FRAC_PI_2 + 0.5 - 0.12) * j as f32 / 14.0;
        let point = |j: i32, r: f32| dome_base + (along * e(j).cos() + Vec3::Y * e(j).sin()) * r;
        for side in [-1.0_f32, 1.0] {
            rails.beam(
                point(i, 6.42) + across * (side * 0.95),
                point(i + 1, 6.42) + across * (side * 0.95),
                0.22,
                0.3,
            );
        }
        slit.beam(point(i, 6.33), point(i + 1, 6.33), 1.75, 0.08);
    }
    // Standing seams up the dome between its plates, lap joints round it, the gutter it turns
    // on and a finial: what a riveted dome shows from a distance.
    for k in 0..28 {
        let a = slit_yaw + (k as f32 + 0.5) / 28.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        // The seams stop at the shutter rails on the slit's side of the dome.
        let aside = out.dot(across).abs();
        let top = if aside < 1.2 / 6.3 && out.dot(along) > 0.0 {
            continue;
        } else if aside < 0.25 {
            1.1
        } else {
            1.42
        };
        for j in 0..10 {
            let e = |j: i32| 0.02 + (top - 0.02) * j as f32 / 10.0;
            let p = |j: i32| dome_base + (out * e(j).cos() + Vec3::Y * e(j).sin()) * 6.33;
            rails.beam(p(j), p(j + 1), 0.07, 0.1);
        }
    }
    for (elevation, size) in [(0.0_f32, 0.2_f32), (0.42, 0.05), (0.84, 0.05), (1.2, 0.05)] {
        let (r, y) = (6.34 * elevation.cos(), 6.34 * elevation.sin());
        for k in 0..48 {
            let p = |k: i32| {
                let a = k as f32 / 48.0 * TAU;
                dome_base + Vec3::new(a.cos() * r, y, a.sin() * r)
            };
            rails.beam(p(k), p(k + 1), size * 1.6, size);
        }
    }
    rails.cone(
        dome_base + Vec3::Y * 6.25,
        dome_base + Vec3::Y * 6.7,
        0.5,
        0.12,
        10,
    );
    rails.rod(
        dome_base + Vec3::Y * 6.7,
        dome_base + Vec3::Y * 8.0,
        0.035,
        5,
    );
    add_batch(scene, rails, metal, "observatory-shutter", true);
    add_batch(scene, slit, dark, "observatory-slit", false);

    // Windows on two storeys, photographed and set into the wall.
    let window = ctx.assets.texture("links/obs_window.jpg", TexKind::Color)?;
    let window_aspect = window.width() as f32 / window.height() as f32;
    let window_material = StandardMaterial::new([0.95, 0.95, 0.95], 0.0, 0.85)
        .with_albedo_map(register(scene, &window));
    let mut windows = Batch::new();
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.25;
        let n = Vec3::new(a.cos(), 0.0, a.sin());
        for (y, h) in [(1.5, 2.5), (5.3, 2.7)] {
            let side = Vec3::new(-a.sin(), 0.0, a.cos()) * (h * window_aspect * 0.5 + 0.12);
            for (lift, depth) in [(-0.08_f32, 0.2_f32), (h + 0.1, 0.14)] {
                let at = o + n * DRUM_RADIUS + Vec3::Y * (y + lift);
                stones.beam(at - side, at + side, depth * 2.0, 0.18);
            }
            card(
                &mut windows,
                o + n * (DRUM_RADIUS + 0.03) + Vec3::Y * y,
                n,
                h * window_aspect,
                h,
            );
        }
        if i % 2 == 0 {
            let side = Vec3::new(-a.sin(), 0.0, a.cos());
            let top = o + n * DRUM_RADIUS + Vec3::Y * (5.0 + 3.0 * hash1(i, 3));
            ivy_run(ivy, top - side * 2.0, top + side * 2.0, n, 3, 100 + i);
        }
    }
    add_batch(scene, stones, stone, "observatory-drum", true);
    add_batch(
        scene,
        windows,
        window_material,
        "observatory-windows",
        false,
    );
    Ok(())
}

fn cinema(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    ivy: &mut Batch,
    weather: &mut Weather,
) -> BuildResult<()> {
    let c = CINEMA;
    let (half_x, half_z, height) = (7.0_f32, 11.0_f32, 9.0_f32);
    for side in [-1.0_f32, 1.0] {
        let foot = c + Vec3::new(side * (half_x + 0.01), 0.7, 0.0);
        weather.wall(
            foot + Vec3::Z * (side * half_z),
            foot - Vec3::Z * (side * half_z),
            height - 0.7,
            Vec3::X * side,
        );
    }
    weather.wall(
        c + Vec3::new(half_x, 0.7, -half_z - 0.01),
        c + Vec3::new(-half_x, 0.7, -half_z - 0.01),
        height - 0.7,
        Vec3::NEG_Z,
    );
    let stucco = ctx.material(scene, "stucco", 3.0)?;
    let concrete = ctx.material(scene, "concrete", 2.0)?;
    let rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.5);

    let mut body = Batch::new();
    body.append(
        &uv::box_m(Vec3::new(2.0 * half_x, height, 2.0 * half_z)),
        Mat4::from_translation(c + Vec3::Y * (height * 0.5)),
    );
    // Pilasters down the long sides and a lower stage block at the rear.
    for side in [-1.0_f32, 1.0] {
        for i in 0..5 {
            let z = -half_z + 2.2 + i as f32 * 4.4;
            body.append(
                &uv::box_m(Vec3::new(0.45, height + 0.5, 0.9)),
                Mat4::from_translation(
                    c + Vec3::new(side * (half_x + 0.1), (height + 0.5) * 0.5, z),
                ),
            );
        }
    }
    add_batch(scene, body, stucco, "cinema-body", true);
    let mut trim = Batch::new();
    // Roof slab, parapet and plinth.
    trim.append(
        &uv::box_m(Vec3::new(2.0 * half_x + 0.5, 0.35, 2.0 * half_z + 0.5)),
        Mat4::from_translation(c + Vec3::Y * (height + 0.18)),
    );
    trim.append(
        &uv::box_m(Vec3::new(2.0 * half_x + 0.4, 0.7, 2.0 * half_z + 0.4)),
        Mat4::from_translation(c + Vec3::Y * 0.35),
    );
    trim.append(
        &uv::box_m(Vec3::new(4.0, 2.4, 3.2)),
        Mat4::from_translation(c + Vec3::new(2.0, height + 1.2, -half_z + 3.0)),
    );
    // The parapet steps down from the front along both sides, and a cornice band runs under it.
    for side in [-1.0_f32, 1.0] {
        for (z, len, rise) in [
            (half_z - 1.6, 1.6, 1.5),
            (half_z - 4.6, 1.4, 0.9),
            (0.0, half_z, 0.45),
        ] {
            trim.cuboid(
                c + Vec3::new(side * (half_x - 0.05), height + 0.35 + rise * 0.5, z),
                Vec3::new(0.22, rise * 0.5, len),
                Quat::IDENTITY,
            );
        }
        trim.cuboid(
            c + Vec3::new(side * (half_x + 0.12), height - 1.0, 0.0),
            Vec3::new(0.16, 0.14, half_z + 0.1),
            Quat::IDENTITY,
        );
        // Blind exit doors in deep reveals, with a step.
        for z in [-6.0_f32, 3.0] {
            trim.cuboid(
                c + Vec3::new(side * (half_x + 0.3), 0.5, z),
                Vec3::new(0.5, 0.2, 1.1),
                Quat::IDENTITY,
            );
        }
    }
    add_batch(scene, trim, concrete, "cinema-trim", true);
    let mut exits = Batch::new();
    for side in [-1.0_f32, 1.0] {
        for z in [-6.0_f32, 3.0] {
            exits.cuboid(
                c + Vec3::new(side * (half_x + 0.04), 1.75, z),
                Vec3::new(0.06, 1.1, 0.8),
                Quat::IDENTITY,
            );
        }
    }
    let mut door = ctx.material(scene, "wood_planks", 1.6)?;
    door.color = [0.2, 0.27, 0.25];
    add_batch(scene, exits, door, "cinema-exits", false);
    // The blade sign: a fin standing off the front corner, lettered down both faces.
    let lettering = ctx.texture(scene, "hill_sign_albedo.jpg", TexKind::Color)?;
    let sign = StandardMaterial::new([1.0, 1.0, 1.0], 0.2, 0.6).with_albedo_map(lettering);
    let mut blade = Batch::new();
    let fin = c + Vec3::new(-half_x + 1.3, 6.4, half_z + 1.35);
    for face in [-1.0_f32, 1.0] {
        let n = Vec3::X * face;
        let right = Vec3::Z * -face * 0.55;
        blade.quad(
            [
                fin + n * 0.09 - right - Vec3::Y * 2.5,
                fin + n * 0.09 + right - Vec3::Y * 2.5,
                fin + n * 0.09 + right + Vec3::Y * 2.5,
                fin + n * 0.09 - right + Vec3::Y * 2.5,
            ],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            n,
        );
    }
    add_batch(scene, blade, sign, "cinema-sign", false);

    // The facade is one photographed elevation, cut to its stepped silhouette, with the parts
    // that stand proud of it built for real.
    let front = ctx
        .assets
        .texture("links/cinema_front_albedo.png", TexKind::Color)?;
    let aspect = front.width() as f32 / front.height() as f32;
    let facade = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.88)
        .with_albedo_map(register(scene, &front))
        .with_alpha_cutoff(0.5);
    let width = 2.0 * half_x + 1.2;
    let mut cards = Batch::new();
    card(
        &mut cards,
        c + Vec3::new(0.0, -0.05, half_z + 0.42),
        Vec3::Z,
        width,
        width / aspect,
    );
    add_batch(scene, cards, facade, "cinema-facade", true);
    let mut marquee = Batch::new();
    marquee.cuboid(
        c + Vec3::new(0.0, 3.55, half_z + 1.6),
        Vec3::new(4.3, 0.32, 1.25),
        Quat::IDENTITY,
    );
    for x in [-3.9_f32, 3.9] {
        marquee.beam(
            c + Vec3::new(x, 3.8, half_z + 2.6),
            c + Vec3::new(x, 6.4, half_z + 0.45),
            0.06,
            0.06,
        );
    }
    marquee.cuboid(fin, Vec3::new(0.08, 2.56, 0.6), Quat::IDENTITY);
    for y in [-1.6_f32, 1.6] {
        marquee.beam(
            fin + Vec3::new(0.0, y, -0.55),
            fin + Vec3::new(0.0, y, -0.95),
            0.06,
            0.06,
        );
    }
    add_batch(scene, marquee, rust, "cinema-marquee", true);

    let top = c + Vec3::new(-half_x - 0.36, height - 0.4, 0.0);
    ivy_run(
        ivy,
        top - Vec3::Z * 9.0,
        top + Vec3::Z * 9.0,
        Vec3::NEG_X,
        5,
        300,
    );
    let top = c + Vec3::new(half_x + 0.36, height - 1.4, 0.0);
    ivy_run(
        ivy,
        top + Vec3::Z * 9.0,
        top - Vec3::Z * 2.0,
        Vec3::X,
        3,
        310,
    );
    Ok(())
}

/// Adds the four buildings.
pub(super) fn add_buildings(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
) -> BuildResult<()> {
    let mut ivy = Batch::new();
    let mut weather = Weather::default();
    observatory(scene, ctx, hour, &mut ivy, &mut weather)?;
    super::greenhouse::add(scene, ctx, hour, &mut ivy)?;
    cinema(scene, ctx, &mut ivy, &mut weather)?;
    super::depot::add(scene, ctx, hour, &mut ivy, &mut weather)?;
    weather.add(scene, ctx, hour)?;
    let leaves = ctx.assets.texture("links/ivy_albedo.png", TexKind::Color)?;
    let material = StandardMaterial::new([0.75, 0.8, 0.7], 0.0, 0.9)
        .with_albedo_map(register(scene, &leaves))
        .with_alpha_cutoff(0.4)
        .with_double_sided(true);
    add_batch(scene, ivy, material, "ivy", true);
    Ok(())
}
