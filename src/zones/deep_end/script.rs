//! The scripted visit: a swim's length round the baths, playing on the way, and down the slide.

use relic::prelude::*;

use super::fittings::LOCKERS;
use super::plumbing::{BUOY, SLUICE, VALVE_V, VALVES, valve_wall};
use super::{DRAIN, MOUTH, loose, marks, wrong};
use crate::interact::spec::Gameplay;
use crate::script::Step;

const fn to(x: f32, z: f32) -> Step {
    Step::WalkTo(Vec3::new(x, 0.0, z))
}

const fn look(x: f32, y: f32, z: f32) -> Step {
    Step::LookAt(Vec3::new(x, y, z))
}

const fn film(name: &'static str, frames: u8, every: f32) -> Step {
    Step::Film {
        name,
        frames,
        every,
    }
}

/// From the arrival through the staff door and round the marks to the valves, and back to the arrival.
pub(super) fn solve(game: &Gameplay) -> Vec<Step> {
    let places = marks::places();
    let mark = |k: usize| {
        let (frame, u, v) = places[k];
        Step::LookAt(frame.at(u, v, 0.0))
    };
    let mut steps = vec![Step::Wait(0.3), Step::Shot("arrive")];

    // The ring by the rail, at the mosaic whose ducks have left it.
    if let (Some(ring), Some(mosaic)) = (
        game.items.get(loose::RING),
        game.marks.iter().find(|m| m.name == "mosaic"),
    ) {
        steps.extend([
            to(0.75, 10.5),
            Step::LookAt(ring.home.position),
            Step::Interact,
            Step::Wait(0.3),
            to(0.1, 9.8),
            Step::LookAt(mosaic.centre),
            // Until the room's name has gone from the middle of the picture.
            Step::Wait(3.0),
            Step::Shot("mosaic"),
            film("mosaic", 10, 0.4),
            Step::Wait(0.4),
            Step::Throw,
            Step::Wait(4.2),
        ]);
    }

    // The tap, and a locker.
    if let Some(tap) = game.toys.iter().find(|t| t.name == "tap") {
        steps.extend([
            to(2.45, 11.5),
            Step::LookAt(tap.focus),
            film("tap", 4, 0.42),
            Step::Interact,
            Step::Wait(1.7),
            // Down to the deck, which it gets to as well.
            look(1.95, 0.25, 12.6),
            film("spill", 4, 1.3),
            Step::Wait(5.0),
            Step::Shot("tap"),
        ]);
    }
    if let Some(locker) = game.toys.iter().find(|t| t.name == "locker 48") {
        steps.extend([
            to(2.75, LOCKERS.from + 2.5),
            Step::LookAt(locker.focus),
            film("locker", 6, 0.24),
            Step::Interact,
            Step::Wait(2.4),
            Step::Shot("locker"),
        ]);
    }

    steps.extend(below(game));
    steps.extend([
        to(0.9, 6.2),
        to(0.8, 4.9),
        look(-0.6, 0.6, -6.0),
        Step::Wait(0.4),
        Step::Shot("hall"),
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("then-hall"),
        Step::Goggles,
        Step::Wait(0.5),
    ]);
    steps.extend(hang(game));

    // The ball by the steps, at the ducks on their shelf.
    let pick = |k: usize, from: Vec3| {
        game.items.get(k).map_or([Step::Wait(0.0); 4], |item| {
            [
                Step::WalkTo(from),
                Step::LookAt(item.home.position),
                Step::Interact,
                Step::Wait(0.3),
            ]
        })
    };
    let throw = |name: &'static str, strip: &'static str, frames: u8, every: f32, then: f32| {
        let aim = game.marks.iter().find(|m| m.name == name);
        let aim = aim.map_or(Vec3::ZERO, |m| m.centre);
        [
            Step::LookAt(aim),
            Step::Wait(0.2),
            film(strip, frames, every),
            Step::Throw,
            Step::Wait(then),
        ]
    };
    let duck = loose::middle_duck();
    steps.extend(pick(loose::POLO, Vec3::new(2.8, 0.0, 4.4)));
    steps.push(to(duck.x - 0.4, duck.z - 2.5));
    steps.extend(throw("row of ducks", "ducks", 8, 0.14, 1.7));

    // The bottle at the bell, and the playball at the diving board.
    steps.extend(pick(loose::BOTTLE, Vec3::new(4.5, 0.0, 4.4)));
    // Past the chair, which stands in the way of the bell.
    steps.extend([
        to(3.5, 3.4),
        look(5.0, 3.2, 0.7),
        Step::Wait(0.4),
        Step::Shot("terrace"),
        film("walk", 4, 0.35),
        to(3.7, -0.5),
        to(3.5, -5.2),
    ]);
    // The bell, and from it round to the pools, which answer.
    steps.extend(throw("bell", "bell", 6, 0.2, 1.15));
    steps.extend([
        look(-4.6, 1.5, -3.4),
        film("toll", 8, 0.36),
        Step::Wait(1.7),
        Step::Shot("toll"),
        Step::Wait(1.6),
    ]);
    steps.extend(pick(loose::BALL, Vec3::new(3.75, 0.0, -5.5)));
    steps.push(to(3.7, -5.4));
    steps.extend(throw("diving board", "board", 8, 0.22, 2.0));

    // Round the deep end to the second mark and the pool in the wall.
    let pool = wrong::UPRIGHT.middle();
    steps.extend([
        to(3.75, -10.9),
        to(0.0, -11.0),
        to(-3.7, -10.8),
        to(-3.7, -7.9),
        mark(1),
        Step::Wait(0.4),
        Step::Shot("ladder"),
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("then-ceiling"),
        Step::Goggles,
        Step::Wait(0.5),
        to(-3.75, pool.z + 0.4),
        Step::LookAt(pool),
        Step::Wait(0.4),
        Step::Shot("wall-pool"),
    ]);
    steps.extend(pick(loose::FLIPPER, Vec3::new(-3.75, 0.0, 0.1)));
    steps.push(to(-3.6, pool.z + 0.3));
    steps.extend(throw("pool", "wall-pool", 8, 0.25, 2.1));
    steps.extend([
        to(-3.5, -3.9),
        look(-5.1, 0.72, -6.8),
        Step::Wait(0.4),
        Step::Shot("swan"),
        to(-3.7, -10.8),
        to(0.0, -11.0),
        to(0.0, -13.2),
        to(-2.2, -13.5),
        look(-3.5, 1.1, -16.2),
        Step::Wait(0.4),
        Step::Shot("boat"),
        // The boat bars this side of the pool: round by the other.
        to(0.0, -13.3),
        to(3.4, -13.5),
        to(3.4, -19.5),
        to(-2.9, -19.4),
        mark(2),
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("then-crust"),
        Step::Goggles,
        Step::Wait(0.4),
        to(3.4, -19.5),
        to(3.4, -13.5),
        to(0.0, -12.9),
        to(0.0, -11.0),
        to(3.75, -10.9),
    ]);

    // The valves, each as many turns as it needs.
    let wall = valve_wall();
    let dials = game.codes.first().map_or(&[][..], |code| &code.dials);
    for (k, (toy, state)) in dials.iter().enumerate() {
        let (Some(dial), Some(u)) = (game.toys.get(*toy), VALVES.get(k)) else {
            continue;
        };
        let stand = wall.at(*u, 0.0, 1.35);
        steps.extend([
            to(stand.x, stand.z),
            Step::LookAt(wall.at(*u, VALVE_V, 0.3)),
            Step::Wait(0.2),
        ]);
        let turns = (state + dial.states - dial.start) % dial.states;
        // One of them with a hand on its rim, the others by pressing the key. Such a hand is soon a
        // good way ahead of the circle it goes in: half of that takes the wheel all the way.
        if k == 1 && (1..4).contains(&turns) {
            let round = 0.5 * f32::from(turns) / f32::from(dial.states);
            steps.extend([
                film("valve", 8, 0.24),
                Step::Wind {
                    turns: -round,
                    seconds: 1.7,
                },
                Step::Wait(0.5),
            ]);
            continue;
        }
        for _ in 0..turns {
            steps.extend([Step::Interact, Step::Wait(0.32)]);
        }
        if k + 1 == dials.len() {
            steps.extend([Step::Wait(0.3), Step::Shot("valves")]);
        }
    }

    // The sluice, and what it does.
    let (u, v, n) = SLUICE;
    let stand = wall.at(u, 0.0, 1.55);
    steps.extend([
        to(stand.x, stand.z),
        Step::LookAt(wall.at(u, v, n)),
        Step::Wait(0.2),
        film("sluice", 8, 0.24),
        Step::Wind {
            turns: 1.7,
            seconds: 2.0,
        },
        // The pawl holds it there, and the water over the plug has begun to stir.
        Step::LookAt(DRAIN.with_y(-0.4)),
        film("stir", 8, 0.3),
        Step::Wait(1.8),
        Step::Shot("stir"),
        Step::LookAt(wall.at(u, v, n)),
        Step::Wait(0.2),
        Step::Wind {
            turns: 1.7,
            seconds: 1.8,
        },
    ]);
    // All of it: the whirl from where the wheel is, while it winds up; from the edge, while the
    // level falls, things go round and the lifebuoy off the wall is thrown in after them; then down
    // the dry end behind the water, to the last of it, which goes with three gulps while the
    // grating opens.
    let drain = DRAIN.with_y(-0.95) + Vec3::new(0.2, 0.0, -0.2);
    steps.extend([
        Step::LookAt(drain),
        film("far", 6, 0.6),
        Step::Wait(1.6),
        Step::Shot("whirlpool-far"),
    ]);
    // Past the attendant's chair.
    steps.push(to(3.6, -4.4));
    steps.extend(pick(loose::BUOY, wall.at(BUOY.0, 0.0, 1.9)));
    steps.extend([
        to(3.75, -4.4),
        Step::LookAt(drain + Vec3::new(-0.3, 0.0, 0.9)),
        film("falls", 14, 0.62),
        Step::Throw,
        Step::Wait(2.5),
        Step::Shot("whirlpool"),
        Step::Wait(6.1),
        // Round to the steps and down behind the water.
        to(3.75, 3.2),
        to(0.5, 4.2),
        look(0.3, -1.5, -6.0),
        film("ebb", 6, 0.7),
        to(0.5, 1.0),
        to(0.5, -1.6),
        Step::Shot("ebb"),
        to(0.8, -4.7),
        Step::LookAt(DRAIN + Vec3::new(0.0, 0.35, 0.0)),
        film("gulp", 10, 0.26),
        Step::Wait(5.4),
        Step::Shot("drained"),
        to(0.5, 1.0),
        to(0.5, 4.2),
    ]);

    // Back the way one came.
    steps.extend([
        to(0.9, 6.3),
        to(0.9, 10.4),
        to(0.0, 11.7),
        look(0.0, 1.62, 0.0),
    ]);
    steps
}

/// Through the door that is there in 1988, down to the plant room, the goggles off and on again, and
/// out with the wheel.
fn below(game: &Gameplay) -> Vec<Step> {
    let wheel = game.items.get(loose::WHEEL).map(|item| item.home.position);
    let Some(wheel) = wheel else {
        return Vec::new();
    };
    vec![
        to(2.2, 9.9),
        look(3.45, 0.85, 7.0),
        Step::Wait(0.6),
        Step::Shot("walled-up"),
        film("door", 8, 0.16),
        Step::Goggles,
        Step::Wait(1.2),
        Step::Shot("then-door"),
        to(3.5, 8.4),
        look(3.55, 1.2, 6.4),
        film("way-in", 12, 0.45),
        to(3.5, 6.45),
        look(6.6, -0.5, 6.45),
        to(4.5, 6.45),
        look(7.2, -0.9, 6.45),
        to(5.6, 6.45),
        look(7.2, -1.3, 6.45),
        to(6.8, 6.45),
        look(6.6, -1.9, 3.4),
        to(6.8, 5.6),
        to(6.75, 4.45),
        look(4.6, -1.7, -1.2),
        Step::Wait(0.4),
        Step::Shot("then-plant-room"),
        film("goggles-off", 10, 0.2),
        Step::Goggles,
        Step::Wait(2.2),
        Step::Shot("plant-room"),
        to(5.5, 4.2),
        to(5.9, 0.4),
        look(3.6, -1.42, -1.35),
        Step::Wait(0.3),
        Step::Shot("chair"),
        to(5.3, -0.1),
        to(3.98, -0.2),
        to(3.98, -1.5),
        look(3.0, -0.95, -1.41),
        film("window", 12, 0.85),
        Step::Wait(10.3),
        to(3.98, -0.1),
        look(3.35, -1.05, 0.2),
        Step::Wait(0.4),
        Step::Shot("first-mark"),
        to(5.9, -0.4),
        Step::LookAt(wheel),
        Step::Wait(0.4),
        Step::Shot("hook"),
        Step::Interact,
        Step::Wait(0.3),
        Step::Goggles,
        Step::Wait(0.5),
        to(5.4, 0.3),
        to(5.5, 4.2),
        to(6.75, 4.45),
        to(6.8, 6.45),
        to(4.5, 6.45),
        to(3.5, 6.45),
        look(3.0, 1.2, 11.0),
        to(3.5, 8.3),
        Step::Goggles,
        Step::Wait(0.5),
        to(0.9, 8.3),
    ]
}

/// The wheel to the sluice and on its spindle.
fn hang(game: &Gameplay) -> Vec<Step> {
    let Some(spindle) = game.sockets.first() else {
        return Vec::new();
    };
    let stand = valve_wall().at(SLUICE.0, 0.0, 1.55);
    vec![
        // The playball lies on the straight way there, and is wanted later.
        to(3.7, 3.6),
        to(3.5, stand.z),
        to(stand.x, stand.z),
        Step::LookAt(spindle.focus),
        Step::Wait(0.3),
        Step::Shot("spindle"),
        Step::Interact,
        Step::Wait(0.9),
        Step::Shot("wheel"),
        to(3.5, stand.z),
        to(3.5, 3.4),
    ]
}

/// From the arrival down the empty pool and away.
pub(super) fn leave(exit: Vec3) -> Vec<Step> {
    vec![
        to(0.9, 10.0),
        to(0.9, 6.2),
        to(0.0, 4.2),
        look(0.0, -1.2, -7.0),
        Step::Wait(0.3),
        Step::Shot("empty"),
        to(0.0, 1.0),
        to(0.4, -3.6),
        look(MOUTH.x, MOUTH.y, MOUTH.z),
        Step::Wait(0.5),
        Step::Shot("mouth"),
        Step::WalkTo(exit),
    ]
}
