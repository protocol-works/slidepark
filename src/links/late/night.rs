//! Where the last tram comes from: the shed it leaves drives it out into this ride, which begins some seconds in, with
//! the car in the middle of the tunnel (`zones/depot/late/state/leave.rs`). Both places keep to what is said here.

use relic::prelude::*;

use super::{line, passage, rings};
use crate::links::tram::car;
pub(crate) use crate::links::tram::car::loan::{Overhead, Piece};
use crate::zone::{BuildCtx, BuildResult};

/// How many seconds of the ride have gone by when it takes over.
pub(crate) const JOINS: f32 = 3.5;
/// How high the floor of the car is over the rails, and how high the middle of the tunnel.
pub(crate) const FLOOR: f32 = car::FLOOR;
/// How far to the right of the middle of the car the passenger sits, which is where the ride has its rail.
pub(crate) const SEAT: f32 = car::SEAT;
/// Where its ceiling begins over the rails, how high that rises, and half as long as it is.
pub(crate) const SPRING: f32 = car::SPRING;
pub(crate) const RISE: f32 = car::RISE;
pub(crate) const HALF: f32 = car::BULKHEAD;
pub(crate) const OVER: f32 = passage::OVER;
/// How fast the tunnel goes by then, in metres per second.
pub(crate) const PACE: f32 = passage::PACE;
/// How fast it gets on the way, in metres per second.
pub(crate) const FASTEST: f32 = line::CRUISE;
/// Where the conductor stands in the car: to the side of its middle, and along it.
pub(crate) const STAFF: (f32, f32) = (-0.30, -4.62);
/// Seconds until its lamps, which are out when it takes over, are lit again.
const LIT: f32 = 1.1;

/// What is over the heads in it, for a car whose windows end at `closes` over the rails, between walls that are `wide`
/// from its middle, with a cord of `cloth`.
pub(crate) fn overhead(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    from: (f32, f32),
    cloth: StandardMaterial,
) -> BuildResult<Overhead> {
    let ctx = &mut BuildCtx { assets: ctx.assets, dir: "links" };
    let [cord, eyes] = rings::strung();
    car::loan::build(scene, ctx, from, (cord, eyes, cloth))
}

/// How high its rails are where its floor is at `floor`.
pub(crate) fn under(floor: f32) -> f32 {
    floor - FLOOR
}

/// How far row `row` of the windows is ahead of the middle of the car when the ride takes over.
pub(crate) fn row(row: usize) -> f32 {
    passage::row(row, JOINS)
}

/// How fast the car goes then.
#[cfg(test)]
pub(crate) fn pace() -> f32 {
    let clock = line::Clock::of(line::seat(), &super::spec());
    let far = |t: f32| clock.progress(t) * line::seat().length();
    (far(JOINS + 0.25) - far(JOINS - 0.25)) / 0.5
}

/// How bright the lamps of the car are after `ride` seconds, of what they would be.
pub(super) fn lamps(ride: f32) -> f32 {
    if ride < JOINS - 0.25 {
        return 1.0;
    }
    crate::links::meshkit::smooth(JOINS + 0.05, JOINS + LIT, ride)
}
