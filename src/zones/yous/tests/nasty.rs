//! What nobody is supposed to do, and everybody does.

use super::super::bath::{Bath, LIES};
use super::*;
use crate::echo::Moment;

/// What is in one hand stays there while the other winds, and until it is let go of.
#[test]
fn the_wheel_leaves_the_other_hand_alone() {
    let mut plays = Plays::new(60.0);
    plays.play(pink()[..5].to_vec());
    assert!(plays.game.hud().carrying.is_some());
    let me = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    let [x, y, z] = plan::WHEEL;
    plays.play(vec![
        Step::WalkTo(me(x + 0.05, 0.0, z + 1.9)),
        Step::LookAt(me(x, y, z)),
        Step::Hold(5.0),
        Step::Wait(0.5),
    ]);
    let yous = plays.yous.borrow();
    assert!(
        yous.bath.up >= 0.8,
        "wound from two metres away: {:?}",
        yous.bath.wound
    );
    assert!(plays.game.hud().carrying.is_some(), "the ball is gone");
    assert!(yous.bath.holds(Side::Pink).is_some());
}

/// Nobody says which way round it goes, so both ways wind the shutter up.
#[test]
fn the_wheel_winds_whichever_way_it_is_turned() {
    let me = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    let [x, y, z] = plan::WHEEL;
    for turns in [2.0, -2.0] {
        let mut plays = Plays::new(60.0);
        plays.play(vec![
            Step::WalkTo(me(x + 0.05, 0.0, z + 1.9)),
            Step::LookAt(me(x, y, z)),
            Step::Wind {
                turns,
                seconds: 4.0,
            },
        ]);
        let wound = plays.yous.borrow().bath.wound;
        assert!(wound > 0.5, "{turns} times round winds only {wound}");
    }
}

/// A ball is found again wherever it has rolled, in the corners as well.
#[test]
fn a_ball_in_the_corner_can_be_picked_up() {
    let me = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    let [x, _, z] = plan::BASKET;
    let mut found = 0;
    for (from, to) in [
        ((-5.6, -9.4), me(-8.3, 1.2, -11.7)),
        ((-6.0, -5.0), me(-8.5, 1.5, -8.5)),
        ((-6.4, 3.0), me(-8.5, 1.0, 2.0)),
        ((5.5, -8.0), me(8.4, 0.6, -11.6)),
        ((6.0, 6.0), me(8.4, 0.6, 11.0)),
    ] {
        let mut plays = Plays::new(60.0);
        plays.play(vec![
            Step::WalkTo(me(x, 0.0, z + 1.1)),
            Step::LookAt(me(x, 0.55, z + 0.1)),
            Step::Interact,
            Step::Wait(0.3),
        ]);
        let index = plays
            .yous
            .borrow()
            .bath
            .holds(Side::Pink)
            .expect("one is in the hand");
        plays.play(vec![
            Step::WalkTo(me(from.0, 0.0, from.1)),
            Step::LookAt(to),
            Step::Throw,
            Step::Wait(5.0),
        ]);
        let at = plays.yous.borrow().bath.balls[index].at;
        println!("from {from:?} it came to lie at {at:.1}");
        let own = at + Vec3::Y * HALF.y;
        if own.y > 1.6 {
            // On the floor of somebody else; there are seven more in the basket.
            assert!(Side::nearest(at) != Side::Pink, "{own:.2}");
            continue;
        }
        found += 1;
        // From a step and a half away, on the side of the room.
        let back = (Vec3::new(-own.x, 0.0, -own.z)).normalize_or(Vec3::Z) * 1.5;
        plays.play(vec![
            Step::WalkTo(me(own.x + back.x, 0.0, own.z + back.z)),
            Step::LookAtItem(index),
            Step::Interact,
            Step::Wait(0.3),
        ]);
        assert!(
            plays.game.hud().carrying.is_some(),
            "{at:.2} is out of reach from {:.2}",
            plays.feet()
        );
    }
    assert!(found >= 3, "{found}");
}

/// All three, in every order of who does their part first, some of it in vain. Whoever has done it again
/// in the right order after that is through.
#[test]
fn every_order_ends_well() {
    use Side::{Blue, Green, Pink};
    for order in [
        [Pink, Green, Blue],
        [Pink, Blue, Green],
        [Green, Pink, Blue],
        [Green, Blue, Pink],
        [Blue, Pink, Green],
        [Blue, Green, Pink],
    ] {
        let mut plays = Plays::new(60.0);
        // Everybody does something first, if only a little, so that there are all three.
        plays.play(pink()[..4].to_vec());
        plays.turn();
        for side in [Side::Green, Side::Blue] {
            assert_eq!(plays.side(), side);
            let out = side.own(side.lies(inside(side), 0.0, 7.4));
            plays.play(vec![Step::WalkTo(out)]);
            plays.turn();
        }
        assert_eq!(plays.has(), [true; 3]);
        let mut left: Vec<Side> = order.to_vec();
        left.extend(Side::ALL);
        for (k, side) in left.into_iter().enumerate() {
            for _ in 0..3 {
                if plays.side() != side && !plays.open() {
                    plays.turn();
                }
            }
            if plays.open() {
                break;
            }
            assert_eq!(plays.side(), side);
            // In vain they cannot do it all: only as far as they get.
            if k < 3 && order != Side::ALL {
                tries(&mut plays, side);
            } else {
                plays.play(script_of(side));
            }
        }
        plays.wait(1.0);
        assert!(
            plays.open(),
            "{order:?}: {:?}",
            plays.yous.borrow().bath.lamps
        );
    }
}

/// Goes as far as one gets if the others have not done their part.
fn tries(plays: &mut Plays, side: Side) {
    let me = |x, z| side.own(side.lies(x, 0.0, z));
    match side {
        Side::Pink => {
            plays.play(pink());
        }
        Side::Green => {
            plays.play(vec![
                Step::WalkTo(me(2.1, -5.0)),
                Step::Stride(1.5),
                Step::WalkTo(me(6.8, -5.0)),
                Step::WalkTo(me(6.8, -9.0)),
            ]);
            assert!(plays.feet().z > -12.0);
        }
        Side::Blue => {
            // Up to the moat, into it, and out again by the steps.
            plays.play(vec![Step::WalkTo(me(0.0, 7.6)), Step::Stride(1.4)]);
            assert!(plays.feet().y < -1.0, "in the water: {:.2}", plays.feet());
            plays.play(out_of_the_moat());
            assert!(plays.feet().y > -0.01, "out of it: {:.2}", plays.feet());
        }
    }
}

/// From in front of the island to the foot of the steps, and up.
fn out_of_the_moat() -> Vec<Step> {
    let me = |x, z| Side::Blue.own(Side::Blue.lies(x, 0.0, z));
    vec![
        Step::WalkTo(me(3.8, 5.0)),
        Step::WalkTo(me(3.8, 3.7)),
        Step::WalkTo(me(5.4, 3.7)),
        Step::WalkTo(me(5.4, 8.2)),
    ]
}

/// Balls go everywhere but where they should, and into another's air; there are always enough.
#[test]
fn a_ball_thrown_away_is_not_the_last() {
    let mut plays = Plays::new(60.0);
    let me = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    let [x, _, z] = plan::BASKET;
    let throws = [
        ((-5.0, 5.0), me(-8.5, 4.0, 4.5)),
        ((x, z + 1.1), me(8.5, 2.0, 5.0)),
        ((x, z + 1.1), me(2.0, 0.5, 11.8)),
        ((x, z + 1.1), me(-2.0, 9.0, 11.0)),
    ];
    for (from, to) in throws {
        plays.play(vec![
            Step::WalkTo(me(x, 0.0, z + 1.1)),
            Step::LookAt(me(x, 0.6, z)),
            Step::Interact,
            Step::Wait(0.3),
            Step::WalkTo(me(from.0, 0.0, from.1)),
            Step::LookAt(to),
            Step::Throw,
            Step::Wait(0.2),
        ]);
    }
    plays.wait(4.0);
    {
        let yous = plays.yous.borrow();
        let gone: Vec<_> = (yous.bath.balls.iter())
            .filter(|ball| ball.has == super::super::bath::Has::Air && ball.way != Side::Pink)
            .collect();
        assert!(!gone.is_empty(), "none has bent into another's air");
        for ball in &yous.bath.balls {
            assert!(
                ball.at.abs().cmple(HALF + 1.0).all(),
                "out of the room: {ball:?}"
            );
        }
    }
    // Back into the cabin, and again as it should be.
    plays.play(script::home(Side::Pink));
    plays.wait(2.5);
    assert_eq!(plays.yous.borrow().time, Time::Waits);
    for side in Side::ALL {
        plays.play(script_of(side));
        if side != Side::Blue {
            plays.turn();
        }
    }
    assert!(plays.open());
}

/// Whoever has a ball in hand when the goggles are switched leaves it with who they were.
#[test]
fn a_ball_in_the_hand_stays_with_whoever_had_it() {
    let mut plays = Plays::new(60.0);
    plays.play(pink()[..4].to_vec());
    assert!(plays.game.hud().carrying.is_some());
    plays.play(vec![Step::Goggles, Step::Wait(1.4)]);
    assert!(plays.game.hud().carrying.is_none());
    let yous = plays.yous.borrow();
    assert_eq!(yous.side, Side::Green);
    assert_eq!(
        yous.bath.holds(Side::Pink),
        None,
        "at first it is where it was"
    );
    drop(yous);
    plays.play(vec![Step::WalkTo(
        Side::Green.own(Side::Green.lies(5.0, 0.0, 7.0)),
    )]);
    while plays.yous.borrow().bath.holds(Side::Pink).is_none() {
        assert!(
            plays.yous.borrow().seconds() < 9.0,
            "nobody has taken it again"
        );
        plays.tick(&Input::default());
    }
}

/// The shutter comes to rest on whoever stands under it, and whoever is shut in can still go on.
#[test]
fn the_shutter_waits_for_whoever_stands_under_it() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    plays.turn();
    let me = |x, z| Side::Green.own(Side::Green.lies(x, 0.0, z));
    let door = (plan::DOOR.0 + plan::DOOR.1) * 0.5;
    plays.play(vec![Step::WalkTo(me(door, plan::CAGE.4 + 0.9))]);
    while plays.yous.borrow().bath.up < 1.0 {
        assert!(
            !matches!(plays.yous.borrow().time, Time::Up { .. }),
            "the shutter never rose"
        );
        plays.tick(&Input::default());
    }
    plays.play(vec![Step::WalkTo(me(door, plan::CAGE.4)), Step::Wait(0.5)]);
    let feet = plays.feet();
    while plays.yous.borrow().bath.wound > 0.0 {
        plays.wait(0.5);
    }
    plays.wait(1.0);
    assert!(
        plays.feet().distance(feet) < 0.05,
        "it pushed: {:.2}",
        plays.feet()
    );
    let up = plays.yous.borrow().bath.up;
    assert!(up > 0.75, "it came down to {up}");
    // Inside, with the shutter down behind them. It lifts for whoever wants out.
    plays.play(vec![
        Step::WalkTo(me(door, plan::CAGE.4 - 2.0)),
        Step::Wait(3.0),
    ]);
    assert!(plays.yous.borrow().bath.up < 0.1);
    plays.play(vec![
        Step::WalkTo(me(door, plan::CAGE.4 + 1.0)),
        Step::Wait(2.0),
    ]);
    assert!(plays.yous.borrow().bath.up < 0.1);
    plays.play(vec![Step::LookAt(me(door, -9.0)), Step::Stride(1.5)]);
    assert!(plays.feet().z > plan::CAGE.4, "in through a shut shutter");
    plays.turn();
    assert_eq!(plays.side(), Side::Blue);
}

/// The bridge comes down on somebody in the water under it, and on somebody where it ends.
#[test]
fn the_bridge_hurts_nobody() {
    for (x, z, swims) in [(0.0, 5.0, true), (0.0, 7.3, false)] {
        let mut plays = Plays::new(60.0);
        for side in [Side::Pink, Side::Green] {
            plays.play(script_of(side));
            plays.turn();
        }
        let me = |x, z| Side::Blue.own(Side::Blue.lies(x, 0.0, z));
        plays.play(vec![
            Step::WalkTo(me(0.0, 7.6)),
            Step::WalkTo(me(x, z)),
            Step::Wait(1.0),
        ]);
        let mut feet = plays.feet();
        while plays.yous.borrow().bath.down < 1.0 {
            assert!(
                !matches!(plays.yous.borrow().time, Time::Up { .. }),
                "the bridge never came"
            );
            plays.tick(&Input::default());
            assert!(plays.feet().distance(feet) < 0.06, "it pushed");
            feet = plays.feet();
        }
        plays.wait(2.0);
        if swims {
            // Out from under it, up the steps and over.
            plays.play(out_of_the_moat());
            plays.play(vec![Step::WalkTo(me(0.0, 7.8))]);
        }
        plays.play(vec![Step::WalkTo(me(0.0, 2.5))]);
        assert!(plays.feet().y > -0.01, "on the island: {:.2}", plays.feet());
    }
}

/// While the pink one stands about, a ball goes up with the jet, floats, and comes back into the basket. Once
/// somebody has thrown one that is over, and in the green one's turn there are balls over their jet.
#[test]
fn the_water_shows_what_it_is_for() {
    use super::super::bath::{Has, SHOWS};
    let mut plays = Plays::new(60.0);
    let nest = plays.yous.borrow().bath.balls[SHOWS].at;
    plays.play(vec![Step::WalkTo(
        Side::Pink.own(Side::Pink.lies(-4.1, 0.0, 8.8)),
    )]);
    let (mut wet, mut home, mut was) = (0, 0, Has::Air);
    for _ in 0..27 * 60 {
        plays.tick(&Input::default());
        let ball = plays.yous.borrow().bath.balls[SHOWS];
        wet += u32::from(ball.has == Has::Water && was != Has::Water);
        home += u32::from(ball.has == Has::Air && ball.at.distance(nest) < 0.01);
        assert!(
            ball.at.distance(ball.was) < 0.35,
            "it jumps at {:.1}",
            ball.at
        );
        was = ball.has;
    }
    assert!(
        wet >= 2 && home > 60,
        "{wet} times in the water, {home} beats in the basket"
    );
    plays.play(script::home(Side::Pink));
    plays.wait(3.0);
    plays.play(pink());
    plays.turn();
    plays.play(green()[..4].to_vec());
    let yous = plays.yous.borrow();
    let near = (yous.bath.balls.iter())
        .filter(|ball| ball.has == Has::Water && ball.at.x < -0.2)
        .count();
    assert!(near >= 2, "{near} balls float on the side of the green one");
}

/// Up a jet, all round the ball of water, and down again on the cage: one always gets back.
#[test]
fn one_comes_down_from_the_ball_of_water_everywhere() {
    for side in [Side::Pink, Side::Green] {
        for k in 0..8 {
            let mut plays = Plays::new(60.0);
            if side == Side::Green {
                plays.play(pink()[..8].to_vec());
                plays.turn();
            }
            let turn = k as f32 * std::f32::consts::TAU / 8.0;
            let to = side.own(side.lies(turn.cos() * 7.6, 0.0, turn.sin() * 7.6));
            plays.play(vec![
                Step::WalkTo(side.own(side.lies(0.2, 0.0, 0.5))),
                Step::Wait(1.6),
            ]);
            assert!(plays.feet().y > 4.0, "the jet lifts: {:.2}", plays.feet());
            plays.play(vec![Step::LookAt(to), Step::Stride(4.2)]);
            plays.wait(2.5);
            let feet = plays.feet();
            assert!(feet.y < 3.4, "{side:?} {k}: hangs at {feet:.2}");
            let home = side.own(side.lies(0.0, 0.0, 4.0));
            if feet.y < 0.1 {
                plays.play(vec![Step::WalkTo(home)]);
            }
        }
    }
}

/// Nobody gets onto the island before there is a bridge.
#[test]
fn nobody_jumps_over_the_moat() {
    let mut plays = Plays::new(60.0);
    for side in [Side::Pink, Side::Green] {
        plays.play(match side {
            Side::Pink => pink(),
            _ => vec![Step::WalkTo(side.own(side.lies(inside(side), 0.0, 7.4)))],
        });
        plays.turn();
    }
    let me = |x, y, z| Side::Blue.own(Side::Blue.lies(x, y, z));
    for beside in [-0.4, 0.8, 3.6] {
        plays.play(vec![
            Step::WalkTo(me(beside, 0.0, 9.6)),
            Step::LookAt(me(beside, 1.6, 0.0)),
        ]);
        for _ in 0..240 {
            let edge = plays.feet().z < 7.15;
            plays.tick(&Input {
                forward: 1.0,
                sprint: true,
                jump: edge,
                ..Input::default()
            });
            assert!(
                plays.feet().y < -0.2 || plays.feet().z > 3.2,
                "on the island: {:.2}",
                plays.feet()
            );
        }
        plays.play(out_of_the_moat());
    }
}

/// Whoever walks up to who they were claps hands with them.
#[test]
fn one_can_clap_hands_with_who_one_was() {
    let mut plays = Plays::new(60.0);
    for side in [Side::Pink, Side::Green] {
        plays.play(script_of(side));
        plays.turn();
        let me = plays.side();
        // And waves to them from the cabin: that is reaching for nothing.
        assert!(plays.yous.borrow().waved > 1.0);
        plays.play(vec![
            Step::LookAt(me.own(me.lies(-4.0, 6.0, 0.0))),
            Step::Interact,
        ]);
        assert!(plays.yous.borrow().waved < 1.0);
        let there = me.lies(7.4, 0.0, 7.4);
        let mut claps = false;
        let mut runner = ScriptRunner::new(vec![
            Step::WalkTo(me.own(me.lies(5.4, 0.0, 7.6))),
            Step::LookAt(me.own(there) + Vec3::Y * 1.3),
        ]);
        while !runner.finished() {
            let view = plays.game.player().view();
            let input = runner.tick(1.0 / plays.rate, &view).input;
            plays.tick(&input);
        }
        // Time goes on until they stand on their plate.
        while !plays.yous.borrow().lamps()[(me as usize) - 1] {
            plays.tick(&Input::default());
        }
        plays.wait(0.5);
        let mut runner = ScriptRunner::new(vec![Step::WalkTo(me.own(there))]);
        while !runner.finished() {
            let view = plays.game.player().view();
            let input = runner.tick(1.0 / plays.rate, &view).input;
            plays.tick(&input);
            claps |= plays.yous.borrow().clap.is_some();
        }
        assert!(claps, "{me:?} at {:.2}", plays.feet());
        plays.play(script::home(me));
        plays.wait(2.5);
    }
}

/// Whoever is the last to have done their part is taken out by the water, from whichever floor.
#[test]
fn everybody_gets_out_through_the_iris() {
    for last in [Side::Pink, Side::Green] {
        let mut plays = Plays::new(60.0);
        for side in Side::ALL {
            let mut steps = script_of(side);
            if side == last {
                // All but the way to their plate, which is the last thing they do.
                let plate = side.own(plan::plate(side));
                steps.truncate(
                    (steps.iter().position(|step| *step == Step::WalkTo(plate)))
                        .expect("they go there"),
                );
            }
            plays.play(steps);
            plays.turn();
        }
        assert!(!plays.open());
        while plays.side() != last {
            plays.turn();
        }
        plays.play(script_of(last));
        for _ in 0..40 {
            plays.wait(1.0);
            if plays.open() {
                break;
            }
        }
        assert!(
            plays.open(),
            "{last:?}: {:?}",
            plays.yous.borrow().bath.lamps
        );
        plays.play(vec![Step::WalkTo(last.own(last.lies(0.2, 0.0, 0.5)))]);
        plays.wait(9.0);
        assert_eq!(
            plays.yous.borrow().time,
            Time::Out,
            "{last:?} at {:.2}",
            plays.feet()
        );
        plays.play(vec![Step::Wait(0.5), Step::Stride(1.0)]);
    }
}

/// Minutes of nonsense: every key there is, at random. Nobody leaves the room or is moved, and after it all
/// can still be done.
#[test]
fn whatever_was_done_it_can_still_be_solved() {
    for seed in 0..6_u32 {
        let mut plays = Plays::new(60.0);
        let hash = |n: u32| {
            let x = (n ^ seed.wrapping_mul(0x1656_67B1)).wrapping_mul(0x9E37_79B1);
            let x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA77);
            ((x >> 9) & 0xffff) as f32 / 65_535.0
        };
        for tick in 0..60 * 150 {
            let spell = tick / 45;
            let once = tick % 45 == 0;
            let input = Input {
                forward: if hash(spell) < 0.75 { 1.0 } else { -0.5 },
                strafe: hash(spell + 10_000) * 2.0 - 1.0,
                sprint: hash(spell + 20_000) < 0.4,
                jump: once && hash(spell + 30_000) < 0.3,
                look_yaw: (hash(spell + 40_000) - 0.5) * 0.09,
                look_pitch: (hash(spell + 50_000) - 0.5) * 0.03,
                interact: once && hash(spell + 60_000) < 0.6,
                interact_held: hash(spell + 80_000) < 0.4,
                throw: once && hash(spell + 90_000) < 0.2,
                goggles: once && hash(spell + 70_000) < 0.06,
                ..Input::default()
            };
            plays.tick(&input);
        }
        plays.wait(1.1);
        if plays.open() {
            continue;
        }
        for side in Side::ALL {
            plays.turn();
            for _ in 0..3 {
                if plays.side() != side {
                    plays.turn();
                }
            }
            assert_eq!(plays.side(), side, "seed {seed}");
            plays.play(script_of(side));
        }
        plays.wait(1.0);
        assert!(plays.open(), "seed {seed}: {:?}", plays.yous.borrow().bath);
    }
}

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
