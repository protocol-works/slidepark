//! What was put out for the opening: deckchairs, benches, the bar, towels to rent.

use super::*;
use crate::zones::whale::kit::Eased;
use crate::zones::whale::ladder;

/// Where the stripes are in `signs.jpg`: across them `u`, along them `v`. Red first, then blue.
pub(super) fn stripe(k: usize, u: f32, v: f32) -> [f32; 2] {
    [0.02 + 0.46 * u + 0.5 * k as f32, 0.64 + 0.22 * v]
}

/// The batches most of it goes into.
#[derive(Default)]
pub(super) struct Put {
    pub white: Batch,
    pub wood: Batch,
    pub steel: Batch,
    pub cloth: Batch,
    pub sand: Batch,
    pub printed: Batch,
    pub coral: Batch,
    pub rings: Batch,
}

/// Sets out all of it.
pub(super) fn furniture(past: &mut Past<'_>, props: &Props) {
    let mut put = Put::default();
    bar(&mut put);
    benches(&mut put);
    // A little terrace for two with a table between them, and one chair by itself.
    let at = Vec3::new(5.6, 0.0, 10.3);
    let turn = Quat::from_rotation_y(-0.04);
    put.white.block(
        Vec3::new(2.86, 0.15, 1.72),
        0.02,
        at + Vec3::Y * 0.075,
        turn,
    );
    for k in 0..12 {
        let z = (k as f32 - 5.5) * 0.136;
        put.wood.block(
            Vec3::new(2.74, 0.026, 0.124),
            0.005,
            at + turn * Vec3::new(0.0, 0.163, z),
            turn,
        );
    }
    let floor = at + Vec3::Y * 0.176;
    for (x, yaw, k) in [(-0.86_f32, 0.16_f32, 0), (0.86, -0.14, 1)] {
        deckchair(&mut put, floor + turn * Vec3::new(x, 0.0, 0.10), yaw, k);
    }
    side_table(&mut put, floor + turn * Vec3::new(0.0, 0.0, -0.12));
    deckchair(&mut put, Vec3::new(0.75, 0.0, 10.25), 0.75 + FRAC_PI_2, 1);
    parasol(&mut put, Vec3::new(-8.3, 0.0, 4.9));
    towels(&mut put);
    stand(&mut put);
    sandpit::sandpit(&mut put);
    corner::corner(&mut put);

    past.coat(put.white, 0xf0ede2);
    past.add(put.wood, props.mats.glulam, "then-slats");
    past.thin(put.steel, 0xf2f0ea);
    past.cloth.add_all(put.cloth);
    past.add(put.sand, props.green.sand, "then-sand");
    past.add(put.printed, props.green.opening, "then-printed");
    past.add(
        put.rings,
        props.signs.with_roughness(0.34).with_clearcoat(0.4, 0.2),
        "then-rings",
    );
    past.thin(put.coral, 0xc8503a);
}

/// The snack bar, where today there is as much of its wall as got built, and a locker.
fn bar(put: &mut Put) {
    let corner = Vec3::new(-9.25, 0.0, 0.95);
    for (at, size) in [
        (Vec3::new(1.33, 0.0, 0.0), Vec2::new(2.84, 0.16)),
        (Vec3::new(0.0, 0.0, 1.12), Vec2::new(0.16, 2.40)),
    ] {
        put.white.block(
            Vec3::new(size.x, 1.0, size.y),
            0.018,
            corner + at + Vec3::Y * 0.5,
            Quat::IDENTITY,
        );
        put.wood.block(
            Vec3::new(size.x + 0.24, 0.045, size.y + 0.24),
            0.012,
            corner + at + Vec3::Y * 1.02,
            Quat::IDENTITY,
        );
        // Coral tongues down its front, a hand apart.
        let long = size.x.max(size.y);
        let turn = if size.x > size.y {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_y(FRAC_PI_2)
        };
        for k in 0..(long / 0.24) as i32 {
            let along = (k as f32 + 0.5) * 0.24 - long * 0.5;
            for face in [-1.0_f32, 1.0] {
                put.coral.block(
                    Vec3::new(0.115, 0.78, 0.012),
                    0.004,
                    corner + at + turn * Vec3::new(along, 0.52, face * 0.084),
                    turn,
                );
            }
        }
    }
    // A hatch to set crates on, and a locker for the one who runs it.
    put.white.block(
        Vec3::new(0.56, 0.62, 0.56),
        0.05,
        Vec3::new(-7.55, 0.31, 1.95),
        Quat::IDENTITY,
    );
    let locker = ladder::FOOT + Vec3::new(0.0, 1.1, -0.35);
    put.white
        .block(Vec3::new(0.50, 2.2, 0.80), 0.02, locker, Quat::IDENTITY);
    for side in [-0.5_f32, 0.5] {
        let door = locker + Vec3::new(0.252, 0.02, side * 0.385);
        put.coral
            .block(Vec3::new(0.012, 2.02, 0.365), 0.004, door, Quat::IDENTITY);
        for k in 0..4 {
            put.steel.block(
                Vec3::new(0.006, 0.010, 0.20),
                0.002,
                door + Vec3::new(0.007, 0.76 + 0.035 * k as f32, 0.0),
                Quat::IDENTITY,
            );
        }
        put.steel.rod(
            door + Vec3::new(0.022, -0.05, -side * 0.28),
            door + Vec3::new(0.022, 0.07, -side * 0.28),
            0.007,
            8,
        );
    }
}

/// A striped deckchair facing `-Z` turned by `yaw`: two frames of square timber and a sling.
fn deckchair(put: &mut Put, at: Vec3, yaw: f32, k: usize) {
    let turn = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut bar = |a: Vec3, b: Vec3, thick: f32| {
        let way = (b - a).normalize();
        let x = turn * Vec3::X;
        let up = x.cross(way).normalize_or(Vec3::Y);
        let along = Quat::from_mat3(&relic::core::glam::Mat3::from_cols(
            way,
            up,
            way.cross(up).normalize(),
        ));
        put.wood.block(
            Vec3::new((b - a).length(), thick, 0.022),
            0.005,
            (a + b) * 0.5,
            along,
        );
    };
    // The seat's frame lies forward, the back's leans away; they cross at a bolt.
    let (head, knee) = ((0.93, 0.50), (0.37, -0.52));
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.29;
        bar(p(x, 0.02, -0.30), p(x, head.0, head.1), 0.042);
        bar(
            p(x - side * 0.03, 0.02, 0.40),
            p(x - side * 0.03, knee.0, knee.1),
            0.042,
        );
        bar(
            p(x - side * 0.05, 0.03, 0.44),
            p(x - side * 0.05, 0.60, 0.26),
            0.030,
        );
    }
    for (y, z) in [head, knee, (0.05, -0.28), (0.05, 0.38)] {
        bar(p(-0.30, y, z), p(0.30, y, z), 0.032);
    }
    // The sling hangs from bar to bar, deepest where one sits.
    let sling = |u: f32, v: f32| {
        let (y0, z0) = (head.0 + 0.02, head.1);
        let (y1, z1) = (knee.0 + 0.02, knee.1);
        let sag = 0.30 * (4.0 * v * (1.0 - v)).powf(0.8) * (0.72 + 0.56 * v);
        let across = u * 2.0 - 1.0;
        let y = y0 + (y1 - y0) * v - sag + 0.018 * across * across;
        (p(across * 0.262, y, z0 + (z1 - z0) * v), stripe(k, u, v))
    };
    put.cloth
        .add(&towards(sheet(10, 26, sling), Vec3::Y), Mat4::IDENTITY);
}

/// A round table with two glasses and a sunhat's worth of shade on it.
fn side_table(put: &mut Put, at: Vec3) {
    put.white.at(
        &kit::lathe(
            &[
                (0.0, 0.40),
                (0.235, 0.40),
                (0.245, 0.412),
                (0.235, 0.424),
                (0.0, 0.424),
            ],
            36,
        ),
        at,
        Quat::IDENTITY,
    );
    let mut legs = Parts::new();
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.4;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        legs.rod(at + d * 0.21, at + d * 0.10 + Vec3::Y * 0.40, 0.010, 10);
    }
    // Tall glasses with a straw in each.
    for (x, z) in [(-0.10_f32, 0.06_f32), (0.11, -0.03)] {
        let foot = at + Vec3::new(x, 0.425, z);
        put.coral.at(
            &kit::lathe(&[(0.026, 0.0), (0.033, 0.105), (0.0, 0.103)], 20),
            foot,
            Quat::IDENTITY,
        );
        legs.rod(
            foot + Vec3::new(0.0, 0.02, 0.0),
            foot + Vec3::new(x * 0.35, 0.185, 0.02),
            0.003,
            6,
        );
    }
    put.steel.parts(legs);
}

/// Slatted benches along the walls.
fn benches(put: &mut Put) {
    for (at, size) in [
        (Vec3::new(3.0, 0.0, 10.9), Vec3::new(1.5, 0.46, 0.62)),
        (Vec3::new(-13.2, 0.0, -9.6), Vec3::new(2.4, 0.46, 0.62)),
        (Vec3::new(10.2, 0.0, 11.35), Vec3::new(5.2, 0.46, 0.42)),
    ] {
        for k in 0..5 {
            let z = (k as f32 - 2.0) * size.z * 0.205;
            put.wood.block(
                Vec3::new(size.x, 0.032, size.z * 0.17),
                0.008,
                at + Vec3::new(0.0, size.y - 0.016, z),
                Quat::IDENTITY,
            );
        }
        let legs = (size.x / 1.2).ceil() as i32;
        for k in 0..=legs {
            let x = (k as f32 / legs as f32 - 0.5) * (size.x - 0.24);
            let p = |z: f32, y: f32| at + Vec3::new(x, y, z * size.z);
            let half = [
                p(-0.42, 0.0),
                p(-0.40, 0.30),
                p(-0.39, size.y - 0.11),
                p(-0.37, size.y - 0.065),
                p(-0.33, size.y - 0.05),
            ];
            let other = half.into_iter().rev();
            let leg: Vec<Vec3> = (half.into_iter())
                .chain(other.map(|q| q.with_z(2.0 * at.z - q.z)))
                .collect();
            put.steel.add(&kit::wire(&leg, 0.017, 10), Mat4::IDENTITY);
        }
    }
    // Folded beach towels and a rolled towel on the front bench so the sun hat rests on them
    // instead of hanging in the air above the slats.
    let stack = Vec3::new(3.10, 0.46, 10.77);
    let fold = |put: &mut Put, y: f32, size: Vec3, yaw: f32, k: usize| {
        let turn = Quat::from_rotation_y(yaw);
        let mut pad = Parts::new();
        pad.eased(size, 0.016, Vec3::ZERO, Quat::IDENTITY);
        let mut mesh = pad.mesh();
        for v in &mut mesh.vertices {
            let u = (v.pos[0] / size.x + 0.5).clamp(0.0, 1.0);
            let w = (v.pos[2] / size.z + 0.5).clamp(0.0, 1.0);
            v.uv = stripe(k, u, w);
        }
        put.cloth.at(&mesh, stack.with_y(y + size.y * 0.5), turn);
    };
    fold(put, 0.460, Vec3::new(0.46, 0.072, 0.36), 0.08, 1);
    fold(put, 0.530, Vec3::new(0.42, 0.068, 0.34), -0.05, 0);
    fold(put, 0.596, Vec3::new(0.38, 0.066, 0.31), 0.14, 1);
    fold(put, 0.660, Vec3::new(0.34, 0.068, 0.28), -0.09, 0);
    roll(
        put,
        Vec3::new(2.62, 0.46 + 0.082, 10.88),
        Quat::from_rotation_y(0.28),
        0.52,
        1,
    );
}

/// The lying drum was going to be a table, and that one needed a parasol.
fn parasol(put: &mut Put, at: Vec3) {
    let mut round = Parts::new();
    round.add(
        &kit::lathe(
            &[
                (0.0, 0.48),
                (0.47, 0.48),
                (0.48, 0.49),
                (0.48, 0.505),
                (0.47, 0.515),
                (0.0, 0.515),
            ],
            44,
        ),
        Mat4::from_translation(at),
    );
    round.add(
        &kit::lathe(
            &[(0.30, 0.0), (0.30, 0.03), (0.05, 0.06), (0.032, 0.48)],
            32,
        ),
        Mat4::from_translation(at),
    );
    round.rod(at + Vec3::Y * 0.5, at + Vec3::Y * 2.28, 0.019, 14);
    const RIBS: u32 = 8;
    for k in 0..RIBS {
        let a = k as f32 / RIBS as f32 * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        round.rod(
            at + Vec3::Y * 2.27,
            at + d * 1.22 + Vec3::Y * 1.85,
            0.007,
            6,
        );
    }
    put.steel.parts(round);
    // Eight gores, coral and cream by turns, with a valance cut in scallops.
    let gore = |u: f32, v: f32| {
        let a = u * TAU;
        let rib = 1.0 - 0.035 * (a * 4.0).sin().abs() * v.min(1.0);
        let out = v.min(0.88) / 0.88;
        let r = 1.25 * out * rib;
        let hang = ((v - 0.88) / 0.12).max(0.0);
        let scallop = 0.10 + 0.05 * (a * 16.0).sin().abs();
        let p = at
            + Vec3::new(
                a.cos() * r,
                2.30 - 0.44 * out.powf(1.5) - hang * scallop,
                a.sin() * r,
            );
        // One wide stripe of each colour for each gore.
        let red = (u * RIBS as f32) as i32 % 2 == 0;
        let u = if red { 0.186 } else { 0.275 };
        (p, [u + 0.02 * (a * 9.0).sin(), 0.66 + 0.19 * v])
    };
    put.cloth
        .add(&towards(sheet(96, 12, gore), Vec3::Y), Mat4::IDENTITY);
}

/// Towels laid out on the sun deck and hung over its rail.
fn towels(put: &mut Put) {
    for (p, yaw, k) in [
        (Vec3::new(-12.4, deck::TOP, 4.6), 1.45_f32, 0),
        (Vec3::new(-12.5, deck::TOP, 1.75), 1.62, 1),
        (Vec3::new(-12.2, deck::TOP, -3.6), 1.50, 0),
        (Vec3::new(-12.6, deck::TOP, -8.4), 1.66, 1),
    ] {
        let turn = Quat::from_rotation_y(yaw);
        let towel = |u: f32, v: f32| {
            let q = turn
                * Vec3::new(
                    (u - 0.5) * 0.85,
                    0.006 + 0.007 * ((u * 9.0).sin() * (v * 13.0).cos()).abs(),
                    (v - 0.5) * 1.65,
                );
            (p + q, stripe(k, v, u))
        };
        put.cloth
            .add(&towards(sheet(12, 20, towel), Vec3::Y), Mat4::IDENTITY);
    }
    for (z, k) in [(2.4_f32, 1), (-5.2, 0), (-6.4, 1)] {
        let over = |u: f32, v: f32| {
            let s = (v - 0.46) * 1.3;
            let x = deck::EDGE - 0.06
                + 0.026 * (s * 40.0).clamp(-1.0, 1.0)
                + 0.02 * s.abs() * (u * 8.0 + z).sin();
            (
                Vec3::new(
                    x,
                    deck::TOP + 1.085 - (s.abs() - 0.02).max(0.0),
                    z + (u - 0.5) * 0.8,
                ),
                stripe(k, u, v),
            )
        };
        put.cloth.add(&sheet(8, 26, over), Mat4::IDENTITY);
    }
}

/// Towels for rent: a set of shelves with rolls on them and the price over it.
fn stand(put: &mut Put) {
    let at = Vec3::new(-6.3, 0.0, 8.2);
    let turn = Quat::from_rotation_y(0.12);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    for side in [-1.0_f32, 1.0] {
        put.white.block(
            Vec3::new(0.035, 0.98, 0.90),
            0.010,
            p(side * 0.575, 0.49, 0.0),
            turn,
        );
    }
    for y in [0.10_f32, 0.42, 0.74] {
        put.wood
            .block(Vec3::new(1.12, 0.028, 0.90), 0.008, p(0.0, y, 0.0), turn);
        for row in 0..if y > 0.7 { 2 } else { 1 } {
            for k in 0..6 - row {
                let x = (k as f32 - 2.5 + 0.5 * row as f32) * 0.178;
                let high = y + 0.014 + 0.084 + 0.145 * row as f32;
                let colour = (k + row + usize::from(y > 0.3)) % 2;
                roll(put, p(x, high, 0.0), turn, 0.84, colour);
            }
        }
    }
    let sign = |u: f32, v: f32| {
        (
            p((0.5 - u) * 1.12, 0.985 - 0.155 * v, -0.462),
            [0.004 + 0.492 * u, 0.753 + 0.056 * v],
        )
    };
    put.printed.add(
        &towards(sheet(1, 1, sign), turn * Vec3::NEG_Z),
        Mat4::IDENTITY,
    );
    put.white.block(
        Vec3::new(1.16, 0.165, 0.024),
        0.008,
        p(0.0, 0.907, -0.449),
        turn,
    );
}

/// A towel rolled up, `long`, lying along `Z` turned by `turn`.
pub(super) fn roll(put: &mut Put, at: Vec3, turn: Quat, long: f32, k: usize) {
    const R: f32 = 0.082;
    let side = |u: f32, v: f32| {
        // One turn and a bit, so that the free edge shows.
        let a = u * 1.04 * TAU + 0.4;
        let r = R * (1.0 + 0.05 * u);
        (
            at + turn * Vec3::new(a.cos() * r, a.sin() * r, (v - 0.5) * long),
            stripe(k, v, u),
        )
    };
    let mut skin = sheet(14, 1, side);
    for v in &mut skin.vertices {
        let out = (turn.inverse() * (Vec3::from(v.pos) - at)).with_z(0.0);
        v.normal = (turn * out.normalize_or(Vec3::Y)).to_array();
    }
    kit::fix_winding(&mut skin);
    put.cloth.add(&skin, Mat4::IDENTITY);
    // Its ends: the spiral of the cloth.
    for end in [-1.0_f32, 1.0] {
        let disc = |u: f32, v: f32| {
            let a = u * TAU * 3.2;
            let r = R * (0.10 + 0.92 * u) * (0.80 + 0.20 * v);
            let deep = if v > 0.5 { 0.0 } else { -0.012 };
            (
                at + turn * Vec3::new(a.cos() * r, a.sin() * r, end * (long * 0.5 + deep)),
                stripe(k, 0.36 + 0.02 * v, u),
            )
        };
        put.cloth.add(
            &towards(sheet(26, 1, disc), turn * Vec3::Z * end),
            Mat4::IDENTITY,
        );
        let plug = kit::lathe(&[(R * 0.97, 0.0), (0.0, 0.0)], 14);
        let facing = turn * Quat::from_rotation_x(end * FRAC_PI_2);
        let mut plug = plug;
        for v in &mut plug.vertices {
            v.uv = stripe(k, 0.36, 0.4);
        }
        put.cloth.at(
            &plug,
            at + turn * Vec3::Z * (end * (long * 0.5 - 0.013)),
            facing,
        );
    }
}
