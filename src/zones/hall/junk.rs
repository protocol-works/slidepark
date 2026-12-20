//! What has been put away along the near wall and never fetched again: spare lengths of slide,
//! shelves, drums, a guard's high chair, a bench under the board that names today's slide.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::fittings::{self, BOARD};
use super::geo::{Point, Sheets, hash};
use super::paint::Paint;
use super::{NEAR, lost};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zone::Collider;

/// Where the guard's high chair stands.
const PERCH: Vec3 = Vec3::new(8.2, 0.0, 6.85);

/// The props of one material each, merged.
#[derive(Default)]
pub(super) struct Piles {
    pub steel: Parts,
    pub rust: Parts,
    pub wood: Parts,
    pub white: Parts,
    pub blue: Parts,
    pub orange: Parts,
    pub rubber: Parts,
    pub card: Parts,
    pub signs: Sheets,
    pub cloth: Sheets,
}

fn turn(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}

/// Three spare half pipes nested on a pallet.
fn spares(scene: &mut Scene, paint: &Paint, piles: &mut Piles, solid: &mut Vec<Collider>) {
    let at = Vec3::new(-12.2, 0.0, 7.0);
    pallet(&mut piles.wood, at, Vec2::new(2.0, 1.5));
    solid.push(Collider::aabb(
        at + Vec3::new(-1.02, 0.0, -0.8),
        at + Vec3::new(1.02, 1.05, 0.8),
    ));
    for (k, colour) in [(0, 0x4f9c94_u32), (1, 0xd98b41), (2, 0xd9c896)] {
        let rise = 0.16 + k as f32 * 0.085;
        let slip = (k as f32 - 1.0) * 0.07;
        let r = 0.68;
        let mut shell = Sheets::new();
        // Inside, rim and outside as one skin round the half circle.
        let mut across: Vec<(Vec2, f32)> = Vec::new();
        for i in 0..=20 {
            let a = PI * i as f32 / 20.0;
            across.push((Vec2::new(-r * a.cos(), r - r * a.sin()), r * a));
        }
        let rim = [
            (0.02, 0.016),
            (0.055, 0.012),
            (0.06, -0.004),
            (0.05, -0.012),
            (0.014, -0.012),
        ];
        for (x, y) in rim {
            across.push((Vec2::new(r + x, r + y), r * PI + x));
        }
        let outer = r + 0.011;
        for i in (0..=20).rev() {
            let a = PI * i as f32 / 20.0;
            across.push((Vec2::new(-outer * a.cos(), r - outer * a.sin()), outer * a));
        }
        for (x, y) in rim.iter().rev() {
            across.push((Vec2::new(-r - x, r + y), -x));
        }
        across.push(across[0]);
        let rows: Vec<Vec<Point>> = (0..=6)
            .map(|j| {
                let z = -0.95 + 1.9 * j as f32 / 6.0;
                across
                    .iter()
                    .map(|(p, s)| {
                        let q = Vec3::new(at.x + z + slip, rise + p.y, at.z + p.x);
                        (q, Vec2::new(z, *s))
                    })
                    .collect()
            })
            .collect();
        shell.whole(&rows, false);
        let name = ["spare-1", "spare-2", "spare-3"][k];
        let skin = paint.gel.with_color_hex(colour).with_double_sided(true);
        shell.spawn(scene, skin, name);
    }
}

/// A pallet of rough boards, 14 cm high.
fn pallet(wood: &mut Parts, at: Vec3, size: Vec2) {
    let boards = (size.x / 0.2) as i32;
    for k in 0..boards {
        let x = (k as f32 + 0.5) / boards as f32 * size.x - size.x * 0.5;
        wood.block(
            Vec3::new(0.14, 0.02, size.y),
            0.004,
            at + Vec3::new(x, 0.13, 0.0),
            turn((hash(k, 1, 3) - 0.5) * 0.02),
        );
    }
    for z in [-0.45, 0.0, 0.45] {
        let runner = at + Vec3::new(0.0, 0.012, z * size.y);
        fittings::plank(wood, Vec3::new(size.x, 0.02, 0.09), 0.004, runner);
        for x in [-0.45, 0.0, 0.45] {
            wood.block(
                Vec3::new(0.14, 0.095, 0.09),
                0.006,
                at + Vec3::new(x * size.x, 0.07, z * size.y),
                Quat::IDENTITY,
            );
        }
    }
}

/// Steel shelves with what nobody sorted.
fn shelves(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let at = Vec3::new(-8.9, 0.0, NEAR - 0.3);
    let (w, d, h) = (1.8, 0.46, 2.0);
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let p = at + Vec3::new(x * w * 0.5, h * 0.5, z * d * 0.5);
            piles
                .rust
                .cuboid(Vec3::new(0.04, h, 0.004), p, Quat::IDENTITY);
            piles.rust.cuboid(
                Vec3::new(0.004, h, 0.04),
                p + Vec3::new(x * 0.018, 0.0, -z * 0.018),
                Quat::IDENTITY,
            );
        }
        let side = at + Vec3::X * (x * w * 0.5);
        piles.rust.rod(
            side + Vec3::new(0.0, 0.2, -d * 0.5),
            side + Vec3::new(0.0, 1.85, d * 0.5),
            0.006,
            6,
        );
    }
    let levels = [0.16, 0.66, 1.16, 1.66];
    for (k, y) in levels.into_iter().enumerate() {
        let p = at + Vec3::Y * y;
        piles
            .rust
            .block(Vec3::new(w, 0.028, d), 0.005, p, Quat::IDENTITY);
        for j in 0..5 {
            let r = |salt: u32| hash(k as i32, j, 40 + salt);
            let x = -0.72 + j as f32 * 0.36 + (r(0) - 0.5) * 0.06;
            let base = p + Vec3::new(x, 0.014, (r(1) - 0.5) * 0.1);
            match (r(2) * 5.0) as i32 {
                0 => {
                    let size = Vec3::new(0.3, 0.2 + 0.12 * r(3), 0.3);
                    let up = base + Vec3::Y * (size.y * 0.5);
                    piles.card.block(size, 0.006, up, turn((r(4) - 0.5) * 0.3));
                }
                1 => {
                    can(&mut piles.white, base, 0.11, 0.24);
                    can(&mut piles.blue, base + Vec3::new(0.0, 0.245, 0.0), 0.1, 0.1);
                }
                2 => {
                    for n in 0..4 {
                        let up = base + Vec3::Y * (0.02 + n as f32 * 0.042);
                        let wide = Vec3::new(0.3, 0.038, 0.24);
                        piles
                            .white
                            .block(wide, 0.018, up, turn((r(5 + n) - 0.5) * 0.12));
                    }
                }
                3 => {
                    for n in 0..5 {
                        let up = base + Vec3::Y * (0.022 + n as f32 * 0.04);
                        coil(&mut piles.rubber, up, 0.11 + 0.008 * r(9 + n), 0.02);
                    }
                }
                _ => {
                    can(&mut piles.orange, base, 0.055, 0.2);
                    can(
                        &mut piles.orange,
                        base + Vec3::new(0.13, 0.0, 0.05),
                        0.055,
                        0.2,
                    );
                }
            }
        }
    }
    solid.push(Collider::aabb(
        at + Vec3::new(-w * 0.5 - 0.02, 0.0, -d * 0.5 - 0.02),
        at + Vec3::new(w * 0.5 + 0.02, h, 0.3),
    ));
}

/// A tin, tub or drum with a rolled rim, standing on `base`.
fn can(parts: &mut Parts, base: Vec3, r: f32, h: f32) {
    let lip = (r * 0.06).clamp(0.003, 0.014);
    parts.turned(
        &[
            (0.0, 0.0),
            (r - lip, 0.0),
            (r, lip),
            (r, h * 0.33),
            (r + lip * 0.7, h * 0.345),
            (r, h * 0.36),
            (r, h * 0.65),
            (r + lip * 0.7, h * 0.665),
            (r, h * 0.68),
            (r, h - lip * 1.5),
            (r + lip * 0.6, h - lip),
            (r + lip * 0.6, h),
            (r - lip, h),
            (r - lip * 1.4, h - lip * 1.4),
            (0.0, h - lip * 1.4),
        ],
        28,
        base,
        Quat::IDENTITY,
    );
}

/// Drums of pool chemicals, one on its side.
fn drums(piles: &mut Piles, solid: &mut Vec<Collider>) {
    for (x, z) in [(-6.95, 7.62), (-6.35, 7.5)] {
        can(&mut piles.blue, Vec3::new(x, 0.0, z), 0.28, 0.86);
        solid.push(Collider::cylinder(Vec3::new(x, 0.0, z), 0.29, 0.88));
        piles.white.turned(
            &[(0.0, 0.0), (0.035, 0.0), (0.035, 0.02), (0.0, 0.022)],
            14,
            Vec3::new(x + 0.14, 0.846, z),
            Quat::IDENTITY,
        );
    }
    let mut lying = Parts::new();
    can(&mut lying, Vec3::new(0.0, -0.43, 0.0), 0.28, 0.86);
    let over = turn(0.55) * Quat::from_rotation_z(FRAC_PI_2);
    let at = Vec3::new(-7.95, 0.285, 6.95);
    piles
        .blue
        .add(&lying.mesh(), Mat4::from_rotation_translation(over, at));
    solid.push(Collider::cuboid_yaw(at, Vec3::new(0.88, 0.56, 0.56), 0.55));
}

/// The guard's chair: painted timber, four splayed legs, rungs, a seat at shoulder height.
fn perch(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let white = &mut piles.white;
    let (seat, foot, top) = (1.28, 0.44, 0.3);
    let leg = |sx: f32, sz: f32, y: f32| {
        let w = foot + (top - foot) * (y / seat);
        PERCH + Vec3::new(sx * w, y, sz * w)
    };
    let beam = |parts: &mut Parts, a: Vec3, b: Vec3, size: Vec2| {
        let long = (b - a).length();
        let along = Quat::from_rotation_arc(Vec3::Y, (b - a) / long);
        parts.block(Vec3::new(size.x, long, size.y), 0.007, (a + b) * 0.5, along);
    };
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            let up = if sz > 0.0 { 2.05 } else { 1.56 };
            let head = leg(sx, sz, seat);
            beam(white, leg(sx, sz, 0.0), head, Vec2::splat(0.06));
            beam(white, head, head + Vec3::Y * (up - seat), Vec2::splat(0.06));
        }
        beam(
            white,
            leg(sx, -1.0, 0.95),
            leg(sx, 1.0, 0.95),
            Vec2::new(0.03, 0.06),
        );
        beam(
            white,
            leg(sx, -1.0, 0.1),
            leg(sx, 1.0, 0.95),
            Vec2::new(0.025, 0.05),
        );
        let arm = PERCH + Vec3::new(sx * top, 1.58, 0.0);
        white.block(Vec3::new(0.09, 0.028, 0.74), 0.01, arm, Quat::IDENTITY);
    }
    for y in [0.28, 0.56, 0.84] {
        beam(
            white,
            leg(-1.0, -1.0, y),
            leg(1.0, -1.0, y),
            Vec2::new(0.06, 0.035),
        );
        beam(
            white,
            leg(-1.0, 1.0, y),
            leg(1.0, 1.0, y),
            Vec2::new(0.06, 0.025),
        );
    }
    for k in 0..5 {
        let z = -0.26 + k as f32 * 0.13;
        white.block(
            Vec3::new(0.66, 0.022, 0.11),
            0.006,
            PERCH + Vec3::new(0.0, seat + 0.012, z),
            Quat::IDENTITY,
        );
    }
    for k in 0..4 {
        let at = PERCH + Vec3::new(0.0, 1.58 + k as f32 * 0.135, 0.27);
        white.block(Vec3::new(0.62, 0.1, 0.02), 0.006, at, Quat::IDENTITY);
    }
    solid.push(Collider::cuboid(
        PERCH + Vec3::Y * 0.8,
        Vec3::new(0.94, 1.6, 0.94),
    ));
    solid.push(Collider::cuboid(
        PERCH + Vec3::new(0.0, 1.8, 0.3),
        Vec3::new(0.7, 0.5, 0.08),
    ));
}

/// The bench under the board, the ladder, the stacked chairs, the rack of kickboards.
fn furniture(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let bench = Vec3::new(BOARD.x, 0.0, NEAR - 0.34);
    for k in 0..4 {
        let at = bench + Vec3::new(0.0, 0.45, -0.15 + k as f32 * 0.1);
        fittings::plank(&mut piles.wood, Vec3::new(1.9, 0.034, 0.088), 0.008, at);
    }
    for x in [-0.72, 0.72] {
        let foot = |z: f32| bench + Vec3::new(x, 0.0, z);
        piles.steel.bent(
            &[
                foot(-0.19),
                foot(-0.18) + Vec3::Y * 0.38,
                foot(-0.13) + Vec3::Y * 0.425,
                foot(0.13) + Vec3::Y * 0.425,
                foot(0.18) + Vec3::Y * 0.38,
                foot(0.19),
            ],
            0.016,
            10,
        );
    }
    solid.push(Collider::cuboid(
        bench + Vec3::Y * 0.235,
        Vec3::new(1.92, 0.47, 0.42),
    ));

    // A ladder leaning where it was left.
    let (foot, lean) = (Vec3::new(-10.55, 0.0, 7.15), Vec3::new(0.12, 2.75, 0.78));
    let side = lean.cross(Vec3::X).cross(lean).normalize_or(Vec3::X) * 0.2;
    for s in [-1.0, 1.0] {
        piles.wood.strap(
            &[
                foot + side * s,
                foot + side * s + lean * 0.5,
                foot + side * s + lean,
            ],
            side,
            0.032,
            0.07,
        );
    }
    for k in 1..10 {
        let p = foot + lean * (k as f32 / 10.0);
        piles.wood.rod(p - side, p + side, 0.015, 10);
    }
    solid.push(Collider::aabb(
        Vec3::new(-10.8, 0.0, 7.1),
        Vec3::new(-10.25, 2.4, NEAR),
    ));

    // Eight chairs in a stack, each slid a little forward over the last.
    let stack = Vec3::new(5.25, 0.0, 7.45);
    for k in 0..8 {
        let up = Vec3::new(0.0, k as f32 * 0.072, k as f32 * -0.018);
        let lean = turn(PI + (hash(k, 2, 60) - 0.5) * 0.06);
        let at = |v: Vec3| stack + up + lean * v;
        for x in [-0.215, 0.215] {
            piles.steel.bent(
                &[
                    at(Vec3::new(x * 1.08, 0.0, 0.23)),
                    at(Vec3::new(x, 0.41, 0.19)),
                    at(Vec3::new(x, 0.425, -0.14)),
                    at(Vec3::new(x, 0.8, -0.25)),
                ],
                0.011,
                7,
            );
            piles.steel.rod(
                at(Vec3::new(x * 1.08, 0.0, -0.26)),
                at(Vec3::new(x, 0.42, -0.1)),
                0.011,
                7,
            );
        }
        let shell = if k % 3 == 1 {
            &mut piles.white
        } else {
            &mut piles.orange
        };
        shell.block(
            Vec3::new(0.41, 0.018, 0.4),
            0.008,
            at(Vec3::new(0.0, 0.445, 0.02)),
            lean,
        );
        shell.block(
            Vec3::new(0.41, 0.25, 0.016),
            0.007,
            at(Vec3::new(0.0, 0.66, -0.232)),
            lean * Quat::from_rotation_x(0.2),
        );
    }
    solid.push(Collider::aabb(
        stack + Vec3::new(-0.26, 0.0, -0.46),
        stack + Vec3::new(0.26, 1.33, 0.36),
    ));

    // Kickboards on edge in a wooden rack.
    let rack = Vec3::new(11.9, 0.0, NEAR - 0.32);
    for y in [0.14, 0.4] {
        for z in [-0.2, 0.2] {
            let at = rack + Vec3::new(0.0, y, z);
            fittings::plank(&mut piles.wood, Vec3::new(1.7, 0.06, 0.028), 0.006, at);
        }
    }
    for k in 0..=9 {
        let x = -0.82 + k as f32 * 0.182;
        for z in [-0.2, 0.2] {
            let post = Vec3::new(0.03, 0.52, 0.034);
            let at = rack + Vec3::new(x, 0.26, z * 0.9);
            piles.wood.block(post, 0.005, at, Quat::IDENTITY);
        }
        if k < 9 && hash(k, 7, 61) > 0.2 {
            let board = match k % 3 {
                0 => &mut piles.blue,
                1 => &mut piles.orange,
                _ => &mut piles.white,
            };
            let tilt = Quat::from_rotation_z((hash(k, 8, 61) - 0.5) * 0.3);
            let at = rack + Vec3::new(x + 0.09, 0.39, 0.0);
            board.block(Vec3::new(0.035, 0.46, 0.3), 0.015, at, tilt);
        }
    }
    solid.push(Collider::aabb(
        rack + Vec3::new(-0.86, 0.0, -0.22),
        rack + Vec3::new(0.86, 0.62, 0.3),
    ));
}

/// One flip-flop, its toes along `yaw`; `side` is 1 for a left one and -1 for a right one.
pub(super) fn flip_flop(parts: &mut Parts, at: Vec3, yaw: f32, side: f32) {
    let place = Mat4::from_rotation_translation(turn(yaw), at);
    let ring = |share: f32, y: f32| -> Vec<Point> {
        (0..=28)
            .map(|k| {
                let a = k as f32 / 28.0 * TAU;
                let wide = 0.043 * (1.0 + 0.2 * a.cos());
                let bend = side * 0.007 * (2.0 * a).cos();
                let p = Vec3::new(0.132 * a.cos() * share, y, (wide * a.sin() + bend) * share);
                (p, Vec2::new(p.x, p.z))
            })
            .collect()
    };
    let mut sole = Sheets::new();
    sole.whole(
        &[
            ring(0.0, 0.013),
            ring(0.9, 0.014),
            ring(0.99, 0.019),
            ring(1.0, 0.016),
            ring(0.97, 0.0),
        ],
        true,
    );
    for mesh in sole.finish() {
        parts.add(&mesh, place);
    }
    let toe = Vec3::new(0.068, 0.014, side * 0.008);
    for s in [-1.0, 1.0] {
        let line = [
            toe,
            toe + Vec3::new(-0.012, 0.02, s * 0.006),
            Vec3::new(0.02, 0.046, s * 0.028),
            Vec3::new(-0.028, 0.016, s * 0.043),
        ]
        .map(|p| place.transform_point3(p));
        parts.bent(&line, 0.0052, 5);
    }
}

/// What people leave at the foot of a slide: odd flip-flops, and paper wristbands.
fn litter(piles: &mut Piles) {
    for (x, z, yaw, pair) in [
        (1.42, -2.02, 1.3, true),
        (-7.45, -1.75, -0.4, false),
        (4.98, 2.35, 0.2, true),
        (-3.75, 7.5, 1.7, true),
        (10.65, -1.85, 2.4, false),
        (-1.35, 1.15, 0.9, false),
    ] {
        let parts = if pair {
            &mut piles.blue
        } else {
            &mut piles.orange
        };
        flip_flop(parts, Vec3::new(x, 0.003, z), yaw, 1.0);
        if pair {
            let beside = turn(yaw + 0.25) * Vec3::new(-0.03, 0.003, 0.13);
            flip_flop(parts, Vec3::new(x, 0.0, z) + beside, yaw + 0.3, -1.0);
        }
    }
    for k in 0..34 {
        let p = Vec2::new(hash(k, 1, 71) * 25.0 - 12.5, hash(k, 2, 71) * 8.6 - 1.9);
        if super::shell::inside_basin(p) {
            continue;
        }
        // A strip of paper that has kept the curl of a wrist.
        let (open, spin) = (1.6 + hash(k, 3, 71) * 3.2, hash(k, 4, 71) * TAU);
        let line: Vec<Vec3> = (0..=9)
            .map(|j| {
                let a = spin + open * j as f32 / 9.0;
                Vec3::new(p.x + 0.033 * a.cos(), 0.012, p.y + 0.033 * a.sin())
            })
            .collect();
        let parts = if k % 3 == 0 {
            &mut piles.orange
        } else {
            &mut piles.white
        };
        parts.strap(&line, Vec3::Y, 0.018, 0.0007);
    }
}

/// A coil of hose lying flat, as coarse as may be at the back of a shelf.
fn coil(parts: &mut Parts, at: Vec3, radius: f32, hose: f32) {
    let mut mesh = torus_mesh(radius, hose, 6, 18);
    for v in &mut mesh.vertices {
        v.uv = [v.uv[0] * TAU * radius, v.uv[1] * hose * 6.0];
    }
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    parts.add(&mesh, Mat4::from_rotation_translation(flat, at));
}

/// The mat under the arriving tube, blue and split along a seam.
fn mat(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let at = Vec3::new(0.0, 0.0, 5.95);
    for (z, yaw) in [(-0.43, 0.012), (0.43, -0.018)] {
        piles.blue.block(
            Vec3::new(2.1, 0.2, 0.84),
            0.05,
            at + Vec3::new(0.0, 0.1, z),
            turn(yaw),
        );
        for x in [-1.0, 1.0] {
            piles
                .rubber
                .ring(at + Vec3::new(x * 1.04, 0.12, z), Vec3::X, 0.045, 0.007);
        }
    }
    solid.push(Collider::cuboid(
        at + Vec3::Y * 0.1,
        Vec3::new(2.1, 0.2, 1.7),
    ));
}

/// Builds the near wall; returns everything that is lit by the probes.
pub(super) fn build(
    scene: &mut Scene,
    paint: &Paint,
    stuff: &Stuff,
    solid: &mut Vec<Collider>,
) -> Vec<NodeId> {
    let before = scene.meshes().len();
    let mut piles = Piles::default();
    spares(scene, paint, &mut piles, solid);
    shelves(&mut piles, solid);
    drums(&mut piles, solid);
    perch(&mut piles, solid);
    furniture(&mut piles, solid);
    fittings::door(&mut piles);
    fittings::standpipe(&mut piles, paint, scene, solid);
    fittings::notices(&mut piles);
    fittings::work_lamp(&mut piles, solid);
    litter(&mut piles);
    lost::build(scene, paint, &mut piles, solid);
    mat(&mut piles, solid);
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    for (parts, material, name) in [
        (piles.steel, paint.steel, "junk-steel"),
        (piles.rust, paint.rust.with_color_hex(0xa59c90), "junk-rust"),
        (piles.wood, paint.wood, "junk-wood"),
        (piles.white, stuff.paint(0xd9d6c8), "junk-white"),
        (piles.blue, stuff.plastic(0x2f6a94), "junk-blue"),
        (piles.orange, stuff.plastic(0xc8642c), "junk-orange"),
        (piles.rubber, paint.rubber, "junk-rubber"),
        (piles.card, stuff.matt(0xa98a62), "junk-card"),
    ] {
        parts.spawn(scene, material, name, still);
    }
    piles.signs.spawn(scene, paint.signs, "junk-signs");
    piles.cloth.spawn(scene, paint.cloth, "junk-cloth");
    scene.meshes()[before..].iter().map(|m| m.node).collect()
}
