//! The dial in the middle of a wheel: the seconds of its take, the moments worth stopping at, a hand, and a small
//! picture of what the wheel winds.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::mats::Works;
use super::super::plan::Bay;
use super::super::take::LONG;
use crate::interact::kit::{Parts, plain};

const LEVEL: Quat = Quat::IDENTITY;
/// Its radius.
const DIAL: f32 = 0.150;

/// Where on a dial `t` is, clockwise from the top.
pub fn angle(t: f32) -> f32 {
    (t / LONG - 0.5) * TAU * 0.86
}

/// Builds the one of the wheel of `bay`, round `hub`. Returns its hand.
pub fn build(works: &mut Works<'_>, bay: Bay, hub: Vec3) -> NodeId {
    let m = works.m;
    // The dial: enamel, a stroke for every second, a drop of amber at what is worth stopping for.
    let face = hub + Vec3::Z * 0.034;
    let mut enamel = Parts::new();
    enamel.turned(
        &[(0.0, 0.0), (DIAL, 0.0), (DIAL, 0.004), (0.0, 0.006)],
        40,
        face,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    works.trinket(enamel, m.white, "cutting-dial");
    let mut strokes = Parts::new();
    for k in 0..=20 {
        let a = angle(k as f32);
        let long = if k % 5 == 0 { 0.022 } else { 0.012 };
        let turn = Quat::from_rotation_z(-a);
        strokes.cuboid(
            Vec3::new(0.0025, long, 0.002),
            face + Vec3::Z * 0.006 + turn * Vec3::Y * (DIAL - 0.008 - long * 0.5),
            turn,
        );
    }
    // A pin at either end, against which the hand knocks.
    for t in [0.0, LONG] {
        let turn = Quat::from_rotation_z(-angle(t) - 0.09 * (t - 1.0).signum());
        let foot = face + turn * Vec3::Y * (DIAL - 0.040);
        strokes.rod(foot, foot + Vec3::Z * 0.020, 0.0045, 10);
    }
    works.trinket(strokes, m.iron.with_color_hex(0x14110e), "cutting-strokes");
    let print = plain(PRINT, 0.6, 0.0);
    works.trinket(
        picture(bay, face + Vec3::Z * 0.0065),
        print,
        "cutting-picture",
    );
    let mut drops = Parts::new();
    for at in bay.moments() {
        let turn = Quat::from_rotation_z(-angle(*at));
        drops.bead(
            0.0075,
            face + Vec3::Z * 0.006 + turn * Vec3::Y * (DIAL - 0.042),
            LEVEL,
        );
    }
    let amber = plain(0xff8a1e, 0.2, 0.0).with_emissive(1.6);
    works.trinket(drops, amber, "cutting-marks");
    let mut hand = Parts::new();
    hand.cone(Vec3::Y * -0.03, Vec3::Y * (DIAL - 0.03), 0.004, 0.0015, 8);
    hand.bead(0.009, Vec3::ZERO, LEVEL);
    let red = plain(0xb3271a, 0.35, 0.1);
    works.mover(hand, red, "cutting-hand", face + Vec3::Z * 0.012)
}

/// The colour of the pictures on the dials.
const PRINT: u32 = 0x1f7f8c;

/// The small picture on the dial of `bay`, whose middle is at `face`: what its wheel winds. Somebody dives, the wind
/// blows, and the lifeguard gets a key.
fn picture(bay: Bay, face: Vec3) -> Parts {
    const FLAT: f32 = 0.0016;
    let mut parts = Parts::new();
    let at = |x: f32, y: f32| face + Vec3::new(x, y, 0.0);
    // A line of ink through `points`, each with where it goes along X and along Y.
    let line = |parts: &mut Parts, points: &[(f32, f32)], wide: f32| {
        let on = |k: f32| {
            let last = points.len() - 1;
            let low = ((k * last as f32) as usize).min(last.saturating_sub(1));
            let part = k * last as f32 - low as f32;
            let get = |n: usize| points.get(n).copied().unwrap_or_default();
            let ((a, b), (c, d)) = (get(low), get(low + 1));
            Vec2::new(a + (c - a) * part, b + (d - b) * part)
        };
        let cells = (points.len() as u32 - 1) * 2;
        parts.sheet(cells, 1, |u, v| {
            let along = (on((u + 0.02).min(1.0)) - on((u - 0.02).max(0.0))).normalize_or(Vec2::X);
            let side = Vec2::new(-along.y, along.x) * (wide * (v - 0.5));
            let spot = on(u) + side;
            (at(spot.x, spot.y) + Vec3::Z * 0.0006, [u, v])
        });
    };
    let waves = |parts: &mut Parts, y: f32, half: f32| {
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|k| {
                let x = half * (k as f32 / 12.0 - 1.0);
                (x, y + 0.0055 * (x * TAU / 0.036).sin())
            })
            .collect();
        line(parts, &points, 0.0055);
    };
    match bay {
        Bay::Pool => {
            // Head down, arms first.
            line(&mut parts, &[(-0.034, 0.062), (-0.012, 0.030)], 0.011);
            line(&mut parts, &[(-0.012, 0.032), (0.012, -0.004)], 0.021);
            line(&mut parts, &[(0.010, -0.002), (0.030, -0.030)], 0.008);
            parts.egg(Vec3::new(0.0105, 0.0105, FLAT), at(0.024, -0.008), LEVEL);
            waves(&mut parts, -0.046, 0.050);
            waves(&mut parts, -0.062, 0.034);
        }
        Bay::Deck => {
            // Three gusts, two of which curl over at their end.
            for (y, from, to, curl) in [
                (0.026, -0.058, 0.026, 0.017),
                (0.0, -0.068, 0.054, 0.0),
                (-0.026, -0.050, 0.022, -0.017),
            ] {
                let mut points = vec![(from, y), (to, y)];
                if curl != 0.0 {
                    points.extend((1..=14).map(|k| {
                        let a = k as f32 / 14.0 * 1.45 * PI;
                        let r = curl * (1.0 - 0.25 * k as f32 / 14.0);
                        (to + r.abs() * a.sin(), y + curl - r * a.cos())
                    }));
                }
                line(&mut parts, &points, 0.0075);
            }
        }
        Bay::Tower => {
            // Somebody with both arms up, and the key that comes down to them.
            line(&mut parts, &[(-0.034, -0.068), (-0.029, -0.026)], 0.009);
            line(&mut parts, &[(-0.012, -0.068), (-0.017, -0.026)], 0.009);
            line(&mut parts, &[(-0.023, -0.032), (-0.023, 0.010)], 0.024);
            line(&mut parts, &[(-0.032, 0.004), (-0.043, 0.044)], 0.008);
            line(&mut parts, &[(-0.014, 0.004), (0.006, 0.038)], 0.008);
            parts.egg(Vec3::new(0.0105, 0.0105, FLAT), at(-0.022, 0.024), LEVEL);
            let bow: Vec<(f32, f32)> = (0..=18)
                .map(|k| {
                    let (s, c) = (k as f32 / 18.0 * TAU).sin_cos();
                    (0.036 + 0.014 * s, 0.050 + 0.014 * c)
                })
                .collect();
            line(&mut parts, &bow, 0.0075);
            line(&mut parts, &[(0.036, 0.038), (0.036, -0.014)], 0.0075);
            for y in [-0.010, 0.004] {
                line(&mut parts, &[(0.036, y), (0.050, y)], 0.007);
            }
        }
    }
    parts
}
