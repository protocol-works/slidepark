//! The scripted walk: the pink one, the green one, the blue one, and down the drain.

use relic::prelude::*;

use super::plan::{BASKET, BOWL, CAGE, DOOR, MOAT, PLATES, Side, WHEEL, tap};
use crate::script::Step;
use crate::zone::Exit;

/// A place by the floor of `side`, in their copy.
fn at(side: Side, [x, y, z]: [f32; 3]) -> Vec3 {
    side.own(side.lies(x, y, z))
}

/// The ball that goes from one to the other.
pub const TAKEN: usize = 4;

/// What the pink one does.
pub fn pink() -> Vec<Step> {
    let me = |place| at(Side::Pink, place);
    let [x, _, z] = BASKET;
    let [wx, wy, wz] = WHEEL;
    vec![
        Step::WalkTo(me([x, 0.0, z + 1.1])),
        // Not the one on top, which is on its way by now.
        Step::LookAtItem(TAKEN),
        Step::Interact,
        Step::Wait(0.25),
        Step::LookAt(me([0.0, 8.5, 0.0])),
        Step::Shot("a-ball"),
        Step::Interact,
        Step::Wait(0.5),
        Step::Shot("thrown"),
        Step::WalkTo(me([wx + 0.05, 0.0, wz + 1.15])),
        Step::LookAt(me([wx, wy, wz])),
        Step::Hold(4.6),
        Step::LookAt(at(Side::Pink, [-6.0, 6.4, -6.6])),
        Step::Shot("shutter-up"),
        Step::WalkTo(me(PLATES[0])),
        Step::LookAt(me([0.0, 8.5, 0.0])),
        Step::Wait(0.4),
        Step::Shot("on-the-plate"),
    ]
}

/// What the green one does.
pub fn green() -> Vec<Step> {
    let me = |place| at(Side::Green, place);
    let door = (DOOR.0 + DOOR.1) * 0.5;
    let [x, y, z] = BOWL;
    vec![
        Step::WalkTo(me([0.3, 0.0, 0.8])),
        Step::Wait(0.7),
        Step::Shot("up-the-jet"),
        Step::SwimTo(me([0.0, 6.4, 0.0])),
        Step::LookAtItem(TAKEN),
        Step::Shot("in-the-ball"),
        Step::Interact,
        Step::Wait(0.2),
        Step::WalkTo(me([door, 0.0, CAGE.4 + 1.0])),
        Step::Wait(0.8),
        Step::LookAt(me([door, 1.4, CAGE.4])),
        Step::Shot("the-shutter"),
        Step::WalkTo(me([door - 0.2, 0.0, CAGE.4 - 1.0])),
        Step::LookAt(me([x, y, z])),
        Step::Interact,
        Step::Wait(0.6),
        Step::Shot("the-bowl"),
        Step::WalkTo(me([door, 0.0, CAGE.4 - 0.9])),
        Step::Wait(0.6),
        Step::WalkTo(me([door, 0.0, CAGE.4 + 1.2])),
        Step::WalkTo(me(PLATES[1])),
        Step::LookAt(me([0.0, 8.5, 0.0])),
        Step::Wait(0.4),
        Step::Shot("on-the-second"),
    ]
}

/// What the blue one does.
pub fn blue() -> Vec<Step> {
    let me = |place| at(Side::Blue, place);
    let [x, y, z] = tap(Side::Blue);
    vec![
        Step::WalkTo(me([x - 0.1, 0.0, z - 1.15])),
        Step::LookAt(me([x, y + 0.1, z - 0.15])),
        // Everybody hurries, until the bridge is down.
        Step::Hold(5.5),
        Step::LookAt(me([0.0, 1.2, 3.0])),
        Step::Shot("the-bridge"),
        // To the green one, who has come to their plate on the wall just beside, and clap hands.
        Step::WalkTo(me([4.9, 0.0, 7.6])),
        Step::LookAt(me([7.4, 1.9, 8.2])),
        Step::Wait(0.6),
        Step::WalkTo(me([6.7, 0.0, 7.15])),
        Step::LookAt(me([7.5, 1.7, 8.2])),
        Step::Shot("clap"),
        Step::WalkTo(me([0.0, 0.0, MOAT + 1.6])),
        Step::WalkTo(me([0.0, 0.0, 2.5])),
        Step::WalkTo(me(PLATES[2])),
        Step::LookAt(me([-3.0, 3.0, 9.0])),
        Step::Wait(1.4),
    ]
}

/// All of it, from the arrival, and to where [`walk`] begins.
pub fn solve() -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(0.4),
        Step::Shot("arrival"),
        Step::Film {
            name: "first",
            frames: 12,
            every: 1.0,
        },
    ];
    steps.extend(pink());
    steps.extend([
        Step::Goggles,
        Step::Film {
            name: "turn",
            frames: 12,
            every: 0.4,
        },
        Step::Wait(0.7),
        Step::Shot("the-other-one"),
        Step::Wait(1.4),
        Step::Shot("back"),
        Step::Wait(1.4),
    ]);
    steps.extend(green());
    steps.extend([
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("the-third-one"),
        Step::Wait(2.8),
    ]);
    steps.extend(blue());
    steps.extend([
        Step::Shot("open"),
        Step::Film {
            name: "round",
            frames: 12,
            every: 1.0,
        },
        // Between the posts of the bridge, where they come over it.
        Step::WalkTo(at(Side::Blue, [0.62, 0.0, 2.7])),
        Step::LookAt(at(Side::Blue, [-0.5, 1.1, 6.5])),
        Step::Wait(2.5),
        Step::Shot("the-round"),
        Step::Wait(7.0),
        Step::Shot("down-the-drain"),
        Step::LookAt(at(Side::Blue, [4.0, 9.0, -8.0])),
        Step::Wait(1.0),
        Step::Shot("all-the-walls"),
        Step::LookAt(at(Side::Blue, [0.0, 0.2, 0.0])),
        Step::Stride(1.3),
        Step::Wait(0.3),
    ]);
    steps
}

/// Down the drain to the mouth of the slide.
pub fn walk(exit: &Exit) -> Vec<Step> {
    vec![
        Step::Wait(0.4),
        Step::Shot("the-drain"),
        Step::WalkTo(exit.trigger_center),
    ]
}

#[cfg(test)]
use super::plan::{SILL, inside};

/// Into one's own cabin and out again.
#[cfg(test)]
pub fn home(side: Side) -> Vec<Step> {
    vec![
        Step::WalkTo(at(side, [inside(side), 0.0, SILL - 1.2])),
        Step::WalkTo(at(side, [inside(side), 0.0, SILL + 0.9])),
    ]
}
