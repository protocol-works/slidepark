//! Below the waist: trousers, shorts, white trainers and socks, and a swimming ring.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::Detail;
use super::super::cloth;
use super::super::tailor::{self, Grain};
use super::{Lay, Ring, done, from, hole, level};
use crate::interact::kit::{Parts, plain};

/// The two halves of a leg: from the hip to the knee, and from there to the ankle.
pub(in crate::zones::guests) const LEG: (f32, f32) = (0.395, 0.39);

/// The seat of trousers, from the waist to where the legs begin.
pub(in crate::zones::guests) fn hips() -> Geometry {
    const CUT: [Ring; 6] = [
        (0.735, 0.150, 0.080),
        (0.775, 0.186, 0.112),
        (0.83, 0.190, 0.124),
        (0.90, 0.184, 0.124),
        (0.97, 0.172, 0.116),
        (1.03, 0.166, 0.112),
    ];
    from(cloth::HIPS, |cloth| {
        let lay = Lay {
            folds: (0.0, 1.0),
            faces: (24, 8),
            ..Lay::WHOLE
        };
        lay.round(cloth, &CUT, level, |a, y| [a / TAU * 0.66, 1.03 - y]);
        cloth.sheet(16, 1, |u, v| {
            let k = 0.02 + 0.98 * v;
            let a = TAU * (1.0 - u);
            let at = tailor::round(a, 0.735 + 0.004 * v, 0.150 * k, 0.080 * k);
            (at, [u * 0.6, 0.30])
        });
    })
}

/// The upper half of a leg of trousers, from the hip down.
pub(in crate::zones::guests) fn thigh() -> Geometry {
    let mut cloth = Parts::new();
    let down = (Vec3::ZERO, Vec3::NEG_Y * LEG.0);
    let grain = Grain::of(Detail::Fine);
    tailor::sleeve(&mut cloth, cloth::DENIM, down, (0.096, 0.077), grain);
    done(cloth)
}

/// The lower half of it, to a hem over the shoe that is turned up once.
pub(in crate::zones::guests) fn shin() -> Geometry {
    let mut cloth = Parts::new();
    let ankle = Vec3::NEG_Y * (LEG.1 + 0.012);
    let down = (Vec3::ZERO, ankle);
    let grain = Grain::of(Detail::Fine);
    tailor::sleeve(&mut cloth, cloth::DENIM, down, (0.077, 0.071), grain);
    cloth::DENIM.cut(&mut cloth, |cloth| {
        cloth.cone(ankle + Vec3::Y * 0.038, ankle, 0.0765, 0.0755, 14);
    });
    cloth::LINING.cut(&mut cloth, |dark| hole(dark, ankle, 0.071, 0.05));
    done(cloth)
}

/// A leg of shorts, wide at its end, with nothing in it.
pub(in crate::zones::guests) fn short_leg() -> Geometry {
    let mut cloth = Parts::new();
    let end = Vec3::NEG_Y * 0.31;
    let grain = Grain::of(Detail::Fine);
    let fall = (Vec3::ZERO, end);
    tailor::sleeve(&mut cloth, cloth::DENIM, fall, (0.098, 0.119), grain);
    cloth::LINING.cut(&mut cloth, |dark| hole(dark, end, 0.117, 0.15));
    done(cloth)
}

/// Along the foot from the heel to the toe: how far, half the width, how high.
const LAST: [(f32, f32, f32); 9] = [
    (0.070, 0.012, 0.050),
    (0.058, 0.033, 0.078),
    (0.030, 0.039, 0.088),
    (-0.010, 0.040, 0.092),
    (-0.055, 0.043, 0.084),
    (-0.105, 0.048, 0.064),
    (-0.150, 0.046, 0.050),
    (-0.182, 0.034, 0.040),
    (-0.196, 0.010, 0.026),
];

/// The [`LAST`] at `v`, `0.0..=1.0`.
fn last(v: f32) -> (f32, f32, f32) {
    let i = ((v * 8.0) as usize).min(7);
    let k = v * 8.0 - i as f32;
    let (a, b) = (LAST[i], LAST[i + 1]);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// `x` further out, for an outline between an ellipse and a box.
fn squared(x: f32) -> f32 {
    x.signum() * x.abs().powf(0.72)
}

/// A white trainer: its origin is on the floor under the ankle, its toe towards `-Z`.
pub(in crate::zones::guests) fn shoe() -> Geometry {
    let mut parts = Parts::new();
    cloth::GLOVE.cut(&mut parts, |white| {
        // The upper: an arch over the sole at every place along it.
        white.sheet(10, 16, |u, v| {
            let (z, w, h) = last(v);
            let a = PI * (1.0 - u);
            let up = 0.018 + (h - 0.018) * a.sin().max(0.0).powf(0.8);
            (Vec3::new(w * squared(a.cos()), up, z), [u * 0.3, v * 0.9])
        });
        // The sole, a finger thick, that stands out a little.
        white.sheet(24, 2, |u, v| {
            let row = (v * 2.0).round() as usize;
            let (y, k) = ([0.0, 0.020, 0.026][row], [0.97, 1.0, 0.94][row]);
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let wide = 0.049 + 0.006 * c;
            let at = Vec3::new(wide * k * squared(s), y, -0.062 - 0.140 * k * squared(c));
            (at, [u * 0.9, 0.5 + v * 0.1])
        });
        // Five laces and the tongue.
        for k in 0..5_u8 {
            let k = f32::from(k);
            let (z, h) = (-0.030 - 0.017 * k, 0.091 - 0.0055 * k);
            let half = Vec3::X * (0.020 - 0.001 * k);
            let middle = Vec3::new(0.0, h, z);
            let slant = Vec3::new(0.0, -0.001, -0.006);
            white.rod(middle - half, middle + half + slant, 0.0032, 5);
        }
        white.cuboid(
            Vec3::new(0.042, 0.050, 0.010),
            Vec3::new(0.0, 0.098, -0.024),
            Quat::from_rotation_x(0.45),
        );
    });
    // The hole that a foot goes into.
    cloth::LINING.cut(&mut parts, |dark| {
        dark.sheet(14, 1, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let k = 0.02 + 0.98 * v;
            let y = 0.0925 + 0.002 * v;
            (
                Vec3::new(0.029 * s * k, y, 0.018 - 0.038 * c * k),
                [u, 0.75],
            )
        });
    });
    done(parts)
}

/// A white sock that stands in the shoe, with nothing coming out of it.
pub(in crate::zones::guests) fn sock() -> Geometry {
    let mut parts = Parts::new();
    let (low, high) = (Vec3::new(0.0, 0.075, 0.012), Vec3::new(0.0, 0.245, 0.016));
    cloth::STOCKING.cut(&mut parts, |sock| {
        sock.sheet(16, 7, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let slouch = 0.0035 * (v * 24.0 + s).sin() * (1.0 - v);
            let r = 0.036 + 0.010 * v + slouch;
            let at = low.lerp(high, v) + Vec3::new(s * r, 0.0, -c * r);
            (at, [u * 0.3, 0.3 * (1.0 - v)])
        });
    });
    cloth::LINING.cut(&mut parts, |dark| {
        dark.sheet(16, 1, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let r = 0.002 + 0.043 * v;
            let at = high + Vec3::new(s * r, 0.03 * (v - 1.0), -c * r);
            (at, [u, 0.75])
        });
    });
    done(parts)
}

/// A swimming ring round the waist.
pub(in crate::zones::guests) fn swim_ring() -> Geometry {
    let mut parts = Parts::new();
    let lies = Quat::from_rotation_x(PI * 0.5 + 0.10);
    parts.add(
        &torus_mesh(0.285, 0.082, 14, 34),
        Mat4::from_rotation_translation(lies, Vec3::new(0.0, 0.90, 0.0)),
    );
    // The valve.
    let valve = Vec3::new(0.205, 0.955, -0.19);
    parts.cone(valve, valve + Vec3::new(0.01, 0.03, -0.01), 0.009, 0.006, 8);
    done(parts)
}

/// What a swimming ring is of.
pub(in crate::zones::guests) fn vinyl() -> StandardMaterial {
    plain(0xffffff, 0.24, 0.0).with_clearcoat(0.5, 0.15)
}
