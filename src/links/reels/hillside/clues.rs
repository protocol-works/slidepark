//! What the maker of the hillside left lying about in it. There is more of it from bend to bend, and
//! it says how large everything is before the edge of the table does: a tree on a wire and a base, a
//! tape measure pulled across the valley, the stub of a pencil as long as a house, a clamp.
//!
//! All of it belongs to the model: beside the trees it is as large as such things are beside the
//! trees on a table, and at the end it is as large as life.

use relic::prelude::*;

use super::land::Land;
use super::models::{Kind, Models};
use super::{Open, size};
use crate::links::meshkit::hash1;

/// Where along the open part each of them is, how far to the right, and how much room it needs, in
/// metres.
const TREE: (f32, f32, f32) = (19.5, 4.4, 2.2);
const TAPE: (f32, f32) = (31.5, 0.6);
const PENCIL: (f32, f32, f32) = (37.0, 2.9, 1.4);
const CLAMP: (f32, f32, f32) = (46.8, 2.05, 0.7);
/// The tape and the pencil are this much larger than that again, or they would go by unseen.
const PLAIN: f32 = 2.4;
/// How far the tape reaches, to the left and to the right.
const PULLED: (f32, f32) = (-8.5, 6.4);

/// How many times larger than on a table a thing is that lies `x` metres along the ride.
fn large(open: &Open, x: f32) -> f32 {
    size(x) / size(open.length())
}

/// A place beside the ride, with the ways ahead and to the right there.
fn beside(open: &Open, (x, out): (f32, f32)) -> (Vec3, Vec3, Vec3) {
    let (ahead, right, _) = open.rail.level_frame(x);
    let at = open.rail.position(x) + right * out;
    (at, ahead.with_y(0.0).normalize_or(Vec3::X), right)
}

/// Whether a tree at `p` that is `wide` would stand in one of them, or hide it.
pub(super) fn taken(open: &Open, p: Vec3, wide: f32) -> bool {
    let off = |a: Vec3| (a - p).with_y(0.0);
    let lies = [TREE, PENCIL, CLAMP].iter().any(|(x, out, room)| {
        let (at, ahead, right) = beside(open, (*x, *out));
        let d = off(at);
        // Nor between it and whoever comes along.
        let before = d.dot(ahead);
        d.length() < room + wide
            || (-7.0..5.0).contains(&before) && d.dot(right).abs() < 0.35 * room + wide
    });
    let (at, ahead, right) = beside(open, (TAPE.0, 0.0));
    let d = -off(at);
    let across = d.dot(right);
    lies || (-6.0..TAPE.1 + wide).contains(&d.dot(ahead)) && (PULLED.0..PULLED.1).contains(&across)
}

pub(super) fn build(models: &mut Models, open: &Open, land: &Land) {
    tree(models, open, land);
    tape(models, open, land);
    pencil(models, open, land);
    clamp(models, open, land);
}

/// A tree nobody has finished: a base of plywood, a trunk of twisted wire, boughs of the same, and
/// sponge on some of them.
fn tree(models: &mut Models, open: &Open, land: &Land) {
    let (x, out, _) = TREE;
    let (at, ..) = beside(open, (x, out));
    let high = 8.2 * size(x) * 0.92;
    let foot = at.with_y(land.ground(at.x, at.z) + 0.02);
    let up = Quat::IDENTITY;
    let r = high * 0.17;
    models.parts(Kind::Wood, x).turned(
        &[
            (0.0, -0.5),
            (r, -0.5),
            (r, high * 0.030),
            (r * 0.97, high * 0.036),
            (0.0, high * 0.036),
        ],
        40,
        foot,
        up,
    );
    let base = foot + Vec3::Y * high * 0.036;
    // Four strands that wind about each other and part, one after the other.
    let strand = high * 0.0095;
    for k in 0..4_u32 {
        let turn = k as f32 * std::f32::consts::FRAC_PI_2;
        let parts = 0.46 + 0.10 * k as f32;
        let lean = Vec3::new((turn * 1.7).cos(), 0.0, (turn * 1.7).sin());
        let way: Vec<Vec3> = (0..=22)
            .map(|i| {
                let t = i as f32 / 22.0;
                let a = turn + t * 15.0;
                let wound = Vec3::new(a.cos(), 0.0, a.sin()) * strand * 1.25;
                let off = ((t - parts) / (1.0 - parts)).max(0.0);
                let bough = lean * high * 0.20 * off + Vec3::Y * high * 0.05 * off * off;
                base + Vec3::Y * high * 0.86 * t + wound * (1.0 - off) + bough
            })
            .collect();
        models.parts(Kind::Steel, x).bent(&way, strand, 7);
        // Its foot is spread out and stapled to the base.
        let toe = Vec3::new(turn.cos(), 0.0, turn.sin()) * r * 0.62;
        models.parts(Kind::Steel, x).bent(
            &[
                base + toe + Vec3::Y * strand,
                base + toe * 0.5 + Vec3::Y * strand * 1.2,
                base + toe * 0.12 + Vec3::Y * high * 0.035,
            ],
            strand,
            7,
        );
    }
    // Sponge, but not enough of it yet.
    for i in 0..13_u32 {
        let a = hash1(i, 151) * std::f32::consts::TAU;
        let out = high * (0.05 + 0.15 * hash1(i, 152));
        let at = base
            + Vec3::new(
                a.cos() * out,
                high * (0.66 + 0.30 * hash1(i, 153)),
                a.sin() * out,
            );
        let r = high * (0.060 + 0.045 * hash1(i, 154));
        models
            .parts(Kind::Sponge, x)
            .egg(Vec3::new(r, r * 0.82, r), at, Quat::from_rotation_y(a));
    }
}

/// A tape of yellow steel, pulled right across the valley under the flume, with its case at the end.
fn tape(models: &mut Models, open: &Open, land: &Land) {
    let x = TAPE.0;
    let k = large(open, x);
    let (_, ahead, right) = beside(open, (x, 0.0));
    let wide = 0.025 * k * PLAIN;
    let on = |off: f32| {
        let (p, ..) = beside(open, (x, off));
        // It is stiff: it lies on what is high and spans what is not.
        let high = [-0.9_f32, -0.45, 0.0, 0.45, 0.9]
            .map(|d| land.ground((p + right * d).x, (p + right * d).z))
            .into_iter()
            .fold(f32::MIN, f32::max);
        p.with_y(high + 0.035)
    };
    let steps = 60;
    let long = PULLED.1 - PULLED.0;
    let way: Vec<Vec3> = (0..=steps)
        .map(|i| on(PULLED.0 + long * i as f32 / steps as f32))
        .collect();
    let along = |d: f32| {
        let f = (d / long).clamp(0.0, 1.0) * steps as f32;
        let i = (f as usize).min(steps - 1);
        way[i].lerp(way[i + 1], f - i as f32)
    };
    models
        .parts(Kind::Yellow, x)
        .strap(&way, ahead, wide, 0.012);
    // A line for every centimetre, longer ones for every five and ten.
    let mark = 0.01 * k * PLAIN;
    for i in 1..(long / mark) as u32 {
        let d = i as f32 * mark;
        let (share, thick) = match i {
            i if i % 10 == 0 => (0.92, 0.16),
            i if i % 5 == 0 => (0.55, 0.12),
            _ => (0.32, 0.10),
        };
        let (a, b) = (along(d), along(d + mark * thick));
        let from = -ahead * wide * 0.5;
        let to = from + ahead * wide * share;
        let up = Vec3::Y * 0.011;
        models
            .parts(Kind::Black, x)
            .sheet(1, 1, |u, v| (a.lerp(b, v) + from.lerp(to, u) + up, [u, v]));
    }
    // The case it comes out of, and the hook at its end.
    let end = along(long);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(
        right,
        Vec3::Y,
        right.cross(Vec3::Y),
    ));
    let body = Vec3::new(0.062, 0.060, 0.030) * k * PLAIN;
    models.parts(Kind::Steel, x).block(
        body,
        body.z * 0.32,
        end + right * body.x * 0.48 + Vec3::Y * body.y * 0.44,
        turn,
    );
    models.parts(Kind::Red, x).block(
        Vec3::new(body.x * 0.52, body.y * 0.52, body.z * 1.05),
        body.z * 0.2,
        end + right * body.x * 0.48 + Vec3::Y * body.y * 0.46,
        turn,
    );
    models.parts(Kind::Steel, x).block(
        Vec3::new(0.006, 0.45 * wide, wide * 1.05),
        0.002,
        way[0] + Vec3::Y * wide * 0.16,
        turn,
    );
}

/// A pencil, yellow, with six sides, and what came off when it was last sharpened.
fn pencil(models: &mut Models, open: &Open, land: &Land) {
    let (x, out, _) = PENCIL;
    let k = large(open, x) * PLAIN;
    let (at, ahead, right) = beside(open, (x, out));
    let (long, r) = (0.100 * k, 0.0078 * k);
    let way = (ahead * 0.55 - right * out.signum() * 0.83).normalize_or(Vec3::X);
    let foot = |d: f32| {
        let p = at + way * d;
        p.with_y(land.ground(p.x, p.z) + r * 1.02)
    };
    let (a, b) = (foot(-long * 0.5), foot(long * 0.5));
    let on = |t: f32| a.lerp(b, t);
    let mut piece = |kind: Kind, (from, to): (f32, f32), (ra, rb): (f32, f32), sides: u32| {
        models
            .parts(kind, x)
            .cone(on(from), on(to), ra * r, rb * r, sides);
    };
    piece(Kind::Yellow, (0.075, 0.875), (1.0, 1.0), 6);
    piece(Kind::Brass, (0.030, 0.078), (1.04, 1.04), 14);
    piece(Kind::Red, (0.0, 0.032), (0.98, 1.0), 14);
    piece(Kind::Wood, (0.875, 0.965), (0.97, 0.34), 12);
    piece(Kind::Black, (0.965, 1.0), (0.34, 0.04), 8);
    // Shavings, edged with its paint.
    for i in 0..5_u32 {
        let off = 0.35 + 0.5 * hash1(i, 161);
        let p = at - right * out.signum() * off * 0.8 + way * long * (hash1(i, 162) - 0.35);
        let p = p.with_y(land.ground(p.x, p.z) + r);
        let spin = Quat::from_rotation_y(hash1(i, 163) * 6.3);
        let curl = |wide: f32| -> Vec<Vec3> {
            (0..=14)
                .map(|j| {
                    let t = j as f32 / 14.0 * 4.6;
                    p + spin * Vec3::new(t.cos() * wide, wide * 0.4 + t * r * 0.18, t.sin() * wide)
                })
                .collect()
        };
        let wide = r * (2.0 + 1.4 * hash1(i, 164));
        models
            .parts(Kind::Wood, x)
            .strap(&curl(wide), Vec3::Y, r * 1.5, 0.004);
        models
            .parts(Kind::Yellow, x)
            .strap(&curl(wide * 1.03), Vec3::Y, r * 0.3, 0.004);
    }
}

/// A clamp that holds two boards together where the hill is not glued yet.
fn clamp(models: &mut Models, open: &Open, land: &Land) {
    let (x, out, _) = CLAMP;
    let k = large(open, x);
    let (at, ahead, right) = beside(open, (x, out));
    let foot = at.with_y(land.ground(at.x, at.z));
    let side = right * out.signum();
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(
        ahead,
        Vec3::Y,
        ahead.cross(Vec3::Y),
    ));
    let v = |a: f32, y: f32, s: f32| foot + (ahead * a + Vec3::Y * y + side * s) * k;
    // The boards stand on edge out of the grass.
    for (kind, s, high) in [(Kind::Wood, 0.0, 0.110), (Kind::Paper, 0.013, 0.085)] {
        models.parts(kind, x).block(
            Vec3::new(0.34, high * 2.0, 0.012) * k,
            0.004,
            v(0.02, 0.0, s),
            turn,
        );
    }
    // The bow of the clamp over them, its foot, and the screw with its bar.
    let high = 0.080;
    let iron = models.parts(Kind::Teal, x);
    let bow = [
        v(-0.05, high, -0.030),
        v(-0.05, high + 0.020, -0.040),
        v(-0.05, high + 0.070, -0.034),
        v(-0.05, high + 0.078, 0.010),
        v(-0.05, high + 0.070, 0.054),
        v(-0.05, high + 0.020, 0.060),
        v(-0.05, high, 0.050),
    ];
    iron.bent(&bow, 0.0070 * k, 10);
    iron.rod(
        v(-0.05, high, -0.034),
        v(-0.05, high, -0.007),
        0.0085 * k,
        14,
    );
    iron.rod(v(-0.05, high, 0.040), v(-0.05, high, 0.062), 0.0115 * k, 14);
    let steel = models.parts(Kind::Steel, x);
    steel.rod(v(-0.05, high, 0.022), v(-0.05, high, 0.112), 0.0052 * k, 12);
    steel.rod(v(-0.05, high, 0.018), v(-0.05, high, 0.026), 0.0110 * k, 16);
    for i in 0..9_u8 {
        let s = 0.066 + 0.0042 * f32::from(i);
        steel.ring(v(-0.05, high, s), side, 0.0052 * k, 0.0011 * k);
    }
    steel.rod(
        v(-0.05, high - 0.030, 0.108),
        v(-0.05, high + 0.034, 0.108),
        0.0028 * k,
        8,
    );
    for y in [-0.030, 0.034] {
        steel.egg(
            Vec3::splat(0.0046 * k),
            v(-0.05, high + y, 0.108),
            Quat::IDENTITY,
        );
    }
}
