//! What some of them have with them: a radio, a beach ball, an ice cream, a towel. Each is in two parts, one
//! in a colour of its own and one that is the same for everybody.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::cloth::summer as cloth;
use super::{SHIRT, done, from, ring};
use crate::interact::kit::Parts;

/// A radio with two loudspeakers and a handle, its face towards `Z` and its middle in the middle.
pub(in crate::zones::guests) fn radio() -> [Geometry; 2] {
    let half = Vec3::new(0.21, 0.108, 0.055);
    let mut body = Parts::new();
    body.block(half * 2.0, 0.014, Vec3::ZERO, Quat::IDENTITY);
    let mut metal = Parts::new();
    let (x, y) = (half.x * 0.88, half.y);
    metal.bent(
        &[
            Vec3::new(-x, y * 0.7, 0.0),
            Vec3::new(-x, y + 0.045, 0.0),
            Vec3::new(-x * 0.84, y + 0.066, 0.0),
            Vec3::new(x * 0.84, y + 0.066, 0.0),
            Vec3::new(x, y + 0.045, 0.0),
            Vec3::new(x, y * 0.7, 0.0),
        ],
        0.008,
        8,
    );
    let front = half.z;
    for side in [-1.0_f32, 1.0] {
        let at = Vec3::new(side * 0.128, -0.022, front);
        for (r, tube) in [(0.066, 0.005), (0.040, 0.003), (0.014, 0.012)] {
            metal.ring(at, Vec3::Z, r, tube);
        }
    }
    // The tape in the middle, the dial over it, and five keys.
    metal.block(Vec3::new(0.092, 0.058, 0.010), 0.004, Vec3::new(0.0, -0.030, front), Quat::IDENTITY);
    metal.block(Vec3::new(0.350, 0.026, 0.008), 0.003, Vec3::new(0.0, 0.072, front), Quat::IDENTITY);
    for key in 0..5_u8 {
        let at = Vec3::new(-0.036 + 0.018 * f32::from(key), 0.018, front + 0.004);
        metal.block(Vec3::new(0.014, 0.012, 0.010), 0.002, at, Quat::IDENTITY);
    }
    metal.rod(
        Vec3::new(x * 0.9, y, -0.03),
        Vec3::new(x * 1.35, y + 0.34, -0.05),
        0.002,
        5,
    );
    [done(body), done(metal)]
}

/// A beach ball: three gores in a colour, and the white rest of it.
pub(in crate::zones::guests) fn ball() -> [Geometry; 2] {
    const R: f32 = 0.150;
    let gores = |first: u8| {
        let mut half = Parts::new();
        for k in (first..6).step_by(2) {
            half.sheet(6, 14, |u, v| {
                let (turn, high) = ((f32::from(k) + u) / 6.0 * TAU, (0.002 + 0.996 * v) * TAU * 0.5);
                let (s, c) = turn.sin_cos();
                let at = Vec3::new(s * high.sin(), -high.cos(), c * high.sin());
                (at * R, [u, v])
            });
        }
        done(half)
    };
    [gores(0), gores(1)]
}

/// An ice cream, held by the cone: a scoop and a half, and the wafer.
pub(in crate::zones::guests) fn cone() -> [Geometry; 2] {
    let mut ice = Parts::new();
    ice.sheet(20, 14, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let high = (0.02 + 0.97 * v) * TAU * 0.5;
        // It has begun to run down.
        let runs = 0.004 * (TAU * u * 3.0).sin() * (1.0 - v);
        let r = 0.036 * high.sin().powf(0.8) * (1.0 + 0.05 * (TAU * u * 5.0 + v * 9.0).sin()) + runs;
        let y = 0.088 - 0.036 * high.cos() + if v > 0.5 { 0.018 * (v - 0.5) } else { -runs };
        (Vec3::new(s * r, y, c * r), [u, v])
    });
    let mut wafer = Parts::new();
    wafer.sheet(20, 8, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        // The squares that are pressed into it.
        let grid = 0.0011 * ((TAU * u * 6.0 + v * 14.0).sin() + (TAU * u * 6.0 - v * 14.0).sin());
        let r = 0.003 + 0.030 * v + grid * v;
        (Vec3::new(s * r, -0.050 + 0.128 * v, c * r), [u, v])
    });
    [done(ice), done(wafer)]
}

/// A towel over the left shoulder, whose origin is where that of a shirt is, and the stripes across it.
pub(in crate::zones::guests) fn towel() -> [Geometry; 2] {
    // Where it lies, `u` over its width and `v` from the hem in front over the shoulder to that behind.
    let lies = |u: f32, v: f32, out: f32| {
        let x = -0.065 - 0.150 * u;
        let k = 2.0 * v - 1.0;
        let (top, edge) = (1.462 - 0.10 * (u - 0.25).max(0.0).powi(2) * 4.0, 1.385);
        let long = if k < 0.0 { 0.47 } else { 0.38 };
        let deep = |y: f32| {
            let last = SHIRT.len() - 1;
            let mut near = SHIRT[0];
            for step in 0..=40_u8 {
                let one = ring(&SHIRT, f32::from(step) / 40.0 * last as f32 / last as f32);
                if (one.0 - y).abs() < (near.0 - y).abs() {
                    near = one;
                }
            }
            near.2 * (1.0 - (x / (near.1 + 0.03)).powi(2)).max(0.0).sqrt() + 0.020
        };
        let folds = 0.011 * (u * 9.0 + 1.3).sin() + 0.006 * (u * 21.0 + k * 3.0).sin();
        // Its outer edge curls down over the end of the shoulder, the inner one up against the neck.
        let curl = ((u - 0.55) / 0.45).clamp(0.0, 1.0).powi(2);
        let (x, top) = (x + 0.022 * curl, top - 0.050 * curl + 0.010 * (1.0 - u).powi(4));
        let (y, z) = if k.abs() < 0.22 {
            // Over the top of the shoulder.
            let turn = k / 0.22 * TAU * 0.25;
            // Squarer than round: a shirt with nobody in it is.
            let square = |x: f32| x.signum() * x.abs().powf(0.62);
            (edge + (top + 0.008 - edge) * square(turn.cos()), deep(edge) * square(turn.sin()))
        } else {
            let down = (k.abs() - 0.22) / 0.78;
            let y = edge - long * down;
            // Neither end is cut straight, and both turn up a little.
            let y = y - down * (0.012 * (u * 5.0 + k.signum()).sin() + 0.016 * (u - 0.5) * k.signum());
            let turned = 0.012 * ((down - 0.90) / 0.10).clamp(0.0, 1.0).powi(2);
            let off = folds * down.min(0.5) * 2.0 + turned - 0.022 * curl * (1.0 - down);
            (y, (deep(y.max(1.12)) + off) * k.signum())
        };
        let off = Vec3::new(0.0, (1.0 - (k.abs() / 0.22).min(1.0)) * out, out * k.clamp(-0.22, 0.22) / 0.22);
        Vec3::new(x, y, z) + off
    };
    let piece = |from: f32, to: f32, rows: u32, out: f32, both: bool| {
        move |cloth: &mut Parts| {
            for back in [false, true] {
                if back && !both {
                    continue;
                }
                cloth.sheet(12, rows, |u, v| {
                    let side = if back { 1.0 - u } else { u };
                    let v = from + (to - from) * v;
                    let off = if back { out - 0.005 } else { out };
                    (lies(side, v, off), [0.1 + 0.16 * side, 0.05 + 0.6 * v])
                });
            }
        }
    };
    let plain = from(cloth::JERSEY, piece(0.0, 1.0, 44, 0.0, true));
    let stripes = from(cloth::JERSEY, |cloth| {
        for (a, b) in [(0.03, 0.06), (0.08, 0.13), (0.15, 0.18), (0.82, 0.85), (0.87, 0.92), (0.94, 0.97)] {
            piece(a, b, 3, 0.0022, false)(cloth);
        }
    });
    [plain, stripes]
}
