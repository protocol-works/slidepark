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
use crate::assets::uv;
use crate::zone::Collider;

const LEVEL: Quat = Quat::IDENTITY;

/// The window: its left and right end, its sill, and how high its upright sides go.
pub const WINDOW: (f32, f32) = (-3.05, 3.05);
pub const SILL: f32 = 0.95;
/// The panes that stand open, where the tram comes in reach.
pub const HATCH: (Vec2, Vec2) = (Vec2::new(-0.45, SILL), Vec2::new(1.15, 1.85));
/// The uprights of the window.
const BARS: [f32; 6] = [-3.05, -1.75, -0.45, 1.15, 2.1, 3.05];
/// The lip the slide in ends in.
pub const LIP: Vec3 = Vec3::new(-1.5, 1.1, LOFT_BACK);
/// How far forward the closet of the slide out goes.
const CLOSET: f32 = 0.95;
/// Inner radius of the tubes.
pub const BORE: f32 = 0.85;
const WALL: f32 = 0.12;

/// Height of the underside of the roof at `x`.
pub fn roof(x: f32) -> f32 {
    KNEE + (RIDGE - KNEE) * (1.0 - x.abs() / LOFT_X)
}

/// The slope at the end of the table: its lower and its upper edge, and how long it is.
const SLOPE: (Vec2, Vec2, f32) = (Vec2::new(2.24, 0.0), Vec2::new(1.68, 0.76), 1.56);

/// What the loft is built of.
pub struct Shell {
    /// The floor and the boarding of the slopes.
    pub boards: Small,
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

/// The inside of a tube from `a` to `b`, and the outside of it.
pub fn tube(a: Vec3, b: Vec3, r: f32) -> MeshData {
    let axis = (b - a).normalize_or(Vec3::Z);
    let side = axis.any_orthonormal_vector();
    let up = axis.cross(side);
    let long = a.distance(b);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    const ROUND: u16 = 48;
    for (r, way) in [(r, -1.0), (r + 0.03, 1.0)] {
        let base = mesh.vertices.len() as u16;
        for i in 0..=ROUND {
            let t = f32::from(i) / f32::from(ROUND) * TAU;
            let out = side * t.cos() + up * t.sin();
            for (end, v) in [(a, 0.0), (b, long)] {
                mesh.vertices.push(Vertex::new(
                    (end + out * r).to_array(),
                    (out * way).to_array(),
                    [t * r, v],
                ));
            }
        }
        for i in 0..ROUND {
            let k = base + i * 2;
            if way > 0.0 {
                mesh.indices.extend([k, k + 2, k + 1, k + 2, k + 3, k + 1]);
            } else {
                mesh.indices.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
            }
        }
    }
    mesh
}

/// Builds it.
pub fn build() -> Shell {
    let mut shell = Shell {
        boards: Small::new(),
        slates: Small::new(),
        plaster: Small::new(),
        beams: Small::new(),
        frame: Small::new(),
        back: Small::new(),
        colliders: Vec::new(),
    };
    let deep = LOFT_BACK - LOFT_FRONT;
    let mid = (LOFT_BACK + LOFT_FRONT) * 0.5;
    floor(&mut shell, deep, mid);
    slopes(&mut shell, deep, mid);
    gable(&mut shell);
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

fn floor(shell: &mut Shell, deep: f32, mid: f32) {
    shell.boards.sheet(2, 2, |u, v| {
        let (x, z) = (LOFT_X * (2.0 * u - 1.0), LOFT_BACK - deep * v);
        (Vec3::new(x, 0.0, z), [x, z])
    });
    shell.beams.cuboid(
        Vec3::new(LOFT_X * 2.0 + 0.2, 0.12, deep + 0.2),
        Vec3::new(0.0, -0.064, mid),
        LEVEL,
    );
}

fn slopes(shell: &mut Shell, deep: f32, mid: f32) {
    let run = Vec2::new(LOFT_X, RIDGE - KNEE);
    let long = run.length();
    for side in [-1.0_f32, 1.0] {
        // The knee wall.
        shell.plaster.cuboid(
            Vec3::new(WALL, KNEE, deep),
            Vec3::new(side * (LOFT_X + WALL * 0.5), KNEE * 0.5, mid),
            LEVEL,
        );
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
        let mut lay = |from: Vec2, to: Vec2| {
            let place = |u: f32, v: f32, lift: f32| {
                let p = from + (to - from) * Vec2::new(u, v);
                (at(p.x, lift, p.y), p)
            };
            shell.boards.sheet(2, 1, |u, v| {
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
            lay(Vec2::new(0.0, z0), Vec2::new(a, z1));
            lay(Vec2::new(b, z0), Vec2::new(long, z1));
            lay(Vec2::new(a, z0), Vec2::new(b, c));
            lay(Vec2::new(a, d), Vec2::new(b, z1));
        } else {
            lay(Vec2::new(0.0, z0), Vec2::new(long, z1));
        }
        // Barge boards close the roof at its ends, and a fascia at the eaves.
        for z in [LOFT_FRONT - WALL * 0.5, LOFT_BACK] {
            let size = Vec3::new(long + 0.1, 0.17, 0.06);
            shell
                .frame
                .block(size, 0.004, at(long * 0.5, 0.04, z), turn);
        }
        let size = Vec3::new(0.05, 0.16, deep + 0.1);
        shell.frame.block(size, 0.004, at(-0.02, 0.05, mid), turn);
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
            shell.beams.block(
                Vec3::new(long, 0.15, 0.085),
                0.006,
                at(long * 0.5, -0.075, z),
                turn,
            );
        }
        for along in [0.02, long * 0.5] {
            shell.beams.block(
                Vec3::new(0.13, 0.17, deep),
                0.008,
                at(along, -0.20, mid),
                turn,
            );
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

/// The gable with the window.
fn gable(shell: &mut Shell) {
    let z = LOFT_FRONT - WALL * 0.5;
    let wall = |shell: &mut Shell, x0: f32, x1: f32, y0: f32, y1: f32| {
        shell.plaster.cuboid(
            Vec3::new(x1 - x0, y1 - y0, WALL),
            Vec3::new((x0 + x1) * 0.5, (y0 + y1) * 0.5, z),
            LEVEL,
        );
    };
    wall(shell, -LOFT_X, LOFT_X, 0.0, SILL);
    // Beside the window up to the slope, and the strip over its slanting head.
    for side in [-1.0_f32, 1.0] {
        let end = WINDOW.1;
        for (facing, z) in [(1.0, LOFT_FRONT), (-1.0, LOFT_FRONT - WALL)] {
            shell.plaster.sheet(1, 1, |u, v| {
                let u = if facing > 0.0 { u } else { 1.0 - u };
                let (a, b) = if side > 0.0 {
                    (end, LOFT_X)
                } else {
                    (-LOFT_X, -end)
                };
                let x = a + (b - a) * u;
                let y = SILL + (roof(x) - SILL) * v;
                (Vec3::new(x, y, z), [x, y])
            });
        }
    }
    shell.colliders.push(Collider::cuboid(
        Vec3::new(0.0, SILL * 0.5, z),
        Vec3::new(LOFT_X * 2.0, SILL, WALL),
    ));
    // The panes keep everything in but where they stand open.
    let pane = |x0: f32, x1: f32, y0: f32, y1: f32| {
        Collider::aabb(
            Vec3::new(x0, y0, LOFT_FRONT - 0.06),
            Vec3::new(x1, y1, LOFT_FRONT),
        )
    };
    let (low, high) = HATCH;
    shell.colliders.extend([
        pane(-LOFT_X, low.x, SILL, RIDGE),
        pane(high.x, LOFT_X, SILL, RIDGE),
        pane(low.x, high.x, high.y, RIDGE),
    ]);
    // The frame: a deep sill, uprights, two transoms, and the slanting head.
    let depth = 0.09;
    let front = LOFT_FRONT - WALL * 0.5;
    shell.frame.block(
        Vec3::new(WINDOW.1 - WINDOW.0 + 0.16, 0.05, 0.30),
        0.01,
        Vec3::new(0.0, SILL - 0.02, front + 0.03),
        LEVEL,
    );
    for x in BARS {
        let top = roof(x) - 0.05;
        let end = x.abs() > 3.0;
        shell.frame.block(
            Vec3::new(if end { 0.11 } else { 0.06 }, top - SILL, depth),
            0.008,
            Vec3::new(x, (top + SILL) * 0.5, front),
            LEVEL,
        );
    }
    for y in [1.85, 2.75] {
        let end = (LOFT_X * (1.0 - (y - KNEE) / (RIDGE - KNEE))).min(WINDOW.1);
        shell.frame.block(
            Vec3::new(end * 2.0, 0.05, depth * 0.9),
            0.008,
            Vec3::new(0.0, y, front),
            LEVEL,
        );
    }
    // Two finer bars in every light but the open ones.
    for pair in BARS.windows(2) {
        let x = (pair[0] + pair[1]) * 0.5;
        let low = if x > HATCH.0.x && x < HATCH.1.x {
            1.85
        } else {
            SILL
        };
        let top = roof(x) - 0.05;
        shell.frame.block(
            Vec3::new(0.026, top - low, 0.04),
            0.005,
            Vec3::new(x, (top + low) * 0.5, front),
            LEVEL,
        );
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

/// The trestle table under the model, which stays where it is while the board on it rocks.
pub fn trestle() -> Small {
    let mut timber = Small::new();
    let (a, b) = (TABLE_MIN, TABLE_MAX);
    let y = 0.46;
    let mid = (a + b) * 0.5;
    for x in [a.x + 0.25, b.x - 0.25] {
        for z in [a.y + 0.2, b.y - 0.2] {
            timber.block(
                Vec3::new(0.09, y, 0.09),
                0.006,
                Vec3::new(x, y * 0.5, z),
                LEVEL,
            );
        }
        timber.block(
            Vec3::new(0.07, 0.10, b.y - a.y - 0.4),
            0.006,
            Vec3::new(x, y - 0.05, mid.y),
            LEVEL,
        );
        timber.block(
            Vec3::new(0.05, 0.07, b.y - a.y - 0.4),
            0.006,
            Vec3::new(x, 0.14, mid.y),
            LEVEL,
        );
    }
    for z in [a.y + 0.2, b.y - 0.2] {
        timber.block(
            Vec3::new(b.x - a.x - 0.5, 0.10, 0.06),
            0.006,
            Vec3::new(mid.x, y - 0.05, z),
            LEVEL,
        );
    }
    timber
}

/// The bench under the eaves.
pub fn bench() -> Small {
    let mut timber = Small::new();
    let (at, size) = BENCH;
    let top = at.y + size.y * 0.5;
    timber.block(
        Vec3::new(size.x, 0.05, size.z),
        0.008,
        Vec3::new(at.x, top - 0.025, at.z),
        LEVEL,
    );
    timber.block(
        Vec3::new(size.x - 0.1, 0.03, size.z - 0.1),
        0.006,
        Vec3::new(at.x, 0.22, at.z),
        LEVEL,
    );
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            timber.block(
                Vec3::new(0.06, top - 0.05, 0.06),
                0.005,
                Vec3::new(
                    at.x + x * (size.x * 0.5 - 0.06),
                    (top - 0.05) * 0.5,
                    at.z + z * (size.z * 0.5 - 0.06),
                ),
                LEVEL,
            );
        }
    }
    timber
}

/// The panes of the window, a little back in the frame, with the open ones left out.
pub fn panes() -> MeshData {
    let mut parts = Small::new();
    let z = LOFT_FRONT - WALL * 0.5;
    for pair in BARS.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let open = x0 >= HATCH.0.x - 0.01 && x1 <= HATCH.1.x + 0.01;
        let low = if open { HATCH.1.y } else { SILL };
        parts.sheet(4, 1, |u, v| {
            let x = x0 + (x1 - x0) * u;
            let y = low + (roof(x) - 0.05 - low) * v;
            (Vec3::new(x, y, z), [x, y])
        });
    }
    let mut mesh = parts.mesh();
    uv::box_project(&mut mesh, Vec3::ONE);
    mesh
}
