//! The Other Yous: the same room for everybody the player might be, each with a wall of their own for a
//! floor.
//!
//! A bare platform for now.

use relic::prelude::*;

use crate::interact::film::{Acts, Facts, Machine, Story};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Pose, Zone};
use crate::zones::platform::{HALF, Platform, walk_to};

/// What goes on here: nothing yet.
#[derive(Debug, Default)]
struct Yous;

impl Machine for Yous {
    fn reset(&mut self) {}

    fn restore(&mut self, _done: u8, _story: Story) {}

    fn step(&mut self, _dt: f32, _facts: &Facts<'_>, _acts: &mut Acts) {}
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut room = Platform::new(ctx, 0x3c5a52, 0xb8d8c4)?;
    room.way_out(Vec3::new(0.0, 0.0, -HALF.y), Vec3::NEG_Z);
    let arrival = Pose::new(Vec3::new(0.0, 0.0, HALF.y - 1.6), 0.0);
    room.way_in(arrival);
    let mut zone = room.finish("Other Yous", arrival, &Shared::new(Yous));
    zone.script = zone.exits.first().map_or_else(Vec::new, walk_to);
    Ok(zone)
}
