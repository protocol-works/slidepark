//! The last door: a plain one, and nothing leads on from here. Whoever has come to it has seen it all:
//! the lights go down ([`Acts::curtain`]), and the game is back where it began.
//!
//! A bare platform for now.

use relic::prelude::*;

use crate::interact::film::{Acts, Facts, Machine, Story};
use crate::portal::Portal;
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Door, Pose, Zone};
use crate::zones::OBSERVATORY;
use crate::zones::platform::{HALF, Platform};

/// Where the door stands.
const DOOR: Vec3 = Vec3::new(0.0, 0.0, -HALF.y + 1.0);
/// Seconds the lights take to go down.
const EBBS: f32 = 2.4;

/// How far it is from over.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum LastDoor {
    /// The door is over there.
    #[default]
    Ahead,
    /// The player has got to it, so many seconds ago.
    Reached(f32),
}

impl Machine for LastDoor {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        *self = Self::default();
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        *self = match *self {
            Self::Ahead if facts.feet.is_some_and(|feet| feet.distance(DOOR) < 1.5) => {
                Self::Reached(0.0)
            }
            Self::Ahead => Self::Ahead,
            Self::Reached(t) => Self::Reached(t + dt),
        };
        acts.curtain = match *self {
            Self::Ahead => 0.0,
            Self::Reached(t) => (t / EBBS).min(1.0),
        };
    }
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut room = Platform::new(ctx, 0xe8dcc0, 0xf0e6d6)?;
    let door = Door::new(DOOR, Vec3::NEG_Z);
    room.door(&door);
    let arrival = Pose::new(Vec3::new(0.0, 0.0, HALF.y - 1.6), 0.0);
    room.way_in(arrival);
    let mut zone = room.finish("Last door", arrival, &Shared::new(LastDoor::default()));
    // Into the observatory, from where the first lap begins.
    let dawn = Pose::facing(Vec3::new(3.0, 0.0, 0.0), Vec3::ZERO);
    let portal = Portal::hang(&mut zone.scene, door, OBSERVATORY, dawn);
    zone.portals.push(portal);
    let eye = Vec3::Y * 1.4;
    zone.script = vec![
        Step::Wait(0.5),
        Step::Shot("arrival"),
        Step::WalkTo(DOOR + Vec3::Z * 3.0),
        Step::LookAt(DOOR + eye),
        Step::Shot("the-door"),
        Step::WalkTo(DOOR + Vec3::new(2.6, 0.0, 2.2)),
        Step::LookAt(DOOR + eye),
        Step::Shot("the-door-aslant"),
        Step::WalkTo(DOOR + Vec3::Z * 1.0),
        Step::Wait(EBBS + 0.5),
    ];
    Ok(zone)
}
