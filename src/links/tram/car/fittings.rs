//! What the passengers touch: the benches, the brass, the lamps, the straps and the
//! driver's controls.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::meshkit::{Batch, hash2};
use super::parts::{band, board, ceiling_height, timber};
use super::{BAY, BULKHEAD, Batches, CarLight, END, FLOOR, HALF_WIDTH, HEAD, RISE, SILL, SPRING};
use crate::zone::{BuildCtx, BuildResult};

/// Height of the strap rails above the rail head, and their distance from the centre line.
pub(super) const STRAP_RAIL: f32 = 2.6;
pub(super) const STRAP_X: f32 = 0.52;
/// Where the lamps hang along the car.
pub(super) const LAMPS: [f32; 3] = [-2.0 * BAY, 0.0, 2.0 * BAY];

/// Slatted benches down both sides of the saloon, on boarded risers, with an end board and
/// arm rest by each doorway.
pub(super) fn benches(b: &mut Batches) {
    let (z0, z1) = (-BULKHEAD + 0.09, BULKHEAD - 0.09);
    const PIECES: u32 = 4;
    for side in [-1.0_f32, 1.0] {
        for piece in 0..PIECES {
            let za = z0 + (z1 - z0) * piece as f32 / PIECES as f32;
            let zb = z0 + (z1 - z0) * (piece + 1) as f32 / PIECES as f32;
            let (mid, half) = ((za + zb) * 0.5, (zb - za) * 0.5 - 0.002);
            for i in 0..5 {
                // No two slats were planed quite alike.
                let sag = (hash2(piece as i32 * 5 + i, side as i32, 61) - 0.5) * 0.006;
                board(
                    &mut b.bench,
                    Vec3::new(
                        side * (HALF_WIDTH - 0.075 - 0.09 * i as f32),
                        FLOOR + 0.45 + sag,
                        mid,
                    ),
                    Vec3::new(0.039, 0.012, half),
                    2,
                );
            }
            for i in 0..4 {
                timber(
                    &mut b.bench,
                    Vec3::new(
                        side * (HALF_WIDTH - 0.092 + 0.017 * i as f32),
                        FLOOR + 0.57 + 0.1 * i as f32,
                        mid,
                    ),
                    Vec3::new(0.011, 0.042, half),
                    Quat::from_rotation_z(-side * 0.17),
                    2,
                );
            }
        }
        board(
            &mut b.varnish,
            Vec3::new(side * (HALF_WIDTH - 0.4), FLOOR + 0.22, 0.0),
            Vec3::new(0.012, 0.22, (z1 - z0) * 0.5),
            1,
        );
        // Cross-bearers tying the slatted bench seat cleanly to the front riser and wall.
        for k in 0..=4 {
            let z = z0 + (z1 - z0) * (k as f32 + 0.5) / 5.0;
            board(
                &mut b.varnish,
                Vec3::new(side * (HALF_WIDTH - 0.22), FLOOR + 0.425, z),
                Vec3::new(0.20, 0.018, 0.024),
                0,
            );
        }
        for end in [-1.0_f32, 1.0] {
            let z = end * (BULKHEAD - 0.07);
            board(
                &mut b.varnish,
                Vec3::new(side * (HALF_WIDTH - 0.25), FLOOR + 0.36, z),
                Vec3::new(0.25, 0.36, 0.016),
                1,
            );
            board(
                &mut b.varnish,
                Vec3::new(side * (HALF_WIDTH - 0.25), FLOOR + 0.735, z),
                Vec3::new(0.27, 0.017, 0.032),
                0,
            );
        }
    }
}

/// Brass: the strap rails and their hangers, the poles by the doorways and on the platforms,
/// and the lamp fittings.
pub(super) fn brass(b: &mut Batches) {
    for side in [-1.0_f32, 1.0] {
        let x = side * STRAP_X;
        b.rails.rod(
            Vec3::new(x, STRAP_RAIL, -BULKHEAD + 0.12),
            Vec3::new(x, STRAP_RAIL, BULKHEAD - 0.12),
            0.014,
            10,
        );
        for k in 0..=6 {
            let z = (-BULKHEAD + BAY * k as f32).clamp(-BULKHEAD + 0.14, BULKHEAD - 0.14);
            let top = ceiling_height(x) - 0.04;
            b.rails
                .rod(Vec3::new(x, STRAP_RAIL, z), Vec3::new(x, top, z), 0.008, 8);
            b.rails.cone(
                Vec3::new(x, top - 0.03, z),
                Vec3::new(x, top, z),
                0.01,
                0.026,
                10,
            );
            // Brass collar ferrule where each hanger meets the overhead strap rail.
            b.rails.cone(
                Vec3::new(x, STRAP_RAIL + 0.005, z),
                Vec3::new(x, STRAP_RAIL + 0.038, z),
                0.022,
                0.011,
                10,
            );
        }
        // Twin brass window-sill guard rails along the saloon bays.
        let gx = side * (HALF_WIDTH - 0.035);
        for dy in [0.085_f32, 0.17] {
            b.poles.rod(
                Vec3::new(gx, SILL + dy, -BULKHEAD + 0.08),
                Vec3::new(gx, SILL + dy, BULKHEAD - 0.08),
                0.008,
                8,
            );
        }
        for k in 0..=6 {
            let z = -BULKHEAD + BAY * k as f32;
            b.poles.rod(
                Vec3::new(gx, SILL + 0.02, z),
                Vec3::new(gx, SILL + 0.18, z),
                0.007,
                6,
            );
        }
        for end in [-1.0_f32, 1.0] {
            let px = side * 0.47;
            let pz = end * (BULKHEAD - 0.11);
            let top = ceiling_height(px) - 0.03;
            b.poles
                .rod(Vec3::new(px, FLOOR, pz), Vec3::new(px, top, pz), 0.016, 12);
            // Brass floor flange and ceiling socket collar grounding each doorway grab pole.
            b.poles.cone(
                Vec3::new(px, FLOOR, pz),
                Vec3::new(px, FLOOR + 0.035, pz),
                0.042,
                0.02,
                10,
            );
            b.poles.cone(
                Vec3::new(px, top - 0.035, pz),
                Vec3::new(px, top, pz),
                0.02,
                0.042,
                10,
            );
            for z in [BULKHEAD + 0.14, END - 0.13] {
                b.poles.rod(
                    Vec3::new(side * (HALF_WIDTH - 0.01), FLOOR, end * z),
                    Vec3::new(side * (HALF_WIDTH - 0.01), HEAD, end * z),
                    0.016,
                    12,
                );
            }
        }
    }
    let crown = SPRING + RISE;
    for z in LAMPS {
        b.rails.cone(
            Vec3::new(0.0, crown - 0.07, z),
            Vec3::new(0.0, crown - 0.005, z),
            0.02,
            0.075,
            16,
        );
        b.rails.rod(
            Vec3::new(0.0, crown - 0.12, z),
            Vec3::new(0.0, crown - 0.07, z),
            0.011,
            8,
        );
        b.rails.cone(
            Vec3::new(0.0, crown - 0.15, z),
            Vec3::new(0.0, crown - 0.12, z),
            0.055,
            0.03,
            16,
        );
    }
}

/// Opal glass round a filament: the middle of the globe burns, its edge only glows.
pub(super) fn opal() -> [StandardMaterial; 2] {
    [
        StandardMaterial::from_hex(0xf2c58c)
            .with_roughness(0.25)
            .with_emissive(0.55)
            .transparent(0.5),
        StandardMaterial::from_hex(0xffd9a0).with_emissive(5.0),
    ]
}

/// The leather of the straps.
pub(super) fn leather(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<StandardMaterial> {
    Ok(ctx
        .material(scene, "tram_leather", 1.0)?
        .with_uv_scale(1.0, 3.4)
        .with_normal_scale(0.6))
}

/// The lamp globes, and the lights that travel with the car: one per lamp and the warm light
/// the sunlit floor throws back up.
pub(super) fn add_lamps(scene: &mut Scene, car: NodeId) -> Vec<CarLight> {
    let [globe, filament] = opal();
    let crown = SPRING + RISE;
    let mut lights = Vec::new();
    for z in LAMPS {
        scene.add_mesh_to(
            car,
            Mesh::new(SphereGeometry::new(0.085, 24), globe)
                .with_name("tram-lamp")
                .with_position(Vec3::new(0.0, crown - 0.225, z))
                .with_cast_shadow(false),
        );
        scene.add_mesh_to(
            car,
            Mesh::new(SphereGeometry::new(0.045, 12), filament)
                .with_name("tram-lamp-filament")
                .with_position(Vec3::new(0.0, crown - 0.225, z))
                .with_scale(Vec3::new(0.8, 1.2, 0.8))
                .with_cast_shadow(false),
        );
        lights.push(CarLight {
            at: Vec3::new(0.0, crown - 0.3, z),
            color: 0xffc27e,
            intensity: 0.5,
            range: 3.2,
        });
    }
    for z in [-1.9_f32, 1.9] {
        lights.push(CarLight {
            at: Vec3::new(0.0, FLOOR + 0.5, z),
            color: 0xffa868,
            intensity: 0.8,
            range: 3.4,
        });
    }
    lights
}

/// One strap hanging from the rail at `z`: a collar round the rail, a doubled band and the
/// loop a hand goes through. Local to the rail's axis.
fn strap(batch: &mut Batch, z: f32, seed: i32) {
    let swing = (hash2(seed, 1, 31) - 0.5) * 0.2;
    let lean = (hash2(seed, 2, 31) - 0.5) * 0.14;
    let length = 0.15 + hash2(seed, 3, 31) * 0.03;
    let turn = Quat::from_rotation_z(swing) * Quat::from_rotation_x(lean);
    let point =
        |across: f32, down: f32| Vec3::new(0.0, 0.0, z) + turn * Vec3::new(across, -down, 0.0);
    let width = turn * Vec3::Z;
    let collar: Vec<Vec3> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * TAU;
            point(0.019 * a.sin(), -0.019 * a.cos())
        })
        .collect();
    band(batch, &collar, width, 0.03, 0.005);
    band(
        batch,
        &[point(0.0, 0.016), point(0.0, length)],
        width,
        0.03,
        0.009,
    );
    let hoop: Vec<Vec3> = (0..=30)
        .map(|i| {
            let a = i as f32 / 30.0 * TAU;
            point(
                0.066 * a.sin() * (a * 0.5).sin(),
                length + 0.145 * (1.0 - a.cos()) * 0.5,
            )
        })
        .collect();
    band(batch, &hoop, width, 0.028, 0.005);
}

/// The straps of one group: every other one on one side.
pub(super) fn straps(batch: &mut Batch, side: usize, parity: usize) {
    for j in (parity..12).step_by(2) {
        let z = -3.575 + 0.65 * j as f32;
        strap(batch, z, j as i32 + side as i32 * 40);
    }
}

/// Hangs the straps in four groups, each free to swing about its rail.
pub(super) fn add_straps(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    car: NodeId,
) -> BuildResult<[NodeId; 4]> {
    let leather = leather(scene, ctx)?;
    let mut groups = [car; 4];
    for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        for parity in 0..2 {
            let mut batch = Batch::new();
            straps(&mut batch, index, parity);
            let group = scene.add_group_to(
                car,
                "tram-straps",
                Transform::from_xyz(side * STRAP_X, STRAP_RAIL, 0.0),
            );
            for mesh in batch.finish() {
                scene.add_mesh_to(
                    group,
                    Mesh::new(Geometry::custom(mesh), leather)
                        .with_name("tram-strap")
                        .with_cast_shadow(false),
                );
            }
            groups[index * 2 + parity] = group;
        }
    }
    Ok(groups)
}

/// The controller and the handbrake on each platform.
pub(super) fn controls(b: &mut Batches) {
    for end in [-1.0_f32, 1.0] {
        let z = end * (END - 0.3);
        let controller = Vec3::new(-end * 0.55, FLOOR + 0.48, z);
        b.iron
            .cuboid(controller, Vec3::new(0.16, 0.48, 0.15), Quat::IDENTITY);
        let top = controller + Vec3::Y * 0.48;
        b.poles.rod(top, top + Vec3::Y * 0.035, 0.11, 18);
        b.poles.rod(
            top + Vec3::Y * 0.05,
            top + Vec3::new(0.17, 0.07, -end * 0.1),
            0.013,
            8,
        );
        let column = Vec3::new(end * 0.52, FLOOR, z);
        b.iron.rod(column, column + Vec3::Y * 1.02, 0.03, 10);
        let hub = column + Vec3::Y * 1.04;
        for i in 0..20 {
            let at = |j: i32| {
                let a = j as f32 / 20.0 * TAU;
                hub + Vec3::new(a.cos(), 0.0, a.sin()) * 0.17
            };
            b.poles.rod(at(i), at(i + 1), 0.012, 8);
            if i % 5 == 0 {
                b.poles.rod(hub, at(i), 0.008, 6);
            }
        }
    }
}

/// A roller-blind box with brass winding bosses above the doorway in each bulkhead.
pub(super) fn blinds(b: &mut Batches) {
    for end in [-1.0_f32, 1.0] {
        let bz = end * (BULKHEAD - 0.07);
        board(
            &mut b.varnish,
            Vec3::new(0.0, HEAD + 0.13, bz),
            Vec3::new(0.46, 0.085, 0.045),
            0,
        );
        b.cream.cuboid(
            Vec3::new(0.0, HEAD + 0.13, bz - end * 0.048),
            Vec3::new(0.39, 0.052, 0.006),
            Quat::IDENTITY,
        );
        for sx in [-0.42_f32, 0.42] {
            b.poles.rod(
                Vec3::new(sx, HEAD + 0.13, bz - end * 0.045),
                Vec3::new(sx, HEAD + 0.13, bz - end * 0.072),
                0.014,
                8,
            );
        }
    }
}
