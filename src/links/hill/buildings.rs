//! The four buildings as they look from outside: the domed stone observatory, the iron and
//! glass greenhouse, the Art Deco cinema and the brick tram depot. The rides only ever see
//! them from the hillside, so each is a shell with a real silhouette and textured faces.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::shapes::{arched_wall, card, dome, ivy_run, lunette, vault};
use super::{CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};
use crate::assets::uv;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// Half the length (along X) and half the width (along Z) of the depot, and its eaves height.
pub(in super::super) const DEPOT_HALF: (f32, f32) = (20.0, 7.0);
/// Radius of the observatory drum's outer face.
pub(in super::super) const DRUM_RADIUS: f32 = 6.5;

fn observatory(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ivy: &mut Batch) -> BuildResult<()> {
    let o = OBSERVATORY;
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
    add_batch(scene, stones, stone, "observatory-drum", true);

    let dome_base = o + Vec3::Y * (wall_height + 0.1);
    scene.add(
        Mesh::new(Geometry::custom(dome(6.3, 0.0, FRAC_PI_2)), metal)
            .with_name("observatory-dome")
            .with_position(dome_base),
    );
    // The shutter: two raised rails over the dome with the dark slit between them.
    let mut rails = Batch::new();
    let mut slit = Batch::new();
    let slit_yaw = 0.9_f32;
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
    add_batch(
        scene,
        windows,
        window_material,
        "observatory-windows",
        false,
    );
    Ok(())
}

fn greenhouse(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ivy: &mut Batch) -> BuildResult<()> {
    let g = GREENHOUSE;
    let (half_x, half_z, wall, rise) = (15.0_f32, 8.0_f32, 4.2_f32, 5.8_f32);
    let glass = ctx
        .material(scene, "glasshouse", 1.0)?
        .with_uv_scale(0.5, 1.0 / 3.0)
        .with_normal_scale(0.6);
    let stone = ctx.material(scene, "stone_wall", 3.0)?;
    // The frame was painted pale green; the paint has chipped to rust.
    let iron = ctx
        .material(scene, "tram_paint", 1.2)?
        .with_color_hex(0xa9bda6);

    // Stone plinth.
    scene.add(
        Mesh::new(
            Geometry::custom(uv::box_m(Vec3::new(
                2.0 * half_x + 0.5,
                1.0,
                2.0 * half_z + 0.5,
            ))),
            stone,
        )
        .with_name("greenhouse-plinth")
        .with_position(g + Vec3::Y * 0.5),
    );
    let mut glazing = Batch::new();
    let base = g + Vec3::Y * 1.0;
    // Side walls.
    for side in [-1.0_f32, 1.0] {
        let at = base + Vec3::Z * (side * half_z);
        let n = Vec3::Z * side;
        glazing.quad(
            [
                at - Vec3::X * half_x,
                at + Vec3::X * half_x,
                at + Vec3::X * half_x + Vec3::Y * wall,
                at - Vec3::X * half_x + Vec3::Y * wall,
            ],
            [
                [0.0, wall],
                [2.0 * half_x, wall],
                [2.0 * half_x, 0.0],
                [0.0, 0.0],
            ],
            n,
        );
    }
    // End walls with the lunette above; the west door stands open.
    for side in [-1.0_f32, 1.0] {
        let at = base + Vec3::X * (side * half_x);
        let door = if side < 0.0 { 1.4 } else { 0.0 };
        for z_side in [-1.0_f32, 1.0] {
            let (z0, z1) = (z_side * door, z_side * half_z);
            glazing.quad(
                [
                    at + Vec3::Z * z0,
                    at + Vec3::Z * z1,
                    at + Vec3::Z * z1 + Vec3::Y * wall,
                    at + Vec3::Z * z0 + Vec3::Y * wall,
                ],
                [
                    [z0 + half_z, wall],
                    [z1 + half_z, wall],
                    [z1 + half_z, 0.0],
                    [z0 + half_z, 0.0],
                ],
                Vec3::X * side,
            );
        }
        lunette(
            &mut glazing,
            at + Vec3::Y * wall,
            half_z,
            rise,
            side,
            (0.0, 0.0),
        );
    }
    glazing.append(
        &vault(2.0 * half_x, half_z, rise, false),
        Mat4::from_translation(base + Vec3::Y * wall),
    );
    // A raised lantern along the ridge.
    glazing.append(
        &vault(13.0, 2.1, 1.7, false),
        Mat4::from_translation(base + Vec3::Y * (wall + rise + 0.9)),
    );
    for side in [-1.0_f32, 1.0] {
        let at = base + Vec3::new(0.0, wall + rise - 0.5, side * 2.1);
        glazing.quad(
            [
                at - Vec3::X * 6.5,
                at + Vec3::X * 6.5,
                at + Vec3::X * 6.5 + Vec3::Y * 1.4,
                at - Vec3::X * 6.5 + Vec3::Y * 1.4,
            ],
            [[0.0, 1.4], [13.0, 1.4], [13.0, 0.0], [0.0, 0.0]],
            Vec3::Z * side,
        );
        lunette(
            &mut glazing,
            base + Vec3::new(side * 6.5, wall + rise + 0.9, 0.0),
            2.1,
            1.7,
            side,
            (0.0, 0.0),
        );
    }
    add_batch(scene, glazing, glass, "greenhouse-glass", true);

    // The iron frame: arched ribs, eaves, ridge and wall posts.
    let mut frame = Batch::new();
    let rib_count = 11;
    for i in 0..=rib_count {
        let x = -half_x + 2.0 * half_x * i as f32 / rib_count as f32;
        let arc = |j: u32| {
            let t = j as f32 / 16.0 * PI;
            base + Vec3::new(
                x,
                wall + t.sin() * (rise + 0.04),
                -t.cos() * (half_z + 0.04),
            )
        };
        for j in 0..16 {
            frame.beam(arc(j), arc(j + 1), 0.12, 0.14);
        }
        for side in [-1.0_f32, 1.0] {
            let foot = base + Vec3::new(x, 0.0, side * (half_z + 0.04));
            frame.beam(foot, foot + Vec3::Y * wall, 0.12, 0.14);
        }
    }
    for (y, z) in [
        (wall, half_z + 0.05),
        (wall, -half_z - 0.05),
        (wall + rise + 0.05, 0.0),
        (0.05, half_z + 0.05),
        (0.05, -half_z - 0.05),
    ] {
        frame.beam(
            base + Vec3::new(-half_x - 0.1, y, z),
            base + Vec3::new(half_x + 0.1, y, z),
            0.16,
            0.16,
        );
    }
    add_batch(scene, frame, iron, "greenhouse-frame", true);

    for side in [-1.0_f32, 1.0] {
        let top = base + Vec3::new(0.0, wall + 0.6, side * (half_z + 0.02));
        ivy_run(
            ivy,
            top - Vec3::X * (half_x - 1.0),
            top + Vec3::X * (half_x - 1.0),
            Vec3::Z * side,
            7,
            200,
        );
    }
    Ok(())
}

fn cinema(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ivy: &mut Batch) -> BuildResult<()> {
    let c = CINEMA;
    let (half_x, half_z, height) = (7.0_f32, 11.0_f32, 9.0_f32);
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
    add_batch(scene, trim, concrete, "cinema-trim", true);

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

fn depot(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ivy: &mut Batch) -> BuildResult<()> {
    let d = DEPOT;
    let (half_x, half_z) = DEPOT_HALF;
    let (eaves, ridge, thick) = (6.2_f32, 9.6_f32, 0.55_f32);
    let brick = ctx.material(scene, "brick", 2.0)?;
    let roof = ctx.material(scene, "roof_rust", 3.0)?.with_metallic(0.4);
    let concrete = ctx.material(scene, "concrete", 2.0)?;
    let glass = ctx
        .material(scene, "glasshouse", 1.0)?
        .with_uv_scale(0.5, 1.0 / 3.0)
        .with_roughness(0.5);

    let mut walls = Batch::new();
    // Long walls.
    for side in [-1.0_f32, 1.0] {
        walls.cuboid(
            d + Vec3::new(0.0, eaves * 0.5, side * (half_z - thick * 0.5)),
            Vec3::new(half_x, eaves * 0.5, thick * 0.5),
            Quat::IDENTITY,
        );
        // Buttresses between the windows.
        for i in 0..=8 {
            let x = -half_x + 2.0 * half_x * i as f32 / 8.0;
            walls.cuboid(
                d + Vec3::new(x, eaves * 0.5 - 0.3, side * (half_z + 0.12)),
                Vec3::new(0.42, eaves * 0.5 - 0.3, 0.2),
                Quat::IDENTITY,
            );
        }
    }
    // Gable ends: the west one has the doorway the tram leaves by.
    for side in [-1.0_f32, 1.0] {
        let at = d + Vec3::X * (side * half_x);
        let door = if side < 0.0 {
            (0.0, 2.3, 2.9)
        } else {
            (0.0, 0.0, 0.0)
        };
        arched_wall(
            &mut walls,
            at,
            Vec3::Z * -side,
            Vec3::X * side,
            2.0 * half_z,
            eaves,
            door,
            thick,
        );
        // The gable triangle with a round vent.
        for z_side in [-1.0_f32, 1.0] {
            for (offset, n) in [(0.0, side), (-thick * side, -side)] {
                let p = |z: f32, y: f32| at + Vec3::new(offset, eaves + y, z_side * z);
                walls.quad(
                    [
                        p(0.0, 0.0),
                        p(half_z, 0.0),
                        p(half_z * 0.02, ridge - eaves),
                        p(0.0, ridge - eaves),
                    ],
                    [
                        [half_z, ridge - eaves],
                        [0.0, ridge - eaves],
                        [half_z, 0.0],
                        [half_z, 0.0],
                    ],
                    Vec3::X * n,
                );
            }
        }
    }
    add_batch(scene, walls, brick, "depot-walls", true);

    // The roof: two rusted pitches and three glazed lanterns along the ridge.
    let mut sheets = Batch::new();
    let pitch = ((ridge - eaves) / half_z).atan();
    let slope_len = (half_z + 0.5) / pitch.cos();
    for side in [-1.0_f32, 1.0] {
        sheets.cuboid(
            d + Vec3::new(
                0.0,
                (eaves + ridge) * 0.5 + 0.1,
                side * (half_z + 0.5) * 0.5,
            ),
            Vec3::new(half_x + 0.6, 0.06, slope_len * 0.5),
            Quat::from_rotation_x(side * pitch),
        );
    }
    add_batch(scene, sheets, roof, "depot-roof", true);
    let mut lanterns = Batch::new();
    let mut curbs = Batch::new();
    for i in 0..3 {
        let x = -half_x + 7.0 + i as f32 * 13.0;
        let at = d + Vec3::new(x, ridge + 0.1, 0.0);
        curbs.cuboid(at, Vec3::new(4.6, 0.5, 2.3), Quat::IDENTITY);
        for side in [-1.0_f32, 1.0] {
            let p = |dx: f32, y: f32, z: f32| at + Vec3::new(dx, 0.5 + y, side * z);
            lanterns.quad(
                [
                    p(-4.5, 0.0, 2.25),
                    p(4.5, 0.0, 2.25),
                    p(4.5, 1.3, 0.0),
                    p(-4.5, 1.3, 0.0),
                ],
                [[0.0, 2.6], [9.0, 2.6], [9.0, 0.0], [0.0, 0.0]],
                Vec3::new(0.0, 0.86, side * 0.5),
            );
        }
    }
    add_batch(scene, lanterns, glass, "depot-skylights", true);
    add_batch(scene, curbs, roof, "depot-lantern-curbs", true);

    // Arched windows along both sides.
    let window = ctx
        .assets
        .texture("links/depot_window.jpg", TexKind::Color)?;
    let window_material =
        StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.8).with_albedo_map(register(scene, &window));
    let mut windows = Batch::new();
    for side in [-1.0_f32, 1.0] {
        for i in 0..8 {
            let x = -half_x + 2.5 + i as f32 * 5.0;
            card(
                &mut windows,
                d + Vec3::new(x, 1.0, side * (half_z + 0.02)),
                Vec3::Z * side,
                3.4,
                3.9,
            );
        }
    }
    add_batch(scene, windows, window_material, "depot-windows", false);

    // What the tram sees before it leaves: a dim floor and the inside of the west bay, closed
    // off from the rest of the shed.
    let dim = |m: StandardMaterial, k: f32| {
        let mut m = m;
        m.color = [k, k, k];
        m
    };
    let mut floor = Batch::new();
    floor.append(
        &uv::plane_m(2.0 * half_x - 1.0, 2.0 * half_z - 1.0),
        Mat4::from_translation(d + Vec3::Y * 0.04),
    );
    add_batch(scene, floor, dim(concrete, 0.45), "depot-floor", false);
    let mut lining = Batch::new();
    lining.cuboid(
        d + Vec3::new(-half_x + 21.0, eaves * 0.5 + 1.5, 0.0),
        Vec3::new(0.3, eaves * 0.5 + 1.5, half_z - thick),
        Quat::IDENTITY,
    );
    // A ceiling under the roof so no sky light reads on the rafters' side.
    for side in [-1.0_f32, 1.0] {
        lining.cuboid(
            d + Vec3::new(0.0, (eaves + ridge) * 0.5 - 0.12, side * half_z * 0.5),
            Vec3::new(half_x - 0.3, 0.05, slope_len * 0.5 - 0.3),
            Quat::from_rotation_x(side * pitch),
        );
    }
    add_batch(scene, lining, dim(brick, 0.22), "depot-lining", true);

    let top = d + Vec3::new(0.0, eaves - 0.2, half_z + 0.34);
    ivy_run(
        ivy,
        top - Vec3::X * 18.0,
        top + Vec3::X * 4.0,
        Vec3::Z,
        6,
        400,
    );
    let top = d + Vec3::new(0.0, eaves - 0.6, -half_z - 0.34);
    ivy_run(
        ivy,
        top + Vec3::X * 18.0,
        top - Vec3::X * 2.0,
        Vec3::NEG_Z,
        5,
        410,
    );
    Ok(())
}

/// Adds the four buildings.
pub(super) fn add_buildings(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let mut ivy = Batch::new();
    observatory(scene, ctx, &mut ivy)?;
    greenhouse(scene, ctx, &mut ivy)?;
    cinema(scene, ctx, &mut ivy)?;
    depot(scene, ctx, &mut ivy)?;
    let leaves = ctx.assets.texture("links/ivy_albedo.png", TexKind::Color)?;
    let material = StandardMaterial::new([0.75, 0.8, 0.7], 0.0, 0.9)
        .with_albedo_map(register(scene, &leaves))
        .with_alpha_cutoff(0.4)
        .with_double_sided(true);
    add_batch(scene, ivy, material, "ivy", true);
    Ok(())
}
