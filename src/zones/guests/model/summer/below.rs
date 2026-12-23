//! Below the waist: the seat of trousers, white trainers and socks, and a swimming ring.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::cloth::summer as cloth;
use super::{Lay, Ring, done, from, level};
use crate::interact::kit::{Parts, plain};

/// The seat of trousers, from the waist to where the legs begin. Below it is as round about the hips as
/// the legs are, so that it goes no lower than they do, whether they hang or lie on a bench.
pub(in crate::zones::guests) fn hips() -> Geometry {
    const CUT: [Ring; 9] = [
        (0.7690, 0.020, 0.008),
        (0.7715, 0.090, 0.034),
        (0.784, 0.140, 0.062),
        (0.806, 0.168, 0.084),
        (0.840, 0.183, 0.112),
        (0.885, 0.188, 0.126),
        (0.930, 0.184, 0.128),
        (0.980, 0.174, 0.124),
        (1.030, 0.166, 0.120),
    ];
    from(cloth::HIPS, |cloth| {
        let lay = Lay {
            of: None,
            faces: (30, 14),
            sags: 0.0,
            ..Lay::WHOLE
        };
        lay.round(cloth, &CUT, level, |a, y| [a / TAU * 0.66, 1.03 - y]);
    })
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
    cloth::TRAINER.cut(&mut parts, |white| {
        // The upper: an arch over the sole at every place along it.
        white.sheet(10, 16, |u, v| {
            let (z, w, h) = last(v);
            let a = PI * (1.0 - u);
            let up = 0.018 + (h - 0.018) * a.sin().max(0.0).powf(0.8);
            (Vec3::new(w * squared(a.cos()), up, z), [u * 0.3, v * 0.32])
        });
        // The sole, a finger thick, that stands out a little.
        white.sheet(24, 2, |u, v| {
            let row = (v * 2.0).round() as usize;
            let (y, k) = ([0.0, 0.020, 0.026][row], [0.97, 1.0, 0.94][row]);
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let wide = 0.049 + 0.006 * c;
            let at = Vec3::new(wide * k * squared(s), y, -0.062 - 0.140 * k * squared(c));
            (at, [u * 0.45, 0.37 + v * 0.08])
        });
        // The tread: bars across the ball of the foot and the heel, and nothing under the arch.
        for z in [-0.176_f32, -0.154, -0.132, -0.110, -0.088, 0.010, 0.032, 0.054] {
            let along = (z + 0.062) / 0.140;
            let half = 0.047 * (1.0 - along * along).max(0.0).powf(0.36);
            let size = Vec3::new(half * 2.0, 0.005, 0.012);
            white.cuboid(size, Vec3::new(0.0, 0.0005, z), Quat::IDENTITY);
        }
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
    cloth::WITHIN.cut(&mut parts, |dark| {
        dark.sheet(14, 1, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let k = 0.02 + 0.98 * v;
            let y = 0.0925 + 0.002 * v;
            (
                Vec3::new(0.029 * s * k, y, 0.018 - 0.038 * c * k),
                [u * 0.3, 0.3],
            )
        });
        // What is between the bars of the tread.
        dark.sheet(20, 1, |u, v| {
            let (s, c) = (TAU * u).sin_cos();
            let (wide, k) = (0.049 + 0.006 * c, 0.95 * (0.02 + 0.98 * v));
            let at = Vec3::new(wide * k * squared(s), 0.002, -0.062 - 0.140 * k * squared(c));
            (at, [u * 0.3, 0.3])
        });
    });
    done(parts)
}

/// A white sock that stands in the shoe, with nothing coming out of it.
pub(in crate::zones::guests) fn sock() -> Geometry {
    let mut parts = Parts::new();
    let (low, high) = (Vec3::new(0.0, 0.075, 0.012), Vec3::new(0.0, 0.305, 0.018));
    cloth::SOCK.cut(&mut parts, |sock| {
        sock.sheet(16, 7, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let slouch = 0.0035 * (v * 24.0 + s).sin() * (1.0 - v);
            let r = 0.036 + 0.010 * v + slouch;
            let at = low.lerp(high, v) + Vec3::new(s * r, 0.0, -c * r);
            (at, [u * 0.3, 0.3 * (1.0 - v)])
        });
    });
    cloth::WITHIN.cut(&mut parts, |dark| {
        dark.sheet(16, 1, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            let r = 0.002 + 0.043 * v;
            let at = high + Vec3::new(s * r, 0.03 * (v - 1.0), -c * r);
            (at, [u * 0.3, 0.3])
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
