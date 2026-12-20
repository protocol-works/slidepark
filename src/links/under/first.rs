//! The wrong slide: the ride from the observatory on the second lap. It goes on for longer than
//! there is hill, past every colour the park ever had, and then there are windows, and something
//! in the sea behind them that has been going the same way.
//!
//! `first/water.rs` is what the sea out there looks like, and the rest of the directory what is
//! in it: `kelp.rs` the weed, `adrift.rs` dust, fish and light, `whale.rs` the large one.
//! `glass.rs` is the windows.

mod adrift;
pub(super) mod glass;
mod kelp;
mod water;
mod whale;

use relic::prelude::*;

pub(super) use water::BINDINGS_WGSL;

use super::super::Link;
use super::super::rail::Rail;
use super::super::tube::sections;
use super::returns::arrivals;
use super::{CORAL, DRENCHED, Ride, SICKLY, TEAL, build, style};
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Where the rings of colour are, and where the windows, as fractions of the ride.
const RINGS: (f32, f32) = (0.2425, 0.4746);
const GLASS: (f32, f32) = (0.5468, 0.8873);

/// Where the rider looks, in metres from the first window: how far to the left, and up.
const GLANCES: [(f32, f32, f32); 7] = [
    (-4.0, 0.0, 0.0),
    (5.0, 0.16, 0.05),
    (17.0, 0.44, 0.05),
    (28.0, 0.82, 0.0),
    (45.0, 0.86, 0.0),
    (56.0, 0.36, 0.0),
    (64.0, 0.0, 0.0),
];

/// The straight with the windows in it, as the things out there see it.
#[derive(Clone, Copy, Debug)]
struct Gallery {
    /// The middle of the tube at the first window, and the unit ways on and right from there.
    origin: Vec3,
    along: Vec3,
    right: Vec3,
    /// Metres from the first window to the last.
    length: f32,
}

impl Gallery {
    /// The glazed stretch of `rail`: where its sections start, how long each is, and the line.
    fn of(rail: &Rail) -> (Vec<f32>, f32, Self) {
        let (count, step) = sections(rail, &style());
        let starts: Vec<f32> = (0..count)
            .map(|i| i as f32 * step)
            .filter(|from| {
                let at = (from + step * 0.5) / rail.length();
                (GLASS.0..GLASS.1).contains(&at)
            })
            .collect();
        let from = starts.first().copied().unwrap_or_default();
        let to = starts.last().map_or(from, |s| s + step);
        let (origin, end) = (rail.position(from), rail.position(to));
        let along = (end - origin).normalize_or(Vec3::X);
        let right = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let line = Self {
            origin,
            along,
            right,
            length: (end - origin).length(),
        };
        (starts, step, line)
    }

    /// The place `s` metres on from the first window, `right` metres to the side and `up` over
    /// the middle of the tube.
    fn at(&self, s: f32, right: f32, up: f32) -> Vec3 {
        self.origin + self.along * s + self.right * right + Vec3::Y * up
    }
}

/// Puts the sea and everything in it outside the windows.
fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let (starts, step, line) = Gallery::of(rail);
    water::add(scene, rail, &line);
    glass::add(scene, rail, &style(), &starts, step);
    kelp::add(scene, ctx, rail, &line)?;
    adrift::add(scene, &line);
    whale::add(scene, ctx, &line)?;
    arrivals::numbers::paint(scene, ctx, rail)?;
    Ok(None)
}

/// The wrong slide: round and down, and on for longer than there is hill.
pub(in crate::links) fn observatory_to_hall(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| {
                c.arc(9.0, 200.0, 5.0)
                    .straight(20.0, 3.0)
                    .arc(8.0, -190.0, 4.6)
                    .straight(72.0, 7.6)
                    .arc(9.0, 80.0, 2.2)
            },
            // The colours the slides ought to have go by, then the lamps are out and there are
            // windows.
            color: |at| {
                if GLASS.0 <= at && at < GLASS.1 {
                    DRENCHED
                } else {
                    rings(at, RINGS, 64.0)
                }
            },
            made: &[],
            marks: &[
                (RINGS.0 + 0.041, "colours"),
                (GLASS.0 - 0.005, "windows"),
                (GLASS.0 + 0.119, "too-long"),
                (GLASS.0 + 0.222, "still-there"),
                (0.900, "nine-to-go"),
            ],
            open: None,
            glazed: Some(GLASS),
            dress: Some(dress),
        },
    )?;
    let (starts, ..) = Gallery::of(&link.rail);
    let from = starts.first().copied().unwrap_or_default();
    if let Some(bore) = &mut link.bore {
        let gaze: Vec<_> = (GLANCES.iter())
            .map(|&(s, yaw, pitch)| (from + s, yaw, pitch))
            .collect();
        bore.gaze = Vec::leak(gaze);
    }
    Ok(link)
}

/// Rings of the park's colours between `from` and `to`, in turn, with yellow everywhere else.
/// `length` is the length of the ride in sections.
fn rings(at: f32, (from, to): (f32, f32), length: f32) -> u32 {
    if !(from..to).contains(&at) {
        return SICKLY;
    }
    [CORAL, SICKLY, TEAL, SICKLY][((at - from) * length) as usize % 4]
}
