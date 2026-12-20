//! The raw hall: block walls tied into a concrete frame, the floor, and the dry river channel
//! that winds across it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet};
use super::{FRONT_X, MOUTH, Set, TUBE, WALL_X, WALL_Z, roof};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// Half width of the channel between its walls, and the width of its kerb.
pub const HALF: f32 = 1.45;
const KERB: f32 = 0.27;
/// Height of the kerb's top and of the channel's floor.
pub const RIM: f32 = 0.15;
pub const BED: f32 = -0.57;
/// Where the boards cross the channel, and where steps go down into it.
pub const BRIDGE_X: f32 = -4.2;
pub const STEPS_X: f32 = 8.9;

/// The channel's middle at `x`, as `z`, and how far it runs sideways for each metre along.
pub fn river(x: f32) -> (f32, f32) {
    let a = 0.27 * (x + 2.2);
    (0.9 + 2.7 * a.sin(), 2.7 * 0.27 * a.cos())
}

/// The point `off` metres square to the channel from its middle at `x`, and the unit vectors
/// along it and across it (towards the front of the hall).
pub fn bank(x: f32, off: f32) -> (Vec3, Vec3, Vec3) {
    let (z, slope) = river(x);
    let along = Vec3::new(1.0, 0.0, slope).normalize();
    let across = Vec3::new(-along.z, 0.0, along.x);
    (Vec3::new(x, 0.0, z) + across * off, along, across)
}

/// How far from the channel's middle, measured along `z`, its outer kerb is at `x`.
fn reach(x: f32) -> f32 {
    let (_, slope) = river(x);
    (HALF + KERB - 0.05) * slope.hypot(1.0)
}

/// Builds walls, floor and channel.
pub fn build(set: &mut Set<'_, '_>) {
    floor(set);
    channel(set);
    walls(set);
    frame(set);
}

fn floor(set: &mut Set<'_, '_>) {
    let mut slab = Batch::new();
    for front in [true, false] {
        let point = |u: f32, v: f32| {
            let x = -WALL_X + 2.0 * WALL_X * u;
            let (z, _) = river(x);
            let (near, far) = if front {
                (z + reach(x), WALL_Z)
            } else {
                (z - reach(x), -WALL_Z)
            };
            let p = Vec3::new(x, 0.0, near + (far - near) * v);
            (p, [p.x, p.z])
        };
        let mut mesh = sheet(120, 10, point);
        for v in &mut mesh.vertices {
            v.normal = [0.0, 1.0, 0.0];
        }
        super::kit::fix_winding(&mut mesh);
        slab.add(&mesh, Mat4::IDENTITY);
    }
    set.solid(slab, set.mats.screed, "floor");

    const COLUMNS: u32 = 75;
    let wide = 2.0 * WALL_X / COLUMNS as f32;
    for k in 0..COLUMNS {
        let x = -WALL_X + (k as f32 + 0.5) * wide;
        let (z, _) = river(x);
        let r = reach(x) - 0.05;
        for (a, b) in [(-WALL_Z - 0.4, z - r), (z + r, WALL_Z + 0.4)] {
            set.colliders.push(Collider::aabb(
                Vec3::new(x - wide * 0.5, -1.2, a),
                Vec3::new(x + wide * 0.5, 0.0, b),
            ));
        }
        for side in [-1.0, 1.0] {
            let (p, along, _) = bank(x, side * (HALF + KERB * 0.5));
            set.colliders.push(Collider::cuboid_yaw(
                p + Vec3::Y * (RIM - 0.4),
                Vec3::new(wide * 1.3 / along.x, 0.8, KERB),
                (-along.z).atan2(along.x),
            ));
        }
    }
    set.colliders
        .push(Collider::floor(0.0, 0.5, 2.0 * WALL_X + 1.0, 14.0, BED));
}

fn channel(set: &mut Set<'_, '_>) {
    // Half of its cut, from the outside of the kerb to the middle of the bed.
    let cut: [(f32, f32); 12] = [
        (HALF + KERB, -0.03),
        (HALF + KERB, RIM - 0.025),
        (HALF + KERB - 0.025, RIM),
        (HALF + 0.03, RIM),
        (HALF + 0.004, RIM - 0.012),
        (HALF, RIM - 0.04),
        (HALF, -0.34),
        (HALF - 0.035, -0.44),
        (HALF - 0.11, -0.52),
        (HALF - 0.23, BED + 0.012),
        (HALF - 0.40, BED),
        (0.0, BED),
    ];
    let mut kerb = Batch::new();
    let mut bed = Batch::new();
    for side in [-1.0, 1.0] {
        let mut gone = 0.0;
        for (k, pair) in cut.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let long = Vec2::new(b.0 - a.0, b.1 - a.1).length();
            let start = gone;
            let point = |u: f32, v: f32| {
                let x = -WALL_X - 0.3 + (2.0 * WALL_X + 0.6) * u;
                let (p, along, _) = bank(x, side * (a.0 + (b.0 - a.0) * v));
                let y = a.1 + (b.1 - a.1) * v;
                (p.with_y(y), [x / along.x, start + long * v])
            };
            let mesh = sheet(120, if k == cut.len() - 2 { 4 } else { 1 }, point);
            let facing = {
                // Up and towards the middle; the outer face of the kerb looks away from it.
                let (_, _, across) = bank(0.0, 0.0);
                if k == 0 {
                    across * side
                } else {
                    Vec3::Y - across * side
                }
            };
            let mesh = towards(mesh, facing);
            if k < 5 { &mut kerb } else { &mut bed }.add(&mesh, Mat4::IDENTITY);
            gone += long;
        }
    }
    set.solid(
        kerb,
        set.mats.formed.with_color_hex(0xe8e6e0),
        "channel-kerb",
    );
    set.solid(bed, set.mats.formed, "channel-bed");
    starters(set);
    steps(set);

    // Where it leaves the hall: boarded up on both sides.
    let mut boards = Batch::new();
    for (x, sign) in [(WALL_X, 1.0), (-WALL_X, -1.0)] {
        let (z, _) = river(x);
        for k in 0..4 {
            let at = Vec3::new(x + sign * 0.02, BED + 0.46, z - 1.83 + k as f32 * 1.22);
            boards.cuboid(Vec3::new(0.05, 1.20, 1.214), at, Quat::IDENTITY);
        }
        let mut props = Batch::new();
        for k in 0..3 {
            let at = Vec3::new(x - sign * 0.05, BED + 0.50, z - 1.2 + 1.2 * k as f32);
            props.block(Vec3::new(0.075, 1.12, 0.1), 0.004, at, Quat::IDENTITY);
        }
        set.trim(props, set.mats.timber, "channel-stop-studs");
        set.colliders.push(Collider::cuboid(
            Vec3::new(x, 0.4, z),
            Vec3::new(0.2, 2.2, 4.9),
        ));
    }
    set.solid(boards, set.mats.ply, "channel-stop");
}

/// Turns a nearly flat mesh to face `way`.
pub fn towards(mut mesh: MeshData, way: Vec3) -> MeshData {
    let mean: Vec3 = mesh.vertices.iter().map(|v| Vec3::from(v.normal)).sum();
    if mean.dot(way) < 0.0 {
        for v in &mut mesh.vertices {
            v.normal = v.normal.map(|n| -n);
        }
        super::kit::fix_winding(&mut mesh);
    }
    mesh
}

/// Whether the bars leave a gap at `x` for people to pass.
pub fn passage(x: f32) -> bool {
    (x - BRIDGE_X).abs() < 1.25 || (x - STEPS_X).abs() < 1.05 || x < -12.8 || x > 13.6
}

/// The starter bars left standing along the kerb, with their orange caps.
fn starters(set: &mut Set<'_, '_>) {
    let mut bars = Batch::new();
    let mut caps = Batch::new();
    let mut rng = Rng::new(3);
    let mut cap = Parts::new();
    cap.turned(
        &[
            (0.011, -0.004),
            (0.012, 0.030),
            (0.028, 0.036),
            (0.025, 0.048),
            (0.0, 0.053),
        ],
        6,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let cap = cap.mesh();
    let mut x = -WALL_X + 0.35;
    while x < WALL_X {
        for side in [-1.0_f32, 1.0] {
            if passage(x) {
                continue;
            }
            let (p, _, _) = bank(x, side * (HALF + KERB * 0.62));
            let lean = Vec3::new(rng.jitter(0.035), 1.0, rng.jitter(0.035)).normalize();
            let high = 0.34 + rng.jitter(0.05);
            let foot = p.with_y(RIM - 0.01);
            bars.rod(foot, foot + lean * high, 0.007, 5);
            if rng.unit() < 0.86 {
                let turn = Quat::from_rotation_arc(Vec3::Y, lean);
                caps.at(&cap, foot + lean * (high - 0.028), turn);
            }
        }
        x += 0.30;
    }
    // A lacing bar tied along them.
    for side in [-1.0_f32, 1.0] {
        let mut run: Vec<Vec3> = Vec::new();
        let mut x = -WALL_X + 0.35;
        while x < WALL_X + 0.3 {
            if passage(x) || x > WALL_X - 0.2 {
                if run.len() > 2 {
                    bars.add(&kit::wire(&run, 0.005, 4), Mat4::IDENTITY);
                }
                run.clear();
            } else {
                let (p, _, _) = bank(x, side * (HALF + KERB * 0.62 + 0.012));
                run.push(p.with_y(RIM + 0.17 + 0.012 * (x * 3.1).sin()));
            }
            x += 0.9;
        }
    }
    set.detail(bars, set.mats.rust, "starter-bars");
    set.trim(caps, set.stuff.plastic(0xe0651c), "starter-caps");
    // They are a low fence, solid to just over the caps: too high to step over without meaning to,
    // low enough to jump, and nothing thrown over them stops in the air.
    const FENCE: (f32, f32) = (RIM - 0.10, RIM + 0.45);
    const PIECES: u32 = 50;
    let wide = 2.0 * WALL_X / PIECES as f32;
    for k in 0..PIECES {
        let x = -WALL_X + (k as f32 + 0.5) * wide;
        if passage(x - wide * 0.4) || passage(x + wide * 0.4) {
            continue;
        }
        for side in [-1.0, 1.0] {
            let (p, along, _) = bank(x, side * (HALF + KERB * 0.62));
            set.colliders.push(Collider::cuboid_yaw(
                p.with_y((FENCE.0 + FENCE.1) * 0.5),
                Vec3::new(wide * 1.25 / along.x, FENCE.1 - FENCE.0, 0.05),
                (-along.z).atan2(along.x),
            ));
        }
    }
}

/// The steps on either side of the bed, two and two: the middle of each tread, how it is turned
/// about Y and how high it stands.
pub fn treads() -> [(Vec3, f32, f32); 4] {
    [(-1.0_f32, 0), (-1.0, 1), (1.0, 0), (1.0, 1)].map(|(side, k)| {
        let high = 0.24 * (k + 1) as f32;
        let (p, along, _) = bank(STEPS_X, side * (HALF - 0.17 - 0.30 * (1 - k) as f32));
        (p.with_y(BED + high), (-along.z).atan2(along.x), high)
    })
}

/// They are knocked up from formwork timber.
fn steps(set: &mut Set<'_, '_>) {
    let (mut boards, mut sides) = (Batch::new(), Batch::new());
    for (top, yaw, high) in treads() {
        let turn = Quat::from_rotation_y(yaw);
        for j in [-0.5_f32, 0.5] {
            let at = top + turn * Vec3::new(0.0, -0.019, j * 0.148);
            boards.block(Vec3::new(1.5, 0.038, 0.143), 0.004, at, turn);
        }
        for j in [-0.62_f32, 0.0, 0.62] {
            let at = top + turn * Vec3::new(j, -0.019 - high * 0.5, 0.0);
            sides.block(Vec3::new(0.045, high - 0.04, 0.26), 0.003, at, turn);
        }
        set.colliders.push(Collider::cuboid_yaw(
            top - Vec3::Y * (high * 0.5),
            Vec3::new(1.5, high, 0.31),
            yaw,
        ));
    }
    set.detail(boards, set.mats.sawn, "channel-steps");
    set.detail(sides, set.mats.timber, "channel-steps");
}

/// One wall seen from inside, from `a` to `b` along the ground, up to the roof, with a square
/// hole about `(middle, radius)` if given.
fn wall(a: Vec3, b: Vec3, hole: Option<(Vec3, f32)>) -> MeshData {
    let long = (b - a).length();
    let way = (b - a) / long;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut cuts = vec![0.0, long];
    if let Some((c, r)) = hole {
        let at = (c - a).dot(way);
        cuts.extend([at - r, at + r]);
    }
    cuts.sort_by(f32::total_cmp);
    let inward = way.cross(Vec3::Y);
    let mut quad = |u0: f32, u1: f32, low: f32, high: Option<f32>| {
        let point = |u: f32, v: f32| {
            let along = u0 + (u1 - u0) * u;
            let p = a + way * along;
            let top = high.unwrap_or(roof::lining(p.x) + 0.1);
            let y = low + (top - low) * v;
            (p.with_y(y), [along, -y])
        };
        let piece = towards(sheet(1, 1, point), inward);
        let base = mesh.vertices.len() as u16;
        mesh.vertices.extend(piece.vertices);
        mesh.indices.extend(piece.indices.iter().map(|i| base + i));
    };
    for pair in cuts.windows(2) {
        let middle = (pair[0] + pair[1]) * 0.5;
        match hole {
            Some((c, r)) if ((c - a).dot(way) - middle).abs() < r * 0.5 => {
                if c.y - r > 0.01 {
                    quad(pair[0], pair[1], -0.05, Some(c.y - r));
                }
                quad(pair[0], pair[1], c.y + r, None);
            }
            _ => quad(pair[0], pair[1], -0.05, None),
        }
    }
    mesh
}

/// Half the side of the cast panel round each tube.
const PANEL: f32 = 1.25;

fn walls(set: &mut Set<'_, '_>) {
    let corner = |x: f32, z: f32| Vec3::new(x * WALL_X, 0.0, z * WALL_Z);
    let front = Vec3::new(FRONT_X, MOUTH, WALL_Z);
    let back = Vec3::new(super::BACK_X, MOUTH, -WALL_Z);
    let mut blocks = Batch::new();
    for (a, b, hole) in [
        (corner(-1.0, -1.0), corner(1.0, -1.0), Some((back, PANEL))),
        (corner(1.0, -1.0), corner(1.0, 1.0), None),
        (corner(1.0, 1.0), corner(-1.0, 1.0), Some((front, PANEL))),
        (corner(-1.0, 1.0), corner(-1.0, -1.0), None),
    ] {
        blocks.add(&wall(a, b, hole), Mat4::IDENTITY);
    }
    set.solid(blocks, set.mats.block, "wall-block");
    // Behind them, thick and dark, so that no light comes round the corners.
    let mut outer = Batch::new();
    let top = roof::lining(WALL_X) + 1.3;
    let mut slab = |lo: Vec3, hi: Vec3| {
        outer.cuboid(hi - lo, (lo + hi) * 0.5, Quat::IDENTITY);
    };
    for side in [-1.0_f32, 1.0] {
        let x = side * (WALL_X + 0.30);
        slab(
            Vec3::new(x - 0.1, -1.5, -WALL_Z - 0.6),
            Vec3::new(x + 0.1, top, WALL_Z + 0.6),
        );
    }
    for (middle, z) in [(front, WALL_Z + 0.30), (back, -WALL_Z - 0.30)] {
        let (l, r, low, high) = (
            middle.x - 0.98,
            middle.x + 0.98,
            middle.y - 0.98,
            middle.y + 0.98,
        );
        let end = WALL_X + 0.6;
        for (x0, x1, y0, y1) in [
            (-end, l, -1.5, top),
            (r, end, -1.5, top),
            (l, r, high, top),
            (l, r, -1.5, low),
        ] {
            slab(Vec3::new(x0, y0, z - 0.1), Vec3::new(x1, y1, z + 0.1));
        }
    }
    let dark = StandardMaterial::from_hex(0x0c0d0e)
        .with_roughness(1.0)
        .with_rim(0.0);
    set.detail(outer, dark, "wall-outer");

    for (x, z, sx, sz) in [
        (WALL_X + 0.5, 0.0, 1.0, 2.0 * WALL_Z + 2.0),
        (-WALL_X - 0.5, 0.0, 1.0, 2.0 * WALL_Z + 2.0),
    ] {
        set.colliders.push(Collider::cuboid(
            Vec3::new(x, 5.0, z),
            Vec3::new(sx, 14.0, sz),
        ));
    }
    let mut cast = Batch::new();
    for (middle, sign) in [(front, 1.0), (back, -1.0)] {
        let z = sign * (WALL_Z + 0.5);
        set.colliders.push(Collider::cuboid(
            Vec3::new(0.0, 5.0, z),
            Vec3::new(2.0 * WALL_X + 2.0, 14.0, 1.0),
        ));
        panel(&mut cast, middle, sign);
    }
    set.solid(cast, set.mats.formed, "tube-panel");
}

/// The cast panel in the wall that a tube comes through: square outside, round inside.
fn panel(cast: &mut Batch, middle: Vec3, sign: f32) {
    let proud = 0.06;
    let round = |a: f32| Vec2::new(a.cos(), a.sin());
    let square = |a: f32| {
        let d = round(a);
        d * (PANEL / d.x.abs().max(d.y.abs()))
    };
    let inner = TUBE + 0.075;
    let face = -sign;
    let at = |p: Vec2, z: f32| middle + Vec3::new(p.x, p.y, z);
    type Edge<'a> = &'a dyn Fn(f32) -> (Vec2, f32);
    let bevel = 0.02;
    let rings: [(Edge<'_>, Edge<'_>, Vec3); 4] = [
        (
            &|a| (square(a), 0.0),
            &|a| (square(a), face * proud),
            Vec3::ZERO,
        ),
        (
            &|a| (square(a) * 0.995, face * proud),
            &|a| (round(a) * (inner + bevel), face * proud),
            Vec3::Z * face,
        ),
        (
            &|a| (round(a) * (inner + bevel), face * proud),
            &|a| (round(a) * inner, face * (proud - bevel)),
            Vec3::Z * face,
        ),
        (
            &|a| (round(a) * inner, face * (proud - bevel)),
            &|a| (round(a) * inner, -face * 0.32),
            Vec3::ZERO,
        ),
    ];
    for (k, (from, to, way)) in rings.into_iter().enumerate() {
        let point = |u: f32, v: f32| {
            let a = u * TAU + std::f32::consts::FRAC_PI_4;
            let ((p, pz), (q, qz)) = (from(a), to(a));
            let c = at(p.lerp(q, v), pz + (qz - pz) * v);
            let uv = if way == Vec3::ZERO {
                [a * inner, v * 0.4]
            } else {
                [c.x, -c.y]
            };
            (c, uv)
        };
        let mut mesh = sheet(96, 1, point);
        if way == Vec3::ZERO {
            // The rim looks outward, the bore inward.
            let out = if k == 0 { 1.0 } else { -1.0 };
            for v in &mut mesh.vertices {
                let p = Vec3::from(v.pos) - middle;
                if Vec3::from(v.normal).dot(p.with_z(0.0)) * out < 0.0 {
                    v.normal = v.normal.map(|n| -n);
                }
            }
            super::kit::fix_winding(&mut mesh);
            cast.add(&mesh, Mat4::IDENTITY);
        } else {
            cast.add(&towards(mesh, way), Mat4::IDENTITY);
        }
    }
}

/// The concrete frame: piers, tie beams and the seats of the roof beams.
fn frame(set: &mut Set<'_, '_>) {
    let mut cast = Batch::new();
    let (x, z) = (WALL_X, WALL_Z);
    let mut pier = |at: Vec3, size: Vec3, colliders: &mut Vec<Collider>| {
        cast.block(size, 0.018, at + Vec3::Y * (size.y * 0.5), Quat::IDENTITY);
        colliders.push(Collider::cuboid(at + Vec3::Y * (size.y * 0.5), size));
    };
    for side in [-1.0_f32, 1.0] {
        for beam in roof::BEAMS {
            let high = roof::soffit(side * x) - 0.02;
            let at = Vec3::new(side * (x - 0.11), -0.05, beam);
            pier(at, Vec3::new(0.30, high + 0.05, 0.40), &mut set.colliders);
        }
    }
    for side in [-1.0_f32, 1.0] {
        for px in [-9.4_f32, 0.9, 5.9, 10.9] {
            let high = roof::lining(px) - 0.15;
            pier(
                Vec3::new(px, -0.05, side * (z - 0.07)),
                Vec3::new(0.40, high + 0.05, 0.22),
                &mut set.colliders,
            );
        }
    }
    for y in [3.28_f32, 6.48] {
        for side in [-1.0_f32, 1.0] {
            cast.block(
                Vec3::new(2.0 * x, 0.24, 0.12),
                0.012,
                Vec3::new(0.0, y, side * (z - 0.02)),
                Quat::IDENTITY,
            );
            cast.block(
                Vec3::new(0.12, 0.24, 2.0 * z),
                0.012,
                Vec3::new(side * (x - 0.02), y, 0.0),
                Quat::IDENTITY,
            );
        }
    }
    set.solid(cast, set.mats.formed, "frame");
    // Conduit up one pier to a dead socket, and a run of it along the tie beam.
    let mut tube = Parts::new();
    let run = |p: f32, y: f32| Vec3::new(p, y, z - 0.21);
    tube.bent(
        &[
            run(5.6, 1.25),
            run(5.6, 2.4),
            run(5.6, 3.05),
            run(5.45, 3.22),
            run(4.8, 3.24),
            run(1.3, 3.24),
        ],
        0.0125,
        8,
    );
    let mut conduit = Batch::new();
    conduit.parts(tube);
    conduit.block(
        Vec3::new(0.09, 0.09, 0.05),
        0.006,
        run(5.6, 1.2),
        Quat::IDENTITY,
    );
    set.trim(conduit, set.mats.galv, "conduit");
}
