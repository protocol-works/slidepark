//! The review cameras, and the walk that shows each of the hall's four choices.

use relic::prelude::*;

use super::{level, mouth, tenth};
use crate::route::Clue;
use crate::script::Step;
use crate::zone::{Shot, Visit};

/// The review cameras.
pub(super) fn shots() -> Vec<Shot> {
    let at = Vec3::new;
    vec![
        Shot::new("nine", at(0.0, 1.62, 4.6), at(0.0, 1.5, -8.0)),
        Shot::new("one-to-three", at(-8.4, 1.62, 0.2), at(-9.0, 0.7, -6.0)).with_fov(60.0),
        Shot::new("four-to-six", at(0.4, 1.62, 0.2), at(0.0, 0.7, -6.0)).with_fov(60.0),
        Shot::new("seven-to-nine", at(7.4, 1.62, 0.2), at(9.0, 0.7, -6.0)).with_fov(60.0),
        Shot::new("trough", at(-4.4, 1.5, -2.4), at(-6.3, 0.9, -7.6)).with_fov(50.0),
        Shot::new("tenth", at(5.1, 1.55, 6.3), at(8.5, 1.75, 2.6)).with_fov(62.0),
        Shot::new("along", at(-13.2, 1.6, 0.9), at(2.0, 1.2, -4.6)).with_fov(52.0),
        Shot::new("near-wall", at(-0.9, 1.6, 5.0), at(-7.4, 1.05, 7.5)).with_fov(52.0),
        Shot::new("perch", at(5.75, 1.62, 6.6), at(12.4, 1.3, 5.9)).with_fov(60.0),
        Shot::new("basin", at(5.1, 1.5, 6.1), at(9.6, 0.5, 2.2)).with_fov(54.0),
        Shot::new("arrival", at(2.3, 1.55, 3.3), at(-0.5, 1.25, 7.4)).with_fov(56.0),
    ]
}

const fn film(name: &'static str, frames: u8, every: f32) -> Step {
    Step::Film {
        name,
        frames,
        every,
    }
}

/// From wherever the ride let the player out to the mouth they are to take, with a look at
/// whatever this choice is about, and at something to play with, on the way.
pub(super) fn script(visit: &Visit) -> Vec<Step> {
    let target = mouth(visit.take);
    let at = Vec3::new;
    // The clear way along the slides, between the columns and the steps.
    let aisle = |x: f32| at(x, 0.0, -1.8);
    let front = aisle(target.x);
    let pick = visit.clue.map_or(3, |Clue { pick, .. }| pick);
    // The slide that has water running, whichever the player is about to take.
    let running = mouth(visit.clue.map_or(visit.take, |clue| clue.mouth));
    let right = visit.clue.is_some_and(|clue| clue.mouth == visit.take);
    let mut steps = vec![Step::Wait(0.25), Step::LookAt(at(0.0, 1.25, -8.0))];
    // Until the room's name has gone from the middle of the picture.
    let named = Step::Wait(4.4);
    // The beach ball, where it lies on the surface, or hangs under it.
    let ball = |high: f32| {
        [
            Step::WalkTo(at(1.0, 0.0, 3.7)),
            Step::LookAt(at(1.55, high + 0.15, 2.75)),
            Step::Interact,
            Step::Wait(0.5),
        ]
    };
    match pick {
        0 => {
            steps.extend([
                // The wave of whoever has just slid in goes out over the hall.
                film("landing", 6, 0.3),
                // The names on the stop strip turn over.
                film("signs", 9, 0.2),
                Step::Wait(1.0),
                Step::Shot("pick-one"),
                // Which slide is running shows from well out in the hall. There and back by the
                // middle, or they would push the ball out of their own reach.
                Step::WalkTo(at(0.0, 0.0, 0.7)),
                Step::WalkTo(at(running.x * 0.5, 0.0, -0.1)),
                Step::LookAt(at(running.x, 0.9, -6.0)),
                named,
                Step::Shot("running-far"),
                // The attendant's whistle still works: the lamps over the slides remember it.
                // Round by the right, clear of the ball.
                Step::WalkTo(at(0.0, 0.0, 0.7)),
                Step::WalkTo(at(2.75, 0.0, 0.8)),
                Step::WalkTo(at(3.2, 0.0, 3.8)),
                Step::LookAt(at(4.26, 1.5, 3.6)),
                Step::Wait(0.6),
                Step::Shot("whistle"),
                Step::Interact,
                Step::LookAt(at(-1.0, 1.7, -8.0)),
                film("called", 9, 0.6),
                Step::Wait(5.6),
                Step::WalkTo(at(2.75, 0.0, 0.8)),
                Step::WalkTo(at(0.0, 0.0, 0.7)),
            ]);
            steps.extend(ball(level::AIR));
            if !right {
                // Once round again for the wrong mouth: the sign has been seen by then.
                steps.extend([
                    Step::WalkTo(at(-3.0, 0.0, 1.6)),
                    Step::WalkTo(at(-5.9, 0.0, 1.5)),
                    Step::LookAt(at(-7.5, 2.45, -1.5)),
                    // It swings, and a tile of the ceiling lets go and gets as far as the air.
                    film("sign", 14, 0.22),
                    Step::Wait(0.2),
                    Step::Throw,
                    Step::Wait(0.5),
                    Step::LookAt(at(-6.9, 1.35, -1.6)),
                    Step::Wait(2.8),
                    Step::WalkTo(aisle(-5.4)),
                ]);
            } else {
                // A ball that is thrown gets no further down than the air, and all the hall
                // feels it.
                steps.extend([
                    Step::WalkTo(at(0.2, 0.0, 4.2)),
                    Step::LookAt(at(-3.4, 0.95, 1.6)),
                    film("splash", 10, 0.2),
                    Step::Wait(0.2),
                    Step::Throw,
                    Step::Wait(3.4),
                    Step::WalkTo(at(0.0, 0.0, 0.7)),
                    Step::WalkTo(aisle(0.0)),
                ]);
            }
            steps.push(Step::WalkTo(front));
            if right {
                // No other slide has water to look at.
                steps.extend([
                    Step::LookAt(at(target.x, 0.25, -3.6)),
                    film("water", 6, 0.16),
                    Step::Shot("running"),
                    Step::Wait(1.0),
                ]);
            }
        }
        1 => {
            steps.extend([
                Step::LookAt(at(target.x * 0.6, 0.9, -5.0)),
                Step::Wait(0.8),
                Step::Shot("pick-two"),
                named,
                // Through the first of them: they give way, and it goes on down the line.
                Step::WalkTo(at(0.5, 0.0, 3.6)),
                Step::LookAt(at(target.x * 0.55, 0.55, -3.2)),
                film("wade", 5, 0.22),
                Step::WalkTo(at(0.1, 0.0, 0.4)),
                Step::Wait(1.2),
                // The tap fills its sink and runs over; where it goes in, rings come out.
                Step::WalkTo(at(1.0, 0.0, 3.7)),
                Step::WalkTo(at(1.9, 0.0, 5.95)),
                Step::LookAt(at(2.55, 0.98, 7.8)),
                film("tap", 5, 1.55),
                Step::Interact,
                Step::Wait(0.7),
                Step::LookAt(at(2.75, 0.62, 7.2)),
                Step::Wait(6.8),
            ]);
            steps.extend(ball(level::AIR));
            steps.extend([
                Step::WalkTo(at(4.6, 0.0, 6.4)),
                // A hit, and the whole curl swings and ploughs through the air.
                Step::LookAt(at(7.5, 1.65, 3.8)),
                film("swing", 10, 0.4),
                Step::Throw,
                Step::Wait(0.3),
                Step::LookAt(at(7.9, 1.35, 3.0)),
                Step::Wait(5.0),
                // Close to its lip: the drops stop in the air.
                Step::WalkTo(at(5.85, 0.0, 4.75)),
                Step::LookAt(tenth::fall().0.lerp(tenth::fall().1, 0.8)),
                film("drops", 5, 0.17),
                Step::Wait(2.2),
                // Out of the basin, and round the column.
                Step::WalkTo(at(5.2, 0.0, 4.7)),
                Step::WalkTo(at(3.2, 0.0, 4.9)),
                Step::WalkTo(at(1.4, 0.0, 3.6)),
                Step::WalkTo(aisle(1.4)),
                Step::WalkTo(front),
                Step::LookAt(target),
                Step::Shot("under-the-rings"),
            ]);
        }
        2 => {
            steps.extend([
                // The hall is full, and what was at the hip goes up.
                Step::LookAt(at(-1.5, 1.9, -5.0)),
                film("full", 8, 0.4),
                Step::Wait(2.6),
                // Back by the tube one came in by, where all nine are in sight at once.
                Step::WalkTo(at(0.0, 0.0, 6.35)),
                Step::LookAt(at(0.0, 1.2, -8.0)),
                Step::Wait(0.4),
                Step::Shot("pick-three-now"),
                Step::Wait(1.0),
                Step::Goggles,
                Step::Wait(1.2),
                Step::Shot("pick-three-then"),
                Step::Goggles,
                Step::Wait(0.8),
            ]);
            steps.extend(ball(level::of_visit(level::FULL)));
            steps.extend([
                Step::WalkTo(at(1.9, 0.0, 5.2)),
                Step::LookAt(at(-0.6, 1.9, 1.2)),
                Step::Wait(0.3),
                // Let go of, it goes up, and a ring runs out over their heads.
                film("rises", 18, 0.22),
                Step::Wait(0.2),
                Step::Drop,
                Step::Wait(4.1),
                Step::WalkTo(at(4.6, 0.0, 6.4)),
                Step::LookAt(at(8.2, 1.4, 2.9)),
                Step::Goggles,
                Step::Wait(1.2),
                Step::Shot("tenth-then"),
                Step::Goggles,
                Step::Wait(1.2),
                Step::Shot("tenth-now"),
                Step::WalkTo(at(1.4, 0.0, 5.2)),
                Step::WalkTo(at(1.4, 0.0, 3.6)),
                Step::WalkTo(aisle(1.4)),
                Step::WalkTo(front),
                Step::LookAt(target),
            ]);
        }
        _ => {
            steps.extend([
                Step::Wait(0.8),
                Step::Shot("pick-four-now"),
                named,
                // Somebody has gone on ahead after every right one: their shoes stand in a row.
                Step::WalkTo(at(-0.75, 0.0, 0.75)),
                Step::LookAt(at(-1.1, 0.0, -0.3)),
                Step::Wait(1.0),
                Step::Shot("queue"),
                Step::WalkTo(at(1.7, 0.0, 6.6)),
                Step::LookAt(at(1.79, 1.66, 8.0)),
                Step::Wait(3.2),
                Step::Shot("lost-property"),
                Step::WalkTo(at(-1.6, 0.0, 5.6)),
                Step::WalkTo(at(-4.6, 0.0, 7.1)),
                Step::LookAt(at(-4.75, 1.32, 8.0)),
                Step::Wait(0.2),
                // Round at once to the dark half, to see its lamps come on.
                film("switch", 7, 0.36),
                Step::Interact,
                Step::Wait(0.1),
                Step::LookAt(at(-9.6, 1.45, 4.2)),
                Step::Wait(3.3),
                // At the counter's lever, so that the prompt stands clear of the figures.
                Step::WalkTo(at(-5.25, 0.0, 7.2)),
                Step::LookAt(at(-5.47, 1.44, 7.9)),
                Step::Wait(0.3),
                film("counter", 4, 0.1),
                Step::Interact,
                Step::Wait(0.5),
                // One more visitor: in by the staff door, past whoever stands here, close enough
                // to touch, through the basin, and up into the slide that hangs there.
                Step::WalkTo(at(-2.9, 0.0, 6.35)),
                Step::LookAt(at(-7.4, 0.1, 5.65)),
                Step::Wait(5.8),
                // Until the way after them leads past a column.
                film("visitor", 13, 0.8),
                Step::Wait(3.4),
                Step::LookAt(at(-2.0, 0.0, 5.05)),
                Step::Wait(1.7),
                Step::LookAt(at(0.6, 0.0, 4.2)),
                Step::Wait(1.2),
                // After them, beside their prints.
                Step::WalkTo(at(-2.2, 0.0, 4.6)),
                Step::WalkTo(at(0.3, 0.0, 2.4)),
                Step::WalkTo(at(2.6, 0.0, 1.2)),
                Step::WalkTo(at(3.7, 0.0, 0.3)),
                Step::LookAt(at(6.6, 0.1, 2.9)),
                Step::Wait(0.4),
                Step::Shot("visitor-in-the-basin"),
                Step::Wait(0.8),
                Step::LookAt(at(7.0, 0.75, 3.3)),
                Step::Wait(0.3),
                film("climbs", 10, 0.45),
                Step::Wait(6.0),
                Step::WalkTo(at(-3.2, 0.0, 5.2)),
                Step::LookAt(at(-3.2, 1.75, 8.0)),
                Step::Shot("board"),
                Step::WalkTo(at(0.0, 0.0, 3.4)),
                Step::LookAt(at(0.0, 1.9, -8.0)),
                Step::Goggles,
                Step::Wait(1.2),
                Step::Shot("pick-four-then"),
                Step::WalkTo(aisle(0.0)),
                Step::WalkTo(front),
                Step::LookAt(target + Vec3::Y * 1.1),
                Step::Shot("number"),
            ]);
        }
    }
    steps.extend([
        Step::WalkTo(at(target.x, 0.0, -2.6)),
        Step::WalkTo(at(target.x, 0.0, -5.0)),
        Step::Shot("at-the-mouth"),
        Step::WalkTo(target + Vec3::new(0.0, 0.0, 0.7)),
    ]);
    steps
}
