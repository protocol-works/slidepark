//! The hats.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::tailor::Grain;
use super::{Detail, Hat};
use crate::interact::kit::Parts;

/// A hat whose brim lies in the plane of its origin, and its band.
pub(super) fn hat_of(kind: Hat, detail: Detail) -> (Parts, Parts) {
    let (mut hat, mut band) = (Parts::new(), Parts::new());
    let sides = Grain::of(detail).hat;
    let plain = detail == Detail::Plain;
    // Radius and height, from the inside of the crown out over the brim to the top.
    let (profile, round, tall): (&[(f32, f32)], f32, f32) = match kind {
        Hat::Bowler => (
            &[
                (0.088, 0.004),
                (0.128, 0.004),
                (0.144, 0.016),
                (0.146, 0.024),
                (0.128, 0.014),
                (0.096, 0.012),
                (0.095, 0.05),
                (0.092, 0.085),
                (0.077, 0.115),
                (0.045, 0.131),
                (0.001, 0.135),
            ],
            0.097,
            0.034,
        ),
        Hat::Top => (
            &[
                (0.088, 0.002),
                (0.132, 0.004),
                (0.148, 0.018),
                (0.149, 0.024),
                (0.130, 0.012),
                (0.093, 0.010),
                (0.089, 0.07),
                (0.092, 0.15),
                (0.099, 0.176),
                (0.094, 0.182),
                (0.001, 0.180),
            ],
            0.094,
            0.042,
        ),
        Hat::Trilby => (
            &[
                (0.090, 0.004),
                (0.136, -0.004),
                (0.154, 0.004),
                (0.153, 0.010),
                (0.128, 0.008),
                (0.097, 0.012),
                (0.093, 0.06),
                (0.084, 0.106),
                (0.062, 0.118),
                (0.030, 0.104),
                (0.001, 0.098),
            ],
            0.098,
            0.038,
        ),
        Hat::Cloche => (
            &[
                (0.098, -0.030),
                (0.112, -0.034),
                (0.118, -0.024),
                (0.112, 0.006),
                (0.106, 0.040),
                (0.094, 0.080),
                (0.070, 0.108),
                (0.036, 0.120),
                (0.001, 0.122),
            ],
            0.113,
            0.030,
        ),
        Hat::Boater => (
            &[
                (0.088, 0.002),
                (0.146, 0.004),
                (0.150, 0.008),
                (0.146, 0.012),
                (0.093, 0.012),
                (0.091, 0.030),
                (0.092, 0.066),
                (0.086, 0.071),
                (0.001, 0.069),
            ],
            0.094,
            0.034,
        ),
    };
    // From far off a hat is its brim and its crown: every other ring of it.
    let coarse: Vec<(f32, f32)> = (profile.iter().enumerate())
        .filter(|(k, _)| k % 2 == 1 || *k == 0 || k + 1 == profile.len())
        .map(|(_, ring)| *ring)
        .collect();
    let softened = if detail == Detail::Fine {
        softer(profile)
    } else {
        Vec::new()
    };
    let profile = match detail {
        Detail::Plain => &coarse,
        Detail::Middle => profile,
        Detail::Fine => &softened,
    };
    hat.turned(profile, sides, Vec3::ZERO, Quat::IDENTITY);
    // Its inside, seen from below.
    let steps = if plain { 2_u8 } else { 7 };
    let inside: Vec<(f32, f32)> = (0..=steps)
        .map(|k| {
            let a = f32::from(k) / f32::from(steps) * PI * 0.5;
            (0.0885 * a.cos().max(0.01), 0.004 + 0.1 * a.sin())
        })
        .collect();
    band.turned(&inside, sides.min(16), Vec3::ZERO, Quat::IDENTITY);
    band.turned(
        &[
            (round, tall - 0.016),
            (round + 0.003, tall - 0.014),
            (round + 0.002, tall + 0.014),
            (round - 0.002, tall + 0.016),
        ],
        sides,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    if kind == Hat::Cloche && !plain {
        for petal in 0..5_u8 {
            let a = f32::from(petal) / 5.0 * TAU;
            band.egg(
                Vec3::new(0.008, 0.02, 0.014),
                Vec3::new(0.118, tall + 0.02 * a.sin(), 0.02 * a.cos()),
                Quat::from_rotation_x(-a),
            );
        }
    }
    (hat, band)
}

/// The same profile with a point more wherever it only bends a little: felt has no corners.
fn softer(profile: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let at = |k: usize| Vec2::from(profile[k.min(profile.len() - 1)]);
    let straight = |k: usize| {
        let (a, b, c) = (at(k.saturating_sub(1)), at(k), at(k + 1));
        (b - a)
            .normalize_or(Vec2::X)
            .dot((c - b).normalize_or(Vec2::X))
            > 0.55
    };
    let mut points = Vec::with_capacity(profile.len() * 2);
    for k in 0..profile.len() {
        points.push(profile[k]);
        if k > 0 && k + 2 < profile.len() && straight(k) && straight(k + 1) {
            let mid = (at(k) + at(k + 1)) * 0.5625 - (at(k - 1) + at(k + 2)) * 0.0625;
            points.push((mid.x.max(0.001), mid.y));
        }
    }
    points
}
