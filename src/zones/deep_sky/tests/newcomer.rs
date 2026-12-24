//! Somebody who comes for the first time: what happens before their eyes, what they are told, and that
//! whoever goes every wrong way there is still gets through.

use relic::prelude::*;

use super::super::plan::{self, ARRIVAL, BEACH, ISLANDS, LAMP, LEAVES, LEFT, NET, PEDALO, PUFFS};
use super::super::state::hull::Hull;
use super::super::state::show::Show;
use super::super::state::thing::At;
use super::super::state::words::Told;
use super::super::state::{self, FALLING, STARS, Sky};
use super::{TICK, world};
use crate::app::playthrough::{Playthrough, Route};
use crate::interact::film::Machine;
use crate::script::Step;
use crate::zones::DEEP_SKY;

const EYES: Vec3 = Vec3::new(0.0, 1.62, 0.0);

/// Where star `star` goes when it leaves her.
fn goes_to(star: usize) -> Vec3 {
    if star == FALLING {
        plan::streak(0.0)
    } else {
        state::home(star)
    }
}

/// The three stars leave one after the other, right before whoever has just come, and none of them goes
/// through anything.
#[test]
fn the_stars_leave_her_before_ones_eyes() {
    let eye = ARRIVAL + EYES;
    let hull = Hull::still(plan::ROOST);
    let mut free = 2.0;
    for (star, leaves) in LEAVES.iter().enumerate() {
        assert!(leaves.after > free, "{star} does not wait for the last");
        // One is there before the next comes loose, but for the last moments of its way.
        free = leaves.after + leaves.takes - 1.2;
        let from = plan::ROOST.place(plan::hole(leaves.hole).0);
        let at = |k: f32| plan::leaving(star, goes_to(star), k);
        assert!(at(0.0).distance(from) < 0.01 && at(1.0).distance(goes_to(star)) < 0.01);
        let steps = (leaves.takes / TICK) as u32;
        let mut last = from;
        for tick in 0..=steps {
            let k = tick as f32 / steps as f32;
            let now = at(k);
            let speed = now.distance(last) / TICK;
            assert!(speed < 45.0, "{star} at {k}: {speed} m/s");
            last = now;
            let off = now - eye;
            let aside = off.x.atan2(-off.z).to_degrees().abs();
            // Until the first is behind the edge of the lawn, all of it is in the picture.
            assert!(aside < 60.0, "{star} at {k}: {aside} degrees aside");
            if now.distance(from) > 3.0 {
                assert!(hull.against(now, 0.3).is_none(), "{star} at {k}: into her");
            }
            for island in &ISLANDS {
                let off = (now - island.at).with_y(0.0).length();
                let past = now.y > island.at.y + 0.3 || now.y < island.at.y - island.deep - 0.3;
                assert!(off > island.radius + 0.3 || past, "{star} at {k}: a rock");
            }
            for puff in &PUFFS {
                let far = now.distance(puff.at - Vec3::Y);
                assert!(far > puff.radius, "{star} at {k}: a cloud");
            }
        }
    }
    const { assert!(LEFT < 20.0) };
}

/// A star that was lost waits where somebody can fetch it by night, wherever it was let go.
#[test]
fn what_is_lost_waits_within_reach() {
    for k in 0..400 {
        let a = k as f32 * 2.399;
        let far = (k as f32 * 0.137).fract() * plan::EDGE;
        let high = plan::BED + (k as f32 * 0.293).fract() * (plan::SURFACE - plan::BED);
        let at = plan::MIDDLE + Vec3::new(a.cos() * far, high, a.sin() * far);
        for star in 0..STARS {
            let waits = plan::waits_at(star, at);
            let deck = waits.distance(plan::BOARD.with_z(plan::BOARD_FROM + 0.62)) < 1.5;
            let lands = ISLANDS.iter().any(|island| {
                let off = waits - island.at;
                off.with_y(0.0).length() < island.radius * 0.85 && (0.8..1.6).contains(&off.y)
            });
            assert!(deck || lands, "{at}: {waits}");
            let well = (waits - plan::FUNNEL).with_y(0.0).length();
            assert!(well > plan::FUNNEL_RADIUS + 1.0 || waits.y < 20.0);
        }
    }
    // What is let go on an island stays on it.
    for island in &ISLANDS {
        let waits = plan::waits_at(0, island.at + Vec3::Y * 1.2);
        assert!((waits - island.at).with_y(0.0).length() < island.radius);
    }
}

/// The room once the stars have fallen, with `done` of them back.
fn fallen(done: u8) -> Sky {
    let mut sky = Sky::default();
    sky.restore(done, Default::default());
    if done == 0 {
        for (index, star) in sky.things[..STARS].iter_mut().enumerate() {
            star.left(index);
        }
    }
    sky
}

/// The line names what is to be done in the state it is in, and the hints lead from it to the way.
#[test]
fn every_state_has_its_line_and_its_hints() {
    let mut told = Vec::new();
    let mut say = |sky: &Sky, line: &str, last: &str| {
        let (now, hints) = (sky.line(), sky.hints());
        assert!(now.contains(line), "{now:?} and not {line:?}");
        assert!(hints[2].contains(last), "{hints:?} without {last:?}");
        told.push((now, hints));
    };
    // The stars are still falling.
    say(&Sky::default(), "She is losing some", "back to her");
    // One hand is empty: first the one on the lawn, then the one under it, then the one that falls.
    let mut sky = fallen(0);
    say(&sky, "Three of her stars", "lamp post");
    sky.things[1].shine(plan::EYE);
    say(&sky, "Two of her stars", "pedal boat");
    sky.things[0].shine(plan::BELLY);
    say(&sky, "One of her stars", "the net");
    sky.things[FALLING].at = At::Sinks(1.0);
    say(&sky, "One of her stars", "stay in the sea");
    // One is in the hand, of the sea and of the air, and each finds the place that suits it.
    let mut sky = fallen(0);
    (sky.things[0].at, sky.things[0].wet) = (At::Held, true);
    say(
        &sky,
        "There is a place for it on her",
        "between the balloons",
    );
    sky.things[0].wet = false;
    say(
        &sky,
        "There is a place for it on her",
        "beach over her back",
    );
    sky.things[1].shine(plan::BACK);
    say(&sky, "There is a place for it on her", "at her eye");
    sky.things[2].shine(plan::EYE);
    say(&sky, "There is a place for it on her", "take it again");
    let mut sky = fallen(0);
    (sky.things[0].at, sky.things[0].wet, sky.wet) = (At::Held, true, true);
    say(&sky, "with her places shut", "until it is night");
    sky.things[0].pose.position = plan::ROOST.place(plan::hole(plan::BELLY).0) - Vec3::Y;
    say(&sky, "only open at night", "until it is night");
    // Lost, and lying where it was let go.
    let mut sky = fallen(0);
    sky.things[1].waits = Some(plan::waits_at(1, ARRIVAL));
    sky.told = Told::Falls(20.0);
    say(&sky, "it rises", "it rises");
    // All of them are hers again.
    let mut sky = fallen(0);
    for (show, line, last) in [
        (Show::Wakes(0.0), "She is awake", "step off the edge"),
        (Show::Stays(1.0), "Every cloud", "step off the edge"),
        (Show::Comes(0.0), "coming round", "her mouth is open"),
        (Show::Waits, "at the jetty", "into her mouth"),
    ] {
        sky.show = show;
        say(&sky, line, last);
    }
    for (line, hints) in &told {
        assert!(line.len() < 72, "{line:?} is long");
        assert!(hints.iter().all(|hint| hint.len() < 112), "{hints:?}");
        assert!(hints[0] != hints[1] && hints[1] != hints[2], "{hints:?}");
        // The last word is no riddle: it names a key or a way.
        assert!(hints[0].len() <= hints[2].len(), "{hints:?}");
    }
}

/// What has just happened is explained for a while, and then the line is about the stars again.
#[test]
fn what_went_wrong_is_explained_and_then_forgotten() {
    let mut sky = fallen(0);
    sky.told.step(TICK, true, &sky.things[..STARS]);
    let mut time = 0.0;
    while sky.line().contains("it falls") {
        let stars = sky.things;
        sky.told.step(TICK, false, &stars[..STARS]);
        time += TICK;
        assert!(time < 30.0);
    }
    assert!((19.0..21.0).contains(&time), "{time} s");
    // One that slips back out of the sea gets a shorter word.
    sky.things[FALLING].slipped = true;
    let stars = sky.things;
    sky.told.step(TICK, false, &stars[..STARS]);
    assert!(sky.line().contains("Out of the sea"), "{}", sky.line());
}

/// Everything somebody tries who does not know what the room wants: grabs at what is out of reach, lets
/// go in the sea, under the wrong place and at the wrong time, and loses what was caught.
fn wrong_ways() -> Vec<Step> {
    let lamp = LAMP + Vec3::Y * plan::LAMP_STAR;
    let lawn = plan::waits_at(1, lamp);
    let stand = ISLANDS[plan::STAND].at + Vec3::Z * 1.3;
    let beach = ISLANDS[BEACH].at;
    let rock = ISLANDS[NET].at;
    let board = plan::BOARD;
    let catch = state::SOON + plan::NEAREST - 0.12;
    vec![
        // They look on until the last of them has gone.
        Step::LookAt(Vec3::new(2.0, 13.0, -14.0)),
        // The goggles go on and off while the first one is on its way.
        Step::Wait(3.5),
        Step::Goggles,
        Step::Wait(2.0),
        Step::Goggles,
        Step::Wait(LEFT - 3.5),
        // The one on the lamp post is too high.
        Step::WalkTo(LAMP + Vec3::new(1.4, 0.0, 0.4)),
        Step::LookAt(lamp),
        Step::Interact,
        Step::Wait(0.5),
        Step::Shot("too-high"),
        // In the sea it is not; they let go of it at once, and it rises and is gone.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(lamp + Vec3::new(1.0, 0.5, 1.0)),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.4),
        Step::Shot("took-it"),
        Step::Drop,
        Step::Wait(15.0),
        Step::Shot("back-on-the-lawn"),
        // Taken by night, it falls: under her belly that does not help.
        Step::SwimTo(lawn + Vec3::new(0.0, 1.0, 2.2)),
        Step::Goggles,
        Step::Wait(1.5),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(Vec3::new(1.0, 5.0, 4.0)),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        // She is shut, held out to her in the sea.
        Step::SwimTo(stand + EYES + Vec3::Y * 5.1),
        Step::Shot("shut"),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(stand),
        Step::LookAt(stand + Vec3::new(0.0, 1.2, 4.0)),
        Step::Drop,
        Step::Wait(3.0),
        Step::Shot("it-falls"),
        // Taken in the sea, from the same place it rises in.
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkToItem(1),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.4),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(stand),
        Step::LookAt(plan::ROOST.place(plan::hole(plan::BELLY).0)),
        Step::Drop,
        Step::Wait(6.0),
        Step::Shot("first-star"),
        // The one of the pedal boat, taken in the sea, over the hole in the beach: it wants to rise, and
        // the sand takes it down.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(stand + Vec3::new(-6.6, 2.0, 5.4)),
        Step::SwimTo(Vec3::new(-6.0, -6.0, -2.0)),
        Step::SwimTo(PEDALO + Vec3::new(0.1, 2.6, -1.5)),
        Step::LookAtItem(0),
        Step::Interact,
        Step::Wait(0.6),
        Step::SwimTo(PEDALO + Vec3::new(-6.0, 14.0, 5.0)),
        Step::SwimTo(Vec3::new(-15.0, 14.0, 9.0)),
        Step::SwimTo(Vec3::new(-13.0, 33.0, -6.0)),
        Step::SwimTo(beach + EYES + Vec3::new(-1.6, 1.0, 1.6)),
        Step::Goggles,
        Step::Wait(2.0),
        Step::WalkTo(plan::FUNNEL + Vec3::new(-1.6, 0.0, 0.9)),
        Step::LookAt(plan::FUNNEL + Vec3::Y * 0.2),
        Step::Throw,
        Step::Wait(7.0),
        Step::Shot("second-star"),
        // The one that falls: too early, then in time and lost again, then in time.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(Vec3::new(-6.0, 34.0, -6.0)),
        Step::SwimTo(Vec3::new(4.0, 26.0, 10.0)),
        Step::SwimTo(rock + EYES + Vec3::new(-0.6, 1.2, 0.8)),
        Step::LookAt(plan::streak(plan::NEAREST - 0.4)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(catch),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Shot("slipped"),
        Step::Wait(catch),
        Step::Goggles,
        // They let it sink, and find it on the bed.
        Step::Wait(48.0),
        Step::Shot("on-the-bed"),
        Step::SwimTo(Vec3::new(11.6, 0.0, 13.4)),
        Step::SwimTo(Vec3::new(14.6, plan::BED + 2.2, 13.6)),
        Step::LookAtItem(FALLING),
        Step::Interact,
        Step::Wait(0.5),
        Step::SwimTo(Vec3::new(20.0, 4.0, 9.0)),
        // Let go of in the sea, it comes back to the diving board by which that was.
        Step::SwimTo(board + EYES + Vec3::new(4.0, 2.0, 6.0)),
        Step::SwimTo(board + EYES + Vec3::new(0.0, 0.5, 3.6)),
        Step::Drop,
        Step::Wait(15.0),
        Step::WalkToItem(FALLING),
        Step::LookAtItem(FALLING),
        Step::Interact,
        Step::Wait(0.4),
        Step::SwimTo(board + EYES + Vec3::new(0.0, 0.5, 2.6)),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(board + Vec3::Z * 0.5),
        Step::LookAt(plan::ROOST.place(plan::hole(plan::EYE).0)),
        Step::Throw,
        Step::Wait(5.0),
        Step::Shot("third-star"),
        // Off the end of the board: any cloud leads up to her.
        Step::SprintTo(PUFFS[4].at + Vec3::Z * 0.6),
        Step::Wait(90.0),
        Step::WalkTo(ARRIVAL),
        Step::Shot("on-the-lawn"),
    ]
}

/// Whoever does all of that gets through all the same, and is told what is the matter on the way.
#[test]
fn whoever_goes_every_wrong_way_still_gets_through() {
    let mut world = world();
    let room = world.zones[DEEP_SKY].as_mut().expect("it is loaded");
    room.zone.gameplay.solve = wrong_ways();
    let mut run = Playthrough::new(world, Route::Zone(DEEP_SKY)).expect("starts");
    let (mut lines, mut time) = (Vec::<&str>::new(), 0.0);
    let near = |run: &Playthrough, star: usize, to: Vec3, by: f32| {
        let at = run.game.item_at(star).expect("it is there");
        assert!(at.distance(to) < by, "star {star} is at {at}, not at {to}");
    };
    loop {
        let tick = run.advance().expect("it does not get stuck");
        time += TICK;
        let line = run.game.hud().objective;
        if lines.last() != Some(&line) {
            println!("{time:7.2} s {line:?}");
            lines.push(line);
        }
        let shot = tick.shot.unwrap_or_default();
        if !shot.is_empty() {
            println!("{time:7.2} s {shot}: feet {:.1}", run.game.player().feet);
        }
        let shot = shot.trim_start_matches("deep-sky-");
        match shot {
            "too-high" => {
                near(&run, 1, state::home(1), 0.4);
                near(&run, 0, state::home(0), 0.6);
            }
            "back-on-the-lawn" => near(&run, 1, plan::waits_at(1, LAMP), 0.6),
            "on-the-bed" => println!("on the bed: {:?}", run.game.item_at(FALLING)),
            "it-falls" => near(&run, 1, ISLANDS[plan::STAND].at, 5.0),
            _ => {}
        }
        if tick.done {
            break;
        }
    }
    assert!(run.warnings().is_empty(), "{:?}", run.warnings());
    for said in [
        "She is losing some",
        "Three of her stars",
        "it rises",
        "with her places shut",
        "only open at night",
        "There is a place for it",
        "Two of her stars",
        "One of her stars",
        "Out of the sea",
        "She is awake",
        "coming round",
        "at the jetty",
    ] {
        let told = lines.iter().any(|line| line.contains(said));
        assert!(told, "nobody said {said:?}");
    }
}
