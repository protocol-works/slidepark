//! The pedal boat that went down here once: two floats, a moulded tub with two bucket seats, and its
//! paddle wheel under a hood.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::super::plan::PEDALO;
use crate::interact::kit::Parts;

/// The pedal boat: two floats, a tub with two seats, the wheel and the tiller. The star lies between
/// the seats.
pub fn pedal_boat(red: &mut Parts, white: &mut Parts, iron: &mut Parts) {
    let turn = Quat::from_rotation_z(0.13) * Quat::from_rotation_x(-0.05);
    // One float has gone into the sand.
    let p = |x: f32, y: f32, z: f32| PEDALO + turn * Vec3::new(x, y, z) - Vec3::Y * 0.07;
    for side in [-1.0, 1.0_f32] {
        // A float: round, and drawn up to a point in front.
        let hull = |u: f32, v: f32| {
            let z = -1.5 + 3.0 * v;
            let body = (1.0 - ((v - 0.55) / 0.55).abs().powf(2.6)).max(0.0).sqrt();
            let lift = 0.30 * (1.0 - v / 0.32).max(0.0).powi(2);
            let (s, c) = (u * TAU).sin_cos();
            let q = p(
                side * 0.56 + c * 0.24 * body,
                0.20 + lift + s * 0.21 * body,
                z,
            );
            (q, [u * 1.4, v * 3.0])
        };
        white.sheet(24, 30, hull);
        red.sheet(24, 30, |u, v| {
            let (q, uv) = hull(u, v * 0.96 + 0.02);
            let stripe = (q - p(side * 0.56, 0.20, -1.5 + 3.0 * v)) * 1.012;
            let up = p(side * 0.56, 0.20, -1.5 + 3.0 * v) + stripe;
            // Only the upper half is red.
            (
                if (u * TAU).sin() > 0.12 {
                    up
                } else {
                    p(side * 0.56, 0.30, -1.5 + 3.0 * v)
                },
                uv,
            )
        });
    }
    // The tub, moulded in one: a floor with a rolled rim all round, the under side a hand below it.
    for under in [false, true] {
        white.sheet(40, 30, |u, v| {
            // Outwards from the middle, squarish as such things are.
            let a = if under { -u } else { u } * TAU;
            let square = |x: f32| x.signum() * x.abs().powf(0.55);
            let k = v.powf(0.7);
            let side = ((k - 0.72) / 0.20).clamp(0.0, 1.0);
            let rolls = ((k - 0.92) / 0.08).clamp(0.0, 1.0);
            let up = 0.17 * side * side * (3.0 - 2.0 * side) - 0.05 * rolls * rolls;
            let sinks = 0.012 * (1.0 - side) * (a * 2.0).cos();
            let reach = k.min(0.94) + 0.03 * rolls;
            let q = Vec3::new(
                square(a.cos()) * 0.70 * reach,
                0.0,
                square(a.sin()) * 0.93 * reach,
            );
            let deep = if under { -0.030 * (1.0 - rolls) } else { 0.0 };
            (
                p(q.x, 0.44 + up + sinks + deep, 0.10 + q.z),
                [q.x + up, q.z + up],
            )
        });
    }
    // The drain, with its plug.
    iron.ring(p(0.0, 0.452, 0.10), turn * Vec3::Y, 0.034, 0.007);
    iron.egg(Vec3::new(0.032, 0.010, 0.032), p(0.0, 0.450, 0.10), turn);
    // The paddle wheel between the floats, under a hood of its own.
    let hub = p(0.0, 0.46, -1.02);
    let across = turn * Vec3::X;
    for x in [-0.22, 0.22] {
        iron.ring(p(x, 0.46, -1.02), across, 0.30, 0.012);
        for k in 0..4 {
            let a = k as f32 / 4.0 * PI + 0.2;
            let arm = Vec3::new(0.0, a.sin(), a.cos()) * 0.30;
            let at = Vec3::new(x, 0.46, -1.02);
            let (m, n) = (at - arm, at + arm);
            iron.rod(p(m.x, m.y, m.z), p(n.x, n.y, n.z), 0.009, 6);
        }
    }
    iron.rod(hub - across * 0.60, hub + across * 0.60, 0.018, 9);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        let at = Vec3::new(0.0, 0.46 + a.sin() * 0.27, -1.02 + a.cos() * 0.27);
        let leans = turn * Quat::from_rotation_x(-a);
        white.block(
            Vec3::new(0.46, 0.012, 0.15),
            0.005,
            p(at.x, at.y, at.z),
            leans,
        );
    }
    for (inner, r) in [(true, 0.375), (false, 0.39)] {
        red.sheet(26, 10, |u, v| {
            let a = (if inner { 1.0 - u } else { u } * 1.10 - 0.02) * PI;
            // Domed towards its sides.
            let x = v * 2.0 - 1.0;
            let r = r - 0.10 * x.powi(8);
            (
                p(x * 0.30, 0.46 + a.sin() * r, -1.02 + a.cos() * r),
                [u * 1.2, v * 0.6],
            )
        });
    }
    for x in [-0.34, 0.34] {
        // A bucket seat: over the knees, along the pan and up the back, with a rolled edge.
        let line = [
            (0.24, 0.56),
            (0.27, 0.62),
            (0.36, 0.615),
            (0.56, 0.585),
            (0.68, 0.61),
            (0.76, 0.74),
            (0.82, 0.94),
            (0.87, 1.08),
        ];
        let seat = |w: f32, v: f32| {
            // A smooth curve through all of it.
            let along = v.clamp(0.0, 1.0) * (line.len() - 1) as f32;
            let i = (along as usize).min(line.len() - 2);
            let t = along - i as f32;
            let at = |k: usize| Vec2::from(line[k]);
            let (a, b) = (at(i), at(i + 1));
            let (m, n) = (
                (b - at(i.saturating_sub(1))) * 0.5,
                (at((i + 2).min(line.len() - 1)) - a) * 0.5,
            );
            let (t2, t3) = (t * t, t * t * t);
            let q = a * (2.0 * t3 - 3.0 * t2 + 1.0)
                + m * (t3 - 2.0 * t2 + t)
                + b * (3.0 * t2 - 2.0 * t3)
                + n * (t3 - t2);
            // Its sides come up, and forwards beside the back.
            let wing = w.abs().powi(4);
            let back = ((v - 0.5) / 0.2).clamp(0.0, 1.0);
            let wide = 0.255 * (1.0 - 0.30 * ((v - 0.80) / 0.20).max(0.0).powi(2));
            p(
                x + w * wide,
                q.y + wing * 0.075 * (1.0 - back),
                q.x - wing * 0.090 * back,
            )
        };
        red.sheet(18, 34, |u, v| {
            let w = u * 2.0 - 1.0;
            (seat(w, v), [w * 0.25, v * 1.1])
        });
        let edge: Vec<Vec3> = (0..=96)
            .map(|k| {
                let k = k as f32 / 24.0;
                match k as u32 {
                    0 => seat(-1.0, k),
                    1 => seat((k - 1.0) * 2.0 - 1.0, 1.0),
                    2 => seat(1.0, 3.0 - k),
                    _ => seat(1.0 - (k - 3.0).min(1.0) * 2.0, 0.0),
                }
            })
            .collect();
        red.bent(&edge, 0.011, 6);
        for s in [-1.0, 1.0] {
            let hub = p(x, 0.66, -0.42);
            let foot = hub + turn * Vec3::new(s * 0.13, s * 0.13, 0.05);
            iron.rod(hub + turn * Vec3::new(s * 0.04, 0.0, 0.0), foot, 0.014, 7);
            white.block(Vec3::new(0.10, 0.03, 0.08), 0.01, foot, turn);
        }
    }
    iron.rod(p(-0.62, 0.66, -0.42), p(0.62, 0.66, -0.42), 0.017, 9);
    for x in [-0.62, 0.62] {
        iron.rod(p(x, 0.42, -0.42), p(x, 0.66, -0.42), 0.02, 8);
    }
    iron.bent(
        &[p(0.0, 0.45, -0.1), p(0.0, 0.86, 0.02), p(0.0, 0.92, 0.22)],
        0.014,
        8,
    );
    red.bead(0.035, p(0.0, 0.92, 0.23), Quat::IDENTITY);
    // The number it was called back by.
    white.turned(
        &[(0.0, 0.0), (0.20, 0.0), (0.20, 0.02), (0.0, 0.02)],
        24,
        p(0.0, 0.80, -0.72),
        turn * Quat::from_rotation_x(1.05),
    );
}
