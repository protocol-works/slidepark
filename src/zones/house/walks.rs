//! The scripted player's evenings at the picture house: one walk for every visit.

use relic::prelude::*;

use super::{cord, corn, premiere, props, rig, state, visits};
use crate::script::Step;
use crate::zone::Visit;

/// Down from the stage.
const DOWN: [Vec3; 3] = [
    Vec3::new(-1.6, 1.1, -7.3),
    Vec3::new(-4.1, 1.1, -6.75),
    Vec3::new(-4.2, 0.0, -4.85),
];
/// Where the door is on the screen.
pub(super) const DOOR_IN_FILM: Vec3 = Vec3::new(0.0, 3.55, -10.25);

/// From the arrival to the open door and back to the stage.
pub(super) fn solve() -> Vec<Step> {
    let down = DOWN;
    let at_dish = Vec3::new(-2.4, 0.0, -4.75);
    let at_door = Vec3::new(-5.55, 0.0, -5.2);
    let hold_ball = state::BALL_LIES;
    let mut steps = vec![Step::Goggles, Step::Wait(1.2), Step::Shot("film-arrival")];
    // Somebody next to a patch of colour on the floor has something to say about that.
    steps.extend([
        Step::LookAt(Vec3::new(-1.35, 0.75, -4.2)),
        Step::Film {
            name: "come-and-see",
            frames: 12,
            every: 0.85,
        },
        Step::Wait(3.2),
        Step::Shot("come-and-see"),
        Step::Wait(4.4),
        Step::Shot("points-there"),
        // So that is what there is without the goggles.
        Step::Goggles,
        Step::Wait(0.8),
        Step::Shot("ball-today"),
        Step::LookAt(hold_ball),
        Step::WalkToItem(state::BALL),
        Step::LookAtItem(state::BALL),
        Step::Shot("ball-lies"),
        Step::Interact,
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(-1.35, 1.1, -3.6)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Shot("ball-in-film"),
    ]);
    steps.extend([
        Step::WalkTo(down[0]),
        Step::WalkTo(down[1]),
        Step::LookAt(rig::DOOR + Vec3::Y * 0.7),
        Step::Shot("shutter-down"),
        Step::WalkTo(down[2]),
    ]);
    steps.extend([
        Step::WalkTo(Vec3::new(-1.7, 0.0, -4.75)),
        Step::LookAt(rig::DOOR + Vec3::Y * 0.5),
        Step::Shot("painted-door"),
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
        Step::LookAt(cord::CORD),
        Step::Shot("cord"),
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
        Step::Film {
            name: "ball-drains",
            frames: 6,
            every: 0.18,
        },
        Step::Wait(0.6),
        Step::Shot("bags-real"),
        // What is left in the hand is grey, and a guest knows what helps.
        Step::LookAt(Vec3::new(-1.75, 1.15, -3.35)),
        Step::Wait(1.0),
        Step::Film {
            name: "goggles-off",
            frames: 9,
            every: 0.4,
        },
        Step::Wait(2.7),
        Step::Shot("ball-grey"),
        Step::Drop,
        Step::Wait(1.6),
        Step::LookAtItem(state::BALL),
        Step::Shot("ball-floats"),
        Step::Interact,
        Step::Wait(0.6),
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
    if visit.lit.is_some() {
        return out_today();
    }
    match visit.reels {
        1 => fetch_the_door(),
        2 => throw_to_them(),
        3 => opening_night(),
        _ => Vec::new(),
    }
}

/// From the arrival to a reel in the hand, in 1936.
fn take_the_reel() -> Vec<Step> {
    vec![
        // It rolls across the picture and lies down.
        Step::Wait(1.7),
        Step::Shot("reel-out"),
        Step::Wait(5.0),
        Step::Shot("reel-lies"),
        Step::WalkToItem(state::REEL),
        Step::LookAtItem(state::REEL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(1.0),
    ]
}

/// The first of the reels does not wait: it rolls off the stage and up the aisle, and has to be
/// followed to the hoist, which is there in 1936.
fn run_after_the_reel() -> Vec<Step> {
    let mut steps = vec![
        // Something rumbles in the slide, and comes out for whoever turns round.
        Step::Wait(0.7),
        Step::LookAt(visits::SLIDE),
        Step::Film {
            name: "reel-comes",
            frames: 6,
            every: 0.2,
        },
        Step::Wait(1.0),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-out"),
        Step::Film {
            name: "reel-rolls",
            frames: 14,
            every: 0.35,
        },
    ];
    // Whoever is astonished stands there and looks after it.
    for _ in 0..12 {
        steps.extend([Step::LookAtItem(state::REEL), Step::Wait(0.12)]);
    }
    steps.extend(DOWN.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::LookAtItem(state::REEL),
        Step::Wait(1.6),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-waits"),
        Step::WalkTo(Vec3::new(0.0, 0.6, 1.5)),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-runs"),
        Step::WalkTo(Vec3::new(0.0, 1.5, 7.6)),
        Step::Wait(2.6),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-lies"),
        Step::WalkToItem(state::REEL),
        Step::LookAtItem(state::REEL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(1.0),
    ]);
    steps
}

/// From the stage up to the back wall.
fn to_the_back() -> [Step; 5] {
    [
        Step::WalkTo(DOWN[0]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
    ]
}

/// The reel in the hand is put on the hoist by somebody who stands at `from` for that.
fn put_it_on(from: Vec3) -> [Step; 7] {
    [
        Step::WalkTo(from),
        Step::LookAt(visits::TRAY),
        Step::Shot("hoist"),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("hoist-up"),
        Step::Wait(1.4),
    ]
}

/// The middle of the screen, for somebody who looks at it from the aisle.
const PICTURE: Vec3 = Vec3::new(0.0, 3.3, -10.0);

/// What the picture has to show for a reel that is back: all of its new scenes, and what comes after
/// them. Whoever watches is `there` after so many seconds more.
fn look_at_the_new(there: f32) -> [Step; 6] {
    [
        Step::WalkTo(Vec3::new(-0.2, 0.0, -1.6)),
        Step::LookAt(PICTURE),
        Step::Wait(there),
        Step::Shot("new-scene"),
        Step::Wait(3.4),
        Step::Shot("house"),
    ]
}

/// The strip of that.
const NEW_SCENES: Step = Step::Film {
    name: "new-scenes",
    frames: 12,
    every: 1.05,
};

/// The reel in the hand is thrown to somebody in the first row, and goes to the back over the hats.
fn hand_it_over(frames: u8, every: f32) -> [Step; 10] {
    [
        Step::WalkTo(Vec3::new(-0.9, 1.1, -6.75)),
        Step::LookAt(Vec3::new(-1.6, 1.3, -3.4)),
        Step::Wait(0.8),
        Step::Shot("gloves-out"),
        Step::LookAt(Vec3::new(-1.5, 2.35, -3.4)),
        Step::Throw,
        Step::Film {
            name: "over-the-hats",
            frames,
            every,
        },
        Step::Wait(1.2),
        Step::LookAt(Vec3::new(-0.6, 1.8, 0.0)),
        Step::Wait(f32::from(frames) * every - 1.0),
    ]
}

/// The second visit: the door that is only in the film.
fn fetch_the_door() -> Vec<Step> {
    let mut steps = run_after_the_reel();
    steps.extend(put_it_on(Vec3::new(1.1, 1.5, 9.6)));
    steps.extend([
        Step::WalkTo(Vec3::new(0.0, 1.5, 8.6)),
        Step::LookAt(PICTURE),
        NEW_SCENES,
        Step::Wait(1.0),
    ]);
    steps.extend(look_at_the_new(2.2));
    steps.extend([
        Step::Wait(1.0),
        // Somebody in the front row has turned round.
        Step::LookAt(Vec3::new(-3.0, 1.3, -3.4)),
        Step::Shot("lady-turns"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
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
        Step::Film {
            name: "door-covered",
            frames: 9,
            every: 0.13,
        },
        Step::Wait(1.4),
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
    let mut steps = take_the_reel();
    steps.extend(hand_it_over(16, 0.6));
    steps.extend([
        // It is on its way up, and from the stage the screen is as large as a house.
        Step::Wait(1.6),
        Step::LookAt(PICTURE),
        NEW_SCENES,
        Step::Wait(1.4),
        Step::WalkTo(DOWN[0]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
    ]);
    steps.extend(look_at_the_new(0.4));
    steps.extend([
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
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
        Step::LookAt(Vec3::new(-6.3, 1.5, -3.6)),
        Step::Wait(0.8),
        Step::Shot("aside"),
    ]);
    steps.extend(leave());
    steps
}

/// The last visit: a full house.
fn opening_night() -> Vec<Step> {
    // The reel comes into the year that is on show: today, where it is looked for.
    let mut steps = vec![
        Step::Wait(6.8),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(Vec3::new(-0.6, 1.1, -7.0)),
        Step::LookAt(Vec3::new(0.0, 1.5, 6.0)),
        Step::Shot("sold-out"),
        Step::Goggles,
    ];
    steps.extend(take_the_reel());
    steps.extend(hand_it_over(18, 0.55));
    steps.extend(to_the_back());
    // One of them has it, and holds it out.
    steps.extend([
        Step::LookAtItem(state::REEL),
        Step::Shot("held-out"),
        Step::Interact,
        Step::Wait(0.4),
    ]);
    // Everybody stands along the wall on either side of it, and waits.
    steps.extend([
        Step::WalkTo(Vec3::new(visits::TRAY.x, 1.5, 8.2)),
        Step::LookAt(visits::TRAY + Vec3::Y * 0.3),
        Step::Shot("in-line"),
    ]);
    steps.extend(put_it_on(Vec3::new(visits::TRAY.x, 1.5, 9.3)));
    steps.extend([
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
        Step::LookAt(Vec3::new(0.0, 2.9, -10.0)),
        Step::Wait(0.6),
        Step::Shot("lamps-down"),
        Step::Film {
            name: "colour-comes",
            frames: 12,
            every: 1.4,
        },
        Step::Wait(15.6),
        Step::Shot("in-colour"),
        // The man in the coat shows what they wait for.
        Step::WalkTo(Vec3::new(0.0, 1.5, 7.2)),
        Step::LookAt(Vec3::new(0.0, 2.5, 10.3)),
        Step::Wait(3.4),
        Step::Film {
            name: "coat-bows",
            frames: 10,
            every: 0.4,
        },
        Step::Wait(4.2),
        Step::WalkTo(Vec3::new(0.0, 0.0, -1.0)),
        Step::LookAt(Vec3::new(-0.6, 1.6, -7.3)),
        Step::Shot("light-waits"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(Vec3::new(-0.6, 1.1, -7.0)),
        Step::LookAt(Vec3::new(0.0, 1.6, 6.0)),
        Step::Wait(0.6),
        Step::Shot("ovation"),
        Step::Film {
            name: "ovation",
            frames: 12,
            every: 0.4,
        },
        Step::Wait(4.9),
        Step::Shot("ovation-late"),
        Step::LookAt(Vec3::new(-0.3, 1.1, -5.9)),
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(0.0, 1.5, 0.0)),
        Step::Film {
            name: "bow",
            frames: 9,
            every: 0.4,
        },
        Step::Wait(2.9),
        // One of them has come forward, with something in her hand.
        Step::LookAt(premiere::gloves() + Vec3::Y * 0.3),
        Step::Film {
            name: "throws",
            frames: 14,
            every: 0.3,
        },
        Step::Wait(1.6),
        Step::Shot("hers"),
        Step::Wait(4.0),
        // One of the flowers is for throwing back.
        Step::LookAtItem(state::FLOWER),
        Step::Wait(0.3),
        Step::Shot("flower"),
        Step::Interact,
        Step::Wait(0.4),
        Step::LookAt(premiere::gloves()),
        Step::Shot("flower-in-hand"),
        // Those in the first row know that they are not theirs.
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(Vec3::new(-1.6, 0.0, -4.9)),
        Step::LookAt(Vec3::new(-1.88, 1.25, -3.4)),
        Step::Wait(1.2),
        Step::Shot("not-theirs"),
        Step::WalkTo(Vec3::new(0.7, 0.0, -5.2)),
        Step::LookAt(premiere::gloves()),
        Step::Wait(0.4),
        Step::Shot("give"),
        Step::Interact,
        Step::Film {
            name: "flower-back",
            frames: 9,
            every: 0.4,
        },
        Step::Wait(1.6),
        Step::Shot("behind-you"),
        Step::LookAt(premiere::BALL_IN_FILM - Vec3::Y * 0.7),
        Step::Film {
            name: "iris",
            frames: 8,
            every: 0.55,
        },
        // The picture closes, and the lights come up on today.
        Step::Wait(12.0),
        Step::LookAt(rig::DOOR),
        Step::Shot("lights-up"),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -4.8)),
    ]);
    steps.extend(leave());
    steps
}

/// The film is over, and there is nothing left to do but go.
fn out_today() -> Vec<Step> {
    let mut steps = vec![Step::Wait(1.0), Step::Shot("today-again")];
    steps.extend(DOWN.map(Step::WalkTo));
    steps.extend([Step::LookAt(rig::DOOR), Step::Shot("way-to-the-depot")]);
    steps.extend(leave());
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
