//! The loft over the stage: boards, rafters, the wide window in its gable, the slide in through the
//! back wall and the closet under the eaves the slide out leaves from. Its shell is kept, for the
//! tiny loft on the edge of the table and the giant one round the set.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::loose::BENCH;
use super::scale::{KNEE, LOFT_BACK, LOFT_FRONT, LOFT_X, RIDGE, TABLE_MAX, TABLE_MIN, TABLE_TOP};
use super::sides::SKYLIGHT;
use super::small::Small;
use super::state::MOUTH;
use super::window;
use crate::zone::Collider;

const LEVEL: Quat = Quat::IDENTITY;

/// The window: its left and right end, its sill, and how high its upright sides go.
pub const WINDOW: (f32, f32) = (-3.05, 3.05);
pub const SILL: f32 = 0.95;
/// The lip the slide in ends in.
pub const LIP: Vec3 = Vec3::new(-1.5, 1.1, LOFT_BACK);
/// How far forward the closet of the slide out goes.
const CLOSET: f32 = 0.95;
/// Inner radius of the tubes.
pub const BORE: f32 = 0.85;
pub const WALL: f32 = 0.12;

/// Height of the underside of the roof at `x`.
pub fn roof(x: f32) -> f32 {
    KNEE + (RIDGE - KNEE) * (1.0 - x.abs() / LOFT_X)
}

/// The slope at the end of the table: its lower and its upper edge, and how long it is.
const SLOPE: (Vec2, Vec2, f32) = (Vec2::new(2.24, 0.0), Vec2::new(1.68, 0.76), 1.56);

/// What the loft is built of.
pub struct Shell {
    /// The floor, and the boarding of the slopes.
    pub boards: Small,
    pub lining: Small,
    /// The slates, which only the other two lofts have: ours is not seen from outside.
    pub slates: Small,
    /// Plastered walls.
    pub plaster: Small,
    /// Posts, rafters, purlins, the frame of the window.
    pub beams: Small,
    /// The frame of the window, painted.
    pub frame: Small,
    /// The back wall and the closet, which the other two lofts do not have.
    pub back: Small,
    /// Boards, plaster, beams, lining and frame that the way out goes through here, and that only
    /// the other two lofts have.
    pub cut: [Small; 5],
    /// What cannot be walked through.
    pub colliders: Vec<Collider>,
}

/// A flat wall about `at`, reaching `right` and `up` from there, from `min` to `max` along them,
/// with a round hole of radius `r` in it. It faces `right` crossed with `up`.
pub fn holed(at: Vec3, right: Vec3, up: Vec3, min: Vec2, max: Vec2, r: f32) -> MeshData {
    let mut angles: Vec<f32> = (0..64).map(|k| k as f32 / 64.0 * TAU).collect();
    for corner in [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y)] {
        angles.push(corner.y.atan2(corner.x).rem_euclid(TAU));
    }
    angles.sort_by(f32::total_cmp);
    angles.push(angles.first().copied().unwrap_or(0.0) + TAU);
    let normal = right.cross(up).normalize_or(Vec3::Z);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for a in &angles {
        let way = Vec2::from_angle(*a);
        let reach = |d: f32, lo: f32, hi: f32| {
            if d > 1e-6 {
                hi / d
            } else if d < -1e-6 {
                lo / d
            } else {
                f32::INFINITY
            }
        };
        let far = reach(way.x, min.x, max.x).min(reach(way.y, min.y, max.y));
        for d in [r, far.max(r)] {
            let p = way * d;
            mesh.vertices.push(Vertex::new(
                (at + right * p.x + up * p.y).to_array(),
                normal.to_array(),
                [p.x, p.y],
            ));
        }
    }
    for i in 0..(angles.len() - 1) as u16 {
        let k = i * 2;
        mesh.indices.extend([k, k + 1, k + 3, k, k + 3, k + 2]);
    }
    mesh
}

/// Builds it.
pub fn build() -> Shell {
    let mut shell = Shell {
        boards: Small::new(),
        lining: Small::new(),
        slates: Small::new(),
        plaster: Small::new(),
        beams: Small::new(),
        frame: Small::new(),
        back: Small::new(),
        cut: Default::default(),
        colliders: Vec::new(),
    };
    let deep = LOFT_BACK - LOFT_FRONT;
    let mid = (LOFT_BACK + LOFT_FRONT) * 0.5;
    floor(&mut shell);
    slopes(&mut shell, deep, mid);
    window::gable(&mut shell);
    back(&mut shell);
    closet(&mut shell);
    shell.colliders.extend([
        Collider::floor(0.0, mid, LOFT_X * 2.0 + 1.0, deep + 1.0, 0.0),
        // The table: solid up to where the ground of the model starts.
        Collider::aabb(
            Vec3::new(TABLE_MIN.x, 0.0, TABLE_MIN.y),
            Vec3::new(TABLE_MAX.x, TABLE_TOP, TABLE_MAX.y),
        ),
        Collider::cuboid(BENCH.0, BENCH.1),
    ]);
    // At its end the floor rises to it in the film; today rolled skies are stacked there.
    shell.colliders.extend(wave());
    shell
}

/// What slopes down from the end of the table to the floor: as high as the wave of boards is.
fn wave() -> impl Iterator<Item = Collider> {
    const THICK: f32 = 0.3;
    let (low, high, long) = SLOPE;
    let front = -0.75 + long * 0.5;
    let ends = [front - long, -0.35, -0.12, front];
    (0..3).map(move |k| {
        let (from, to) = (ends[k], ends[k + 1]);
        let middle = (from + to) * 0.5;
        let high = Vec2::new(high.x, high.y * super::turnings::crest(middle));
        let along = high - low;
        let out = Vec2::new(along.y, -along.x).normalize_or(Vec2::X);
        Collider::Box {
            center: ((low + high) * 0.5 - out * THICK * 0.5).extend(middle),
            half_extents: Vec3::new(along.length(), THICK, to - from) * 0.5,
            rotation: Quat::from_rotation_z(along.y.atan2(along.x)),
        }
    })
}

/// Where the way out goes through the floor and the wall under the eaves, front and back.
const CUT: (f32, f32) = (-1.35, 0.72);

fn floor(shell: &mut Shell) {
    let mut lay = |out: bool, (x0, x1): (f32, f32), (z0, z1): (f32, f32)| {
        let [cut_boards, _, cut_beams, ..] = &mut shell.cut;
        let (boards, beams) = if out {
            (cut_boards, cut_beams)
        } else {
            (&mut shell.boards, &mut shell.beams)
        };
        boards.sheet(2, 2, |u, v| {
            let (x, z) = (x0 + (x1 - x0) * u, z1 - (z1 - z0) * v);
            (Vec3::new(x, 0.0, z), [x, z])
        });
        beams.cuboid(
            Vec3::new(x1 - x0, 0.12, z1 - z0),
            Vec3::new((x0 + x1) * 0.5, -0.064, (z0 + z1) * 0.5),
            LEVEL,
        );
    };
    lay(false, (-LOFT_X, MOUTH.x), (LOFT_FRONT, LOFT_BACK));
    for (out, along) in [
        (false, (LOFT_FRONT, CUT.0)),
        (true, CUT),
        (false, (CUT.1, LOFT_BACK)),
    ] {
        lay(out, (MOUTH.x, LOFT_X), along);
    }
}

/// The knee wall of `side` along the loft, and whether the way out goes through that part of it.
fn split(side: f32) -> Vec<(bool, f32, f32)> {
    if side < 0.0 {
        return vec![(false, LOFT_FRONT, LOFT_BACK)];
    }
    vec![
        (false, LOFT_FRONT, CUT.0),
        (true, CUT.0, CUT.1),
        (false, CUT.1, LOFT_BACK),
    ]
}

fn slopes(shell: &mut Shell, deep: f32, mid: f32) {
    let run = Vec2::new(LOFT_X, RIDGE - KNEE);
    let long = run.length();
    for side in [-1.0_f32, 1.0] {
        // The knee wall.
        for (out, z0, z1) in split(side) {
            let plaster = if out {
                &mut shell.cut[1]
            } else {
                &mut shell.plaster
            };
            plaster.cuboid(
                Vec3::new(WALL, KNEE, z1 - z0),
                Vec3::new(side * (LOFT_X + WALL * 0.5), KNEE * 0.5, (z0 + z1) * 0.5),
                LEVEL,
            );
        }
        shell.colliders.push(Collider::cuboid(
            Vec3::new(side * (LOFT_X + 0.25), KNEE, mid),
            Vec3::new(0.5, KNEE * 2.4, deep + 1.0),
        ));
        let angle = (run.y / run.x).atan();
        let turn = Quat::from_rotation_z(-side * angle);
        let at = |along: f32, lift: f32, z: f32| {
            // `along` runs from the knee wall to the ridge.
            let k = along / long;
            let foot = Vec3::new(side * LOFT_X * (1.0 - k), KNEE + run.y * k, z);
            foot + turn * Vec3::Y * lift
        };
        // The lining and the slates over it, with the skylight left out of the right-hand slope.
        let sky = (SKYLIGHT.x.abs() / LOFT_X, Vec2::new(0.62, 0.52));
        let sky_along = (1.0 - sky.0) * long;
        // Behind the wall of the closet the way out needs the room up to here.
        let clear = (1.0 - (MOUTH.x + 0.06) / LOFT_X) * long;
        let mut lay = |out: bool, from: Vec2, to: Vec2| {
            let place = |u: f32, v: f32, lift: f32| {
                let p = from + (to - from) * Vec2::new(u, v);
                (at(p.x, lift, p.y), p)
            };
            let lining = if out {
                &mut shell.cut[3]
            } else {
                &mut shell.lining
            };
            lining.sheet(2, 1, |u, v| {
                let u = if side > 0.0 { u } else { 1.0 - u };
                let (at, p) = place(u, 1.0 - v, 0.0);
                (at, [p.x, p.y])
            });
            shell.slates.sheet(1, 1, |u, v| {
                let u = if side > 0.0 { 1.0 - u } else { u };
                let (at, p) = place(u, 1.0 - v, 0.11);
                (at, [p.y, -p.x])
            });
        };
        let (z0, z1) = (LOFT_FRONT, LOFT_BACK);
        if side > 0.0 {
            let (a, b) = (sky_along - sky.1.x, sky_along + sky.1.x);
            let (c, d) = (SKYLIGHT.z - sky.1.y, SKYLIGHT.z + sky.1.y);
            for (out, z0, z1) in split(side) {
                lay(out, Vec2::new(0.0, z0), Vec2::new(clear, z1));
            }
            lay(false, Vec2::new(clear, z0), Vec2::new(a, z1));
            lay(false, Vec2::new(b, z0), Vec2::new(long, z1));
            lay(false, Vec2::new(a, z0), Vec2::new(b, c));
            lay(false, Vec2::new(a, d), Vec2::new(b, z1));
        } else {
            lay(false, Vec2::new(0.0, z0), Vec2::new(long, z1));
        }
        // Barge boards close the roof at its ends, and a fascia at the eaves.
        for z in [LOFT_FRONT - WALL * 0.5, LOFT_BACK] {
            let size = Vec3::new(long + 0.1, 0.17, 0.06);
            shell
                .frame
                .block(size, 0.004, at(long * 0.5, 0.04, z), turn);
        }
        for (out, z0, z1) in split(side) {
            let frame = if out {
                &mut shell.cut[4]
            } else {
                &mut shell.frame
            };
            let size = Vec3::new(0.05, 0.16, z1 - z0);
            frame.block(size, 0.004, at(-0.02, 0.05, (z0 + z1) * 0.5), turn);
        }
        shell.colliders.push(Collider::Box {
            center: at(long * 0.5, 0.25, mid),
            half_extents: Vec3::new(long * 0.5 + 0.2, 0.25, deep * 0.5 + 0.5),
            rotation: turn,
        });
        // Rafters, and two purlins across them.
        for k in 0..8 {
            let z = LOFT_FRONT + 0.06 + k as f32 / 7.0 * (deep - 0.12);
            if side > 0.0 && (z - SKYLIGHT.z).abs() < sky.1.y {
                continue;
            }
            let through = side > 0.0 && (CUT.0..CUT.1).contains(&z);
            let from = if through { clear } else { 0.0 };
            let [_, _, cut_beams, ..] = &mut shell.cut;
            let rafter = |beams: &mut Small, from: f32, to: f32| {
                let size = Vec3::new(to - from, 0.15, 0.085);
                beams.block(size, 0.006, at((from + to) * 0.5, -0.075, z), turn);
            };
            rafter(&mut shell.beams, from, long);
            if through {
                rafter(cut_beams, 0.0, clear);
            }
        }
        shell.beams.block(
            Vec3::new(0.13, 0.17, deep),
            0.008,
            at(long * 0.5, -0.20, mid),
            turn,
        );
        for (out, z0, z1) in split(side) {
            let beams = if out {
                &mut shell.cut[2]
            } else {
                &mut shell.beams
            };
            let size = Vec3::new(0.13, 0.17, z1 - z0);
            beams.block(size, 0.008, at(0.02, -0.20, (z0 + z1) * 0.5), turn);
        }
        if side > 0.0 {
            // The frame of the skylight.
            for (dx, dz, size) in [
                (sky.1.x, 0.0, Vec3::new(0.07, 0.10, sky.1.y * 2.0 + 0.07)),
                (-sky.1.x, 0.0, Vec3::new(0.07, 0.10, sky.1.y * 2.0 + 0.07)),
                (0.0, sky.1.y, Vec3::new(sky.1.x * 2.0, 0.10, 0.07)),
                (0.0, -sky.1.y, Vec3::new(sky.1.x * 2.0, 0.10, 0.07)),
                (0.0, 0.0, Vec3::new(sky.1.x * 2.0, 0.03, 0.028)),
            ] {
                let at = at(sky_along + dx, 0.0, SKYLIGHT.z + dz);
                shell.frame.block(size, 0.006, at, turn);
            }
        }
    }
    shell.beams.block(
        Vec3::new(0.14, 0.24, deep),
        0.008,
        Vec3::new(0.0, RIDGE - 0.12, mid),
        LEVEL,
    );
    // Two tie beams, high enough to walk under, each with its king post.
    for z in [-1.85, 2.3] {
        let y = 2.95;
        let x = LOFT_X * (1.0 - (y - KNEE) / (RIDGE - KNEE));
        shell
            .beams
            .block(
                Vec3::new(x * 2.0, 0.17, 0.15),
                0.01,
                Vec3::new(0.0, y, z),
                LEVEL,
            )
            .block(
                Vec3::new(0.13, RIDGE - y - 0.1, 0.13),
                0.01,
                Vec3::new(0.0, (RIDGE + y) * 0.5, z),
                LEVEL,
            );
        for side in [-1.0, 1.0] {
            let (a, b) = (
                Vec3::new(side * 0.06, y + 0.2, z),
                Vec3::new(side * 0.95, roof(0.95) - 0.12, z),
            );
            shell.beams.block(
                Vec3::new(a.distance(b), 0.085, 0.07),
                0.006,
                (a + b) * 0.5,
                Quat::from_rotation_arc(Vec3::X, (b - a).normalize()),
            );
        }
    }
}

/// The back wall with the slide in.
fn back(shell: &mut Shell) {
    let wall = holed(
        LIP,
        Vec3::NEG_X,
        Vec3::Y,
        Vec2::new(LIP.x - LOFT_X, -LIP.y),
        Vec2::new(LIP.x + LOFT_X, 2.05 - LIP.y),
        BORE + 0.02,
    );
    shell.back.add(&wall, Mat4::IDENTITY);
    shell.back.sheet(24, 1, |u, v| {
        let x = LOFT_X * (1.0 - 2.0 * u);
        let y = 2.05 + (roof(x) - 2.05).max(0.0) * v;
        (Vec3::new(x, y, LOFT_BACK), [x, y])
    });
    // A picture rail along it, where the plasterers stopped for the day.
    let long = 2.0 * LOFT_X * (RIDGE - 2.05) / (RIDGE - KNEE);
    shell.frame.block(
        Vec3::new(long, 0.05, 0.03),
        0.006,
        Vec3::new(0.0, 2.05, LOFT_BACK - 0.012),
        LEVEL,
    );
    for (x0, x1, y0, y1) in [
        (-LOFT_X, LIP.x - BORE, 0.0, RIDGE),
        (LIP.x + BORE, LOFT_X, 0.0, RIDGE),
        (LIP.x - BORE, LIP.x + BORE, LIP.y + BORE, RIDGE),
        (LIP.x - BORE, LIP.x + BORE, 0.0, LIP.y - BORE),
    ] {
        shell.colliders.push(Collider::aabb(
            Vec3::new(x0, y0, LOFT_BACK),
            Vec3::new(x1, y1, LOFT_BACK + 0.4),
        ));
    }
}

/// The closet under the right eaves, with the way out in its wall.
fn closet(shell: &mut Shell) {
    let x = MOUTH.x;
    let top = roof(x);
    let wall = holed(
        MOUTH,
        Vec3::Z,
        Vec3::Y,
        Vec2::new(LOFT_FRONT - MOUTH.z, -MOUTH.y),
        Vec2::new(CLOSET - MOUTH.z, top - MOUTH.y),
        BORE + 0.02,
    );
    shell.back.add(&wall, Mat4::IDENTITY);
    shell.back.sheet(8, 1, |u, v| {
        let x = LOFT_X + (MOUTH.x - LOFT_X) * (1.0 - u);
        (Vec3::new(x, roof(x) * v, CLOSET), [x, roof(x) * v])
    });
    let post = 0.09;
    shell.beams.block(
        Vec3::new(post, top, post),
        0.006,
        Vec3::new(x - 0.02, top * 0.5, CLOSET - 0.02),
        LEVEL,
    );
    for (z0, z1, y0, y1) in [
        (LOFT_FRONT, MOUTH.z - BORE, 0.0, top),
        (MOUTH.z + BORE, CLOSET, 0.0, top),
        (MOUTH.z - BORE, MOUTH.z + BORE, MOUTH.y + BORE, top),
        (MOUTH.z - BORE, MOUTH.z + BORE, 0.0, MOUTH.y - BORE),
    ] {
        shell.colliders.push(Collider::aabb(
            Vec3::new(x, y0, z0),
            Vec3::new(x + 0.3, y1, z1),
        ));
    }
    shell.colliders.push(Collider::aabb(
        Vec3::new(x, 0.0, CLOSET - 0.1),
        Vec3::new(LOFT_X, RIDGE, CLOSET),
    ));
}
