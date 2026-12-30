//! What a building site has standing about: a wall somebody began, blocks, sand, a barrow, and
//! something under a dust sheet.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::clutter::pallet;
use super::kit::{self, Batch, Rng, retouch, sheet, smooth};
use super::shell::towards;
use super::{Mats, PLASTER, Set};
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Collider};

/// A concrete block: length, height and thickness with its joint taken off.
const BLOCK: Vec3 = Vec3::new(0.44, 0.215, 0.10);
const JOINT: f32 = 0.010;
/// The foot of the heap of sand.
const HEAP: Vec3 = Vec3::new(13.2, 0.0, -7.75);

/// Builds all of it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut wood = Batch::new();
    kiosk(set);
    stacks(set, &mut wood);
    let sand = set
        .ctx
        .material_with(&mut set.scene, "sand", 0.8, PLASTER)?
        .with_rim(0.0);
    set.trim(one(heap(HEAP, 1.30, 0.66, 5)), sand, "sand");
    set.colliders.push(Collider::cylinder(HEAP, 0.95, 0.5));
    shovel(
        set,
        HEAP + Vec3::new(-0.42, 0.30, 0.34),
        Quat::from_rotation_y(0.9) * Quat::from_rotation_x(-0.30),
    );
    barrow(set, sand);
    sheeted(set);
    set.detail(wood, set.mats.sawn.with_color_hex(0xf0dcb8), "pallets");
    Ok(())
}

/// `mesh` as a batch.
fn one(mesh: MeshData) -> Batch {
    let mut batch = Batch::new();
    batch.add(&mesh, Mat4::IDENTITY);
    batch
}

/// Steel dulled by work: it must not mirror the dark end of the hall.
pub fn worn(hex: u32) -> StandardMaterial {
    StandardMaterial::from_hex(hex)
        .with_roughness(0.46)
        .with_metallic(0.35)
        .with_rim(0.0)
}

/// A heap of something loose, `wide` across its half and `high`, slumped and dug into.
fn heap(at: Vec3, wide: f32, high: f32, seed: u32) -> MeshData {
    let mut rng = Rng::new(seed);
    let (p, q) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
    let point = |u: f32, v: f32| {
        let a = u * TAU;
        let r = v * wide * (1.0 + 0.09 * (a * 2.0 + p).sin() + 0.05 * (a * 5.0 + q).sin());
        // Straight flanks at the angle sand lies at, a rounded top and a thin skirt.
        let k = r / wide;
        let flank = (1.0 - k).max(0.0) * 1.16;
        let mut y = high
            * (flank - 0.16 * smooth(0.35, 0.0, k)).max(0.0)
            * (1.0 - 0.10 * smooth(0.8, 1.0, k));
        // Somebody has been taking from one side.
        let dug = smooth(0.75, 0.0, (a - 2.35).abs().min(TAU - (a - 2.35).abs()))
            * smooth(0.95, 0.5, k)
            * smooth(0.10, 0.38, k);
        y *= 1.0 - 0.42 * dug;
        y += 0.012 * ((r * 17.0 + a * 4.0).sin() + (a * 13.0 + p).sin()) * smooth(1.0, 0.75, k);
        let d = Vec3::new(a.cos() * r, y.max(0.002), a.sin() * r);
        (at + d, [d.x, d.z])
    };
    towards(sheet(64, 22, point), Vec3::Y)
}

/// The kiosk: a corner of wall three courses up, as far as the blocks went.
fn kiosk(set: &mut Set<'_, '_>) {
    let corner = Vec3::new(-9.25, 0.0, 0.95);
    let (mut blocks, mut mortar) = (Batch::new(), Batch::new());
    let mut rng = Rng::new(61);
    // `(direction, how many whole blocks in each course)`
    for (way, counts) in [(Vec3::X, [6_usize, 6, 5, 3, 2]), (Vec3::Z, [5, 5, 4, 3, 1])] {
        let turn = Quat::from_rotation_arc(Vec3::X, way);
        for (row, count) in counts.into_iter().enumerate() {
            // Every other course starts half a block on, and the two walls take the corner in turn.
            let first = if (row % 2 == 0) == (way == Vec3::X) {
                0.0
            } else {
                0.5 * (BLOCK.x + JOINT) + 0.05
            };
            let y = row as f32 * (BLOCK.y + JOINT) + JOINT + BLOCK.y * 0.5;
            for k in 0..count {
                let x = first + (k as f32 + 0.5) * (BLOCK.x + JOINT) - 0.05;
                let at = corner + way * x + Vec3::new(rng.jitter(0.002), y, rng.jitter(0.002));
                blocks.cuboid(BLOCK, at, turn * Quat::from_rotation_y(rng.jitter(0.004)));
            }
            let long = first + count as f32 * (BLOCK.x + JOINT) - 0.06;
            let middle = corner + way * (long * 0.5 - 0.04) + Vec3::Y * (y - JOINT * 0.5);
            mortar.cuboid(
                Vec3::new(long - 0.02, BLOCK.y + JOINT, BLOCK.z - 0.012),
                middle,
                turn,
            );
        }
    }
    let grey = set
        .mats
        .formed
        .with_color_hex(0xbcbab2)
        .with_normal_scale(0.62)
        .with_uv_scale(1.7, 1.7);
    set.detail(blocks, grey, "kiosk");
    set.trim(mortar, set.stuff.matt(0x9a968d), "mortar");
    set.colliders.push(Collider::aabb(
        corner + Vec3::new(-0.08, 0.0, -0.07),
        corner + Vec3::new(2.75, 0.68, 0.07),
    ));
    set.colliders.push(Collider::aabb(
        corner + Vec3::new(-0.07, 0.0, -0.08),
        corner + Vec3::new(0.07, 0.68, 2.3),
    ));

    // The line the next course was to follow, and a tub of mortar that went off.
    let mut line = Batch::new();
    line.rod(
        corner + Vec3::new(-0.1, 0.90, 0.062),
        corner + Vec3::new(1.3, 0.90, 0.062),
        0.0018,
        4,
    );
    set.trim(line, set.stuff.matt(0xe0521d), "line");
    let tub = Vec3::new(-7.55, 0.0, 1.95);
    let mut black = Batch::new();
    black.at(
        &kit::lathe(
            &[
                (0.0, 0.008),
                (0.215, 0.008),
                (0.285, 0.30),
                (0.30, 0.31),
                (0.315, 0.305),
                (0.312, 0.285),
                (0.290, 0.283),
                (0.222, 0.0),
                (0.0, 0.0),
            ],
            40,
        ),
        tub,
        Quat::IDENTITY,
    );
    set.detail(black, set.stuff.matt(0x1a1b1c), "tub");
    let set_hard = |u: f32, v: f32| {
        let a = u * TAU;
        let r = v * 0.262;
        let y = 0.205
            + 0.030 * (1.0 - v) * (a * 2.0 + 0.7).sin()
            + 0.02 * (r * 30.0 + a).sin() * (1.0 - v)
            + 0.03 * v * v;
        (
            tub + Vec3::new(r * a.cos(), y, r * a.sin()),
            [r * a.cos(), r * a.sin()],
        )
    };
    set.trim(
        one(towards(sheet(32, 7, set_hard), Vec3::Y)),
        set.mats.formed,
        "mortar-set",
    );
    set.colliders.push(Collider::cylinder(tub, 0.29, 0.31));
}

/// Blocks as they were delivered, one lot broken into.
fn stacks(set: &mut Set<'_, '_>, wood: &mut Batch) {
    let mut blocks = Batch::new();
    let mut bands = Batch::new();
    let mut rng = Rng::new(29);
    // `(place, heading, layers, blocks missing from the top)`
    for (n, (at, yaw, layers, gone)) in [
        (Vec3::new(-6.3, 0.0, 8.2), 0.12_f32, 3_usize, 7_usize),
        (Vec3::new(10.9, 0.0, -5.1), -0.22, 5, 0),
        (Vec3::new(12.35, 0.0, -4.5), 0.5, 2, 3),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = Quat::from_rotation_y(yaw);
        let top = pallet(wood, at, yaw, 90 + n as u32);
        for layer in 0..layers {
            for k in 0..20 {
                if layer + 1 == layers && k >= 20 - gone {
                    continue;
                }
                // On edge, two long and ten across.
                let x = (k % 2) as f32 - 0.5;
                let z = (k / 2) as f32 - 4.5;
                let p = Vec3::new(
                    x * 0.446 + rng.jitter(0.003),
                    top + (layer as f32 + 0.5) * 0.2155,
                    z * 0.1005,
                );
                blocks.block(
                    BLOCK - 0.002,
                    0.006,
                    at + turn * p,
                    turn * Quat::from_rotation_y(rng.jitter(0.012)),
                );
            }
        }
        let high = top + layers as f32 * 0.2155;
        if gone == 0 {
            for x in [-0.24_f32, 0.24] {
                let mut band = Parts::new();
                let p = |y: f32, z: f32| at + turn * Vec3::new(x, y, z);
                band.strap(
                    &[
                        p(0.1, 0.508),
                        p(high - 0.01, 0.508),
                        p(high + 0.003, 0.495),
                        p(high + 0.003, -0.495),
                        p(high - 0.01, -0.508),
                        p(0.1, -0.508),
                    ],
                    turn * Vec3::X,
                    0.019,
                    0.0012,
                );
                bands.parts(band);
            }
        }
        // The pallet is wider than what stands on it.
        for (wide, high) in [(1.2, top), (0.9, high)] {
            set.colliders.push(Collider::cuboid_yaw(
                at + Vec3::Y * (high * 0.5),
                Vec3::new(wide, high, 1.02),
                yaw,
            ));
        }
    }
    // A few that were dropped.
    for (x, z, yaw, lean) in [
        (-5.35_f32, 8.75_f32, 0.9_f32, 0.0_f32),
        (-5.45, 7.55, 2.1, 0.0),
        (9.95, -4.25, 0.4, 0.0),
        (-6.5, 2.3, 0.2, FRAC_PI_2),
    ] {
        let y = if lean == 0.0 {
            BLOCK.z * 0.5
        } else {
            BLOCK.y * 0.5
        };
        let flat = if lean == 0.0 { FRAC_PI_2 } else { 0.0 };
        blocks.cuboid(
            BLOCK,
            Vec3::new(x, y, z),
            Quat::from_rotation_y(yaw) * Quat::from_rotation_x(flat),
        );
    }
    let grey = set
        .mats
        .formed
        .with_color_hex(0xbcbab2)
        .with_normal_scale(0.62)
        .with_uv_scale(1.7, 1.7);
    set.detail(blocks, grey, "kiosk");
    set.trim(bands, set.mats.galv, "bands");
}

/// A long-handled shovel with the tip of its blade at `at`, standing up along `turn`'s `Y`.
fn shovel(set: &mut Set<'_, '_>, at: Vec3, turn: Quat) {
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut wood = Batch::new();
    let mut shaft = Parts::new();
    shaft.bent(
        &[
            p(0.0, 0.30, 0.012),
            p(0.0, 0.55, -0.02),
            p(0.0, 0.95, -0.030),
            p(0.0, 1.28, -0.030),
        ],
        0.0165,
        12,
    );
    // The grip: a yoke and a bar.
    shaft.rod(p(-0.058, 1.40, -0.030), p(0.058, 1.40, -0.030), 0.0135, 12);
    wood.parts(shaft);
    set.trim(wood, set.mats.timber, "shovel-shaft");
    let mut steel = Batch::new();
    let blade = |u: f32, v: f32| {
        let x = u * 2.0 - 1.0;
        let narrow = 0.118 * (1.0 - 0.10 * v) * smooth(-0.10, 0.28, v).powf(0.5);
        let y = 0.31 * v - 0.028 * (1.0 - x * x) * (1.0 - v);
        (
            p(x * narrow, y, 0.030 * x * x + 0.018 * (v * PI).sin()),
            [x * 0.1, v * 0.3],
        )
    };
    let mut socket = Parts::new();
    socket.cone(p(0.0, 0.24, 0.004), p(0.0, 0.46, -0.008), 0.026, 0.0195, 14);
    for side in [-1.0_f32, 1.0] {
        socket.bent(
            &[
                p(0.0, 1.27, -0.030),
                p(side * 0.035, 1.31, -0.030),
                p(side * 0.058, 1.36, -0.030),
                p(side * 0.058, 1.41, -0.030),
            ],
            0.0075,
            8,
        );
    }
    steel.parts(socket);
    set.trim(steel, set.mats.rust, "shovel-steel");
    set.trim(
        one(sheet(10, 8, blade)),
        worn(0x8d8f8c).with_double_sided(true),
        "shovel-blade",
    );
}

/// A barrow with a little sand in it.
fn barrow(set: &mut Set<'_, '_>, sand: StandardMaterial) {
    let at = Vec3::new(0.75, 0.0, 10.25);
    let turn = Quat::from_rotation_y(0.75);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    // The tray: a pan with sloping sides, deeper in front, over the wheel at `-X`.
    let pan = |grow: f32| {
        move |u: f32, v: f32| {
            let a = u * TAU;
            let d = Vec2::new(a.cos(), a.sin());
            let square = (d.x.abs().powi(5) + d.y.abs().powi(5)).powf(-0.2);
            let (wall, floor) = (smooth(0.45, 1.0, v), v.min(0.5) * 2.0);
            let wide = Vec2::new(0.26 * floor + 0.18 * wall, 0.19 * floor + 0.13 * wall)
                + Vec2::splat(grow);
            let q = d * square * wide;
            let lip = if d.x < 0.0 { 0.06 * wall * -d.x } else { 0.0 };
            (
                p(
                    q.x - 0.05 - lip,
                    0.37 + 0.235 * wall + 0.03 * wall * (-d.x).max(0.0) - grow,
                    q.y,
                ),
                [q.x, q.y + wall * 0.2],
            )
        }
    };
    set.detail(
        one(sheet(48, 12, pan(0.0))),
        set.stuff.paint(0x2f6b4c).with_double_sided(true),
        "barrow",
    );
    let mut steel = Batch::new();
    let mut tube = Parts::new();
    let rim: Vec<Vec3> = (0..=36)
        .map(|k| pan(0.004)(k as f32 / 36.0, 1.0).0)
        .collect();
    tube.bent(&rim, 0.008, 6);
    for side in [-1.0_f32, 1.0] {
        tube.bent(
            &[
                p(-0.62, 0.20, side * 0.06),
                p(-0.40, 0.30, side * 0.16),
                p(0.10, 0.355, side * 0.20),
                p(0.50, 0.47, side * 0.25),
                p(0.88, 0.56, side * 0.27),
            ],
            0.0155,
            8,
        );
        tube.bent(
            &[
                p(0.04, 0.35, side * 0.195),
                p(0.20, 0.02, side * 0.235),
                p(0.34, 0.016, side * 0.235),
                p(0.32, 0.41, side * 0.225),
            ],
            0.0125,
            8,
        );
    }
    tube.rod(p(-0.62, 0.20, -0.09), p(-0.62, 0.20, 0.09), 0.009, 10);
    steel.parts(tube);
    set.trim(steel, set.mats.galv, "barrow-steel");
    let mut rubber = Parts::new();
    rubber.ring(p(-0.62, 0.20, 0.0), turn * Vec3::Z, 0.155, 0.043);
    for side in [-1.0_f32, 1.0] {
        rubber.rod(
            p(0.78, 0.54, side * 0.264),
            p(0.90, 0.565, side * 0.272),
            0.021,
            12,
        );
    }
    let mut dark = Batch::new();
    dark.parts(rubber);
    set.detail(dark, set.stuff.matt(0x1a1b1c), "barrow-rubber");
    let mut hub = Batch::new();
    hub.rod(p(-0.62, 0.20, -0.028), p(-0.62, 0.20, 0.028), 0.118, 28);
    set.trim(hub, set.stuff.paint(0xb23a22), "barrow-hub");
    let mut load = heap(Vec3::ZERO, 0.25, 0.15, 8);
    for v in &mut load.vertices {
        let q = Vec3::from(v.pos);
        v.pos = p(q.x - 0.04, 0.415 + q.y, q.z * 0.80).to_array();
        v.normal = (turn * Vec3::from(v.normal)).to_array();
    }
    set.trim(one(load), sand, "sand");
    set.colliders.push(Collider::cuboid_yaw(
        p(0.10, 0.32, 0.0),
        Vec3::new(1.5, 0.64, 0.62),
        0.75,
    ));
}

/// Where the crates under the dust sheet stand, and how they are turned.
const CRATES: (Vec3, f32) = (Vec3::new(-7.9, 0.0, -5.5), 0.35);
/// How far the sheet reaches from there, and how many cells it has each way.
const REACH: Vec2 = Vec2::new(1.45, 1.05);
const CELLS: (u32, u32) = (60, 42);

/// The hem of the sheet at `(u, v)`, which wanders, and how far in from it one is, up to `1.0`.
fn hem(u: f32, v: f32, at: Vec2) -> (Vec2, f32) {
    let edge = smooth(1.0, 0.95, (u * 2.0 - 1.0).abs().max((v * 2.0 - 1.0).abs()));
    let way = Vec2::new((at.y * 5.0).sin(), (at.x * 4.0).cos()) * 0.035 * (1.0 - edge);
    (at + way, edge)
}

/// Crates waiting under a dust sheet. The bake has the cloth in a rough shape; [`drape`] hangs it.
fn sheeted(set: &mut Set<'_, '_>) {
    let (at, yaw) = CRATES;
    let turn = Quat::from_rotation_y(yaw);
    // What is under it, as boxes `(x, z, half x, half z, height)`: a stack of two and a lower one.
    let boxes = [
        (-0.42_f32, 0.0_f32, 0.40_f32, 0.34_f32, 0.96_f32),
        (0.50, 0.06, 0.34, 0.38, 0.60),
    ];
    let point = |u: f32, v: f32| {
        let (x, z) = ((u * 2.0 - 1.0) * REACH.x, (v * 2.0 - 1.0) * REACH.y);
        // The cloth lies taut on each and falls nearly straight off its edge, in pleats, then
        // runs out over the floor.
        let mut y = 0.0_f32;
        for (cx, cz, hx, hz, high) in boxes {
            let d = Vec2::new((x - cx).abs() - hx, (z - cz).abs() - hz).max(Vec2::ZERO);
            let off = d.length();
            let round = x * 1.3 * (d.y > d.x) as u8 as f32
                + z * 1.3 * (d.x >= d.y) as u8 as f32
                + d.y.atan2(d.x);
            let pleat =
                (round * 21.0 + cx * 9.0).sin() * 0.6 + (round * 37.0 + cx * 5.0).sin() * 0.4;
            let off = (off + 0.055 * pleat * smooth(0.02, 0.16, off)).max(0.0);
            let fall = (1.0 - off / 0.40).max(0.0).powf(2.4);
            let slack = 0.014
                * ((x * 7.0 + cz).sin() * (z * 8.0 + 1.0).cos())
                * smooth(0.0, 0.05, -(x - cx).abs() + hx);
            y = y.max(high * fall + slack);
        }
        let roll = 0.024
            * smooth(0.14, 0.0, y)
            * (0.5 + 0.5 * (x * 8.0 + (z * 6.0).sin() * 1.7).sin()).powi(2);
        let (p, edge) = hem(u, v, Vec2::new(x, z));
        (
            at + turn * Vec3::new(p.x, y + roll * edge + 0.008, p.y),
            [x, z],
        )
    };
    set.detail(
        one(towards(sheet(CELLS.0, CELLS.1, point), Vec3::Y)),
        set.mats.cloth,
        "dust-sheet",
    );
    set.colliders.push(Collider::cuboid_yaw(
        at + turn * Vec3::new(-0.1, 0.46, 0.0),
        Vec3::new(1.65, 0.92, 0.95),
        yaw,
    ));
    // Bricks keep it down.
    let mut bricks = Batch::new();
    for (x, z, yaw) in [
        (1.30_f32, 0.90_f32, 0.5_f32),
        (-1.28, 0.92, -0.3),
        (1.28, -0.90, 0.1),
    ] {
        bricks.block(
            Vec3::new(0.215, 0.065, 0.102),
            0.004,
            at + turn * Vec3::new(x, 0.046, z),
            turn * Quat::from_rotation_y(yaw),
        );
    }
    set.trim(bricks, set.mats.formed.with_color_hex(0xc06a48), "bricks");
}

/// Hangs the dust sheet as cloth hangs: straight down the sides of the crates, its folds gathered
/// at their corners, its weave as wide on the sides as on top. Runs after the bake, which had it
/// in about the same place.
pub fn drape(scene: &mut Scene, mats: &Mats) {
    let cloth = Geometry::custom(hung());
    let nodes = retouch(scene, &mats.cloth, |look| look.normal_scale = 0.22);
    for node in nodes {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.geometry = cloth.clone();
        }
    }
}

/// How high the cloth is over a crate `(x, z, half x, half z, height)`, at `at`.
fn over_crate((cx, cz, hx, hz, high): (f32, f32, f32, f32, f32), at: Vec2) -> f32 {
    let p = at - Vec2::new(cx, cz);
    let (near, half) = (p.abs(), Vec2::new(hx, hz));
    let out = (near - half).max(Vec2::ZERO);
    // Round the crate from the middle of one side to that of the next, in metres. The cloth is
    // taut across a side, and what there is too much of stands out in folds by the corner.
    let turns = 0.25 * out.y.atan2(out.x);
    let way = near.y.min(hz) + turns + (hx - near.x).max(0.0);
    let corner = hz + 0.20;
    let gathered = smooth(0.02, hz * 0.9, way) * smooth(hz + hx + 0.37, hz + 0.40, way);
    let own = 0.7 * (p.x.signum() * 1.9 + p.y.signum() * 1.1 + cx * 5.0).sin();
    let fold = (TAU * (way - corner) / 0.23 + own).cos();
    let flare = 0.105 + (0.075 + 0.070 * fold) * gathered;
    let down = (out.length() / flare).min(1.0);
    high * (1.0 - down).powf(1.25)
}

/// Where `at` is on the cloth when that is laid flat, in metres: as much further out from a crate as
/// it has come down from it. What lies over the lower crate came down from the higher one first.
fn laid_flat(crates: &[(f32, f32, f32, f32, f32); 2], at: Vec2) -> Vec2 {
    let mut share = 0.0;
    let mut moved = Vec2::ZERO;
    for &(cx, cz, hx, hz, high) in crates {
        let (middle, half) = (Vec2::new(cx, cz), Vec2::new(hx, hz));
        let out = at - at.clamp(middle - half, middle + half);
        let over = over_crate((cx, cz, hx, hz, high), at);
        // The crate it lies on has it to itself; on the floor one gives way to the other slowly.
        let own = ((over * 5.0 - out.length()) / 0.08).exp();
        share += own;
        moved += (Vec2::X * (crates[0].4 - high) + out.normalize_or_zero() * (high - over)) * own;
    }
    at + moved / share
}

/// The sheet as it hangs, its texture in metres of cloth.
fn hung() -> MeshData {
    let (at, yaw) = CRATES;
    let turn = Quat::from_rotation_y(yaw);
    // It spans what little is between the two.
    let crates = [
        (-0.42, 0.0, 0.40, 0.34, 0.965),
        (0.41, 0.06, 0.43, 0.38, 0.605),
    ];
    // Most of its cells are where it falls.
    let across = crowded(REACH.x, &[-0.87, 0.03, 0.89]);
    let along = crowded(REACH.y, &[-0.38, 0.40, 0.49]);
    let point = |u: f32, v: f32| {
        let p = Vec2::new(across(u), along(v));
        let lies = 0.005 * (p.x * 7.0).sin() * (p.y * 8.0 + 1.0).cos();
        let over = crates
            .map(|crate_| over_crate(crate_, p))
            .into_iter()
            .fold(0.0, f32::max);
        // It lies in low waves on the floor.
        let wave = 0.018 * (0.5 + 0.5 * (p.x * 8.0 + (p.y * 6.0).sin() * 1.7).sin()).powi(2);
        let (p, edge) = hem(u, v, p);
        let y = over + lies * smooth(0.3, 0.5, over) + wave * smooth(0.14, 0.0, over) * edge;
        (
            at + turn * Vec3::new(p.x, y + 0.008, p.y),
            laid_flat(&crates, p).to_array(),
        )
    };
    towards(sheet(CELLS.0, CELLS.1, point), Vec3::Y)
}

/// Spreads `0.0..=1.0` over `-half..=half`, most closely round each of `edges`.
fn crowded(half: f32, edges: &[f32]) -> impl Fn(f32) -> f32 {
    const CUTS: usize = 256;
    let step = 2.0 * half / CUTS as f32;
    let mut gone = [0.0_f32; CUTS + 1];
    for k in 0..CUTS {
        let x = (k as f32 + 0.5) * step - half;
        let near = edges.iter().map(|e| (-((x - e) / 0.075).powi(2)).exp());
        gone[k + 1] = gone[k] + 1.0 + 3.0 * near.sum::<f32>();
    }
    move |t| {
        let want = t * gone[CUTS];
        let k = gone.partition_point(|g| *g < want).clamp(1, CUTS);
        let part = (want - gone[k - 1]) / (gone[k] - gone[k - 1]);
        (k as f32 - 1.0 + part) * step - half
    }
}
