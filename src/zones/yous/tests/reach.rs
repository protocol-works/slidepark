//! What the hand reaches, and what waits for it.

use super::super::bath::{Bath, LIES};
use super::*;
use crate::echo::Moment;

/// Three turns of the wheel keep the cage open for twenty seconds and more; it shuts slowly, and a ball in the doorway
/// keeps it open.
#[test]
fn the_cage_stays_open_long_enough() {
    let solids: Vec<_> = plan::solids().into_iter().map(|(block, _)| block).collect();
    let door = (plan::DOOR.0 + plan::DOOR.1) * 0.5;
    for (turns, least) in [(1.0_f32, 5.0), (3.0, 20.0), (4.0, 30.0)] {
        for blocked in [false, true] {
            let mut bath = Bath::default();
            let wheel = Moment {
                turns: 0.01,
                ..Moment::default()
            };
            let mut beat = 0;
            while (beat as f32) * 0.01 < turns {
                bath.beat(beat, &[Some(wheel), None, None], &solids);
                beat += 1;
            }
            if blocked {
                bath.balls[2].at =
                    Side::Green.lies(door, super::super::bath::ROUND, plan::CAGE.4 - 0.06);
                bath.balls[2].way = Side::Green;
                bath.balls[2].speed = Side::Green.down() * 0.01;
            }
            let (mut open, mut comes) = (0, 0);
            for _ in 0..60 * 60 {
                bath.beat(beat, &[None; 3], &solids);
                beat += 1;
                open += u32::from(bath.up >= 0.8);
                comes += u32::from(bath.up > 0.0 && bath.up < 0.99);
            }
            if blocked {
                assert!(bath.up >= 0.8, "the ball does not hold it: {}", bath.up);
            } else {
                assert!(open as f32 / 60.0 >= least, "{turns}: {open}");
                assert!(
                    (4.0..6.0).contains(&(comes as f32 / 60.0)),
                    "{turns}: {comes}"
                );
                assert_eq!(bath.up, 0.0);
            }
        }
    }
}

/// The hand reaches a ball from two and a half metres off, on one's own floor and on another's, and says so.
#[test]
fn balls_are_in_reach() {
    let mut plays = Plays::new(60.0);
    let sees = |plays: &mut Plays, index: usize, from: Vec3| {
        plays.play(vec![
            Step::WalkTo(from),
            Step::LookAtItem(index),
            Step::Wait(0.1),
        ]);
        let prompt = plays.game.hud().prompt;
        prompt.is_some_and(|prompt| prompt.verb == "Pick up" && prompt.available)
    };
    let [x, _, z] = plan::BASKET;
    let me = Side::Pink.own(Side::Pink.lies(x, 0.0, z + 2.3));
    assert!(sees(&mut plays, 4, me), "the basket");
    plays.turn();
    // The one that lies there from the start, for whom it hangs on the wall.
    let lies = Side::Green.own(plays.yous.borrow().bath.balls[LIES].at);
    let from = Vec3::new(lies.x - 1.9, 0.0, lies.z + 1.6);
    assert!(sees(&mut plays, LIES, from), "on the wall");
    plays.play(vec![Step::Interact, Step::Wait(0.4)]);
    assert!(plays.game.hud().carrying.is_some());
    assert_eq!(plays.yous.borrow().bath.holds(Side::Green), Some(LIES));
}

/// What the hand was on is forgotten as soon as it is let go of and out of reach.
#[test]
fn the_prompt_of_the_wheel_stays_at_the_wheel() {
    let mut plays = Plays::new(60.0);
    let me = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    let [x, y, z] = plan::WHEEL;
    plays.play(vec![
        Step::WalkTo(me(x + 0.05, 0.0, z + 1.15)),
        Step::LookAt(me(x, y, z)),
        Step::Hold(2.0),
        Step::Wait(0.1),
    ]);
    assert!(plays.game.hud().prompt.is_some());
    for (from, to) in [
        ((x + 0.05, z + 1.15), me(-6.0, 6.4, -6.6)),
        ((x + 0.05, z + 1.15), me(x + 2.0, 0.0, z)),
        ((x + 0.05, z + 3.6), me(x, y, z)),
    ] {
        plays.play(vec![
            Step::WalkTo(me(from.0, 0.0, from.1)),
            Step::LookAt(to),
            Step::Wait(0.1),
        ]);
        let prompt = plays.game.hud().prompt;
        assert!(prompt.is_none(), "{prompt:?}");
    }
}

/// What lies on a floor is stepped over: nothing that is lower than a step stands in anybody's way.
#[test]
fn nothing_low_is_in_the_way() {
    for side in Side::ALL {
        for (block, stuff) in plan::solids() {
            let own = [
                side.way(block.low).y + HALF.y,
                side.way(block.high).y + HALF.y,
            ];
            let (low, high) = (own[0].min(own[1]), own[0].max(own[1]));
            assert!(
                !(low.abs() < 0.05 && (0.005..0.15).contains(&high)),
                "{side:?}: {stuff:?} {block:?}"
            );
        }
    }
}
