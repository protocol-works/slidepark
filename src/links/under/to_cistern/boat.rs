//! The rowing boat: clinker built, with its thwarts, its boards and its oars.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::stretch::{empty, patch};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};

/// Length of the boat and half its greatest breadth.
const BOAT: (f32, f32) = (3.1, 0.6);

/// Half the breadth at the sheer, the height of the keel and of the sheer over the waterline, at
/// `t` from the transom (0) to the stem (1).
fn lines(t: f32) -> (f32, f32, f32) {
    let beam = if t < 0.42 {
        BOAT.1 * (0.7 + 0.3 * (t / 0.42 * FRAC_PI_2).sin())
    } else {
        BOAT.1 * (1.0 - ((t - 0.42) / 0.58).powf(2.4)).max(0.0).powf(0.8)
    };
    let keel = -0.15 + 0.4 * ((t - 0.72).max(0.0) / 0.28).powf(2.2);
    let sheer = 0.27
        + 0.17 * ((t - 0.4).max(0.0) / 0.6).powi(2)
        + 0.04 * ((0.4 - t).max(0.0) / 0.4).powi(2);
    (beam.max(0.012), keel, sheer)
}

/// A point of the boat's side: `t` along it, `v` from the keel to the sheer.
fn side(t: f32, v: f32) -> Vec3 {
    let (beam, keel, sheer) = lines(t);
    let turn = v * FRAC_PI_2;
    Vec3::new(
        beam * turn.sin().powf(0.8),
        keel + (sheer - keel) * (1.0 - turn.cos()).powf(0.92),
        (t - 0.5) * BOAT.0 + 0.14 * v * ((t - 0.8).max(0.0) / 0.2).powi(2),
    )
}

/// The way the side faces there, outwards.
fn out(t: f32, v: f32) -> Vec3 {
    const E: f32 = 0.012;
    let along = side((t + E).min(1.0), v) - side((t - E).max(0.0), v);
    let up = side(t, (v + E).min(1.0)) - side(t, (v - E).max(0.0));
    let n = up.cross(along).normalize_or(Vec3::X);
    if n.x < 0.0 { -n } else { n }
}

/// The boat right way up on its own waterline, its bow towards `+Z`: its paint, and its timber.
pub(in crate::links::under) fn boat() -> (Batch, Batch) {
    const STRAKES: u16 = 7;
    let (mut paint, mut wood) = (Batch::new(), Batch::new());
    let flip = |p: Vec3, s: f32| Vec3::new(p.x * s, p.y, p.z);
    for s in [1.0, -1.0] {
        for j in 0..STRAKES {
            let (v0, v1) = (
                f32::from(j) / f32::from(STRAKES),
                f32::from(j + 1) / f32::from(STRAKES),
            );
            let shade = hash1(u32::from(j) * 3 + u32::from(s > 0.0), 41) * 3.0;
            let (mut outer, mut inner) = (empty(), empty());
            patch(&mut outer, (32, 2), |t, b| {
                let v = v0 + (v1 - v0) * b;
                let n = out(t, v);
                let p = side(t, v) + n * (0.004 + 0.011 * (1.0 - b));
                (flip(p, s), flip(n, s), [t * BOAT.0, b * 0.13 + shade])
            });
            patch(&mut inner, (32, 2), |t, b| {
                let v = v0 + (v1 - v0) * b;
                let n = out(t, v);
                let p = side(t, v) - n * (0.006 + 0.011 * b);
                (
                    flip(p, s),
                    flip(-n, s),
                    [t * BOAT.0 + 0.7, b * 0.13 + shade],
                )
            });
            if j > 0 {
                patch(&mut inner, (32, 1), |t, b| {
                    let n = out(t, v0);
                    let p = side(t, v0) - n * (0.006 + 0.011 * (1.0 - b));
                    (flip(p, s), Vec3::Y, [t * BOAT.0, b * 0.01])
                });
            }
            paint.append(&outer, Mat4::IDENTITY);
            wood.append(&inner, Mat4::IDENTITY);
        }
    }
    let mut trim = Parts::new();
    let mut inside = Parts::new();
    for s in [1.0, -1.0] {
        let along = |off: f32, down: f32| -> Vec<Vec3> {
            (0..=24)
                .map(|k| {
                    let t = k as f32 / 24.0 * 0.992;
                    flip(side(t, 1.0) + out(t, 1.0) * off - Vec3::Y * down, s)
                })
                .collect()
        };
        trim.strap(&along(0.022, 0.014), Vec3::Y, 0.03, 0.034);
        trim.strap(&along(-0.026, 0.01), Vec3::Y, 0.026, 0.028);
        trim.bent(&along(0.0, -0.006), 0.017, 8);
        for k in 0..11 {
            let t = 0.07 + k as f32 * 0.082;
            let rib: Vec<Vec3> = (0..=8)
                .map(|i| {
                    let v = 0.06 + i as f32 / 8.0 * 0.93;
                    flip(side(t, v) - out(t, v) * 0.026, s)
                })
                .collect();
            inside.strap(&rib, Vec3::Z, 0.026, 0.013);
        }
    }
    let spine = |v: f32, n: u32| -> Vec<Vec3> {
        (0..=n)
            .map(|k| side(k as f32 / n as f32, v) * Vec3::new(0.0, 1.0, 1.0) - Vec3::Y * 0.02)
            .collect()
    };
    trim.strap(&spine(0.0, 20), Vec3::X, 0.035, 0.045);
    let stem: Vec<Vec3> = (0..=10)
        .map(|k| side(1.0, k as f32 / 10.0) + Vec3::Z * 0.02)
        .collect();
    trim.strap(&stem, Vec3::X, 0.04, 0.05);
    // The transom, its two faces, and the seats with their knees.
    for (z, n) in [(-0.008, Vec3::NEG_Z), (0.016, Vec3::Z)] {
        let mut board = empty();
        patch(&mut board, (10, 8), |a, b| {
            let p = side(0.0, b);
            let x = p.x * (a * 2.0 - 1.0);
            (Vec3::new(x, p.y, p.z + z), n, [x, p.y])
        });
        if z < 0.0 {
            paint.append(&board, Mat4::IDENTITY);
        } else {
            wood.append(&board, Mat4::IDENTITY);
        }
    }
    let breadth = |t: f32, y: f32| {
        (0..=40)
            .map(|i| side(t, i as f32 / 40.0))
            .filter(|p| p.y <= y)
            .map(|p| p.x)
            .fold(0.0, f32::max)
            - 0.02
    };
    for (t, y, deep) in [
        (0.27, 0.165, 0.19),
        (0.5, 0.165, 0.19),
        (0.735, 0.175, 0.17),
        (0.08, 0.16, 0.3),
    ] {
        let half = breadth(t, y);
        let z = (t - 0.5) * BOAT.0;
        inside.block(
            Vec3::new(deep, 0.022, half * 2.0),
            0.006,
            Vec3::new(0.0, y, z),
            Quat::from_rotation_y(FRAC_PI_2),
        );
        for s in [1.0, -1.0] {
            inside.block(
                Vec3::new(0.022, 0.1, deep * 0.34),
                0.005,
                Vec3::new(s * (half - 0.02), y + 0.055, z),
                Quat::from_rotation_z(s * 0.42),
            );
        }
    }
    for k in -3_i32..=3 {
        let x = k as f32 * 0.105;
        let bow = if k.abs() == 3 {
            0.62
        } else {
            0.84 - 0.04 * k.abs() as f32
        };
        let (z0, z1) = ((0.04 - 0.5) * BOAT.0, (bow - 0.5) * BOAT.0);
        inside.block(
            Vec3::new(z1 - z0, 0.012, 0.098),
            0.003,
            Vec3::new(x, 0.04, (z0 + z1) * 0.5),
            Quat::from_rotation_y(FRAC_PI_2),
        );
    }
    // The planking under the boards, which keeps the water out of the boat.
    let mut bilge = empty();
    patch(&mut bilge, (6, 32), |a, b| {
        let t = 0.01 + 0.93 * b;
        let half = breadth(t, 0.034) + 0.034;
        let z = (t - 0.5) * BOAT.0;
        let p = Vec3::new(half * (a * 2.0 - 1.0), 0.033, z);
        (p, Vec3::Y, [p.z, p.x])
    });
    wood.append(&bilge, Mat4::IDENTITY);
    for (at, yaw, roll) in [
        (Vec3::new(0.19, 0.2, 0.1), 0.035_f32, 0.1),
        (Vec3::new(-0.24, 0.2, -0.06), PI - 0.05, -0.2),
    ] {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
        let p = |z: f32| at + turn * (Vec3::Z * z);
        inside
            .cone(p(-1.05), p(-0.93), 0.015, 0.016, 12)
            .cone(p(-0.93), p(0.55), 0.023, 0.019, 12);
        let mut blade = empty();
        for (face, n) in [(1.0, Vec3::Y), (-1.0, Vec3::NEG_Y)] {
            patch(&mut blade, (6, 10), |a, b| {
                let x = a * 2.0 - 1.0;
                let wide = 0.02 + 0.052 * (b * 1.7).min(1.0).powf(0.7);
                let thick = (0.018 - 0.012 * b) * (1.0 - x * x * 0.85);
                (
                    Vec3::new(x * wide, face * thick + 0.012 * b * b, 0.5 + b * 0.52),
                    n + Vec3::X * (x * 0.5),
                    [0.5 + b * 0.56, 0.1 + x * wide],
                )
            });
        }
        inside.add(&blade, Mat4::from_rotation_translation(turn, at));
    }
    paint.append(&trim.mesh(), Mat4::IDENTITY);
    wood.append(&inside.mesh(), Mat4::IDENTITY);
    (paint, wood)
}
