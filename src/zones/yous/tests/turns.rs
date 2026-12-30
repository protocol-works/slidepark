//! Whose turn it is: where they open their eyes, which attempt stays, and what the clock says.

use super::super::bath::{Bath, LIES};
use super::*;

/// The goggles, over and over, at every moment there is: it is always the next one's turn, and nothing that has been
/// done is lost.
#[test]
fn switching_over_and_over_does_no_harm() {
    let mut plays = Plays::new(60.0);
    let press = Input {
        goggles: true,
        ..Input::default()
    };
    for round in 0..30 {
        assert_eq!(plays.side(), Side::ALL[round % 3]);
        plays.tick(&press);
        plays.wait(0.16 + 0.17 * (round % 9) as f32);
    }
    assert_eq!(plays.has(), [true; 3], "all of them stand there");
    plays.wait(4.0);
    plays.play(pink());
    for round in 1..40 {
        plays.tick(&press);
        plays.wait(0.16 + 0.17 * (round % 9) as f32);
        assert_eq!(plays.side(), Side::ALL[round % 3]);
    }
    assert_eq!(plays.yous.borrow().has_done(Side::Pink), Some(Worth::All));
    while plays.side() != Side::Green {
        plays.tick(&press);
        plays.wait(0.4);
    }
    plays.wait(4.0);
    plays.play(green());
    plays.turn();
    assert_eq!(plays.side(), Side::Blue);
    plays.play(blue());
    plays.wait(1.0);
    assert!(plays.open());
    // And now they do nothing but shut an eye.
    let feet = plays.feet();
    plays.tick(&press);
    plays.wait(1.2);
    assert!(plays.open() && plays.side() == Side::Blue);
    assert!(plays.feet().distance(feet) < 0.1);
}

/// Two presses in one breath are two turns, and one is told who one is.
#[test]
fn no_press_is_lost() {
    let mut plays = Plays::new(60.0);
    for side in [Side::Pink, Side::Blue, Side::Green, Side::Pink] {
        assert_eq!(plays.side(), side);
        plays.play(vec![Step::Goggles, Step::Goggles, Step::Wait(0.5)]);
    }
    assert_eq!(plays.side(), Side::Blue);
    let says = plays.game.hud().objective;
    assert!(says.starts_with("Blue again."), "{says}");
}

/// Whoever holds the switch down begins their own turn again, wherever they are, and what they did before stays if it
/// was more.
#[test]
fn holding_the_switch_begins_ones_own_turn_again() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    assert!(plays.yous.borrow().lamps()[0]);
    plays.play(vec![Step::HoldGoggles(0.7), Step::Wait(0.3)]);
    assert_eq!(plays.side(), Side::Green, "that was a press");
    plays.play(vec![Step::HoldGoggles(1.3), Step::Wait(1.0)]);
    assert_eq!(plays.side(), Side::Green, "that was not");
    assert_eq!(
        plays.has(),
        [true, false, false],
        "and nobody is left behind"
    );
    // In the middle of it all.
    let me = |x, z| Side::Green.own(Side::Green.lies(x, 0.0, z));
    plays.play(vec![Step::WalkTo(me(4.0, 4.0)), Step::Wait(1.0)]);
    let at = plays.feet();
    plays.play(vec![Step::HoldGoggles(1.3), Step::Wait(0.6)]);
    assert!(plays.feet().distance(at) > 3.0 && plays.feet().z > plan::SILL);
    assert_eq!(plays.has(), [true, true, false]);
    assert!(plays.yous.borrow().seconds() < 1e-3);
    // Less than that is thrown away, and one hears of it now.
    plays.play(vec![Step::HoldGoggles(1.3), Step::Wait(0.6)]);
    plays.play(vec![Step::WalkTo(me(5.6, 8.9)), Step::Wait(0.2)]);
    let robe = plays.yous.borrow().robes[1].clone();
    plays.play(vec![Step::HoldGoggles(1.1), Step::Wait(0.2)]);
    assert!(plays.yous.borrow().robes[1] == robe);
    assert_eq!(plays.side(), Side::Green);
}

/// The first picture of a turn is that of its beginning: nothing of the turn before is left, not for a frame.
#[test]
fn a_turn_begins_with_everything_as_it_was() {
    let mut plays = Plays::new(60.0);
    let fresh = Bath::default();
    for k in 0..7 {
        let side = plays.side();
        plays.play(script_of(side));
        if plays.open() {
            break;
        }
        plays.tick(&Input {
            goggles: true,
            ..Input::default()
        });
        for tick in 0..90 {
            let yous = plays.yous.borrow();
            if yous.side != side {
                assert_eq!(yous.bath, fresh, "turn {k}, tick {tick}");
                assert!(yous.seconds() < 1e-6 && yous.lamps() == [false; 3]);
                for (index, ball) in fresh.balls.iter().enumerate() {
                    if index == LIES {
                        continue;
                    }
                    let at = plays.game.item_at(index).expect("there are balls");
                    let own = yous.side.own(ball.at);
                    assert!(
                        at.distance(own) < 1e-3,
                        "ball {index} at {at:.2}, not {own:.2}"
                    );
                }
            }
            drop(yous);
            plays.tick(&Input::default());
        }
        assert_ne!(plays.side(), side);
        plays.wait(2.0);
    }
}

/// Always out of the cabin, and level, wherever somebody looked last. And whoever they were stands there on the wall at
/// arm's length, their collar at the height of the eyes.
#[test]
fn eyes_open_on_the_room_and_on_who_one_was() {
    let mut plays = Plays::new(60.0);
    let mut before: Option<Side> = None;
    for side in [Side::Pink, Side::Green, Side::Blue, Side::Pink, Side::Green] {
        assert_eq!(plays.side(), side);
        if let Some(last) = before {
            let view = plays.game.player().view();
            let turned = if side == Side::Pink { 0.0 } else { -0.52 };
            assert!(
                (view.yaw - turned).abs() < 1e-3 && view.pitch.abs() < 1e-3,
                "{side:?}"
            );
            assert_eq!(plays.yous.borrow().bath, Bath::default());
            if side != Side::Pink {
                let robe = plays.yous.borrow().robe(last).expect("they are there");
                // From collar to slippers in the picture, which reaches forty-five degrees to either side.
                let [head, feet] = [1.48, 0.0].map(|high| {
                    let to = side.own(robe.feet - last.down() * high) - view.eye;
                    assert!((1.2..3.4).contains(&to.length()) && to.y.abs() < 0.3);
                    (to.x.atan2(-to.z) + view.yaw).to_degrees()
                });
                println!("{side:?}: from {head:.0} to {feet:.0} degrees to the right");
                assert!(head > -20.0 && feet < 32.0 && head < feet);
            }
        }
        // Somewhere else, looking elsewhere.
        plays.play(vec![
            Step::WalkTo(side.own(side.lies(inside(side) - 0.6, 0.0, 7.9))),
            Step::LookAt(side.own(side.lies(8.0, 9.0, 11.0))),
            Step::Wait(0.3),
            Step::Goggles,
            Step::Wait(0.2),
        ]);
        before = Some(side);
    }
}

/// The clock begins at nought when the player steps out, and goes round in every turn of everybody.
#[test]
fn the_clock_runs_in_every_turn() {
    let mut plays = Plays::new(60.0);
    for turn in 0..7 {
        let side = plays.side();
        assert_eq!(side, Side::ALL[turn % 3]);
        {
            let yous = plays.yous.borrow();
            assert!(
                yous.seconds() < 1e-3,
                "{side:?} begins at {}",
                yous.seconds()
            );
            assert!(
                !yous.lamps()[side as usize],
                "{side:?} has not been to their plate"
            );
        }
        plays.play(vec![
            Step::WalkTo(side.own(side.lies(inside(side), 0.0, 7.9))),
            Step::Wait(6.0),
        ]);
        let gone = plays.yous.borrow().seconds();
        assert!((6.0..9.0).contains(&gone), "{side:?}, turn {turn}: {gone}");
        plays.play(vec![Step::Goggles, Step::Wait(0.2)]);
        let next = plays.side();
        assert!(!plays.yous.borrow().lamps()[next as usize]);
        plays.wait(3.6);
    }
}

/// Everybody meets somebody at least once in a turn, two steps away or less: they open their eyes before them.
#[test]
fn their_ways_cross() {
    let mut plays = Plays::new(60.0);
    for side in Side::ALL {
        let mut nearest = f32::INFINITY;
        let mut steps = vec![Step::Wait(3.8)];
        if side != Side::Pink {
            steps.insert(0, Step::Goggles);
        }
        steps.extend(script_of(side));
        let mut runner = ScriptRunner::new(steps);
        while !runner.finished() {
            let mut view = plays.game.player().view();
            view.item = runner.seeks().and_then(|item| plays.game.item_at(item));
            let scripted = runner.tick(1.0 / 60.0, &view);
            plays.tick(&scripted.input);
            let yous = plays.yous.borrow();
            for other in Side::ALL {
                if let Some(robe) = yous.robe(other).filter(|_| yous.side == side) {
                    let theirs = robe.feet - other.down() * 1.2;
                    nearest = nearest.min(theirs.distance(yous.feet - side.down() * 1.2));
                }
            }
        }
        assert_eq!(plays.side(), side);
        println!("{side:?} comes within {nearest:.2} m of somebody");
        assert!(
            side == Side::Pink || nearest < 2.8,
            "{side:?}: {nearest:.2}"
        );
    }
}

/// An attempt that did less leaves the one before it as it was, and one sees that it does.
#[test]
fn the_better_attempt_stays() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    plays.turn();
    plays.play(green());
    plays.turn();
    let kept = plays.yous.borrow().robes.clone();
    let walk = |side: Side| Step::WalkTo(side.own(side.lies(inside(side), 0.0, 6.6)));
    for round in 0..2 {
        // Blue does nothing, pink looks out for a moment, green waits in the cabin.
        plays.turn();
        assert_eq!(plays.side(), Side::Pink);
        plays.play(vec![walk(Side::Pink), Step::Goggles, Step::Wait(0.2)]);
        assert_eq!(
            plays.yous.borrow().dropped,
            Some(Side::Pink),
            "{round}: that was less"
        );
        plays.wait(3.8);
        assert_eq!(plays.side(), Side::Green);
        plays.turn();
        assert_eq!(
            plays.yous.borrow().dropped,
            None,
            "nobody stepped out: there is nothing to say"
        );
        assert_eq!(plays.side(), Side::Blue);
        assert_eq!(plays.has(), [true; 3]);
    }
    {
        let now = &plays.yous.borrow().robes;
        assert!(now[0] == kept[0] && now[1] == kept[1]);
    }
    plays.play(blue());
    plays.wait(1.0);
    assert!(plays.open());
}

/// Lit beats something beats a walk, whatever helps another beats that, and the last of equals stays.
#[test]
fn what_an_attempt_is_worth() {
    let mut plays = Plays::new(60.0);
    let me = |x, z| Side::Pink.own(Side::Pink.lies(x, 0.0, z));
    let round = |plays: &mut Plays, steps: Vec<Step>| {
        plays.play(steps);
        for _ in 0..3 {
            plays.turn();
        }
        assert_eq!(plays.side(), Side::Pink);
        plays.yous.borrow().has_done(Side::Pink)
    };
    let [x, _, z] = plan::PLATES[0];
    let ball = pink()[..5].to_vec();
    let wheel: Vec<Step> = pink()[8..].iter().take(4).cloned().collect();
    assert_eq!(round(&mut plays, vec![]), Some(Worth::Nothing));
    assert_eq!(
        round(&mut plays, vec![Step::WalkTo(me(-4.1, 6.6))]),
        Some(Worth::Walked)
    );
    assert_eq!(round(&mut plays, ball.clone()), Some(Worth::Did));
    assert_eq!(
        round(&mut plays, vec![Step::WalkTo(me(x, z))]),
        Some(Worth::Lit)
    );
    assert_eq!(round(&mut plays, ball), Some(Worth::Lit));
    assert_eq!(round(&mut plays, wheel), Some(Worth::Worked));
    assert_eq!(
        round(&mut plays, vec![Step::WalkTo(me(x, z))]),
        Some(Worth::Worked)
    );
    assert_eq!(round(&mut plays, pink()), Some(Worth::All));
}

/// Out of the cabin and in again: everything runs back, and nobody has to press anything.
#[test]
fn going_back_into_the_cabin_begins_again() {
    let mut plays = Plays::new(60.0);
    let out = Side::Pink.own(Side::Pink.lies(inside(Side::Pink), 0.0, 9.3));
    for _ in 0..3 {
        plays.play(vec![Step::WalkTo(out), Step::Wait(3.0)]);
        assert!(matches!(plays.yous.borrow().time, Time::Runs { .. }));
        plays.play(script::home(Side::Pink));
        plays.wait(0.6);
        assert_eq!(plays.yous.borrow().time, Time::Waits);
        assert_eq!(plays.has(), [false; 3], "that was nothing");
    }
    // In the middle of it.
    plays.play(pink()[..9].to_vec());
    plays.play(script::home(Side::Pink));
    plays.wait(0.6);
    {
        let yous = plays.yous.borrow();
        assert_eq!((yous.time, yous.side), (Time::Waits, Side::Pink));
        assert_eq!(yous.bath, Bath::default());
    }
    assert_eq!(plays.has(), [true, false, false]);
    // Whoever only steps back over the sill has not given up.
    plays.play(vec![Step::WalkTo(out), Step::Wait(1.0)]);
    let ran = plays.yous.borrow().seconds();
    for forward in [-1.0, 1.0] {
        for _ in 0..120 {
            if plan::in_cabin(Side::Pink, plays.yous.borrow().feet) == (forward < 0.0) {
                break;
            }
            plays.tick(&Input {
                forward,
                ..Input::default()
            });
        }
        plays.wait(0.1);
    }
    let still = plays.yous.borrow().seconds();
    println!("{ran:.2} s, and {still:.2} s after a step back in");
    assert!(still > ran);
    // Out again at once.
    plays.play(pink());
    plays.play(script::home(Side::Pink));
    plays.wait(0.5);
    plays.play(vec![Step::WalkTo(out), Step::Wait(1.0)]);
    let yous = plays.yous.borrow();
    assert!(
        matches!(yous.time, Time::Runs { .. }) && yous.seconds() < 2.0,
        "{:?}",
        yous.time
    );
}

/// When one's time is over the lids shut by themselves after a moment, and it is the next one's turn: nobody walks
/// about in a turn that is dead.
#[test]
fn when_time_is_up_the_next_one_comes() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    while !matches!(plays.yous.borrow().time, Time::Up { .. }) {
        plays.tick(&Input::default());
    }
    plays.wait(0.2);
    let objective = plays.game.hud().objective;
    assert!(objective.contains("somebody else"), "{objective}");
    plays.wait(LINGERS - 0.4);
    assert_eq!(plays.side(), Side::Pink, "time to read it");
    plays.wait(0.4);
    assert_eq!(plays.side(), Side::Green);
    assert_eq!(plays.yous.borrow().has_done(Side::Pink), Some(Worth::All));
    plays.wait(4.0);
    // And so on, for somebody who only stands about.
    for side in [Side::Green, Side::Blue, Side::Pink] {
        assert_eq!(plays.side(), side);
        plays.play(vec![Step::WalkTo(side.own(side.lies(
            inside(side),
            0.0,
            7.4,
        )))]);
        plays.wait(45.0 + LINGERS + 3.6);
    }
    assert_eq!(
        plays.yous.borrow().has_done(Side::Pink),
        Some(Worth::All),
        "that stays"
    );
}

/// The tap makes everybody's time go four times as fast, and shuts when something happens.
#[test]
fn the_tap_hurries_everybody() {
    let mut plays = Plays::new(60.0);
    let steps = |side: Side| {
        let [x, y, z] = plan::tap(side);
        let me = |x, y, z| side.own(side.lies(x, y, z));
        vec![
            Step::WalkTo(me(x - 0.1, 0.0, z - 1.15)),
            Step::LookAt(me(x, y + 0.1, z - 0.15)),
        ]
    };
    plays.play(steps(Side::Pink));
    let from = plays.yous.borrow().seconds();
    plays.play(vec![Step::Hold(1.0)]);
    let went = plays.yous.borrow().seconds() - from;
    assert!(
        (2.5..4.4).contains(&went),
        "alone it hurries as well: {went}"
    );
    plays.play(pink());
    plays.turn();
    plays.play(steps(Side::Green));
    let from = plays.yous.borrow().seconds();
    plays.play(vec![Step::Hold(1.0)]);
    assert!(plays.yous.borrow().pours() || plays.yous.borrow().bath.up > 0.7);
    let went = plays.yous.borrow().seconds() - from;
    assert!((2.5..4.4).contains(&went), "{went}");
    plays.play(vec![Step::Hold(6.0)]);
    let yous = plays.yous.borrow();
    assert!(
        yous.bath.up >= 0.8 && yous.bath.up <= 1.0,
        "it stopped when the shutter was up"
    );
    assert_ne!(yous.tap, Tap::Pours);
}

/// The clock knows when the shutter will be up and when the bridge will be down.
#[test]
fn the_clock_knows_what_is_coming() {
    let mut plays = Plays::new(60.0);
    plays.play(pink());
    let opens = plays.yous.borrow().arcs[0];
    let marked = opens.iter().filter(|on| **on).count();
    assert!((20..36).contains(&marked), "{opens:?}");
    plays.turn();
    {
        let yous = plays.yous.borrow();
        let off = yous.arcs[0]
            .iter()
            .zip(&opens)
            .filter(|(a, b)| a != b)
            .count();
        assert!(off <= 2, "{opens:?}\n{:?}", yous.arcs[0]);
        assert!(!yous.arcs[1].contains(&true));
    }
    plays.play(green());
    assert!(plays.yous.borrow().arcs[1].contains(&true));
    plays.turn();
    let yous = plays.yous.borrow();
    let from = yous.arcs[1]
        .iter()
        .position(|on| *on)
        .expect("the bridge comes");
    assert!(
        yous.arcs[1][from..].iter().all(|on| *on),
        "and stays: {:?}",
        yous.arcs[1]
    );
}

/// Who one was stays until one has gone past them, however soon one sets off.
#[test]
fn who_one_was_waits_until_one_is_past() {
    let mut plays = Plays::new(60.0);
    let mut back = |past: bool| {
        plays.play(vec![Step::Goggles]);
        while !plays.game.eyes_shut() {
            plays.tick(&Input::default());
        }
        // Who they are now they know once the lids open.
        plays.wait(0.4);
        let (from, side) = (plays.seconds(), plays.side());
        if past {
            let x = inside(side) + 0.7;
            plays.play(vec![Step::WalkTo(side.own(side.lies(x, 0.0, 7.9)))]);
        }
        while matches!(plays.yous.borrow().time, Time::Back { .. }) {
            plays.tick(&Input::default());
        }
        plays.seconds() - from
    };
    let _first = back(false);
    let (waits, hurries) = (back(false), back(true));
    println!("{waits:.2} s, {hurries:.2} s");
    assert!(waits > hurries + 0.2 && waits > 2.0);
}

/// Whoever stands before the cage hears that it comes too late, while there is still a way to do better.
#[test]
fn one_is_told_what_comes_too_late() {
    let says = |waits: f32| {
        let mut plays = Plays::new(60.0);
        plays.wait(0.2);
        let mut steps = vec![
            Step::WalkTo(Side::Pink.own(Side::Pink.lies(inside(Side::Pink), 0.0, 9.0))),
            Step::Wait(waits),
        ];
        // Only the wheel.
        steps.extend(pink()[8..].iter().take(4).cloned());
        plays.play(steps);
        plays.turn();
        let [door, z] = [(plan::DOOR.0 + plan::DOOR.1) * 0.5, plan::CAGE.4 + 1.2];
        plays.play(vec![Step::WalkTo(
            Side::Green.own(Side::Green.lies(door, 0.0, z)),
        )]);
        {
            let yous = plays.yous.borrow();
            let opens = yous.arcs[0].iter().position(|on| *on);
            println!("at {:.1} s, it opens at {opens:?}", yous.seconds());
        }
        plays.game.hud().objective.to_string()
    };
    let (soon, late) = (says(0.0), says(30.0));
    println!("{soon} / {late}");
    assert!(late.contains("too late") && !soon.contains("too late"));
}
