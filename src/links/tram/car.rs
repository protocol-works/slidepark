//! The tram car, built around the passenger: a saloon panelled in varnished boards with slatted
//! benches down both sides, brass poles and rails, leather straps and globe lamps under a
//! boarded clerestory ceiling, a bulkhead with an open doorway to the driver's platform, and
//! dirty glass all round.
//!
//! The car's origin is the rail point under the passenger and it faces `-Z`.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, hash2, tint};
use crate::zone::{BuildCtx, BuildResult};

/// Height of the passenger's eye above the rail.
pub(super) const EYE_HEIGHT: f32 = 2.0;

const FLOOR: f32 = 0.55;
const HALF_WIDTH: f32 = 1.12;
const FRONT: f32 = -5.2;
const REAR: f32 = 3.4;
/// Where the bulkhead between the saloon and the driver's platform stands.
const BULKHEAD: f32 = -3.9;
const SILL: f32 = 1.48;
const HEAD: f32 = 2.5;
const CEILING: f32 = 2.78;

/// Grime on glass: mostly clear, dirtier in streaks and towards the edges of each pane.
fn grime() -> Texture2D {
    const SIZE: i32 = 256;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32, y as f32 / SIZE as f32);
            let edge = (u.min(1.0 - u).min(v).min(1.0 - v) * 9.0).min(1.0);
            let cell = |s: i32, seed: u32| {
                let (fx, fy) = (u * s as f32, v * s as f32 * 0.25);
                let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
                let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
                let at = |i: i32, j: i32| hash2(i.rem_euclid(s), j.rem_euclid(s), seed);
                let top = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * tx;
                let bottom = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * tx;
                top + (bottom - top) * ty
            };
            // Vertical rain streaks over a fine speckle.
            let streak = (cell(24, 3) * 0.6 + cell(61, 4) * 0.4).powi(3);
            let speck = hash2(x, y, 5).powi(8);
            let alpha = 0.14 + 0.5 * streak + 0.4 * (1.0 - edge).powi(2) + 0.25 * speck;
            let tone = 150.0 + 60.0 * cell(9, 6);
            rgba.extend_from_slice(&[
                tone as u8,
                (tone * 0.93) as u8,
                (tone * 0.8) as u8,
                (alpha.clamp(0.0, 0.85) * 255.0) as u8,
            ]);
        }
    }
    Texture2D::from_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
}

/// A pane of glass in the plane `x = const` or `z = const`, one grime tile per pane.
fn pane(batch: &mut Batch, a: Vec3, b: Vec3, normal: Vec3) {
    let (lo, hi) = (a.min(b), a.max(b));
    let corners = if normal.x.abs() > 0.5 {
        [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(lo.x, lo.y, hi.z),
            Vec3::new(lo.x, hi.y, hi.z),
            Vec3::new(lo.x, hi.y, lo.z),
        ]
    } else {
        [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, lo.z),
            Vec3::new(hi.x, hi.y, lo.z),
            Vec3::new(lo.x, hi.y, lo.z),
        ]
    };
    batch.quad(
        corners,
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        normal,
    );
}

/// Builds the car and returns its group node.
pub(super) fn add_car(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let car = scene.add_group("tram-car", Transform::default());
    let tinted = |mut m: StandardMaterial, hex: u32| {
        m.color = tint(hex, 1.0);
        m
    };
    let boards = ctx.material(scene, "wood_boards", 0.9)?;
    let floor_boards = ctx.material(scene, "wood_boards", 1.3)?;
    let timber = ctx.material(scene, "wood_plain", 0.8)?;
    let paint = ctx.material(scene, "tram_paint", 1.4)?;
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);
    let brass = StandardMaterial::from_hex(0xb48a3c)
        .with_metallic(1.0)
        .with_roughness(0.34);
    let leather = StandardMaterial::from_hex(0x2e1c12).with_roughness(0.6);

    let (hw, mid_z, half_len) = (HALF_WIDTH, (FRONT + REAR) * 0.5, (REAR - FRONT) * 0.5);
    let x_box = |b: &mut Batch, c: Vec3, half: Vec3| b.cuboid(c, half, Quat::IDENTITY);

    let mut varnish = Batch::new(); // dado, posts, sills, bulkhead: dark varnished boards
    let mut cream = Batch::new(); // ceiling and the boards above the windows
    let mut red = Batch::new(); // the outside below the windows
    let mut glass = Batch::new();
    let mut iron = Batch::new();
    let mut metal = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let x = side * hw;
        let dado_mid = (FLOOR + SILL) * 0.5 - 0.1;
        let dado_half = (SILL - FLOOR) * 0.5 + 0.1;
        x_box(
            &mut varnish,
            Vec3::new(x - side * 0.02, dado_mid, mid_z),
            Vec3::new(0.02, dado_half, half_len),
        );
        x_box(
            &mut red,
            Vec3::new(x + side * 0.025, dado_mid, mid_z),
            Vec3::new(0.02, dado_half, half_len + 0.02),
        );
        let head_mid = (HEAD + CEILING) * 0.5 + 0.05;
        let head_half = (CEILING - HEAD) * 0.5 + 0.05;
        x_box(
            &mut cream,
            Vec3::new(x, head_mid, mid_z),
            Vec3::new(0.035, head_half, half_len),
        );
        // Window posts every 1.3 m, with a pane between each pair.
        let mut z = FRONT;
        while z <= REAR + 0.01 {
            x_box(
                &mut varnish,
                Vec3::new(x, (SILL + HEAD) * 0.5, z),
                Vec3::new(0.05, (HEAD - SILL) * 0.5, 0.045),
            );
            if z + 1.3 <= REAR + 0.01 {
                pane(
                    &mut glass,
                    Vec3::new(x, SILL, z + 0.045),
                    Vec3::new(x, HEAD, z + 1.255),
                    Vec3::X * -side,
                );
                // A thin top light above a transom.
                x_box(
                    &mut varnish,
                    Vec3::new(x, HEAD - 0.24, z + 0.65),
                    Vec3::new(0.03, 0.018, 0.61),
                );
            }
            z += 1.3;
        }
        // The sill the passengers lean on, and the moulding over the windows.
        x_box(
            &mut varnish,
            Vec3::new(side * (hw - 0.05), SILL, mid_z),
            Vec3::new(0.065, 0.028, half_len),
        );
        x_box(
            &mut varnish,
            Vec3::new(side * (hw - 0.03), HEAD + 0.03, mid_z),
            Vec3::new(0.045, 0.03, half_len),
        );
    }
    for (z, facing) in [(FRONT, 1.0_f32), (REAR, -1.0)] {
        let dado_mid = (FLOOR + SILL) * 0.5 - 0.13;
        x_box(
            &mut red,
            Vec3::new(0.0, dado_mid, z - facing * 0.025),
            Vec3::new(hw + 0.04, (SILL - FLOOR) * 0.5 + 0.07, 0.02),
        );
        x_box(
            &mut varnish,
            Vec3::new(0.0, dado_mid, z + facing * 0.02),
            Vec3::new(hw, (SILL - FLOOR) * 0.5 + 0.07, 0.02),
        );
        x_box(
            &mut cream,
            Vec3::new(0.0, (HEAD + CEILING) * 0.5 + 0.05, z),
            Vec3::new(hw, (CEILING - HEAD) * 0.5 + 0.05, 0.035),
        );
        for x in [-hw + 0.04, -0.42, 0.42, hw - 0.04] {
            x_box(
                &mut varnish,
                Vec3::new(x, (SILL + HEAD) * 0.5, z),
                Vec3::new(0.045, (HEAD - SILL) * 0.5, 0.045),
            );
        }
        for (x0, x1) in [(-hw + 0.08, -0.46), (-0.38, 0.38), (0.46, hw - 0.08)] {
            pane(
                &mut glass,
                Vec3::new(x0, SILL - 0.02, z),
                Vec3::new(x1, HEAD, z),
                Vec3::Z * facing,
            );
        }
    }
    // The bulkhead: panelled below, glazed above, with an open doorway in the middle.
    for side in [-1.0_f32, 1.0] {
        let (x0, x1) = (side * 0.4, side * hw);
        let mid = (x0 + x1) * 0.5;
        let half = (x1 - x0).abs() * 0.5;
        x_box(
            &mut varnish,
            Vec3::new(mid, (FLOOR + SILL) * 0.5, BULKHEAD),
            Vec3::new(half, (SILL - FLOOR) * 0.5, 0.025),
        );
        x_box(
            &mut varnish,
            Vec3::new(side * 0.43, (FLOOR + CEILING) * 0.5, BULKHEAD),
            Vec3::new(0.04, (CEILING - FLOOR) * 0.5, 0.04),
        );
        pane(
            &mut glass,
            Vec3::new(x0 + side * 0.07, SILL, BULKHEAD),
            Vec3::new(x1 - side * 0.04, HEAD - 0.1, BULKHEAD),
            Vec3::Z,
        );
        metal.rod(
            Vec3::new(side * 0.36, FLOOR + 0.9, BULKHEAD + 0.07),
            Vec3::new(side * 0.36, FLOOR + 1.75, BULKHEAD + 0.07),
            0.016,
            8,
        );
    }
    x_box(
        &mut varnish,
        Vec3::new(0.0, (HEAD + CEILING) * 0.5 - 0.05, BULKHEAD),
        Vec3::new(hw, (CEILING - HEAD) * 0.5 + 0.1, 0.03),
    );
    // Ceiling boards, the raised clerestory and its ribs.
    x_box(
        &mut cream,
        Vec3::new(0.0, CEILING + 0.16, mid_z),
        Vec3::new(0.62, 0.02, half_len),
    );
    for side in [-1.0_f32, 1.0] {
        cream.cuboid(
            Vec3::new(side * 0.87, CEILING + 0.07, mid_z),
            Vec3::new(0.27, 0.02, half_len),
            Quat::from_rotation_z(side * -0.32),
        );
    }
    let mut z = FRONT + 0.65;
    while z < REAR {
        x_box(
            &mut varnish,
            Vec3::new(0.0, CEILING + 0.12, z),
            Vec3::new(0.62, 0.03, 0.022),
        );
        for side in [-1.0_f32, 1.0] {
            varnish.cuboid(
                Vec3::new(side * 0.87, CEILING + 0.04, z),
                Vec3::new(0.27, 0.03, 0.022),
                Quat::from_rotation_z(side * -0.32),
            );
        }
        z += 1.3;
    }
    // The driver's dash, controller and brake column.
    x_box(
        &mut varnish,
        Vec3::new(0.0, SILL - 0.08, FRONT + 0.16),
        Vec3::new(hw - 0.05, 0.03, 0.16),
    );
    x_box(
        &mut iron,
        Vec3::new(-0.5, FLOOR + 0.5, FRONT + 0.4),
        Vec3::new(0.17, 0.5, 0.15),
    );
    iron.rod(
        Vec3::new(0.45, FLOOR, FRONT + 0.4),
        Vec3::new(0.45, FLOOR + 1.05, FRONT + 0.4),
        0.035,
        10,
    );
    // Underframe, bogies and wheels, for the view from the hillside.
    x_box(
        &mut iron,
        Vec3::new(0.0, FLOOR - 0.14, mid_z),
        Vec3::new(hw + 0.02, 0.1, half_len + 0.25),
    );
    for z in [FRONT + 1.3, REAR - 1.3] {
        x_box(
            &mut iron,
            Vec3::new(0.0, 0.27, z),
            Vec3::new(0.82, 0.1, 0.95),
        );
        for dz in [-0.6_f32, 0.6] {
            iron.rod(
                Vec3::new(-0.74, 0.25, z + dz),
                Vec3::new(0.74, 0.25, z + dz),
                0.05,
                8,
            );
            for side in [-1.0_f32, 1.0] {
                iron.rod(
                    Vec3::new(side * 0.66, 0.25, z + dz),
                    Vec3::new(side * 0.78, 0.25, z + dz),
                    0.25,
                    18,
                );
            }
        }
    }

    // Floor boards and the slatted benches.
    let mut floor = Batch::new();
    x_box(
        &mut floor,
        Vec3::new(0.0, FLOOR - 0.02, mid_z),
        Vec3::new(hw, 0.03, half_len),
    );
    let mut slats = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let (z0, z1) = (BULKHEAD + 0.1, REAR - 0.1);
        let (zc, zh) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        // Seat and back are separate slats with gaps between them.
        for i in 0..5 {
            let x = side * (hw - 0.09 - 0.09 * i as f32);
            x_box(
                &mut slats,
                Vec3::new(x, FLOOR + 0.45, zc),
                Vec3::new(0.037, 0.014, zh),
            );
        }
        for i in 0..4 {
            let y = FLOOR + 0.58 + 0.1 * i as f32;
            slats.cuboid(
                Vec3::new(side * (hw - 0.065 - 0.012 * i as f32), y, zc),
                Vec3::new(0.012, 0.04, zh),
                Quat::from_rotation_z(side * 0.1),
            );
        }
        let mut z = z0;
        while z <= z1 + 0.01 {
            // Cast-iron bench ends and legs.
            x_box(
                &mut iron,
                Vec3::new(side * (hw - 0.27), FLOOR + 0.22, z),
                Vec3::new(0.2, 0.22, 0.018),
            );
            z += (z1 - z0) / 5.0;
        }
    }

    // Brass: poles by the doorway, grab rails along the ceiling, lamp fittings, the controls.
    for side in [-1.0_f32, 1.0] {
        metal.rod(
            Vec3::new(side * 0.56, CEILING - 0.07, BULKHEAD + 0.1),
            Vec3::new(side * 0.56, CEILING - 0.07, REAR - 0.2),
            0.015,
            8,
        );
        metal.rod(
            Vec3::new(side * (hw - 0.1), SILL + 0.09, BULKHEAD + 0.2),
            Vec3::new(side * (hw - 0.1), SILL + 0.09, REAR - 0.3),
            0.013,
            8,
        );
        let mut z = BULKHEAD + 0.1;
        while z < REAR {
            metal.rod(
                Vec3::new(side * 0.56, CEILING - 0.07, z),
                Vec3::new(side * 0.56, CEILING + 0.05, z),
                0.011,
                6,
            );
            z += 1.3;
        }
    }
    metal.rod(
        Vec3::new(0.2, CEILING + 0.1, FRONT + 0.3),
        Vec3::new(0.2, CEILING + 0.1, REAR - 0.2),
        0.006,
        6,
    );
    metal.rod(
        Vec3::new(-0.5, FLOOR + 1.0, FRONT + 0.4),
        Vec3::new(-0.5, FLOOR + 1.08, FRONT + 0.4),
        0.09,
        14,
    );
    metal.rod(
        Vec3::new(-0.5, FLOOR + 1.1, FRONT + 0.4),
        Vec3::new(-0.3, FLOOR + 1.12, FRONT + 0.52),
        0.014,
        8,
    );
    metal.rod(
        Vec3::new(0.45, FLOOR + 1.05, FRONT + 0.4),
        Vec3::new(0.45, FLOOR + 1.07, FRONT + 0.4),
        0.14,
        16,
    );
    let mut lamps = Vec::new();
    let mut z = BULKHEAD + 1.0;
    while z < REAR - 0.5 {
        metal.rod(
            Vec3::new(0.0, CEILING + 0.14, z),
            Vec3::new(0.0, CEILING + 0.06, z),
            0.035,
            10,
        );
        lamps.push(Vec3::new(0.0, CEILING - 0.01, z));
        z += 2.1;
    }

    // Straps: a leather loop by every seat, each hanging a little differently.
    let mut straps = Batch::new();
    for side in [-1.0_f32, 1.0] {
        for i in 0..7 {
            let z = BULKHEAD + 0.7 + i as f32 * 0.98 + side * 0.2;
            let swing = (hash2(i, side as i32, 31) - 0.5) * 0.22;
            let top = Vec3::new(side * 0.56, CEILING - 0.085, z);
            let hang = Vec3::new(swing * 0.4, -1.0, swing).normalize();
            straps.beam(top, top + hang * 0.19, 0.03, 0.01);
            let center = top + hang * 0.245;
            for k in 0..24 {
                let a = |j: i32| j as f32 / 24.0 * TAU;
                let p = |j: i32| center + (Vec3::Z * a(j).cos() + hang * a(j).sin()) * 0.055;
                straps.beam(p(k), p(k + 1), 0.026, 0.011);
            }
        }
    }

    // The roof outside.
    let mut roof = Batch::new();
    x_box(
        &mut roof,
        Vec3::new(0.0, CEILING + 0.3, mid_z),
        Vec3::new(0.7, 0.04, half_len + 0.3),
    );
    for side in [-1.0_f32, 1.0] {
        roof.cuboid(
            Vec3::new(side * 0.95, CEILING + 0.17, mid_z),
            Vec3::new(0.36, 0.035, half_len + 0.3),
            Quat::from_rotation_z(side * -0.32),
        );
    }

    let grime = scene.add_texture(grime());
    let glazing = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.25)
        .with_albedo_map(grime)
        .transparent(1.0)
        .with_double_sided(true);
    let parts: [(Batch, StandardMaterial, &str, bool); 10] = [
        (varnish, tinted(boards, 0xa86a40), "tram-varnish", true),
        (
            cream,
            StandardMaterial::from_hex(0xd6ccb0).with_roughness(0.85),
            "tram-cream",
            true,
        ),
        (red, tinted(paint, 0x8a2f24), "tram-red", true),
        (floor, tinted(floor_boards, 0x7a6a5c), "tram-floor", true),
        (slats, tinted(timber, 0xe2b888), "tram-benches", true),
        (iron, tinted(steel, 0x6a6460), "tram-iron", true),
        (metal, brass, "tram-brass", false),
        (straps, leather, "tram-straps", false),
        (roof, tinted(steel, 0x666c66), "tram-roof", true),
        (glass, glazing, "tram-glass", false),
    ];
    for (batch, material, name, shadow) in parts {
        for mesh in batch.finish() {
            scene.add_mesh_to(
                car,
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(shadow),
            );
        }
    }
    // Lamp globes: milk glass, long dark.
    let globe = StandardMaterial::from_hex(0xd8d2c0).with_roughness(0.25);
    for at in lamps {
        scene.add_mesh_to(
            car,
            Mesh::new(SphereGeometry::new(0.075, 14), globe)
                .with_name("tram-lamp")
                .with_position(at)
                .with_cast_shadow(false),
        );
    }
    Ok(car)
}
