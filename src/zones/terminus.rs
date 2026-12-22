//! Terminus: the tram's last stop, on a cloud, which the player comes back to after every room of the
//! last lap. Its ways out are one mouth, moved and turned, so that every ride can be laid at all of
//! them; [`crate::route::Route::opens`] says which of them is open. One gets here by the tram's door the
//! first time, and by slide after that.
//!
//! A bare platform for now.

use relic::prelude::*;

use crate::interact::film::{Acts, Facts, Machine, Story};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Door, Exit, Pose, Visit, Zone};
use crate::zones::platform::{HALF, Platform, walk_to};

/// Where the ways out stand on the floor and which way they lead: to the Deep Sky, the Cutting Room, the
/// Other Yous and the last door.
const WAYS_OUT: [(Vec3, Vec3); 4] = [
    (Vec3::new(-4.5, 0.0, -HALF.y), Vec3::NEG_Z),
    (Vec3::new(4.5, 0.0, -HALF.y), Vec3::NEG_Z),
    (Vec3::new(HALF.x, 0.0, -1.0), Vec3::X),
    (Vec3::new(-HALF.x, 0.0, -1.0), Vec3::NEG_X),
];
/// Where the diamond is found.
const DIAMOND: Vec3 = Vec3::new(-3.0, 0.0, 3.2);

/// What goes on here: whoever comes near the diamond has it.
#[derive(Debug, Default)]
struct Terminus;

impl Machine for Terminus {
    fn reset(&mut self) {}

    fn restore(&mut self, _done: u8, _story: Story) {}

    fn step(&mut self, _dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let near = |feet: Vec3| feet.distance(DIAMOND) < 1.4;
        acts.diamond = facts.feet.is_some_and(near);
    }
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut room = Platform::new(ctx, 0xb7a6c8, 0xe6dcd2)?;
    for (at, ahead) in WAYS_OUT {
        room.way_out(at, ahead);
    }
    let arrival = Pose::facing(Vec3::new(3.0, 0.0, HALF.y - 1.6), Vec3::ZERO);
    let arrival = Pose::new(arrival.position, 0.0);
    room.way_in(arrival);
    let door = Door::new(Vec3::new(-3.0, 0.0, HALF.y - 0.6), Vec3::NEG_Z);
    room.door(&door);
    room.post(DIAMOND + Vec3::new(-1.0, 0.0, 0.0));
    let mut zone = room.finish("Terminus", arrival, &Shared::new(Terminus));
    zone.door_in = Some(door);
    zone.script = zone.exits.first().map_or_else(Vec::new, first_visit);
    zone.revisit = Some(revisit);
    Ok(zone)
}

/// The first visit: the diamond, and what it shows.
fn first_visit(exit: &Exit) -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(0.5),
        Step::Shot("off-the-tram"),
        Step::WalkTo(DIAMOND),
        Step::Wait(1.2),
        Step::Shot("beside"),
        Step::Goggles,
        Step::Wait(1.2),
    ];
    steps.extend(walk_to(exit));
    steps
}

/// The later ones, each to the next way out.
fn revisit(visit: &Visit) -> Vec<Step> {
    let lit = visit.lit.unwrap_or(0);
    let Some((at, ahead)) = WAYS_OUT.get(usize::from(lit)) else {
        return Vec::new();
    };
    let exit = Exit::new(*at + Vec3::Y * 1.12, *ahead, 0.0);
    match lit {
        0 => first_visit(&exit),
        1 | 2 => walk_to(&exit),
        // The last one is taken with the diamond on.
        _ => [Step::Wait(1.0), Step::Goggles, Step::Wait(1.0)]
            .into_iter()
            .chain(walk_to(&exit))
            .collect(),
    }
}
