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
        (Vec3::new(s * r, -down, c * r), uv(u, down))
    });
}

/// The same cut from a piece that is `round` metres about and begins `over` metres over the joint.
fn cut(
    parts: &mut Parts,
    piece: Piece,
    rings: &[Ring],
    rows: u32,
    crook: (f32, f32),
    (round, over): (f32, f32),
) {
    piece.cut(parts, |cloth| {
        let lies = |u: f32, down: f32| piece.lies(u * round, down + over);
        tube(cloth, rings, rows, crook, lies, |u, down| {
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
fn inside(parts: &mut Parts, end: f32, r: f32, deep: f32) {
    let rings = [
        (end, r),
        (end - deep * 0.25, r * 0.95),
        (end - deep, r * 0.88),
        (end - deep * 0.98, 0.003),
    ];
    cloth::WITHIN.cut(parts, |dark| {
        tube(dark, &rings, 6, NONE, flat, |u, down| [u * 0.3, end - down]);
    });
}

/// The bend of something that has none, and those of the lower halves of an arm and a leg.
const NONE: (f32, f32) = (9.0, 0.0);
const ELBOW: (f32, f32) = (0.0, 0.05);
const KNEES: (f32, f32) = (0.0, 0.0);

/// The upper half of a long sleeve, and the lower one with a cuff that is gathered.
pub(in crate::zones::guests) fn long_sleeve() -> [Geometry; 2] {
    let (a, _) = super::super::super::ARM;
    let upper = [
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
        (-0.0498, 0.0288),
        (-0.0288, 0.0498),
        (0.000, 0.0575),
        (0.060, 0.0605),
        (0.130, 0.0600),
        (0.180, 0.0595),
        (0.212, 0.0560),
        (0.228, 0.0465),
        (0.260, 0.0450),
        (0.262, 0.0410),
    ];
    let (mut arm, mut cuffed) = (Parts::new(), Parts::new());
    let about = (cloth::ARM, OVER);
    cut(&mut arm, cloth::UPPER, &upper, 18, (a, 0.05), about);
    cut(&mut cuffed, cloth::FOREARM, &fore, 18, ELBOW, about);
    inside(&mut cuffed, 0.262, 0.0410, 0.10);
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
    cut(&mut plain, cloth::UPPER, &rings, 13, NONE, about);
    inside(&mut plain, 0.1865, 0.0765, 0.12);
    let mut flowers = Parts::new();
    let tiled = |u: f32, down: f32| {
        // Twice round, or it would not meet itself at the seam.
        [u * 2.0, down * 2.0 / cloth::ARM]
    };
    let lies = |u: f32, down: f32| cloth::UPPER.lies(u * cloth::ARM, down + OVER);
    tube(&mut flowers, &rings, 13, NONE, lies, tiled);
    // The print goes on on the inside.
    let back = [
        (0.1865, 0.0765),
        (0.140, 0.072),
        (0.070, 0.064),
        (0.072, 0.003),
    ];
    tube(&mut flowers, &back, 6, NONE, flat, |u, down| {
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
    cut(&mut leg, cloth::DENIM, &rings, 20, knee, (0.60, HIP));
    super::done(leg)
}

/// The lower half of it, to a hem over the shoe that is turned up once.
pub(in crate::zones::guests) fn shin() -> Geometry {
    let rings = [
        (-0.0750, 0.003),
        (-0.0650, 0.0375),
        (-0.0375, 0.0650),
        (0.000, 0.0750),
        (0.070, 0.0760),
        (0.140, 0.0760),
        (0.215, 0.0735),
        (0.262, 0.0722),
        (0.288, 0.0790),
        (0.304, 0.0716),
        (0.326, 0.0808),
        (0.342, 0.0726),
        (0.3625, 0.0732),
        (0.3645, 0.0762),
        (0.402, 0.0765),
        (0.404, 0.0725),
    ];
    let mut leg = Parts::new();
    cut(&mut leg, cloth::SHANK, &rings, 34, KNEES, (0.50, KNEE));
    inside(&mut leg, 0.404, 0.0725, 0.11);
    super::done(leg)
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
    cut(&mut leg, cloth::DENIM, &rings, 22, NONE, (0.60, HIP));
    inside(&mut leg, 0.310, 0.1150, 0.20);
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
