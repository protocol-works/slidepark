//! Whose turn it is: where they open their eyes, which attempt stays, and what the clock says.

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

/// The first switch does the real thing, whatever has been done before it: they are the next one, and whoever they
/// were stands there, near enough to be seen by somebody who looks level.
#[test]
fn the_first_switch_shows_who_one_was() {
    let me = |x, z| Side::Pink.own(Side::Pink.lies(x, 0.0, z));
    let first: [Vec<Step>; 4] = [
        vec![Step::Wait(0.5)],
        vec![Step::WalkTo(me(-4.0, 8.2)), Step::Wait(0.5)],
        vec![Step::WalkTo(me(plan::BASKET[0], plan::BASKET[2] + 1.2))],
        pink(),
    ];
    for (k, steps) in first.into_iter().enumerate() {
        let mut plays = Plays::new(60.0);
        plays.play(steps);
        plays.play(vec![Step::Goggles, Step::Wait(0.3)]);
        assert_eq!(plays.side(), Side::Green);
        let view = plays.game.player().view();
        assert!(
            (-0.11..0.39).contains(&view.pitch),
            "{k}: level is {:.2}",
            view.pitch
        );
        let yous = plays.yous.borrow();
        let robe = yous.robe(Side::Pink).expect("they are there");
        let chest = Side::Green.own(robe.feet - Side::Pink.down() * 1.1);
        let way = (chest - view.eye).normalize();
        let up = way.y.asin() - view.pitch;
        println!(
            "{k}: {:.1} m away, {:.0} degrees over the middle",
            chest.distance(view.eye),
            up.to_degrees()
        );
        assert!(up.abs() < 0.56, "{k}: out of the picture by {up:.2}");
        let ahead = Vec3::new(-view.yaw.sin(), 0.0, -view.yaw.cos());
        assert!(
            way.with_y(0.0).normalize().dot(ahead) > 0.93,
            "{k}: they look elsewhere"
        );
    }
}

/// Level, whoever comes after whomever.
#[test]
fn eyes_open_level() {
    let mut plays = Plays::new(60.0);
    for side in [Side::Pink, Side::Green, Side::Blue, Side::Pink, Side::Green] {
        assert_eq!(plays.side(), side);
        let up = side.own(side.lies(0.0, 9.0, 0.0));
        plays.play(vec![
            Step::WalkTo(side.own(side.lies(inside(side), 0.0, 7.9))),
            Step::LookAt(up),
            Step::Wait(0.3),
            Step::Goggles,
            Step::Wait(0.2),
        ]);
        let pitch = plays.game.player().view().pitch;
        assert!(
            (-0.11..0.39).contains(&pitch),
            "after {side:?} at {pitch:.2}"
        );
        plays.wait(3.6);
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
        // While everything still runs back nobody's own lamp burns.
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
        plays.wait(0.3);
        assert_eq!(plays.yous.borrow().time, Time::Waits);
        assert_eq!(plays.has(), [false; 3], "that was nothing");
    }
    // In the middle of it.
    plays.play(pink()[..9].to_vec());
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

/// The tap makes everybody's time go four times as fast, and shuts when something happens. As long as there is nobody
/// to hurry it is only a tap.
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
        (0.9..1.2).contains(&went),
        "there is nobody to hurry: {went}"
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
    let opens = plays.yous.borrow().opens;
    let marked = opens.iter().filter(|on| **on).count();
    assert!((8..20).contains(&marked), "{opens:?}");
    plays.turn();
    {
        let yous = plays.yous.borrow();
        let off = yous
            .opens
            .iter()
            .zip(&opens)
            .filter(|(a, b)| a != b)
            .count();
        assert!(off <= 2, "{opens:?}\n{:?}", yous.opens);
        assert!(!yous.downs.contains(&true));
    }
    plays.play(green());
    assert!(plays.yous.borrow().downs.contains(&true));
    plays.turn();
    let yous = plays.yous.borrow();
    let from = yous
        .downs
        .iter()
        .position(|on| *on)
        .expect("the bridge comes");
    assert!(
        yous.downs[from..].iter().all(|on| *on),
        "and stays: {:?}",
        yous.downs
    );
}
