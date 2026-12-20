//! The last ride, and the way home: a street at the bottom of the sea goes by outside long
//! windows, and then the sea goes down past them. What is left of the ride crosses it in the open,
//! in the evening, between lamps that stand in the water, towards a glass roof that does too.
//!
//! `home/evening.rs` is the sea and the sky, and how high the one stands under the other;
//! `home/street.rs` is what stands and floats in it; `home/tube.rs` is how the tube takes the
//! light.

mod evening;
mod street;
mod tube;

use relic::prelude::*;

use super::super::Link;
use super::super::rail::Rail;
use super::super::tube::sections;
use super::{CORAL, DRENCHED, Ride, SICKLY, TEAL, build, style};
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Where the windows are and where there is no roof, as fractions of the ride.
const GLASS: (f32, f32) = (0.2314, 0.5296);
const OPEN: (f32, f32) = (0.5296, 0.7235);
/// How far round the last bend turns, in degrees, to the left, and its radius in metres.
const LAST_BEND: (f32, f32) = (100.0, 9.0);
/// The straight between the bends: length and fall in metres. It is the gentlest of them all.
const STRAIGHT: (f32, f32) = (84.0, 3.1);
/// Speed lost per second per metre per second: the water under the open trough carries one on.
const GLIDES: f32 = 0.042;

/// Where the rider looks, in metres from the first window: how far to the left, and up.
const GLANCES: [(f32, f32, f32); 9] = [
    (-4.0, 0.0, 0.0),
    (5.0, 0.42, 0.16),
    (13.0, 0.66, 0.10),
    (27.0, 0.60, 0.02),
    (37.0, 0.08, 0.02),
    (45.0, 0.0, 0.03),
    (52.0, -0.46, 0.04),
    (59.0, -0.30, 0.03),
    (65.0, 0.05, 0.0),
];

/// The straight, as everything out there sees it.
#[derive(Clone, Copy, Debug)]
struct Passage {
    /// The middle of the tube at the first window, and the unit ways on and right from there.
    origin: Vec3,
    along: Vec3,
    right: Vec3,
    /// Metres from the first window to the last, and to where the last bend starts.
    glass: f32,
    bend: f32,
    /// How far along the ride the first window is.
    from: f32,
}

impl Passage {
    /// The straight of `rail`, and where each glazed section of it starts and how long it is.
    fn of(rail: &Rail) -> (Vec<f32>, f32, Self) {
        let (count, step) = sections(rail, &style());
        let starts: Vec<f32> = (0..count)
            .map(|i| i as f32 * step)
            .filter(|from| (GLASS.0..GLASS.1).contains(&((from + step * 0.5) / rail.length())))
            .collect();
        let from = starts.first().copied().unwrap_or_default();
        let to = starts.last().map_or(from, |s| s + step);
        let origin = rail.position(from);
        let along = (rail.position(to) - origin).normalize_or(Vec3::X);
        // The bend has started where the way on is three degrees off the straight.
        let level = |v: Vec3| v.with_y(0.0).normalize_or(Vec3::X);
        let bend = (from as u32..rail.length() as u32)
            .map(|s| s as f32)
            .find(|s| *s > to && level(rail.tangent(*s)).dot(level(along)) < 0.9986)
            .unwrap_or(to);
        let line = Self {
            origin,
            along,
            right: along.cross(Vec3::Y).normalize_or(Vec3::Z),
            glass: to - from,
            bend: bend - from,
            from,
        };
        (starts, step, line)
    }

    /// The place `s` metres on from the first window and `right` metres to the side, at height `y`.
    fn at(&self, s: f32, right: f32, y: f32) -> Vec3 {
        (self.origin + self.along * s + self.right * right).with_y(y)
    }

    /// How far on from the first window `at` is.
    fn on(&self, at: Vec3) -> f32 {
        (at - self.origin).dot(self.along)
    }
}

/// Puts the sea, the evening and the street outside.
fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let (starts, step, line) = Passage::of(rail);
    evening::add(scene, rail, &line);
    evening::glaze(scene, rail, &line, &starts, step);
    tube::light(scene, rail, &line);
    street::add(scene, ctx, rail, &line)?;
    Ok(None)
}

/// From the hall back to the park.
pub(in crate::links) fn hall_to_greenhouse(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| {
                c.arc(9.0, 100.0, 2.4).straight(STRAIGHT.0, STRAIGHT.1).arc(
                    LAST_BEND.1,
                    -LAST_BEND.0,
                    3.4,
                )
            },
            // The yellow gives way to the park's own colours: teal as far as the sea, and over it
            // the coral this slide should have been all along.
            color: |at| match at {
                _ if at < 0.125 => SICKLY,
                _ if at < GLASS.0 => TEAL,
                _ if at < GLASS.1 => DRENCHED,
                _ => CORAL,
            },
            made: &[],
            marks: &[
                (GLASS.0 + 0.021, "the-street"),
                (GLASS.0 + 0.1355, "the-sea-goes-down"),
                (OPEN.0 + 0.01, "evening"),
                (OPEN.0 + 0.125, "the-right-colour"),
            ],
            open: Some(OPEN),
            glazed: Some(GLASS),
            dress: Some(dress),
        },
    )?;
    link.ride.drag = GLIDES;
    let (starts, ..) = Passage::of(&link.rail);
    let from = starts.first().copied().unwrap_or_default();
    if let Some(bore) = &mut link.bore {
        let gaze: Vec<_> = (GLANCES.iter())
            .map(|&(s, yaw, pitch)| (from + s, yaw, pitch))
            .collect();
        bore.gaze = Vec::leak(gaze);
    }
    Ok(link)
}
