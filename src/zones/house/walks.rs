//! The scripted player's evenings at the picture house: one walk for every visit.

use relic::prelude::*;

use super::{corn, premiere, props, rig, state, visits};
use crate::script::Step;
use crate::zone::Visit;

/// Down from the stage.
const DOWN: [Vec3; 3] = [
    Vec3::new(-1.6, 1.1, -7.3),
    Vec3::new(-4.1, 1.1, -6.75),
    Vec3::new(-4.2, 0.0, -4.85),
];
/// Where the door is on the screen.
pub(super) const DOOR_IN_FILM: Vec3 = Vec3::new(-0.6, 3.35, -10.25);

/// From the arrival to the open door and back to the stage.
pub(super) fn solve() -> Vec<Step> {
    let down = DOWN;
    let at_dish = Vec3::new(-2.4, 0.0, -4.75);
    let at_door = Vec3::new(-5.55, 0.0, -5.2);
    let hold_ball = Vec3::new(-0.6, 0.2, -4.9);
    let mut steps = vec![Step::Goggles, Step::Wait(1.2), Step::Shot("film-arrival")];
    steps.push(Step::Goggles);
    steps.extend(down.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(Vec3::new(-1.7, 0.0, -4.75)),
        Step::LookAt(hold_ball),
        Step::Interact,
        Step::Wait(0.5),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Shot("ball-in-film"),
        // The popcorn first: it is nearer, and it is popcorn.
        Step::WalkTo(Vec3::new(1.9, 0.0, -4.75)),
        Step::LookAt(corn::FOCUS),
        Step::Shot("popcorn"),
        Step::Film {
            name: "corn",
            frames: 8,
            every: 0.12,
        },
        // The ball in the hand is near enough: it all comes down.
        Step::WalkTo(Vec3::new(3.7, 0.0, -4.75)),
        Step::LookAt(corn::FOCUS),
        Step::Wait(1.6),
        Step::Shot("popcorn-down"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
        Step::WalkTo(Vec3::new(0.35, 0.0, -2.3)),
        Step::LookAt(Vec3::new(2.2, 0.4, -2.35)),
        Step::Wait(1.2),
        Step::Shot("meadow"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
        Step::WalkTo(at_dish),
        Step::LookAt(rig::DISH),
        Step::Interact,
        Step::Wait(1.6),
        Step::WalkTo(Vec3::new(-0.9, 0.0, -4.6)),
        Step::LookAt(rig::BAGS.lerp(rig::DOOR, 0.5)),
        Step::Shot("dish"),
        Step::WalkTo(at_dish),
        Step::LookAt(rig::DISH),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(rig::BAGS),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("bags-real"),
        // Today gives the ball its colour back.
        Step::Goggles,
        Step::Wait(0.8),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(at_door),
        Step::LookAt(rig::DOOR),
        Step::Wait(0.8),
        Step::Shot("door-warm"),
        Step::Interact,
        Step::Wait(2.2),
        Step::Shot("door-open"),
        Step::Drop,
        Step::WalkTo(down[2]),
        Step::WalkTo(down[1]),
        Step::WalkTo(down[0]),
        Step::WalkTo(Vec3::new(2.1, 1.1, -8.45)),
    ]);
    steps
}

/// The later visits.
pub(super) fn revisit(visit: &Visit) -> Vec<Step> {
    match visit.reels {
        1 => fetch_the_door(),
        2 => throw_to_them(),
        3 => opening_night(),
        _ => Vec::new(),
    }
}

/// From the arrival with a reel to the hoist at the back, with a look around on the way.
fn feed_the_hoist() -> Vec<Step> {
    vec![
        Step::Wait(2.6),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-out"),
        Step::WalkToItem(state::REEL),
        Step::LookAtItem(state::REEL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(DOWN[0]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
        Step::WalkTo(Vec3::new(1.1, 1.5, 9.6)),
        Step::LookAt(visits::TRAY),
        Step::Shot("hoist"),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("hoist-up"),
        Step::Wait(1.8),
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
        Step::LookAt(Vec3::new(0.0, 2.9, -10.0)),
        Step::Wait(0.6),
        Step::Shot("house"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
    ]
}

/// The second visit: the door that is only in the film.
fn fetch_the_door() -> Vec<Step> {
    let mut steps = feed_the_hoist();
    steps.extend([
        Step::WalkTo(Vec3::new(-1.9, 0.0, -4.95)),
        Step::LookAtItem(state::PROGRAMME),
        Step::Shot("programme"),
        Step::Interact,
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(-0.4, 0.0, -4.6)),
        Step::LookAt(DOOR_IN_FILM),
        Step::Wait(0.4),
        Step::Shot("door-in-film"),
        Step::Interact,
        Step::Wait(0.9),
        Step::Shot("door-in-hand"),
        Step::WalkTo(Vec3::new(-4.9, 0.0, -5.2)),
        Step::LookAt(props::HOOK),
        Step::Wait(0.3),
        Step::Shot("bare-wall"),
        Step::Interact,
        Step::Film {
            name: "door-grows",
            frames: 8,
            every: 0.2,
        },
        Step::Wait(3.6),
        Step::Shot("door-hung"),
    ]);
    steps.extend(leave());
    steps
}

/// The third visit: an audience in front of the door.
fn throw_to_them() -> Vec<Step> {
    let mut steps = feed_the_hoist();
    steps.extend([
        Step::WalkTo(Vec3::new(-2.2, 0.0, -4.8)),
        Step::LookAt(rig::DOOR + Vec3::Y * 0.6),
        Step::Shot("audience"),
        // The ball lies about in today.
        Step::Goggles,
        Step::Wait(0.8),
        Step::WalkToItem(state::BALL),
        Step::LookAtItem(state::BALL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(0.8),
        Step::WalkTo(Vec3::new(-2.6, 0.0, -4.85)),
        Step::LookAt(Vec3::new(-5.2, 2.5, -5.1)),
        Step::Throw,
        Step::Film {
            name: "passed-along",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.9),
        Step::Shot("passed-along"),
        Step::Wait(4.4),
        Step::LookAt(rig::DOOR),
        Step::Shot("made-room"),
        Step::Wait(1.6),
        Step::Shot("door-real"),
    ]);
    steps.extend(leave());
    steps
}

/// The last visit: a full house.
fn opening_night() -> Vec<Step> {
    // The reel falls out into the year that is on show: today, where it is looked for.
    let mut steps = vec![
        Step::Wait(3.4),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(Vec3::new(-0.6, 1.1, -7.0)),
        Step::LookAt(Vec3::new(0.0, 1.5, 6.0)),
        Step::Shot("sold-out"),
        Step::Goggles,
    ];
    steps.extend(feed_the_hoist());
    steps.truncate(steps.len() - 1);
    steps.extend([
        Step::Film {
            name: "colour-comes",
            frames: 12,
            every: 0.8,
        },
        Step::Wait(10.5),
        Step::Shot("in-colour"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(Vec3::new(-0.6, 1.1, -7.0)),
        Step::LookAt(Vec3::new(0.0, 1.6, 6.0)),
        Step::Wait(0.6),
        Step::Shot("ovation"),
        Step::LookAt(Vec3::new(-0.3, 1.1, -5.9)),
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(0.0, 1.5, 0.0)),
        Step::Film {
            name: "bow",
            frames: 8,
            every: 0.45,
        },
        Step::Wait(3.8),
        Step::Shot("behind-you"),
        Step::LookAt(premiere::BALL_IN_FILM - Vec3::Y * 0.7),
        Step::Film {
            name: "iris",
            frames: 8,
            every: 0.55,
        },
        Step::Wait(5.0),
    ]);
    steps
}

/// Through the open door.
fn leave() -> [Step; 2] {
    [
        Step::WalkTo(Vec3::new(-5.4, 0.0, -5.2)),
        Step::WalkTo(Vec3::new(-8.4, 0.0, rig::DOOR.z)),
    ]
}

pub(super) fn script(exit: Vec3) -> Vec<Step> {
    vec![
        Step::WalkTo(Vec3::new(-1.6, 1.1, -7.3)),
        Step::WalkTo(Vec3::new(-4.1, 1.1, -6.75)),
        Step::WalkTo(Vec3::new(-4.2, 0.0, -4.85)),
        Step::WalkTo(Vec3::new(-5.4, 0.0, -5.2)),
        Step::WalkTo(exit),
    ]
}
