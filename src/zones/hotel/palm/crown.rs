//! What grows on a palm: fronds as cards where nobody comes near, fronds with every leaflet where
//! somebody does, and the shaggy place they come out of, with its bunch of nuts.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::fall::smooth;
use super::super::kit::hash;
use super::super::nut;
use crate::interact::kit::Parts;

/// A frond that leaves `root` along `way`, arching over by its own weight.
fn frond(parts: &mut Parts, root: Vec3, way: Vec3, long: f32, droop: f32, twist: f32) {
    let flat = way.with_y(0.0).normalize_or(Vec3::X);
    let rise = way.y;
    let side = flat.cross(Vec3::Y);
    let spine = |v: f32| {
        let out = long * (v - 0.10 * v * v);
        root + flat * out + Vec3::Y * (rise * long * v - droop * long * v * v)
    };
    for half in [-1.0_f32, 1.0] {
        parts.sheet(1, 9, |u, v| {
            // Both halves hang down from the rib like a tent.
            let lean = half * (0.45 + 0.3 * v) + twist * v;
            let across = side * lean.cos() * half - Vec3::Y * (half * lean.sin());
            let edge = if half > 0.0 { u } else { 1.0 - u };
            let at = spine(v) + across * (0.30 * long.sqrt() * edge);
            (at, [0.5 + half * 0.5 * edge, 1.0 - v])
        });
    }
}

/// The crown of a palm at `at`, of cards: `count` fronds of about `long` metres.
pub fn crown(parts: &mut Parts, at: Vec3, count: u32, long: f32, salt: u32) {
    for k in 0..count {
        let h = |s: u32| hash(k, s + salt);
        // The golden angle: no two over each other.
        let a = k as f32 * 2.399_963 + h(1) * 0.3;
        let level = k as f32 / count as f32;
        let way = Vec3::new(a.cos(), 1.35 - 1.5 * level, a.sin());
        frond(
            parts,
            at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.08,
            way,
            long * (0.8 + 0.35 * h(2)),
            0.55 + 0.35 * (1.0 - level),
            (h(3) - 0.5) * 0.7,
        );
    }
}

/// A crown with every leaflet.
pub struct Plume<'a> {
    pub count: u32,
    /// How long a frond is, and how many leaflets it has on either side.
    pub long: f32,
    pub leaflets: u32,
    pub salt: u32,
    /// Those that point this way stand up and leave the view of what lies below them.
    pub free: Vec3,
    /// How far there is room in a direction.
    pub room: &'a dyn Fn(Vec3) -> f32,
}

/// Its fronds, out of `at`: they go up, arch over and hang, the older the lower.
pub fn plume(parts: &mut Parts, at: Vec3, own: &Plume<'_>) {
    let scale = own.long / 1.9;
    for k in 0..own.count {
        let h = |s: u32| hash(k, own.salt + s);
        let a = k as f32 * 2.399_963 + h(1) * 0.35;
        let level = k as f32 / own.count as f32;
        let flat = Vec3::new(a.cos(), 0.0, a.sin());
        let held = smooth((flat.dot(own.free) - 0.1) / 0.5);
        let long = own.long * (0.88 + 0.28 * h(2)) * (1.0 - 0.3 * held);
        // Whatever comes to a wall goes up along it.
        let out = ((own.room)(flat) / (0.88 * long)).min(1.0);
        let rise = 1.5 - 1.35 * level + held * (0.55 + 1.2 * level) + 0.8 * (1.0 - out);
        let droop = (0.85 + 0.55 * level) * (1.0 - 0.5 * held);
        let swerve = flat.cross(Vec3::Y) * ((h(4) - 0.5) * 0.35 * long);
        let rib = |t: f32| {
            at + flat * (0.05 * scale + out * long * (t - 0.12 * t * t))
                + swerve * (t * t)
                + Vec3::Y * long * (rise * t - (rise * 0.45 + droop) * t * t)
        };
        parts.sheet(7, 12, |u, t| {
            let ahead = (rib(t + 0.02) - rib(t - 0.02)).normalize_or(flat);
            let across = flat.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = across.cross(ahead);
            let turn = -u * TAU;
            let thick = 0.021 * scale * (1.02 - t).powf(1.2);
            // Broader than high, as they are where they hold on.
            let wide = thick * (1.0 + 0.9 * (1.0 - t * 5.0).max(0.0));
            let ring = across * (turn.cos() * wide) + up * (turn.sin() * thick);
            (rib(t) + ring, [0.1 + 0.25 * u, 0.16 + 0.55 * t])
        });
        let side = flat.cross(Vec3::Y);
        let roll = (h(5) - 0.5) * 0.9;
        for j in 0..own.leaflets {
            let t = 0.16 + 0.83 * j as f32 / (own.leaflets - 1) as f32;
            let root = rib(t);
            let ahead = (rib((t + 0.02).min(1.0)) - rib(t - 0.02)).normalize_or(flat);
            let up = side.cross(ahead);
            // Longest in the middle; the last ones point ahead.
            let size = (0.13 + 0.47 * (t * PI).sin().max(0.0).powf(0.65)) * own.long * 0.42;
            for half in [-1.0_f32, 1.0] {
                let odd = hash(j + 60 * k, own.salt + if half > 0.0 { 60 } else { 61 });
                // The wind has had some of them.
                if odd > 0.96 {
                    continue;
                }
                let lift = 0.32 - 0.45 * odd + half * roll;
                let way = (side * half * (1.0 - 0.5 * t)
                    + ahead * (0.42 + 0.65 * t + 0.2 * (odd - 0.5))
                    + up * lift)
                    .normalize_or(side);
                let blade = (ahead - way * ahead.dot(way)).normalize_or(ahead);
                let keel = way.cross(blade) * half;
                let size = size * (0.82 + 0.3 * odd);
                parts.sheet(2, 4, |u, v| {
                    let across = (u - 0.5) * 2.0;
                    let wide =
                        0.0135 * scale.sqrt() * (1.0 - v).powf(0.55) * (0.45 + 2.2 * v).min(1.0);
                    let sag = Vec3::Y * (size * v * v * (0.42 + 0.7 * odd));
                    // Folded along its rib, and more so near the stalk.
                    let fold = keel * (across.abs() * wide * (0.75 - 0.4 * v));
                    let p = root + way * (size * v) - sag + blade * (across * wide) + fold;
                    (p, [u, 0.04 + 0.95 * v])
                });
            }
        }
    }
}

/// Where the fronds come from, `foot` its lower end and `along` its way: coir, and the stubs of the
/// fronds of other years all round it.
pub fn boots(parts: &mut Parts, foot: Vec3, along: Quat, high: f32) {
    parts.turned(
        &[
            (0.12, -0.14),
            (0.165, -0.05),
            (0.175, high * 0.35),
            (0.15, high * 0.75),
            (0.09, high),
            (0.03, high * 1.15),
        ],
        26,
        foot,
        along,
    );
    let count = 46_u32;
    for k in 0..count {
        let h = |s: u32| hash(k, 1800 + s);
        let a = k as f32 * 2.399_963;
        let level = k as f32 / count as f32;
        let y = -0.12 + (high * 0.85 + 0.12) * level;
        let r = 0.155 * (1.0 - 0.35 * smooth((level - 0.5) / 0.5));
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let root = foot + along * (way * r + Vec3::Y * (y - 0.03));
        let out = 0.045 + 0.05 * h(1);
        let end = root + along * (way * out + Vec3::Y * (0.085 + 0.06 * h(2)));
        // Broad and flat where it holds on to the trunk, cut off at the other end.
        parts.cone(root, end, 0.036, 0.019, 7).cone(
            end,
            end + (end - root) * 0.03,
            0.019,
            0.012,
            7,
        );
    }
    // Coir that has come loose.
    for k in 0..90_u32 {
        let h = |s: u32| hash(k, 1900 + s);
        let a = h(1) * TAU;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let root = foot + along * (way * 0.17 + Vec3::Y * (high * 0.9 * h(2) - 0.08));
        let end = root + way * (0.03 + 0.05 * h(3)) - Vec3::Y * (0.05 + 0.12 * h(4));
        parts.cone(root, end, 0.0016, 0.0004, 3);
    }
}

/// A bunch of nuts that hangs from `foot` on the side of `front`: green stalks into `stalks`, and
/// the nuts into `nuts`.
pub fn bunch(stalks: &mut Parts, nuts: &mut Parts, foot: Vec3, front: Vec3) {
    let side = front.cross(Vec3::Y);
    let places = [
        (-1.15_f32, 0.25_f32, -0.12_f32),
        (-0.62, 0.36, -0.08),
        (-0.05, 0.29, -0.13),
        (0.5, 0.35, -0.12),
        (1.1, 0.27, -0.13),
        (-0.85, 0.24, 0.03),
        (0.3, 0.25, 0.02),
    ];
    for (k, (turn, out, high)) in places.into_iter().enumerate() {
        let way = front * turn.cos() + side * turn.sin();
        let at = foot + way * out + Vec3::Y * high;
        let k = k as u32;
        let tilt = Quat::from_rotation_y(hash(k, 1960) * TAU)
            * Quat::from_rotation_x((hash(k, 1961) - 0.5) * 0.9 + PI);
        nut::shell(nuts, at, tilt, 22);
        let top = at + Vec3::Y * (nut::NUT * 0.9);
        stalks.bent(
            &[
                foot + way * 0.1 + Vec3::Y * 0.12,
                foot + way * (out * 0.8) + Vec3::Y * (0.17 + 0.03 * hash(k, 1962)),
                top,
            ],
            0.011,
            7,
        );
        // The little cap every one of them hangs by.
        stalks.egg(
            Vec3::new(0.03, 0.012, 0.03),
            top - Vec3::Y * 0.004,
            Quat::IDENTITY,
        );
    }
}
