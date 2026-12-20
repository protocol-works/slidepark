//! By the way out in 1988: rings to take along on the slide, more of them on pegs, shelves for
//! one's things where the shuttering leans today, and a lifebuoy on the pier.

use super::furniture::{Put, roll};
use super::*;
use crate::zones::whale::corner::{APART, PEGS, RINGS};

/// Places of one plain colour in `signs.jpg`.
pub(super) const CREAM: [f32; 2] = [0.295, 0.80];
pub(super) const RED: [f32; 2] = [0.205, 0.80];
pub(super) const BLUE: [f32; 2] = [0.705, 0.80];
pub(super) const TEAL: [f32; 2] = [0.965, 0.40];
pub(super) const NAVY: [f32; 2] = [0.40, 0.335];

/// Sets it out.
pub(super) fn corner(put: &mut Put) {
    // Four rings on a pole.
    let mut pole = Parts::new();
    pole.add(
        &kit::lathe(
            &[
                (0.43, 0.0),
                (0.43, 0.022),
                (0.40, 0.034),
                (0.05, 0.048),
                (0.021, 0.07),
                (0.021, 1.14),
            ],
            36,
        ),
        Mat4::from_translation(RINGS),
    );
    pole.egg(Vec3::splat(0.045), RINGS + Vec3::Y * 1.17, Quat::IDENTITY);
    put.steel.parts(pole);
    for (k, colour) in [BLUE, RED, TEAL, RED].into_iter().enumerate() {
        let k = k as f32;
        let at = RINGS + Vec3::new(0.016 * (k * 2.1).sin(), 0.142 + 0.212 * k, 0.014 * k.cos());
        let turn = Quat::from_rotation_y(0.35 * k) * Quat::from_rotation_x(0.012 * (k - 1.0));
        ring(&mut put.rings, at, turn, (0.335, 0.108), colour, 5);
    }
    // What they are for.
    let sign = Vec3::new(-8.48, 1.66, -WALL_Z + 0.03);
    put.white
        .block(Vec3::new(1.14, 0.165, 0.030), 0.008, sign, Quat::IDENTITY);
    let words = |u: f32, v: f32| {
        (
            sign + Vec3::new((u - 0.5) * 1.12, (0.5 - v) * 0.14, 0.0158),
            [0.004 + 0.492 * u, 0.628 + 0.056 * v],
        )
    };
    put.printed
        .add(&towards(sheet(1, 1, words), Vec3::Z), Mat4::IDENTITY);

    // A rail of pegs: two rings more, and a towel.
    put.white.block(
        Vec3::new(4.0 * APART, 0.10, 0.026),
        0.008,
        PEGS + Vec3::Z * 0.014,
        Quat::IDENTITY,
    );
    let flat = Quat::from_rotation_x(FRAC_PI_2);
    let peg = |k: f32| PEGS + Vec3::new((k - 1.5) * APART, 0.0, 0.024);
    for (k, colour) in [(0.12_f32, TEAL), (1.88, RED)] {
        let on = peg(k);
        let mut hook = Parts::new();
        hook.rod(on, on + Vec3::new(0.0, 0.03, 0.19), 0.011, 12);
        put.steel.parts(hook);
        let hangs = on + Vec3::new(0.0, -0.205, 0.112);
        let lean = Quat::from_rotation_z(0.5 * k) * Quat::from_rotation_x(0.05);
        ring(
            &mut put.rings,
            hangs,
            lean * flat,
            (0.325, 0.100),
            colour,
            5,
        );
    }
    towel(put, peg(3.0));
    shelves(put);

    // The lifebuoy on the pier, on its board.
    let buoy = Vec3::new(-9.4, 1.72, -WALL_Z + 0.18);
    put.white.block(
        Vec3::new(0.10, 0.74, 0.022),
        0.006,
        buoy + Vec3::Z * 0.012,
        Quat::IDENTITY,
    );
    let on = buoy + Vec3::Z * 0.088;
    let quarter = Quat::from_rotation_z(PI / 8.0);
    ring(&mut put.rings, on, quarter * flat, (0.255, 0.058), RED, 4);
    let mut rope = Parts::new();
    for k in 0..4 {
        let from = (k as f32 + 0.5) * FRAC_PI_2;
        let slack: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let a = from + t * FRAC_PI_2;
                let r = 0.255 + 0.062 + 0.022 * (t * PI).sin();
                on + Vec3::new(a.cos() * r, a.sin() * r - 0.018 * (t * PI).sin(), 0.0)
            })
            .collect();
        rope.bent(&slack, 0.006, 6);
    }
    put.white.parts(rope);
}

/// A rubber ring in `count` fields of cream and `count` of `colour`, round Y.
pub(super) fn ring(
    into: &mut Batch,
    at: Vec3,
    turn: Quat,
    (radius, tube): (f32, f32),
    colour: [f32; 2],
    count: usize,
) {
    let fields = 2 * count;
    for k in 0..fields {
        let uv = if k % 2 == 0 { CREAM } else { colour };
        let part = |u: f32, v: f32| {
            let a = (k as f32 + u) / fields as f32 * TAU;
            let b = v * TAU;
            let r = radius + b.cos() * tube;
            (Vec3::new(a.cos() * r, b.sin() * tube, a.sin() * r), uv)
        };
        let mut part = sheet((36 / fields as u32).max(3), 10, part);
        for v in &mut part.vertices {
            let p = Vec3::from(v.pos);
            let middle = p.with_y(0.0).normalize_or(Vec3::X) * radius;
            v.normal = (p - middle).normalize_or(Vec3::Y).to_array();
        }
        kit::fix_winding(&mut part);
        into.at(&part, at, turn);
    }
}

/// A towel over a peg, hung up by its middle.
fn towel(put: &mut Put, peg: Vec3) {
    let mut hook = Parts::new();
    hook.rod(peg, peg + Vec3::new(0.0, 0.03, 0.10), 0.011, 12);
    put.steel.parts(hook);
    let drape = |u: f32, v: f32| {
        let x = u * 2.0 - 1.0;
        let y = 0.66 * v;
        let wide = 0.030 + 0.115 * smooth(0.0, 0.55, v);
        let fold = 0.022 * smooth(0.0, 0.5, v) * (x * 8.0 + 0.8).sin();
        let long = 1.0 - 0.16 * x * x;
        let at = peg + Vec3::new(x * wide, 0.026 - y * long, 0.060 + fold - 0.03 * x * x);
        (at, furniture::stripe(1, u, v))
    };
    put.cloth
        .add(&towards(sheet(18, 18, drape), Vec3::Z), Mat4::IDENTITY);
}

/// Open shelves against the wall: towels, and what people put down.
fn shelves(put: &mut Put) {
    let at = Vec3::new(-10.75, 0.0, -WALL_Z + 0.19);
    let (wide, high, deep) = (1.80_f32, 1.18_f32, 0.34_f32);
    for k in 0..4 {
        let x = (k as f32 / 3.0 - 0.5) * (wide - 0.03);
        put.white.block(
            Vec3::new(0.030, high - 0.03, deep),
            0.006,
            at + Vec3::new(x, (high - 0.03) * 0.5, 0.0),
            Quat::IDENTITY,
        );
    }
    put.white.block(
        Vec3::new(wide, high - 0.05, 0.012),
        0.003,
        at + Vec3::new(0.0, high * 0.5, -deep * 0.5 + 0.008),
        Quat::IDENTITY,
    );
    let levels = [0.09_f32, 0.46, 0.83];
    for y in levels.into_iter().chain([high - 0.015]) {
        let over = if y > 1.0 { 0.05 } else { -0.06 };
        put.wood.block(
            Vec3::new(wide + over, 0.030, deep + over.max(0.0) * 0.4),
            0.008,
            at + Vec3::new(0.0, y, 0.0),
            Quat::IDENTITY,
        );
    }
    let cell = |col: usize| (col as f32 - 1.0) * (wide - 0.03) / 3.0;
    let away = Quat::IDENTITY;
    for (col, level, rolls, colour) in [(0, 1, 3, 0), (1, 2, 3, 1), (2, 0, 3, 0), (2, 2, 2, 1)] {
        for k in 0..rolls {
            let x = cell(col) + (k as f32 - 1.0) * 0.172;
            let y = levels[level] + 0.015 + 0.086;
            roll(put, at + Vec3::new(x, y, 0.01), away, 0.28, colour);
        }
    }
    // Two pairs of flip-flops and a beach bag.
    let on =
        |k: usize, x: f32, level: usize| at + Vec3::new(cell(k) + x, levels[level] + 0.015, 0.0);
    soles(&mut put.coral, &mut put.white, on(0, -0.06, 0), 0.08, 1.0);
    soles(&mut put.coral, &mut put.white, on(1, 0.10, 0), -0.15, 1.0);
    sack(&mut put.cloth, &mut put.white, on(1, -0.04, 1), 0.0, 1);
}

/// A pair of flip-flops, toes to `-Z` turned by `yaw`; a grown one's are as `long` as 1.
pub(super) fn soles(rubber: &mut Batch, strap: &mut Batch, at: Vec3, yaw: f32, long: f32) {
    for side in [-1.0_f32, 1.0] {
        let turn = Quat::from_rotation_y(yaw + 0.10 * side);
        let foot = at + Quat::from_rotation_y(yaw) * Vec3::new(side * 0.058 * long, 0.0, 0.0);
        let sole: Vec<(f32, f32)> = (0..20)
            .map(|k| {
                let a = k as f32 / 20.0 * TAU;
                let z = a.sin() * 0.125;
                let x = a.cos() * (0.040 + 0.030 * z / 0.125 * -0.25);
                (x * long, z * long)
            })
            .collect();
        rubber.at(
            &kit::extrude(&sole, 0.018, true),
            foot + Vec3::Y * 0.010,
            turn * Quat::from_rotation_x(-FRAC_PI_2),
        );
        let p = |x: f32, y: f32, z: f32| foot + turn * (Vec3::new(x, y, z) * long);
        let thong = [
            p(-0.037, 0.018, 0.020),
            p(-0.031, 0.036, 0.001),
            p(-0.018, 0.045, -0.026),
            p(-0.006, 0.037, -0.054),
            p(0.0, 0.020, -0.072),
            p(0.006, 0.037, -0.054),
            p(0.018, 0.045, -0.026),
            p(0.031, 0.036, 0.001),
            p(0.037, 0.018, 0.020),
        ];
        strap.add(&kit::wire(&thong, 0.0045 * long, 5), Mat4::IDENTITY);
    }
}

/// A beach bag of striped cloth `k` with two rope handles, standing on `foot`.
pub(super) fn sack(cloth: &mut Batch, rope: &mut Batch, foot: Vec3, yaw: f32, k: usize) {
    let turn = Quat::from_rotation_y(yaw);
    let bag = |u: f32, v: f32| {
        let a = u * TAU;
        let (w, d) = (0.150 + 0.026 * v, 0.085 - 0.018 * v);
        let soft = 1.0 + 0.03 * (a * 5.0 + v * 6.0).sin();
        (
            Vec3::new(a.cos() * w * soft, 0.225 * v, a.sin() * d * soft),
            furniture::stripe(k, (u * 2.0).fract().min(0.999), v),
        )
    };
    let mut skin = sheet(40, 6, bag);
    for v in &mut skin.vertices {
        let out = Vec3::from(v.pos).with_y(0.0);
        v.normal = out.normalize_or(Vec3::Z).to_array();
    }
    kit::fix_winding(&mut skin);
    cloth.at(&skin, foot, turn);
    for z in [-0.05_f32, 0.05] {
        let p = |x: f32, y: f32, out: f32| foot + turn * Vec3::new(x, y, z + out);
        let mut handle = Parts::new();
        handle.bent(
            &[
                p(-0.07, 0.20, 0.0),
                p(-0.055, 0.275, 0.01),
                p(0.055, 0.275, 0.01),
                p(0.07, 0.20, 0.0),
            ],
            0.006,
            6,
        );
        rope.parts(handle);
    }
}
