//! The balustrade of the gallery, whole as in 1936 and as the palm has left it.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::kit::{Kind, Set, Skin, When, hash};
use super::super::plan::{EDGE, GALLERY, GAP, WIDE};
use super::super::slab::Slab;

/// What is left of the balustrade where the trunk came over it: stumps, a rail that ends in
/// splinters, and what it pushed out of its way.
pub(super) fn broken(set: &mut Set) {
    let z = EDGE + 0.03;
    let world = Mat4::from_translation(Vec3::new(0.0, GALLERY, z));
    let mut place = set.at(world, Kind::Prop, When::Today);
    let (a, b) = (GAP.1, WIDE);
    let baluster = |low: f32, high: f32| -> Vec<(f32, f32)> {
        BALUSTER
            .into_iter()
            .filter(|(_, y)| (low..=high).contains(y))
            .collect()
    };
    place.of(Skin::Marble, |p| {
        for (from, to, tip) in [(a, 5.98_f32, 0.0_f32), (6.86, b, 0.0), (6.02, 6.3, -0.16)] {
            p.slab(
                Vec3::new(to - from, 0.1, 0.2),
                0.012,
                Vec3::new((from + to) * 0.5, 0.05 + 0.4 * tip, tip),
                Quat::from_rotation_x(tip * 2.2),
            );
        }
        // One still stands, one leans on the trunk, two are stumps and two lie about.
        let whole = baluster(0.0, 1.0);
        let mut stump = baluster(0.0, 0.3);
        // Broken off, not cut off.
        stump.extend([(0.045, 0.285), (0.024, 0.30), (0.001, 0.275)]);
        let mut top = vec![(0.001, 0.36), (0.04, 0.33)];
        top.extend(baluster(0.3, 1.0));
        for (profile, at, turn) in [
            (&whole, Vec3::new(5.76, 0.0, 0.0), Quat::IDENTITY),
            (
                &whole,
                Vec3::new(5.97, 0.02, 0.01),
                Quat::from_rotation_z(0.22) * Quat::from_rotation_x(0.1),
            ),
            (&stump, Vec3::new(6.88, 0.0, 0.0), Quat::IDENTITY),
            (
                &stump,
                Vec3::new(7.06, 0.0, 0.0),
                Quat::from_rotation_y(1.0),
            ),
            (
                &top,
                Vec3::new(5.35, 0.06, 0.62),
                Quat::from_rotation_y(0.6) * Quat::from_rotation_x(1.53),
            ),
        ] {
            p.turned(profile, 12, at, turn);
        }
        for k in 0..16_u32 {
            let h = |s: u32| hash(k, 610 + s);
            p.slab(
                Vec3::new(0.03 + 0.05 * h(1), 0.02 + 0.03 * h(2), 0.03 + 0.05 * h(3)),
                0.006,
                Vec3::new(5.1 + 0.75 * h(4), 0.018, 0.2 + 0.75 * h(5)),
                Quat::from_rotation_y(h(6) * PI),
            );
        }
    });
    place.of(Skin::Wood, |p| {
        // The rail lifted off its balusters by what grew under it.
        let lift = Quat::from_rotation_z(0.16) * Quat::from_rotation_y(-0.07);
        let from = Vec3::new(a, 0.93, 0.0);
        let mut end = from;
        for (long, high) in [(0.42_f32, 0.09_f32), (0.12, 0.06), (0.1, 0.035)] {
            let to = end + lift * Vec3::X * long;
            p.slab(
                Vec3::new(long + 0.01, high, 0.17 * (0.4 + high * 6.6)),
                0.012,
                (end + to) * 0.5 - lift * Vec3::Y * (0.045 - high * 0.5),
                lift,
            );
            end = to;
        }
        for k in 0..7_u32 {
            let h = |s: u32| hash(k, 640 + s);
            let root = end + lift * Vec3::new(-0.12, 0.03 * (h(1) - 0.7), 0.13 * (h(2) - 0.5));
            let tip = root + lift * Vec3::new(0.12 + 0.14 * h(3), 0.05 * (h(4) - 0.3), 0.0);
            p.cone(root, tip, 0.011, 0.001, 4);
        }
        // And the other end of it, pushed against the wall.
        p.slab(
            Vec3::new(0.4, 0.09, 0.16),
            0.012,
            Vec3::new(b - 0.17, 0.98, -0.02),
            Quat::from_rotation_z(-0.3) * Quat::from_rotation_y(0.15),
        );
    });
}

/// A baluster, as radius and height.
const BALUSTER: [(f32, f32); 12] = [
    (0.055, 0.1),
    (0.055, 0.15),
    (0.036, 0.18),
    (0.05, 0.26),
    (0.066, 0.38),
    (0.055, 0.5),
    (0.03, 0.66),
    (0.04, 0.72),
    (0.032, 0.76),
    (0.055, 0.82),
    (0.055, 0.88),
    (0.001, 0.882),
];

/// A length of balustrade along the edge of the gallery.
pub fn balustrade(set: &mut Set, when: When, a: f32, b: f32) {
    let z = EDGE + 0.03;
    let world = Mat4::from_translation(Vec3::new(0.0, GALLERY, z));
    let mut place = set.at(world, Kind::Prop, when);
    let middle = (a + b) * 0.5;
    place.of(Skin::Marble, |parts| {
        parts.slab(
            Vec3::new(b - a, 0.1, 0.2),
            0.02,
            Vec3::new(middle, 0.05, 0.0),
            Quat::IDENTITY,
        );
        let count = ((b - a) / 0.27).round().max(1.0);
        for k in 0..count as u32 {
            let x = a + (k as f32 + 0.5) * (b - a) / count;
            parts.turned(&BALUSTER, 12, Vec3::new(x, 0.0, 0.0), Quat::IDENTITY);
        }
    });
    place.of(Skin::Wood, |parts| {
        parts
            .slab(
                Vec3::new(b - a, 0.09, 0.17),
                0.04,
                Vec3::new(middle, 0.94, 0.0),
                Quat::IDENTITY,
            )
            .slab(
                Vec3::new(b - a, 0.03, 0.11),
                0.01,
                Vec3::new(middle, 0.885, 0.0),
                Quat::IDENTITY,
            );
    });
}
