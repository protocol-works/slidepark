//! Sleeves and legs with nothing in them. A half of a limb is one skin that hangs from the origin
//! along `-Y`: round over the joint, down, and at a cuff over its edge and up again inside, where it
//! gets dark. The rounded ends lie in one another at an elbow and a knee, and those at a shoulder
//! and a hip in the body, however a limb is held.
//!
//! What is in front of somebody who lets it hang is `-Z`.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::cloth::Piece;
use super::super::cloth::summer as cloth;
use crate::interact::kit::Parts;

/// The two halves of a leg: from the hip to the knee, and from there to the ankle.
pub(in crate::zones::guests) const LEG: (f32, f32) = (0.395, 0.39);
/// How far over a joint each piece of cloth begins.
const OVER: f32 = 0.06;
const HIP: f32 = 0.10;
const KNEE: f32 = 0.08;

/// One ring of a limb: how far down it is, and how wide.
type Ring = (f32, f32);

/// The ring of `cut` at `v`, on a smooth line through all of them.
fn at(cut: &[Ring], v: f32) -> Ring {
    let last = cut.len() - 1;
    let v = v.clamp(0.0, 1.0) * last as f32;
    let i = (v as usize).min(last - 1);
    let k = v - i as f32;
    let p = |n: usize| cut[n.min(last)];
    let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
    // Half as round as a line through all of them usually is, so that it never bulges at an edge.
    let through = |a: f32, b: f32, c: f32, d: f32| {
        let (m, n) = ((c - a) * 0.25, (d - b) * 0.25);
        let (k2, k3) = (k * k, k * k * k);
        b * (2.0 * k3 - 3.0 * k2 + 1.0)
            + m * (k3 - 2.0 * k2 + k)
            + c * (3.0 * k2 - 2.0 * k3)
            + n * (k3 - k2)
    };
    (through(a.0, b.0, c.0, d.0), through(a.1, b.1, c.1, d.1))
}

/// How limbs are laid: faces round one.
const SIDES: u32 = 24;

/// Lays cloth over `cut`, `SIDES` faces round. `crook` is where the limb bends, and how far the cloth
/// gives way there in front, as a part of its width. It gives none at a knee: both halves end in the
/// same ball there, and one sees no edge between them. `lies` is how far a fold stands out at a part
/// of the way round and so far down.
fn tube(
    parts: &mut Parts,
    cut: &[Ring],
    rows: u32,
    crook: (f32, f32),
    hangs: Hangs,
    lies: impl Fn(f32, f32) -> f32,
    uv: impl Fn(f32, f32) -> [f32; 2],
) {
    parts.sheet(SIDES, rows, |u, v| {
        let (down, r) = at(cut, v);
        // From the outside of a right limb round behind it.
        let turn = TAU * (1.25 - u);
        let (s, c) = turn.sin_cos();
        let near = (-((down - crook.0) / 0.085).powi(4)).exp();
        let gives = near * crook.1 * (0.5 - 0.5 * c).powi(2);
        // No sleeve hangs quite round, but at a joint, where the next piece has to fit it, and at
        // its ends.
        let slack = 0.022 * (turn * 2.0 + down * 13.0).sin() + 0.014 * (turn - down * 21.0).sin();
        let free = (1.0 - near) * ((r - 0.03) / 0.02).clamp(0.0, 1.0);
        let r = r * (1.0 + slack * free - gives) + lies(u, down) * free;
        let (thin, deep, out, up) = hangs(0.5 - 0.5 * c, down);
        let r = r + out;
        (Vec3::new(s * r * thin, up - down, c * r * deep), uv(u, down))
    });
}

/// How a limb hangs with nobody in it, at a part of the way round to its front and so far down: how much of its
/// width and its depth is left, how far the cloth stands out, and how far up it is pushed.
///
/// It is as narrow on either side of an elbow, which bends about the axis it is narrowed along.
type Hangs = fn(f32, f32) -> (f32, f32, f32, f32);

fn soft(from: f32, to: f32, x: f32) -> f32 {
    let k = ((x - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// As round as somebody's leg.
fn round(_: f32, _: f32) -> (f32, f32, f32, f32) {
    (1.0, 1.0, 0.0, 0.0)
}

/// The head of a sleeve: nobody's shoulder is in there, so it lies nearly flat where it is sewn on, and does not
/// stand up over the seam. How wide it is, and how far down it has sunk.
fn head(down: f32) -> (f32, f32) {
    (0.74 - 0.12 * soft(0.02, 0.15, down), 0.42 * down.min(0.0) - 0.006)
}

/// The folds that run from the pit of an arm up to the seam on the shoulder.
fn drags(front: f32, down: f32) -> f32 {
    let there = soft(-0.01, 0.05, down) * soft(0.22, 0.10, down);
    0.0045 * there * ((front * 3.1 - down * 24.0).sin() + 0.6 * (front * 7.3 + down * 15.0).sin())
}

/// The half of a sleeve below the shoulder: an oval as deep as an arm and not two thirds as wide.
fn upper(front: f32, down: f32) -> (f32, f32, f32, f32) {
    let (wide, sunk) = head(down);
    let between = soft(0.0, 0.13, down) * soft(0.29, 0.18, down);
    (wide - 0.02 * between, 1.0 + 0.12 * between, drags(front, down), sunk)
}

/// The half below the elbow, down to a cuff that keeps more of its shape.
fn lower(_: f32, down: f32) -> (f32, f32, f32, f32) {
    let between = soft(0.03, 0.10, down) * soft(0.23, 0.17, down);
    (0.60 + 0.20 * soft(0.20, 0.25, down), 1.0 + 0.12 * between, 0.0, 0.0)
}

/// A short sleeve, whose hem hangs lower at the back.
fn short(front: f32, down: f32) -> (f32, f32, f32, f32) {
    let (wide, sunk) = head(down);
    let edge = soft(0.10, 0.18, down);
    let deep = 1.0 + 0.06 * soft(0.0, 0.12, down);
    (wide, deep, drags(front, down), sunk + (0.012 * front - 0.006) * edge)
}

/// The leg of a pair of trousers that is too long: in front it stands on the shoe and breaks there, behind it
/// hangs down to the heel.
fn breaks(front: f32, down: f32) -> (f32, f32, f32, f32) {
    let at = |high: f32, wide: f32| (-((down - high) / wide).powi(2)).exp();
    let f = front * front;
    let out = f * (0.0150 * at(0.336, 0.017) - 0.0120 * at(0.300, 0.016) + 0.0070 * at(0.262, 0.020))
        - (1.0 - front).powi(2) * 0.0060 * at(0.315, 0.030);
    let up = (0.024 * f - 0.006) * soft(0.25, 0.40, down);
    (1.0 - 0.10 * soft(0.05, 0.25, down), 1.0, out, up)
}

/// A leg of shorts.
fn wide(front: f32, down: f32) -> (f32, f32, f32, f32) {
    (1.0, 1.0, 0.0, (0.014 * front - 0.007) * soft(0.15, 0.30, down))
}

/// The same cut from a piece that is `round` metres about and begins `over` metres over the joint.
fn cut(
    parts: &mut Parts,
    piece: Piece,
    rings: &[Ring],
    rows: u32,
    (crook, hangs): ((f32, f32), Hangs),
    (round, over): (f32, f32),
) {
    piece.cut(parts, |cloth| {
        let lies = |u: f32, down: f32| piece.lies(u * round, down + over);
        tube(cloth, rings, rows, crook, hangs, lies, |u, down| {
            [u * round, down + over]
        });
    });
}

/// No folds.
fn flat(_: f32, _: f32) -> f32 {
    0.0
}

/// The inside of a cuff that ends `end` down, `r` wide there, to where nobody can see: from its edge
/// up, and closed at the top.
fn inside(parts: &mut Parts, (end, r): (f32, f32), deep: f32, hangs: Hangs) {
    let rings = [
        (end, r),
        (end - deep * 0.25, r * 0.95),
        (end - deep, r * 0.88),
        (end - deep * 0.98, 0.003),
    ];
    cloth::WITHIN.cut(parts, |dark| {
        tube(dark, &rings, 6, NONE, hangs, flat, |u, down| [u * 0.3, end - down]);
    });
}

/// The bend of something that has none, and those of the lower halves of an arm and a leg.
const NONE: (f32, f32) = (9.0, 0.0);
const ELBOW: (f32, f32) = (0.0, 0.05);
const KNEES: (f32, f32) = (0.0, 0.0);

/// The upper half of a long sleeve, and the lower one with a cuff that is gathered.
pub(in crate::zones::guests) fn long_sleeve() -> [Geometry; 2] {
    let (a, _) = super::super::super::ARM;
    let high = [
        (-0.050, 0.003),
        (-0.042, 0.034),
        (-0.018, 0.062),
        (0.020, 0.0760),
        (0.075, 0.0765),
        (0.135, 0.0710),
        (0.195, 0.0670),
        (0.250, 0.0660),
        (0.296, 0.0655),
        (0.300, 0.0645),
        (0.301, 0.0590),
    ];
    // Round in the open end of the other, and full over the cuff that holds it.
    let fore = [
        (-0.0575, 0.003),
        (-0.0498, 0.0270),
        (-0.0288, 0.0450),
        (0.000, 0.0520),
        (0.060, 0.0590),
        (0.130, 0.0600),
        (0.180, 0.0595),
        (0.212, 0.0560),
        (0.228, 0.0465),
        (0.260, 0.0450),
        (0.262, 0.0410),
    ];
    let (mut arm, mut cuffed) = (Parts::new(), Parts::new());
    let about = (cloth::ARM, OVER);
    cut(&mut arm, cloth::UPPER, &high, 24, ((a, 0.05), upper), about);
    cut(&mut cuffed, cloth::FOREARM, &fore, 24, (ELBOW, lower), about);
    inside(&mut cuffed, (0.262, 0.0410), 0.10, lower);
    [super::done(arm), super::done(cuffed)]
}

/// A short sleeve, from the shoulder down; one cut from the sheet, and one from the print.
pub(in crate::zones::guests) fn short_sleeve() -> [Geometry; 2] {
    let rings = [
        (-0.050, 0.003),
        (-0.042, 0.034),
        (-0.018, 0.062),
        (0.020, 0.0755),
        (0.075, 0.0775),
        (0.135, 0.0790),
        (0.185, 0.0800),
        (0.1865, 0.0765),
    ];
    let mut plain = Parts::new();
    let about = (cloth::ARM, OVER);
    cut(&mut plain, cloth::UPPER, &rings, 17, (NONE, short), about);
    inside(&mut plain, (0.1865, 0.0765), 0.12, short);
    let mut flowers = Parts::new();
    let tiled = |u: f32, down: f32| {
        // Twice round, or it would not meet itself at the seam.
        [u * 2.0, down * 2.0 / cloth::ARM]
    };
    let lies = |u: f32, down: f32| cloth::UPPER.lies(u * cloth::ARM, down + OVER);
    tube(&mut flowers, &rings, 17, NONE, short, lies, tiled);
    // The print goes on on the inside.
    let back = [
        (0.1865, 0.0765),
        (0.140, 0.072),
        (0.070, 0.064),
        (0.072, 0.003),
    ];
    tube(&mut flowers, &back, 6, NONE, short, flat, |u, down| {
        tiled(u, 0.373 - down)
    });
    [super::done(plain), super::done(flowers)]
}

/// The upper half of a leg of trousers, from the hip down.
pub(in crate::zones::guests) fn thigh() -> Geometry {
    let rings = [
        (-0.092, 0.003),
        (-0.078, 0.050),
        (-0.042, 0.084),
        (0.010, 0.0980),
        (0.080, 0.0970),
        (0.160, 0.0910),
        (0.240, 0.0850),
        (0.325, 0.0800),
        (LEG.0, 0.0780),
        (LEG.0 + 0.0390, 0.0675),
        (LEG.0 + 0.0675, 0.0390),
        (LEG.0 + 0.0780, 0.003),
    ];
    let mut leg = Parts::new();
    let knee = (LEG.0, 0.0);
    cut(&mut leg, cloth::DENIM, &rings, 24, (knee, round), (0.60, HIP));
    super::done(leg)
}

/// The lower half of it, to a hem over the shoe that is turned up once.
pub(in crate::zones::guests) fn shin() -> Geometry {
    let rings = [
        (-0.0750, 0.003),
        (-0.0650, 0.0375),
        (-0.0375, 0.0650),
        (0.000, 0.0750),
        (0.070, 0.0750),
        (0.140, 0.0735),
        (0.215, 0.0715),
        (0.262, 0.0712),
        (0.288, 0.0718),
        (0.304, 0.0724),
        (0.326, 0.0734),
        (0.342, 0.0736),
        (0.3625, 0.0736),
        (0.3645, 0.0762),
        (0.402, 0.0765),
        (0.404, 0.0725),
    ];
    let mut leg = Parts::new();
    cut(&mut leg, cloth::SHANK, &rings, 38, (KNEES, breaks), (0.50, KNEE));
    inside(&mut leg, (0.404, 0.0725), 0.11, breaks);
    super::done(leg)
}

/// Half a leg of a long stocking, for above the knee and for below it: what is white of it, and its stripes.
pub(in crate::zones::guests) fn stocking() -> [Geometry; 2] {
    let r = |down: f32| 0.056 - 0.012 * soft(0.05, 0.36, down);
    let rings = [
        (-0.050, 0.003),
        (-0.036, 0.036),
        (0.000, r(0.0)),
        (0.080, r(0.08)),
        (0.160, r(0.16)),
        (0.240, r(0.24)),
        (0.320, r(0.32)),
        (0.390, r(0.39)),
        (0.420, 0.034),
        (0.432, 0.003),
    ];
    let mut white = Parts::new();
    let lay = |parts: &mut Parts, rings: &[Ring], rows: u32| {
        cloth::SOCK.cut(parts, |cloth| {
            tube(cloth, rings, rows, NONE, round, flat, |u, down| [u * 0.3, (down + 0.05) * 0.4]);
        });
    };
    lay(&mut white, &rings, 20);
    let mut red = Parts::new();
    for k in 0..5_u8 {
        let from = 0.004 + 0.080 * f32::from(k);
        let at = |down: f32| (down, r(down) + 0.0016);
        lay(&mut red, &[at(from), at(from + 0.02), at(from + 0.04)], 2);
    }
    [super::done(white), super::done(red)]
}

/// A leg of shorts, wide at its end, with nothing in it.
pub(in crate::zones::guests) fn short_leg() -> Geometry {
    let rings = [
        (-0.092, 0.003),
        (-0.078, 0.050),
        (-0.042, 0.084),
        (0.010, 0.0985),
        (0.080, 0.1020),
        (0.160, 0.1080),
        (0.240, 0.1150),
        (0.308, 0.1190),
        (0.310, 0.1150),
    ];
    let mut leg = Parts::new();
    cut(&mut leg, cloth::DENIM, &rings, 22, (NONE, wide), (0.60, HIP));
    inside(&mut leg, (0.310, 0.1150), 0.20, wide);
    super::done(leg)
}

/// A band of terry cloth round a wrist: it tells where there would be a hand.
pub(in crate::zones::guests) fn wristband() -> Geometry {
    let at = Vec3::NEG_Y * (super::super::super::ARM.1 * 0.74);
    super::from(cloth::JERSEY, |band| {
        band.sheet(16, 6, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            // Round over and back in.
            let k = v * PI;
            let r = 0.0335 + 0.0065 * k.sin();
            let y = -0.030 * k.cos().signum() * k.cos().abs().powf(0.45);
            (
                at + Vec3::new(s * r, y, -c * r),
                [0.3 + u * 0.25, 0.30 + v * 0.06],
            )
        });
    })
}
