//! The rowing boat that comes through the wall of the plunge room.

use relic::prelude::*;

use super::kit::{Frame, Sheet, sweep};
use super::wrong::BOAT;
use super::{Baths, ROOM_C};
use crate::interact::kit::Parts;

/// Length of the boat in front of the wall.
const BOW: f32 = 2.0;

/// A point of the hull `s` metres out from the wall and `q` of the way from keel to gunwale, on
/// the side `side`, relative to the middle of the boat at the wall.
fn hull(s: f32, q: f32, side: f32, inset: f32) -> Vec3 {
    let k = (s / BOW).clamp(-0.1, 1.0);
    let beam = 0.52 * (1.0 - k.max(0.0).powf(2.4)).max(0.0).powf(0.72);
    let keel = -0.30 + 0.34 * k.max(0.0).powf(3.2);
    let sheer = 0.24 + 0.20 * k.max(0.0).powi(2);
    let wide = (q * std::f32::consts::FRAC_PI_2).sin().powf(0.8);
    let y = keel + (sheer - keel) * q.powf(1.45);
    let x = (beam * wide - inset).max(0.0);
    Vec3::new(side * x, y + inset * 0.6 * (1.0 - q), s)
}

/// Adds the boat, half of it on this side of the wall.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    const STRAKES: u32 = 6;
    const RINGS: u32 = 26;
    const LAP: f32 = 0.02;
    let frame = Frame::wall_x(-ROOM_C.0, 1.0);
    let (u, v) = BOAT.centre;
    let place = |p: Vec3| frame.at(u + p.x, v + p.y, p.z);
    let along = |i: u32| {
        let t = i as f32 / RINGS as f32;
        -0.04 + (BOW + 0.04) * (1.0 - (1.0 - t) * (1.0 - t) * (1.0 - 0.35 * t))
    };
    let (mut outside, mut inside) = (Sheet::new(), Sheet::new());
    let mut shade = [Sheet::new(), Sheet::new()];
    let mut rivets = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for plank in 0..STRAKES {
            // Each plank laps over the one below and stands proud of it by its own thickness,
            // until they run out flush into the stem.
            let proud = |i: u32| LAP * ((BOW - along(i)) / 0.3).clamp(0.0, 1.0);
            let skin = |i: u32, t: f32, inset: f32| {
                let q = (plank as f32 + t) / STRAKES as f32;
                place(hull(along(i), q, side, inset - proud(i) * (1.0 - t)))
            };
            let normal = |i: u32, t: f32, inset: f32| {
                let (a, b) = (
                    skin((i + 1).min(RINGS), t, inset) - skin(i.saturating_sub(1), t, inset),
                    skin(i, (t + 0.1).min(1.0), inset) - skin(i, (t - 0.1).max(0.0), inset),
                );
                let n = a.cross(b) * side;
                let out = frame.u * side - frame.v * 0.4;
                let n = if n.dot(out) < 0.0 { -n } else { n };
                n.normalize_or(out.normalize_or(Vec3::X))
            };
            // Along the plank, each cut from another part of the picture.
            let uv = |i: u32, t: f32| {
                let cut = plank as f32 * 0.37 + side * 0.21;
                Vec2::new(along(i) + cut, t * 0.115 + cut * 1.7)
            };
            outside.grid(RINGS, 3, |i, j| {
                let t = j as f32 / 3.0;
                (skin(i, t, 0.0), normal(i, t, 0.0), uv(i, t))
            });
            // The lower edge of the plank.
            outside.grid(RINGS, 1, |i, j| {
                let inset = if j == 0 { 0.0 } else { proud(i) + 0.001 };
                (skin(i, 0.0, inset), -frame.v, uv(i, 0.0))
            });
            // The shade under the lap of the next, in two steps.
            if plank + 1 < STRAKES {
                for (k, strip) in shade.iter_mut().enumerate() {
                    let from = 0.80 + 0.11 * k as f32;
                    strip.grid(RINGS, 1, |i, j| {
                        let t = if j == 0 { from } else { 1.0 };
                        let lift = -0.0012 - 0.0008 * k as f32;
                        (skin(i, t, lift), normal(i, t, 0.0), uv(i, t))
                    });
                }
            }
            // Copper rivets through the lap, a hand apart.
            for i in 1..15_u32 {
                let s = i as f32 * 0.13;
                let q = (plank as f32 + 0.16) / STRAKES as f32;
                if s > BOW - 0.12 || plank == 0 {
                    continue;
                }
                let e = 0.01;
                let at = place(hull(s, q, side, -LAP * 0.84));
                let way = place(hull(s + e, q, side, -LAP * 0.84)) - at;
                let up = place(hull(s, q + e, side, -LAP * 0.84)) - at;
                let n = way.cross(up) * side;
                let n = if n.dot(frame.u * side) < 0.0 { -n } else { n };
                rivets.turned(
                    &[(0.0055, -0.002), (0.0045, 0.0012), (0.0, 0.0022)],
                    7,
                    at,
                    Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y)),
                );
            }
            inside.grid(RINGS, 2, |i, j| {
                let t = j as f32 / 2.0;
                (skin(i, t, 0.026), -normal(i, t, 0.026), uv(i, t))
            });
        }
    }
    // Gunwale, stem, ribs and a thwart.
    let mut rail = Sheet::new();
    let mut timber = Parts::new();
    let path: Vec<Vec3> = (0..=RINGS)
        .map(|i| hull(along(i), 1.0, -1.0, 0.0))
        .chain((0..RINGS).rev().map(|i| hull(along(i), 1.0, 1.0, 0.0)))
        .map(place)
        .collect();
    let mut flat = path.clone();
    flat.dedup_by(|a, b| (*a - *b).length() < 0.004);
    let bar = [
        (-0.016, -0.034),
        (-0.022, -0.028),
        (-0.022, 0.006),
        (-0.016, 0.012),
        (0.028, 0.012),
        (0.034, 0.006),
        (0.034, -0.012),
    ];
    let sides: Vec<(f32, f32)> = bar.iter().rev().map(|(a, b)| (-*a, *b)).collect();
    sweep(&mut rail, &flat, false, Vec3::Y, &sides);
    let stem: Vec<Vec3> = (0..=10)
        .map(|k| {
            let q = k as f32 / 10.0;
            place(Vec3::new(
                0.0,
                -0.02 + (0.50 + 0.02) * q,
                BOW - 0.02 + 0.05 * (q * 3.0).sin() * (1.0 - q),
            ))
        })
        .collect();
    timber.strap(&stem, frame.u, 0.05, 0.075);
    timber.block(
        Vec3::new(0.075, 0.06, 0.05),
        0.012,
        place(Vec3::new(0.0, 0.50, BOW - 0.01)),
        Quat::IDENTITY,
    );
    let keel: Vec<Vec3> = (0..=12)
        .map(|k| {
            let s = -0.04 + (BOW + 0.02) * k as f32 / 12.0;
            place(hull(s, 0.0, 1.0, 0.0) - Vec3::Y * 0.02)
        })
        .collect();
    timber.strap(&keel, frame.u, 0.045, 0.06);
    for k in 0..5 {
        let s = 0.16 + 0.34 * k as f32;
        let rib: Vec<Vec3> = (-8_i32..=8)
            .map(|j| {
                place(hull(
                    s,
                    j.unsigned_abs() as f32 / 8.0,
                    j.signum() as f32,
                    0.036,
                ))
            })
            .collect();
        timber.strap(&rib, frame.n, 0.03, 0.016);
    }
    let seat = hull(0.62, 0.72, 1.0, 0.03);
    timber.block(
        Vec3::new(0.22, 0.026, seat.x * 2.0),
        0.006,
        place(Vec3::new(0.0, seat.y, 0.62)),
        Quat::IDENTITY,
    );
    // A ring in the stem with an end of rope through it.
    let eye = place(Vec3::new(0.0, 0.36, BOW + 0.065));
    let mut iron = Parts::new();
    iron.ring(eye - Vec3::Y * 0.035, frame.u, 0.034, 0.0055);
    let mut rope = Parts::new();
    rope.bent(
        &[
            eye + Vec3::new(0.0, -0.07, 0.03),
            eye + Vec3::new(0.012, -0.072, 0.0),
            eye + Vec3::new(0.016, -0.16, -0.03),
            eye + Vec3::new(0.02, -0.42, -0.02),
            eye + Vec3::new(0.0, -0.62, -0.03),
        ],
        0.0085,
        10,
    );
    let (stuff, steel) = (baths.stuff, baths.mats.steel);
    // The planks are thin shells; what stops the light is a core between them.
    let mut core = Sheet::new();
    for side in [-1.0_f32, 1.0] {
        for face in [-1.0_f32, 1.0] {
            core.grid(RINGS, 12, |i, j| {
                let q = j as f32 / 12.0;
                let p = place(hull(along(i), q, side, 0.013));
                let out = (frame.u * side - frame.v * (1.2 - q)).normalize_or(frame.u);
                (p, out * face, Vec2::ZERO)
            });
        }
    }
    for mesh in core.finish() {
        baths.fitting(
            "boat-core",
            mesh,
            stuff.matt(0x3a2c1e).with_double_sided(true),
        );
    }
    let planks = baths.mats.hull;
    for mesh in outside.finish() {
        let node = baths.fitting("boat", mesh, planks);
        baths.no_shadow(node);
    }
    for (sheet, dark) in shade.into_iter().zip([0.62, 0.34]) {
        let mut paint = planks;
        paint.color = paint.color.map(|c| c * dark);
        for mesh in sheet.finish() {
            let node = baths.fitting("boat-laps", mesh, paint);
            baths.no_shadow(node);
        }
    }
    let copper = stuff.metal(0x7c5a3c, 0.5).with_metallic(0.6);
    let node = baths.fitting("boat-rivets", rivets.mesh(), copper);
    baths.no_shadow(node);
    for mesh in inside.finish() {
        let node = baths.fitting(
            "boat-inside",
            mesh,
            stuff.timber(0x8d6a44).with_double_sided(true),
        );
        baths.no_shadow(node);
    }
    for mesh in rail.finish() {
        baths.fitting(
            "boat-gunwale",
            mesh,
            stuff.timber(0x5d3a22).with_double_sided(true),
        );
    }
    baths.fitting("boat-timber", timber.mesh(), stuff.timber(0x6b4527));
    baths.fitting("boat-ring", iron.mesh(), steel);
    baths.fitting("boat-rope", rope.mesh(), stuff.matt(0xa08a64));
    let (a, b) = (
        place(Vec3::new(-0.45, -0.32, 0.0)),
        place(Vec3::new(0.45, 0.35, BOW * 0.72)),
    );
    baths.solid(a.min(b), a.max(b));
    let (a, b) = (
        place(Vec3::new(-0.2, -0.25, BOW * 0.7)),
        place(Vec3::new(0.2, 0.42, BOW + 0.05)),
    );
    baths.solid(a.min(b), a.max(b));
}
