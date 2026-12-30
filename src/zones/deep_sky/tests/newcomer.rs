//! Somebody who comes for the first time: what happens before their eyes, what they are told, and that
//! whoever goes every wrong way there is still gets through.

use relic::prelude::*;

use super::super::plan::{self, ARRIVAL, ISLANDS, LAMP, LAWN, LEAVES, LEFT, NET, PEDALO, PUFFS};
use super::super::state::hull::Hull;
use super::super::state::show::Show;
use super::super::state::thing::{At, Wrong};
use super::super::state::words::{FELL, Focus, SINKING, Told};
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
    // Both hands are empty: it is about the star that is nearest.
    let mut sky = fallen(0);
    say(&sky, "Three of her stars", "Lamp post on the lawn");
    sky.things[1].shine(plan::EYE);
    sky.about = Focus(0);
    say(&sky, "Two of her stars", "Pedal boat");
    sky.things[0].shine(plan::BELLY);
    sky.about = Focus(FALLING);
    say(&sky, "by the guest with the butterfly net", "butterfly net");
    sky.things[FALLING].at = At::Sinks(1.0);
    sky.wet = true;
    say(
        &sky,
        "below the guest with the butterfly net",
        "Stay in the sea",
    );
    // There are webs out there as large as houses: nothing is ever called just the net.
    for hint in FELL[FALLING].iter().chain(&SINKING) {
        assert!(
            hint.contains("butterfly net") && hint.contains("small rock"),
            "{hint:?}"
        );
        assert!(hint.to_lowercase().contains("beside the lawn"), "{hint:?}");
    }
    // One is in the hand: by night with the sea in it, and without, and in the sea.
    let mut sky = fallen(0);
    (sky.things[0].at, sky.things[0].wet) = (At::Held, true);
    say(&sky, "Let go of it", "Let go of the star with Q");
    sky.things[0].wet = false;
    say(&sky, "Taken at night it is heavy", "Press V for the sea");
    (sky.things[0].wet, sky.wet) = (true, true);
    say(&sky, "sleeps in the sea", "Press V until it is night");
    sky.things[0].pose.position = plan::ROOST.place(plan::hole(plan::BELLY).0) - Vec3::Y;
    say(&sky, "only open at night", "Press V until it is night");
    // Let go of in vain.
    let mut sky = fallen(0);
    for (why, line) in [
        (Wrong::Asleep, "takes no star"),
        (Wrong::Heavy, "never been in the sea"),
    ] {
        sky.told = Told::Strays {
            star: 1,
            why,
            left: 5.0,
        };
        say(&sky, line, "Lamp post");
    }
    // All of them are hers again.
    let mut sky = fallen(0);
    for (show, line, last) in [
        (
            Show::Wakes(0.0),
            "coming to the jetty",
            "foot of the gold ribbons",
        ),
        (
            Show::Stays(1.0),
            "coming to the jetty",
            "foot of the gold ribbons",
        ),
        (Show::Comes(0.0), "coming to the jetty", "her mouth is open"),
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

/// What has just happened is explained for a while, and then the line is about the stars again; at once if they
/// have one in the hand again.
#[test]
fn what_went_wrong_is_explained_and_then_forgotten() {
    let mut sky = fallen(0);
    let mut lost = sky.things;
    lost[1].wrong = Some(Wrong::Asleep);
    assert!(sky.told.step(TICK, &lost[..STARS]).is_some());
    let mut time = 0.0;
    while sky.line().contains("takes no star") {
        let stars = sky.things;
        assert_eq!(
            sky.told.step(TICK, &stars[..STARS]),
            None,
            "it is said once"
        );
        time += TICK;
        assert!(time < 30.0);
    }
    assert!((10.0..20.0).contains(&time), "{time} s");
    sky.told.step(TICK, &lost[..STARS]);
    let mut held = sky.things;
    held[1].at = At::Held;
    sky.told.step(TICK, &held[..STARS]);
    assert_eq!(sky.told, Told::Nothing);
}

/// Everything somebody tries who does not know what the room wants: grabs at what is out of reach, lets go in
/// the sea, lets go of what has never been there, walks off into the night, and dives under the cloud.
fn wrong_ways() -> Vec<Step> {
    let lamp = LAMP + Vec3::Y * plan::LAMP_STAR;
    let stand = ISLANDS[plan::STAND].at + Vec3::Z * 1.3;
    let rock = ISLANDS[NET].at;
    let edge = rock + (plan::CAUGHT - rock).with_y(0.0).normalize() * 2.5;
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
        // In the sea it is not; they let go of it at once, and it sails back.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(lamp + Vec3::new(1.6, 0.5, 1.6)),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.4),
        Step::Shot("took-it"),
        Step::SwimTo(ISLANDS[LAWN].at + EYES + Vec3::new(2.0, 1.0, 1.0)),
        Step::Drop,
        Step::Wait(1.0),
        Step::Shot("asleep"),
        Step::Wait(7.0),
        Step::Shot("back-on-the-lamp"),
        // By night, out of the net: it only falls, and is in the net again.
        Step::SwimTo(edge + EYES + Vec3::Y * 0.8),
        Step::Goggles,
        Step::Wait(1.6),
        Step::WalkTo(edge),
        Step::LookAtItem(FALLING),
        Step::Interact,
        Step::Wait(0.6),
        Step::Shot("out-of-the-net"),
        Step::Drop,
        Step::Wait(1.0),
        Step::Shot("heavy"),
        Step::Wait(4.0),
        // The next time it goes through the sea with them.
        Step::LookAtItem(FALLING),
        Step::Interact,
        Step::Wait(0.6),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Throw,
        Step::Wait(7.0),
        Step::Shot("first-star"),
        // The one from the lamp post, held out to her in the sea.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(lamp + Vec3::new(1.6, 0.5, 1.6)),
        Step::LookAtItem(1),
        Step::Interact,
        Step::Wait(0.4),
        Step::SwimTo(Vec3::new(1.0, 5.0, 4.0)),
        Step::SwimTo(stand + EYES + Vec3::Y * 0.6),
        Step::SwimTo(stand + EYES + Vec3::Y * 5.1),
        Step::Shot("shut"),
        // It gets night while there is nothing under them, and they stride out into the open.
        Step::SwimTo(Vec3::new(1.0, 5.0, 1.0)),
        Step::Goggles,
        Step::Wait(5.0),
        Step::Shot("borne"),
        Step::LookAt(Vec3::new(20.0, -30.0, 30.0)),
        Step::Stride(6.0),
        Step::Shot("still-borne"),
        Step::Drop,
        Step::Wait(8.0),
        Step::Shot("second-star"),
        // The one in the pedal boat, and night with it at the bottom.
        Step::Goggles,
        Step::Wait(0.6),
        Step::SwimTo(Vec3::new(-6.0, -6.0, -3.0)),
        // From well over it: in the sea one need not get near to a star.
        Step::SwimTo(PEDALO + Vec3::new(0.1, 10.0, -1.5)),
        Step::LookAtItem(0),
        Step::Interact,
        Step::Wait(0.6),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Shot("out-of-the-depths"),
        Step::Wait(3.0),
        Step::Throw,
        Step::Wait(7.0),
        Step::Shot("third-star"),
        // She comes, whatever they do.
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
            "too-high" | "back-on-the-lamp" => {
                near(&run, 1, state::home(1), 0.1);
                near(&run, 0, state::home(0), 0.1);
            }
            "asleep" | "heavy" => {
                let toast = run
                    .game
                    .hud()
                    .toasts
                    .iter()
                    .any(|t| t.text.contains("sails back"));
                assert!(toast, "nothing is said");
            }
            "borne" | "still-borne" | "out-of-the-depths" => {
                let feet = run.game.player().feet;
                assert!(feet.y > plan::CLOUD + 3.0, "{shot}: down at {feet}");
            }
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
        "takes no star",
        "She sleeps in the sea, and wakes",
        "only open at night",
        "Taken at night it is heavy",
        "never been in the sea, and only falls",
        "Let go of it",
        "There it goes",
        "Two of her stars",
        "One of her stars",
        "coming to the jetty",
        "at the jetty, with her mouth open",
    ] {
        let told = lines.iter().any(|line| line.contains(said));
        assert!(told, "nobody said {said:?}");
    }
}
