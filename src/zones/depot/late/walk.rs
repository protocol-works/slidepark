//! How the last evening is played for the pictures and the tests: the things of today, the queue of 1988, the board of
//! 1936, and then the way out. The first time round the walk sees the shed go from its floor; for any later one it takes
//! the conductor at his word and sees it from the car.

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::queue::{self, CONDUCTOR, DOOR_Z, LIFEGUARD, LISTENER, Queue};
use super::state::{self, BALL, CAP, PHONES, SHADES, SKY, STRIP};
use super::{booth, lost};
use crate::script::Step;
use crate::zone::Visit;

/// The way of somebody who knows: the things of today, the queue of 1988, the board of 1936.
pub fn revisit(visit: &Visit) -> Vec<Step> {
    let step = TRACKS[1] - tram::HALF_WID;
    if visit.lit.is_none() {
        // Nobody waits here on any other lap: to the tram, and in.
        return vec![
            Step::Wait(0.6),
            Step::WalkTo(Vec3::new(0.8, 0.0, 8.6)),
            Step::WalkTo(Vec3::new(1.2, 0.0, -3.0)),
            Step::WalkTo(Vec3::new(-0.2, 0.0, -6.4)),
            Step::WalkTo(Vec3::new(0.9, 0.0, DOOR_Z + 0.6)),
            Step::WalkTo(Vec3::new(step - 0.9, 0.0, DOOR_Z)),
            Step::LookAt(Vec3::new(TRACKS[1] + 0.5, 1.7, DOOR_Z - 2.6)),
            Step::Shot("again"),
            Step::WalkTo(Vec3::new(TRACKS[1] - 0.3, 0.0, DOOR_Z)),
        ];
    }
    let people = Queue::default();
    let chest = |who: usize| people.all[who].head() - Vec3::Y * 0.3;
    let beside = |who: usize| people.all[who].manner.feet() + Vec3::X * -1.15;
    let gate = Vec3::new(step, 1.5, DOOR_Z);
    let aisle = [Vec3::new(0.6, 0.0, 8.6), Vec3::new(-0.8, 0.0, -3.0)];
    let shelf = lost::BEFORE;
    let mut steps = vec![
        Step::Wait(0.6),
        Step::Shot("late"),
        // The first thing the goggles show is who waits here.
        Step::Goggles,
        Step::Wait(1.2),
        Step::Shot("late-queue"),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.6),
        // Today: the shelf at the end of the queue, and what lies on it.
        Step::WalkTo(Vec3::new(1.4, 0.0, 7.6)),
        Step::LookAt(lost::TOP + Vec3::Y * 0.4),
        Step::Wait(0.3),
        Step::Shot("late-lost"),
        Step::WalkTo(shelf + Vec3::Z * 0.35),
        Step::LookAt(lost::TOP + Vec3::new(0.0, 0.02, 0.0)),
        Step::Wait(0.3),
        Step::Shot("late-shelf"),
        Step::WalkTo(shelf),
        Step::LookAtItem(PHONES),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(0.6, 0.0, 5.2)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::LookAt(Vec3::new(2.3, 1.3, -7.0)),
        Step::Shot("late-gate"),
        // 1988: everybody is there.
        Step::Goggles,
        Step::Wait(1.0),
        Step::LookAt(people.all[LIFEGUARD].head() - Vec3::Y * 0.5),
        Step::Wait(0.3),
        Step::Shot("late-sun"),
        Step::WalkTo(Vec3::new(0.9, 0.0, 5.6)),
        Step::LookAt(people.all[LIFEGUARD].head() - Vec3::Y * 0.35),
        Step::Shot("late-lifeguard"),
        Step::WalkTo(beside(LISTENER)),
        Step::LookAt(chest(LISTENER)),
        Step::Shot("late-walkman"),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("late-headphones"),
        Step::LookAt(people.all[CONDUCTOR].head() - Vec3::Y * 0.1),
        Step::Wait(1.0),
        Step::Shot("late-conductor"),
    ];
    // While they wait: the ball, the boombox and the photo booth.
    let by_the_box = booth::BOX.with_y(0.0) + Vec3::new(-1.1, 0.0, 0.5);
    let by_the_wall = Vec3::new(4.3, 0.0, 5.35);
    let dancer = people.all[queue::DANCER].manner.feet();
    steps.extend([
        Step::WalkTo(Vec3::new(0.9, 0.0, 5.6)),
        Step::WalkTo(aisle[0]),
        Step::WalkTo(Vec3::new(4.6, 0.0, 9.2)),
        Step::LookAtItem(BALL),
        Step::Interact,
        Step::Wait(0.3),
        Step::Shot("late-toy"),
        Step::WalkTo(aisle[0]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(Vec3::new(-0.9, 0.0, -1.2)),
        Step::LookAt(people.all[queue::FIRST + 6].head()),
        Step::Throw,
        Step::Film {
            name: "late-ball",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.4),
        Step::Shot("late-ball"),
        Step::Wait(3.0),
        // Past the shelf, to the wall.
        Step::WalkTo(Vec3::new(0.9, 0.0, 5.35)),
        Step::WalkTo(by_the_wall),
        Step::WalkTo(by_the_box),
        Step::LookAt(booth::BOX),
        Step::Interact,
        // Back again, at those who hear it.
        Step::WalkTo(by_the_wall),
        Step::WalkTo(Vec3::new(0.95, 0.0, 5.35)),
        Step::LookAt(Vec3::new(1.75, 1.0, -1.0)),
        Step::Wait(0.4),
        Step::Shot("late-music"),
        Step::WalkTo(by_the_wall),
        Step::WalkTo(by_the_box),
        Step::LookAt(booth::BOX),
        Step::Interact,
        Step::WalkTo(by_the_wall),
        Step::WalkTo(Vec3::new(0.9, 0.0, 5.35)),
        Step::WalkTo(dancer - Vec3::X * 2.4),
        Step::LookAt(dancer + Vec3::Y * 0.9),
        Step::Film {
            name: "late-spin",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.0),
        Step::Shot("late-spin"),
        Step::WalkTo(aisle[0]),
        Step::WalkTo(Vec3::new(4.9, 0.0, 11.5)),
        Step::LookAt(booth::BUTTON),
        Step::Interact,
        Step::Wait(2.8),
        Step::Shot("late-booth"),
        Step::Wait(6.0),
        Step::LookAtItem(STRIP),
        Step::Wait(0.3),
        Step::Shot("late-strip"),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("late-photo"),
        Step::Wait(2.2),
        Step::Drop,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(4.7, 0.0, 12.3)),
        Step::WalkTo(Vec3::new(4.7, 0.0, 14.3)),
        Step::LookAt(Vec3::new(6.95, 1.55, 16.6)),
        Step::Wait(0.3),
        Step::Shot("late-office"),
        Step::WalkTo(Vec3::new(4.7, 0.0, 12.3)),
        Step::WalkTo(aisle[0]),
    ]);
    // Back to today for the other two.
    steps.extend([
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::WalkTo(aisle[0]),
        Step::WalkTo(shelf),
        Step::LookAtItem(SHADES),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(0.7, 0.0, 5.4)),
        Step::Goggles,
        Step::Wait(1.1),
        Step::LookAt(people.all[LIFEGUARD].head() + Vec3::Y * 0.12),
        Step::Wait(0.2),
        Step::Throw,
        Step::Wait(1.8),
        Step::Shot("late-sunglasses"),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::WalkTo(Vec3::new(-2.2, 0.0, 5.5)),
        Step::LookAtItem(CAP),
        Step::Wait(0.2),
        Step::Shot("late-cap"),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(Vec3::new(-0.7, 0.0, -1.4)),
        Step::Goggles,
        Step::Wait(1.1),
        Step::LookAt(chest(CONDUCTOR)),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("late-capped"),
        Step::WalkTo(aisle[1]),
        Step::WalkTo(Vec3::new(-1.3, 0.0, -4.4)),
        Step::LookAt(gate),
        Step::Wait(3.05),
        Step::Shot("late-boarding"),
        // 1936: the only thing in the shed that says where to.
        Step::Goggles,
        Step::Wait(0.6),
        // From behind the camera, which looks at it too.
        Step::WalkTo(Vec3::new(0.8, 0.0, -9.7)),
        Step::LookAt(Vec3::new(-1.3, 1.9, -16.5)),
        Step::Wait(0.4),
        Step::Shot("late-stage"),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -15.3)),
        Step::LookAtItem(SKY),
        Step::Wait(0.3),
        Step::Shot("late-sky"),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -6.0)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.6),
        Step::LookAt(state::NOSE - Vec3::Y * 0.2),
        Step::Shot("late-bracket"),
        Step::WalkTo(Vec3::new(1.9, 0.0, -5.3)),
        Step::LookAt(state::NOSE),
        Step::Interact,
    ]);
    steps.extend(if visit.lit == Some(0) { from_the_floor() } else { from_the_car() });
    steps
}

/// The end of the evening for somebody who stays outside until the step is down.
fn from_the_floor() -> Vec<Step> {
    vec![
        // From where it all comes together: the rails out of the floor, the car, and the way out.
        Step::WalkTo(Vec3::new(-0.6, 0.0, -5.5)),
        Step::LookAt(Vec3::new(-0.4, 2.9, -20.0)),
        // The conductor asks everybody in first; the car lets go at about 3.6 seconds.
        Step::Wait(2.2),
        Step::Shot("late-asks"),
        Step::Wait(3.0),
        Step::Shot("late-rise-2"),
        Step::Wait(3.0),
        Step::Shot("late-rise-5"),
        Step::Wait(3.0),
        Step::Shot("late-rise-8"),
        Step::Wait(3.0),
        Step::Shot("late-rise-11"),
        // Back into the shed, whose roof has begun to go.
        Step::LookAt(Vec3::new(0.6, 6.0, 20.0)),
        Step::Wait(2.6),
        Step::Shot("late-rise-14"),
        Step::LookAt(Vec3::new(-0.4, 4.4, -20.0)),
        Step::Wait(5.4),
        Step::Shot("late-rise-20"),
        Step::WalkTo(Vec3::new(-1.0, 0.0, -10.4)),
        Step::LookAt(Vec3::new(TRACKS[0], 3.4, -20.6)),
        Step::Wait(0.4),
        Step::Shot("late-rails"),
        Step::WalkTo(Vec3::new(-1.0, 0.0, -15.5)),
        Step::LookAt(Vec3::new(2.4, 2.8, -4.0)),
        Step::Wait(0.4),
        Step::Shot("late-hangs"),
        Step::Wait(9.0),
        Step::LookAt(Vec3::new(-1.6, 3.4, 8.0)),
        Step::Wait(0.4),
        Step::Shot("late-35"),
        Step::WalkTo(Vec3::new(-0.9, 0.0, DOOR_Z)),
        Step::LookAt(Vec3::new(TRACKS[1], 2.7, DOOR_Z)),
        Step::Shot("late-aboard"),
        Step::WalkTo(Vec3::new(TRACKS[1], 0.0, DOOR_Z)),
        Step::WalkTo(Vec3::new(TRACKS[1] + 0.05, 0.0, TRAM_Z + 1.1)),
        // The conductor has further to go from where he stands between the doors.
        Step::Wait(1.6),
    ]
    .into_iter()
    .chain(driven_off())
    .collect()
}

/// Whoever is in has nothing more to do: ahead, back at the shed, and ahead again until the ride has taken over.
fn driven_off() -> Vec<Step> {
    let ahead = Vec3::new(TRACKS[1] - 2.0, 3.6, -90.0);
    let mut steps = vec![Step::LookAt(ahead)];
    for name in ["late-leaves-1", "late-leaves-2", "late-leaves-3"] {
        steps.extend([Step::Wait(2.4), Step::Shot(name)]);
    }
    steps.extend([
        Step::LookAt(Vec3::new(-7.0, 1.0, -9.0)),
        Step::Wait(0.4),
        Step::Shot("late-falls"),
        Step::LookAt(ahead),
    ]);
    for name in ["late-leaves-4", "late-leaves-5", "late-leaves-6", "late-leaves-7"] {
        steps.extend([Step::Wait(1.5), Step::Shot(name)]);
    }
    // For as long as it takes.
    steps.push(Step::Wait(12.0));
    steps
}

/// And for somebody who gets in when they are asked to.
fn from_the_car() -> Vec<Step> {
    let ahead = Vec3::new(TRACKS[1] - 0.9, 3.4, -21.0);
    let seat = Vec3::new(TRACKS[1] + 0.05, 0.0, TRAM_Z + 1.1);
    vec![
        Step::WalkTo(Vec3::new(0.7, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(0.9, 0.0, DOOR_Z + 0.2)),
        Step::WalkTo(Vec3::new(TRACKS[1], 0.0, DOOR_Z)),
        Step::WalkTo(seat),
        Step::LookAt(ahead),
        Step::Shot("late-in"),
        Step::Wait(1.6),
        Step::Shot("late-in-2"),
        Step::Wait(3.0),
        Step::Shot("late-in-5"),
        Step::Wait(3.0),
        Step::Shot("late-in-8"),
        // Out on the left, where everybody looks.
        Step::LookAt(Vec3::new(-6.0, 4.4, TRAM_Z - 1.6)),
        Step::Wait(1.8),
        Step::Shot("late-in-11"),
        // Up, where the roof of the car was.
        Step::LookAt(Vec3::new(TRACKS[1] - 0.2, 9.5, TRAM_Z - 1.2)),
        Step::Wait(1.8),
        Step::Shot("late-in-14"),
        // And back at the shed.
        Step::LookAt(Vec3::new(0.6, 4.6, 10.0)),
        Step::Wait(1.8),
        Step::Shot("late-in-17"),
        Step::LookAt(ahead + Vec3::Y * 1.4),
        Step::Wait(1.8),
        Step::Shot("late-in-20"),
        Step::Wait(3.0),
        Step::Shot("late-in-24"),
    ]
    .into_iter()
    .chain(driven_off())
    .collect()
}
