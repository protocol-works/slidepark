//! What nobody is supposed to do, and everybody does.

use super::*;

/// The goggles, over and over, at every moment there is. Until something has been done there is nobody
/// else; after that nobody is skipped who is needed next.
#[test]
fn switching_over_and_over_does_no_harm() {
    let mut plays = Plays::new(60.0);
    let press = Input {
        goggles: true,
        ..Input::default()
    };
    for _ in 0..30 {
        plays.tick(&press);
        plays.wait(0.23);
        assert_eq!(plays.side(), Side::Pink, "there is nobody else yet");
    }
    plays.wait(1.5);
    plays.play(pink());
    for round in 0..40 {
        plays.tick(&press);
        plays.wait(0.1 + 0.17 * (round % 9) as f32);
        assert_ne!(plays.side(), Side::Blue, "nobody has let the bridge down");
        assert_eq!(plays.has(), [true, false, false]);
    }
    if plays.side() == Side::Pink {
        plays.wait(1.1);
        plays.tick(&press);
    }
    plays.wait(4.0);
    plays.play(green());
    plays.turn();
    assert_eq!(plays.side(), Side::Blue);
    plays.play(blue());
    assert!(plays.open());
    // And now they do nothing but shut an eye.
    let feet = plays.feet();
    plays.tick(&press);
    plays.wait(1.2);
    assert!(plays.open() && plays.side() == Side::Blue);
    assert!(plays.feet().distance(feet) < 0.1);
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
        plays.play(pink()[..3].to_vec());
        plays.turn();
        for side in [Side::Green, Side::Blue] {
            assert_eq!(plays.side(), side);
            let out = side.own(side.lies(INSIDE, 0.0, 7.4));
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
        assert!(plays.open(), "{order:?}: {:?}", plays.yous.borrow().bath.lamps);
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
            assert!(ball.at.abs().cmple(HALF + 1.0).all(), "out of the room: {ball:?}");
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
    assert!(yous.shown().holds(Side::Pink).is_some());
}

/// An attempt that did nothing leaves the one before it as it was, and so does one that only walked.
#[test]
fn nothing_done_undoes_nothing() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    plays.turn();
    plays.play(green());
    plays.turn();
    let kept = plays.yous.borrow().robes.clone();
    let walk = |side: Side| Step::WalkTo(side.own(side.lies(INSIDE, 0.0, 7.4)));
    for _ in 0..2 {
        // Blue does nothing, pink looks out for a moment, green waits in the cabin.
        plays.turn();
        assert_eq!(plays.side(), Side::Pink);
        plays.play(vec![walk(Side::Pink)]);
        plays.turn();
        assert_eq!(plays.side(), Side::Green);
        plays.turn();
        assert_eq!(plays.side(), Side::Blue);
        assert_eq!(plays.has(), [true, true, false]);
    }
    let now = plays.yous.borrow().robes.clone();
    assert!(now == kept);
    plays.play(blue());
    assert!(plays.open());
}

/// Out of the cabin and in again: everything runs back, and nobody has to press anything.
#[test]
fn going_back_into_the_cabin_begins_again() {
    let mut plays = Plays::new(60.0);
    let out = Side::Pink.own(Side::Pink.lies(INSIDE, 0.0, 9.3));
    for _ in 0..3 {
        plays.play(vec![Step::WalkTo(out), Step::Wait(3.0)]);
        // Nobody has done anything yet: there is all the time in the world to look about.
        assert_eq!(plays.yous.borrow().time, Time::Waits);
        plays.play(script::home(Side::Pink));
        plays.wait(0.3);
        assert_eq!(plays.yous.borrow().time, Time::Waits);
        assert_eq!(plays.has(), [false; 3], "that was nothing");
    }
    // In the middle of it.
    plays.play(pink()[..8].to_vec());
    plays.play(script::home(Side::Pink));
    plays.wait(2.4);
    {
        let yous = plays.yous.borrow();
        assert_eq!((yous.time, yous.side), (Time::Waits, Side::Pink));
        assert_eq!(yous.bath, super::super::bath::Bath::default());
    }
    assert_eq!(plays.has(), [true, false, false]);
    // Out again before everything has run back.
    plays.play(pink());
    plays.play(script::home(Side::Pink));
    plays.play(vec![Step::WalkTo(out), Step::Wait(1.0)]);
    let yous = plays.yous.borrow();
    assert!(matches!(yous.time, Time::Runs { .. }) && yous.seconds() < 2.0, "{:?}", yous.time);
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
        assert!(plays.yous.borrow().time != Time::Up, "the shutter never rose");
        plays.tick(&Input::default());
    }
    plays.play(vec![Step::WalkTo(me(door, plan::CAGE.4)), Step::Wait(0.5)]);
    let feet = plays.feet();
    plays.wait(20.0);
    assert!(plays.feet().distance(feet) < 0.05, "it pushed: {:.2}", plays.feet());
    let up = plays.yous.borrow().bath.up;
    assert!(up > 0.75, "it came down to {up}");
    // Inside, with the shutter down behind them. It lifts for whoever wants out.
    plays.play(vec![Step::WalkTo(me(door, plan::CAGE.4 - 2.0)), Step::Wait(3.0)]);
    assert!(plays.yous.borrow().bath.up < 0.1);
    plays.play(vec![Step::WalkTo(me(door, plan::CAGE.4 + 1.0)), Step::Wait(2.0)]);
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
        plays.play(vec![Step::WalkTo(me(0.0, 7.6)), Step::WalkTo(me(x, z)), Step::Wait(1.0)]);
        let mut feet = plays.feet();
        while plays.yous.borrow().bath.down < 1.0 {
            assert!(plays.yous.borrow().time != Time::Up, "the bridge never came");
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

/// The time runs out on somebody who does nothing about it: the next one's turn, or home.
#[test]
fn when_time_is_up_it_waits() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    plays.wait(50.0);
    assert_eq!(plays.yous.borrow().time, Time::Up);
    let objective = plays.game.hud().objective;
    assert!(objective.contains("somebody else"), "{objective}");
    plays.turn();
    assert_eq!(plays.side(), Side::Green);
    plays.play(vec![Step::WalkTo(Side::Green.own(Side::Green.lies(6.5, 0.0, 6.0)))]);
    plays.wait(50.0);
    plays.play(script::home(Side::Green));
    plays.wait(2.4);
    assert_eq!(plays.yous.borrow().time, Time::Waits);
}

/// The tap makes everybody's time go four times as fast, and shuts when something happens.
#[test]
fn the_tap_hurries_everybody() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    plays.turn();
    let [x, y, z] = plan::TAP;
    let me = |x, y, z| Side::Green.own(Side::Green.lies(x, y, z));
    plays.play(vec![
        Step::WalkTo(me(x - 0.9, 0.0, z - 1.3)),
        Step::LookAt(me(x, y, z - 0.1)),
    ]);
    let from = plays.yous.borrow().seconds();
    plays.play(vec![Step::Hold(1.0)]);
    let went = plays.yous.borrow().seconds() - from;
    assert!((2.5..4.4).contains(&went), "{went}");
    plays.play(vec![Step::Hold(3.0)]);
    let yous = plays.yous.borrow();
    assert!(yous.bath.up >= 0.8 && yous.bath.up <= 1.0, "it stopped when the shutter was up");
    assert_ne!(yous.tap, Tap::Pours);
    assert_eq!(yous.has_done(Side::Pink), Worth::Did);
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
            _ => vec![Step::WalkTo(side.own(side.lies(INSIDE, 0.0, 7.4)))],
        });
        plays.turn();
    }
    let me = |x, y, z| Side::Blue.own(Side::Blue.lies(x, y, z));
    for beside in [-0.4, 0.8, 3.6] {
        plays.play(vec![Step::WalkTo(me(beside, 0.0, 9.6)), Step::LookAt(me(beside, 1.6, 0.0))]);
        for _ in 0..240 {
            let edge = plays.feet().z < 7.15;
            plays.tick(&Input {
                forward: 1.0,
                sprint: true,
                jump: edge,
                ..Input::default()
            });
            assert!(plays.feet().y < -0.2 || plays.feet().z > 3.2, "on the island: {:.2}", plays.feet());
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
        plays.play(vec![Step::LookAt(me.own(me.lies(-4.0, 6.0, 0.0))), Step::Interact]);
        assert!(plays.yous.borrow().waved < 1.0);
        let there = me.lies(7.4, 0.0, 7.2);
        let mut claps = false;
        let mut runner = ScriptRunner::new(vec![
            Step::WalkTo(me.own(me.lies(7.6, 0.0, 9.4))),
            Step::LookAt(me.own(there) + Vec3::Y * 1.3),
        ]);
        while !runner.finished() {
            let view = plays.game.player().view();
            let input = runner.tick(1.0 / plays.rate, &view).input;
            plays.tick(&input);
        }
        // Time goes on until they stand on their plate.
        plays.wait(27.0);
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
                    (steps.iter().position(|step| *step == Step::WalkTo(plate))).expect("they go there"),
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
        assert!(plays.open(), "{last:?}: {:?}", plays.yous.borrow().bath.lamps);
        plays.play(vec![Step::WalkTo(last.own(last.lies(0.2, 0.0, 0.5)))]);
        plays.wait(9.0);
        assert_eq!(plays.yous.borrow().time, Time::Out, "{last:?} at {:.2}", plays.feet());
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
