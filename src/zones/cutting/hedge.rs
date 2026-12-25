//! The hedge round the picture, clipped this morning. Nobody gets through it, but the pool does.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::mats::Works;
use super::plan::DEEP;
use super::take::{self, ARM};
use crate::interact::kit::Parts;
use crate::zone::Collider;
use crate::zones::cinema::{hash, shash};

/// How high it is: over the lawn that rises behind it.
const HIGH: f32 = 2.3;
/// Half of how wide it is, and how far its shoulders are clipped.
const HALF: f32 = 0.45;
const SHOULDER: f32 = 0.10;
/// From where to where along X the slide goes over it.
const SLIDE: (f32, f32) = (5.0, 7.0);
/// How much of a hedge a repeat of its leaves shows, in metres.
const LEAVES: f32 = 0.9;

/// What it looks like from its end, from the foot in front over the top to the foot behind: how far to
/// the front, how high, and how far round that is, for one so `high` with its foot at `foot`.
fn round(foot: f32, high: f32) -> [(f32, f32, f32); 15] {
    let mut points = [
        (0.70, 0.0),
        (0.90, 0.10),
        (1.00, 0.30),
        (1.00, 0.50),
        (0.985, 0.72),
        (0.97, 0.90),
        (0.965, 1.0),
        (0.0, 1.0),
        (-0.965, 1.0),
        (-0.97, 0.90),
        (-0.985, 0.72),
        (-1.00, 0.50),
        (-1.00, 0.30),
        (-0.90, 0.10),
        (-0.70, 0.0),
    ]
    .map(|(out, up): (f32, f32)| (out * HALF, foot + (high - foot) * up, 0.0));
    for k in [6, 8] {
        points[k].0 -= SHOULDER * points[k].0.signum();
    }
    for k in [5, 9] {
        points[k].1 = high - SHOULDER;
    }
    for k in 1..points.len() {
        let by = Vec2::new(points[k].0 - points[k - 1].0, points[k].1 - points[k - 1].1);
        points[k].2 = points[k - 1].2 + by.length();
    }
    points
}

/// Builds it from `left` to `right`, and forward to the wall at both ends.
pub fn build(works: &mut Works<'_>, left: f32, right: f32) {
    let mut own = Hedge::default();
    let back = DEEP - 0.35;
    let line = |a: f32, b: f32| (Vec3::new(a, 0.0, back), Vec3::new(b, 0.0, back));
    let (from, to) = (ARM.0.x - 0.12, ARM.1.x + 0.12);
    // Over the water it is clipped short from below.
    for ((a, b), foot, high) in [
        (line(left - 0.75, from), 0.0, HIGH),
        (line(from, to), 0.34, HIGH),
        // Under the slide as well, which goes over it.
        (line(to, right + 0.95), 0.0, HIGH),
        (
            (
                Vec3::new(left - 0.3, 0.0, 0.0),
                Vec3::new(left - 0.3, 0.0, back),
            ),
            0.0,
            HIGH + 0.1,
        ),
        (
            (
                Vec3::new(right + 0.5, 0.0, back),
                Vec3::new(right + 0.5, 0.0, 0.0),
            ),
            0.0,
            HIGH + 0.1,
        ),
    ] {
        own.run(a, b, foot, high);
        // Nobody leaps over it either, but where the slide goes over it that is open.
        let (low, high) = (a.min(b), a.max(b));
        let under = low.x < SLIDE.0 && high.x > SLIDE.1;
        let pieces = if under {
            [
                Some((low, high.with_x(SLIDE.0 - 0.40), 9.0)),
                Some((low.with_x(SLIDE.0), high.with_x(SLIDE.1), 4.0)),
                Some((low.with_x(SLIDE.1 + 0.40), high, 9.0)),
            ]
        } else {
            [Some((low, high, 9.0)), None, None]
        };
        let deep = if foot > 0.0 { take::DEEP } else { 0.0 };
        for (low, high, tall) in pieces.into_iter().flatten() {
            works.solids.push(Collider::aabb(
                low - Vec3::new(0.40, deep, 0.40),
                high + Vec3::new(0.40, tall, 0.40),
            ));
        }
    }
    let m = works.m;
    works.fix(own.body, m.leaves, "cutting-hedge");
    let sprigs = works.trinket(own.sprigs, m.sprigs, "cutting-bushes");
    works.unshaded(sprigs);
    works.fix(own.earth, m.grass.with_color_hex(0xf0dcb4), "cutting-kerb");
}

/// All there is of it.
#[derive(Default)]
struct Hedge {
    body: Parts,
    sprigs: Parts,
    earth: Parts,
}

impl Hedge {
    /// A straight piece of it with its front to the right of the way from `a` to `b`.
    fn run(&mut self, a: Vec3, b: Vec3, foot: f32, high: f32) {
        let along = (b - a).normalize_or(Vec3::X);
        let out = along.cross(Vec3::Y);
        let long = a.distance(b);
        let shape = round(foot, high);
        // `k` counts the points of its outline, and what is between two of them is there too, so that every
        // side of it is lit as what it is.
        let point = |s: f32, k: f32| {
            let low = (k.max(0.0) as usize).min(shape.len() - 2);
            let ((a0, b0, c0), (a1, b1, c1)) = (shape[low], shape[low + 1]);
            let part = (k - low as f32).clamp(0.0, 1.0);
            let (off, up, round) = (
                a0 + (a1 - a0) * part,
                b0 + (b1 - b0) * part,
                c0 + (c1 - c0) * part,
            );
            // Uneven as leaves are, and not at the ends, where the next piece begins.
            let at = a.x + a.z + along.x * s + along.z * s;
            let ends = (s.min(long - s) / 0.4).clamp(0.0, 1.0);
            let bulge = 0.030 * (at * 2.3 + round).sin() + 0.022 * (at * 5.1 + round * 3.0).sin();
            let off = off + bulge * ends * off.signum() * (off.abs() / HALF);
            let up = up + bulge * 0.7 * ends * (up / high);
            (
                a + along * s + out * off + Vec3::Y * up,
                [at / LEAVES, round / LEAVES],
            )
        };
        let cells = (long * 3.0).ceil().max(2.0) as u32;
        let rows = shape.len() - 1;
        self.body
            .sheet(cells, rows as u32, |u, v| point(long * u, v * rows as f32));
        // Its two ends, or the sun would shine in there and out at the other side.
        for end in [false, true] {
            self.body.sheet(2, 7, |u, v| {
                let u = if end { u } else { 1.0 - u };
                let s = if end { long } else { 0.0 };
                let (front, back) = (point(s, 7.0 * v).0, point(s, 14.0 - 7.0 * v).0);
                let at = front.lerp(back, u);
                (at, [2.0 * HALF * u / LEAVES, at.y / LEAVES])
            });
        }
        if foot > 0.0 {
            // Its lower side, over the water.
            self.body.sheet(cells, 1, |u, v| {
                let ((front, uv), (back, _)) =
                    (point(long * (1.0 - u), 0.0), point(long * (1.0 - u), 14.0));
                (front.lerp(back, v), [uv[0], uv[1] + v * 0.6])
            });
        } else {
            // Earth along the foot of it.
            self.earth.sheet(cells, 4, |u, v| {
                let s = long * u;
                let off = 0.62 - 0.35 * v;
                let at = a + along * s + out * off;
                (
                    at.with_y(0.006 + 0.05 * (v * 1.4).min(1.0)),
                    super::mats::ground(at.x, at.z),
                )
            });
        }
        // Sprigs that have grown since, along the shoulders, here and there out of its front, and all over its
        // top, on which one looks down from the deck.
        let count = (long / 0.10) as u32;
        let over = (long * 9.0) as u32;
        for k in 0..over {
            let id = k + 5000 + ((a.x * 7.0 + a.z * 13.0).abs() * 11.0) as u32;
            let s = (k as f32 + hash(id, 3)) / over as f32 * long;
            let at = out * ((HALF - 0.12) * shash(id, 5)) + Vec3::Y * (high + 0.02);
            let size = 0.18 + 0.12 * hash(id, 4);
            // They lie, each a little to a side of its own.
            let turn = Quat::from_rotation_y(TAU * hash(id, 6))
                * Quat::from_rotation_x(0.35 * shash(id, 8) - 1.1);
            let kind = (hash(id, 9) * 3.99).floor();
            self.sprigs.card(
                a + along * s + at,
                turn * Vec3::X * size,
                turn * Vec3::Y * size,
                [kind * 0.25, 0.0, kind * 0.25 + 0.25, 1.0],
            );
        }
        for k in 0..count {
            let id = k + ((a.x * 7.0 + a.z * 13.0).abs() * 11.0) as u32;
            let s = (k as f32 + hash(id, 3)) / count as f32 * long;
            let (at, size) = if k % 2 == 0 {
                let side = if k % 4 == 0 { 1.0 } else { -1.0 };
                let at = out * (side * (HALF - 0.07)) + Vec3::Y * (high - 0.01);
                (at, 0.20 + 0.14 * hash(id, 4))
            } else {
                let up = foot + 0.12 + (high - foot - 0.3) * hash(id, 5);
                (
                    out * (HALF - 0.01) + Vec3::Y * up,
                    0.20 + 0.14 * hash(id, 4),
                )
            };
            let turn = Quat::from_axis_angle(out, shash(id, 6) * 1.3)
                * Quat::from_axis_angle(Vec3::Y, shash(id, 8) * 0.8);
            let kind = (hash(id, 9) * 3.99).floor();
            self.sprigs.card(
                a + along * s + at,
                turn * -along * size,
                turn * Vec3::Y * size,
                [kind * 0.25, 0.0, kind * 0.25 + 0.25, 1.0],
            );
        }
    }
}
