//! The scripted visit: the puzzle's solution, then a walk round the hall with the things in it.

use relic::prelude::*;

use super::hooter::HOOTER;
use super::odd;
use super::pipes::{self, GAPS, WHEEL};
use super::shell::{BED, STEPS_X, bank};
use super::site::{self, TABLE};
use super::{FRONT_X, WALL_Z, deck, ladder, mixer, passage, tins};
use crate::script::Step;
use crate::zone::{Exit, Pose};

/// Where the player stands when the tube has let go of them.
pub fn arrival() -> Pose {
    Pose::facing(Vec3::new(FRONT_X, 0.0, 9.9), Vec3::new(1.5, 0.0, -2.0))
}

/// Where one walks along the pipes.
const BESIDE: f32 = -WALL_Z + 2.15;

/// Ground at `(x, z)`.
const fn at(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}

/// Over the boards, from the front of the hall to the back, or the other way.
fn over(steps: &mut Vec<Step>, back: bool) {
    let (middle, way) = passage::crossing();
    let way = if back { way } else { -way };
    steps.extend([
        Step::WalkTo(middle - way * 2.7),
        Step::WalkTo(middle),
        Step::WalkTo(middle + way * 2.7),
    ]);
}

/// Up to gap `k`, the carried length into it, and drawn home.
fn fit(steps: &mut Vec<Step>, k: usize) {
    let x = GAPS[k];
    steps.push(Step::WalkTo(at(x, BESIDE)));
    if k == FILMED {
        steps.extend([
            // All of it from where it is handed up: the arm over the gap, the slings, the swing.
            Step::WalkTo(at(x + 0.45, BESIDE + 0.30)),
            Step::LookAt(pipes::on(x) + Vec3::new(0.0, 0.26, 0.0)),
            film("fitting", 10, 0.14),
            Step::Interact,
            Step::Wait(1.7),
        ]);
    } else {
        steps.extend([Step::LookAt(pipes::on(x)), Step::Interact, Step::Wait(1.7)]);
    }
    // Eyes on the wheel; the joint is seen beside it: the claw on the flange, the gap, the bolts.
    let hub = pipes::draw::hub(x);
    let (name, first, then) = match k {
        0 => ("knocks", 0.8, 1.1),
        1 => ("stiff", 0.7, 1.2),
        _ => ("draw", 0.7, 1.2),
    };
    let wind = |turns: f32, quick: f32| Step::Wind {
        turns: -turns,
        seconds: turns * quick,
    };
    let quick = if k == 1 { 1.75 } else { 1.35 };
    steps.extend([
        Step::WalkTo(at(x + 0.28, -WALL_Z + 1.72)),
        Step::LookAt(hub),
        film(name, 10, 0.33),
        Step::Wait(0.15),
        wind(first, quick),
        Step::Wait(0.35),
        wind(then, quick),
        Step::Wait(1.0),
    ]);
}
const FILMED: usize = 2;

/// Up the stairs to the deck, or down again.
fn stairs(steps: &mut Vec<Step>, up: bool) {
    let mut way = [
        Step::WalkTo(at(-9.4, 10.6)),
        Step::WalkTo(at(-14.35, 11.3)),
        Step::WalkTo(at(-14.35, 6.4)),
        Step::WalkTo(at(-13.35, 4.8)),
    ];
    if !up {
        way.reverse();
    }
    steps.extend(way);
}

/// Where one stands at the rail to lift the length off her, and where that is.
pub const AT_THE_RAIL: Vec3 = Vec3::new(deck::EDGE - 0.46, deck::TOP, 2.5);
const ON_HER: Vec3 = Vec3::new(-8.6, 4.06, 2.5);
/// Her eye when she lies there.
const HER_EYE: Vec3 = Vec3::new(-10.1, 5.6, 5.1);
/// From where the hooter is thrown at.
const THROWS: Vec3 = at(0.4, -4.6);

/// The solution. It starts and ends at the arrival.
pub fn solve() -> Vec<Step> {
    let mut s = vec![Step::Wait(0.3)];
    // The red length is up on the deck, beyond the loose boards.
    stairs(&mut s, true);
    s.extend([
        Step::WalkTo(at(-13.1, 1.4)),
        // A jump on the boards, to see them give and the string of lamps take it up.
        Step::WalkTo(at(-13.1, -0.45)),
        // Down at the boards before one's feet, where the dust comes out from under them.
        Step::LookAt(Vec3::new(-12.95, deck::TOP, -1.75)),
        Step::Wait(0.8),
        Step::Jump,
        film("boards", 8, 0.11),
        Step::Wait(1.9),
        Step::WalkTo(at(-13.0, -2.9)),
        Step::WalkTo(at(-13.0, -4.1)),
        Step::LookAt(Vec3::new(-12.7, deck::TOP + 0.18, -5.4)),
        Step::Interact,
        Step::LookAt(Vec3::new(2.0, 5.0, 1.0)),
        Step::Shot("from-the-deck"),
        Step::WalkTo(at(-13.0, -2.8)),
        Step::WalkTo(at(-13.1, 1.4)),
    ]);
    stairs(&mut s, false);
    over(&mut s, true);
    s.extend([
        Step::WalkTo(at(1.6, -6.4)),
        Step::LookAt(Vec3::new(3.6, 1.3, -WALL_Z)),
        Step::Shot("run-today"),
        Step::Goggles,
        Step::Wait(0.8),
        Step::Shot("run-then"),
        // What the sign round the hooter said, which is how one gets the length she carries.
        Step::WalkTo(at(1.2, -5.4)),
        Step::LookAt(HOOTER),
        Step::Shot("gong-then"),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(at(6.4, -8.6)),
    ]);
    fit(&mut s, 0);
    // The blue one is in the bed of the river.
    let (middle, _, across) = bank(STEPS_X, 0.0);
    s.extend([
        Step::WalkTo(middle - across * 2.15),
        Step::WalkTo(middle),
        Step::LookAt(Vec3::new(7.5, BED + 0.18, super::shell::river(7.5).0 - 0.1)),
        Step::Interact,
        Step::WalkTo(middle - across * 2.15),
        Step::WalkTo(at(1.6, -8.6)),
    ]);
    fit(&mut s, 2);
    // The yellow one is on the whale. A ball for the hooter, and she comes.
    over(&mut s, false);
    s.extend([
        // Round it, not through it: it is light, and rolls.
        Step::WalkTo(at(-3.6, 6.7)),
        Step::LookAt(Vec3::new(-2.4, 0.2, 6.3)),
        Step::Interact,
    ]);
    over(&mut s, true);
    s.extend([
        Step::WalkTo(THROWS),
        Step::LookAt(HOOTER),
        film("hooter", 8, 0.22),
        Step::Throw,
        Step::Wait(1.3),
        Step::LookAt(Vec3::new(2.4, 4.6, -1.0)),
        film("answer", 5, 0.4),
        Step::Wait(2.0),
    ]);
    over(&mut s, false);
    stairs(&mut s, true);
    s.extend([
        Step::WalkTo(at(-12.6, 3.4)),
        Step::LookAt(Vec3::new(-8.2, 5.4, -1.6)),
        film("alongside", 8, 0.8),
        // She has come past and lies still, and looks at whoever stands there.
        Step::Wait(5.6),
        Step::LookAt(HER_EYE),
        Step::Wait(3.1),
        // She breathes, and blinks at whoever stands there.
        film("looks", 7, 0.22),
        Step::Wait(4.9),
        Step::Shot("whale-beside-the-deck"),
        Step::Goggles,
        Step::Wait(0.8),
        Step::Shot("whale-stop"),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(AT_THE_RAIL),
        Step::LookAt(ON_HER),
        Step::Shot("on-her-pallet"),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(at(-12.4, 3.2)),
        Step::LookAt(Vec3::new(-8.2, 5.3, 4.0)),
        // It comes up by what it was pressed down, and then she goes.
        Step::Wait(4.4),
        film("off-again", 7, 0.95),
        Step::Wait(6.6),
    ]);
    stairs(&mut s, false);
    over(&mut s, true);
    s.push(Step::WalkTo(at(1.6, -8.6)));
    fit(&mut s, 1);
    s.extend([
        Step::WalkTo(at(11.2, -WALL_Z + 2.0)),
        Step::LookAt(WHEEL),
        film("valve", 7, 0.5),
        Step::Wind {
            turns: 1.0,
            seconds: 1.4,
        },
        Step::Wait(0.3),
        Step::Wind {
            turns: 1.3,
            seconds: 1.8,
        },
        // Along with the water, from gap to gap, and there before it each time.
        Step::LookAt(pipes::on(GAPS[0] + 0.3)),
        film("water", 14, 0.36),
        Step::SprintTo(at(GAPS[0] + 0.9, BESIDE)),
        Step::LookAt(pipes::on(GAPS[0])),
        Step::Wait(0.3),
        Step::SprintTo(at(GAPS[1] + 0.9, BESIDE)),
        // Before the slide, ahead of the water: the ring coughs, the gate goes, and it runs.
        Step::SprintTo(at(-3.9, -7.5)),
        Step::SprintTo(at(-6.8, -8.55)),
        Step::LookAt(pipes::lip() + Vec3::new(0.14, 0.02, 0.0)),
        film("jets", 12, 0.25),
        Step::Wait(3.0),
        Step::WalkTo(at(-6.9, -8.3)),
        Step::LookAt(pipes::lip() + Vec3::new(0.0, -0.45, 0.0)),
        Step::Shot("slide-runs"),
    ]);
    over(&mut s, false);
    s.extend([
        Step::WalkTo(arrival().position),
        Step::LookAt(Vec3::new(1.5, 1.62, -2.0)),
    ]);
    s
}

/// A strip of pictures.
const fn film(name: &'static str, frames: u8, every: f32) -> Step {
    Step::Film {
        name,
        frames,
        every,
    }
}

/// What to look at and play with once it is solved, and out.
pub fn tour(exit: &Exit) -> Vec<Step> {
    let mut s = vec![Step::Wait(0.4), Step::Shot("arrive")];
    // The tins, with a block of foam.
    let middle = tins::STALL + Vec3::Y * 0.36;
    s.extend([
        Step::WalkTo(at(-2.3, 7.4)),
        Step::LookAt(Vec3::new(-0.85, 0.15, 7.5)),
        Step::Interact,
        Step::WalkTo(at(-0.6, 6.9)),
        Step::LookAt(middle),
        Step::Shot("tins"),
        Step::Goggles,
        Step::Wait(0.8),
        Step::Shot("tins-then"),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(at(0.45, 7.0)),
        Step::LookAt(tins::STALL + Vec3::new(0.0, 0.60, -0.25)),
        film("tins", 12, 0.15),
        Step::Throw,
        Step::Wait(2.6),
        Step::Shot("tins-down"),
    ]);
    // The whale, from where its shadow comes by.
    s.extend([
        Step::WalkTo(at(-1.0, 6.2)),
        Step::LookAt(Vec3::new(2.4, 3.6, -3.0)),
        film("lap", 4, 1.6),
        Step::Wait(4.9),
        // Her best year: all of her as she comes round by the deck, and the Sunday under her.
        Step::WalkTo(at(1.9, 9.25)),
        Step::Goggles,
        Step::LookAt(Vec3::new(-5.2, 3.4, 1.5)),
        Step::Wait(0.2),
        Step::Shot("august-1988"),
        Step::Goggles,
        // It comes over from behind, and its shadow goes on ahead over the floor and the tins.
        Step::WalkTo(at(-2.6, 7.4)),
        Step::LookAt(Vec3::new(2.35, 0.75, 6.2)),
        film("shadow", 8, 0.9),
        Step::Wait(10.4),
        Step::LookAt(Vec3::new(5.6, 4.4, 2.0)),
        Step::Shot("whale-passing"),
    ]);
    // Table, lamp, mixer.
    s.extend([
        Step::WalkTo(at(0.2, 8.6)),
        Step::WalkTo(TABLE.with_y(0.0) + Vec3::new(-0.2, 0.0, 1.45)),
        Step::LookAt(TABLE),
        Step::Shot("table"),
        Step::LookAt(site::bulb()),
        Step::Interact,
        film("lamp", 9, 0.24),
        // What its light does to the mixer and the wall of the river.
        Step::LookAt(Vec3::new(5.6, 0.7, 6.0)),
        Step::Wait(2.4),
        // The pool in the wall, past the end of the table.
        Step::WalkTo(at(9.2, 8.3)),
        Step::WalkTo(at(9.3, 5.6)),
        Step::LookAt(odd::on(4.9, 0.0, 5.9)),
        Step::Shot("wall-pool"),
        Step::WalkTo(at(9.2, 8.3)),
        // Into the mouth of the mixer, and back from it.
        Step::WalkTo(at(5.55, 7.65)),
        Step::LookAt(mixer::centre() + Vec3::Y * 0.12),
        Step::Shot("mixer-at-rest"),
        Step::Interact,
        Step::WalkTo(at(3.9, 9.5)),
        Step::LookAt(mixer::centre() + Vec3::Y * 0.9),
        film("mixer", 12, 0.35),
        Step::Wait(4.6),
    ]);
    s.extend([
        Step::WalkTo(at(-1.5, 6.9)),
        Step::LookAt(Vec3::new(-1.35, 1.5, 9.05)),
        Step::Shot("tools"),
    ]);
    over(&mut s, true);
    s.extend([
        // The ladder calls her as well, without a ball.
        Step::WalkTo(at(-0.6, -8.0)),
        Step::LookAt(ladder::focus()),
        Step::Interact,
        film("ladder", 7, 0.18),
        Step::LookAt(Vec3::new(0.1, 2.9, -WALL_Z)),
        Step::Wait(2.2),
        Step::Shot("ladder-over"),
        Step::WalkTo(at(-5.4, -6.6)),
        Step::LookAt(exit.mouth),
        Step::Shot("way-out"),
        Step::WalkTo(exit.trigger_center),
    ]);
    s
}

#[cfg(test)]
mod check {
    use crate::app::playthrough::{Playthrough, Route, TICK};
    use crate::audio::observe::snapshot;
    use crate::bake::BakeQuality;
    use crate::interact::bearer::Bearing;
    use crate::world::{LoadOptions, World};
    use crate::zones::ZONES;

    /// A step that misses does not stop the script, so what matters is looked at: the ball hits the
    /// hooter, all three lengths are picked up, and with them the run is whole.
    #[test]
    fn a_ball_calls_her_and_all_three_lengths_are_fitted() {
        let zone = ZONES.iter().position(|z| z.name == "whale");
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: zone,
            ..LoadOptions::default()
        })
        .expect("the hall builds");
        let mut run = Playthrough::new(world, Route::Zone(zone.expect("listed"))).expect("starts");
        // What happened and when, for whoever has to find out why it did not go on.
        let mut story = Vec::new();
        let (mut hits, mut lifted, mut last) = (Vec::new(), 0, (None, Bearing::Away, 0));
        assert!(!snapshot(&run.game).solved);
        let mut time = 0.0;
        loop {
            let tick = match run.advance() {
                Ok(tick) => tick,
                Err(why) => panic!("{why}\n{}", story.join("\n")),
            };
            time += TICK;
            let snap = snapshot(&run.game);
            let heard = snap.heard;
            let hud = run.game.hud();
            if heard.strikes as usize > hits.len() {
                hits.push(heard.struck.0);
                story.push(format!("{time:6.1} s: the {} is hit", heard.struck.0));
            }
            let now = (hud.carrying, heard.bearing.0, snap.done);
            if now != last {
                if last.0.is_none() && now.0 == Some("length of pipe") {
                    lifted += 1;
                }
                let toasts: Vec<_> = hud.toasts.iter().map(|t| t.text).collect();
                story.push(format!("{time:6.1} s: {now:?} {toasts:?}"));
                last = now;
            }
            if tick.done {
                break;
            }
        }
        println!("{}", story.join("\n"));
        assert_eq!(lifted, 3, "{}", story.join("\n"));
        assert!(hits.contains(&"hooter"), "{hits:?}");
        assert!(snapshot(&run.game).solved, "{}", story.join("\n"));
    }
}
