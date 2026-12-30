//! Tests of the director with hand-made snapshots.

use super::super::cue::{HALL_BED, HILLSIDE_BED, LOOPS, LoopLevel};
use super::super::observe::{Aimed, ItemPos, PartKind};
use super::beds::{BED_FADE, TUBE_HILLSIDE};
use super::*;
use crate::goggles::Viewer;

#[path = "director_tests/film.rs"]
mod film;
#[path = "director_tests/late.rs"]
mod late;
#[path = "director_tests/rides.rs"]
mod rides;

const DT: f32 = 1.0 / 60.0;

fn walking(zone: usize, name: &'static str) -> Snapshot {
    Snapshot {
        place: Where::Walk { zone },
        zone_name: name,
        grounded: true,
        exit: Vec3::new(0.0, 1.0, -10.0),
        machine: Vec3::new(3.0, 1.0, 0.0),
        lamp: Vec3::new(3.0, 1.0, 0.0),
        ..Snapshot::default()
    }
}

/// Runs `frames` frames of `snap`, advancing time, and collects every cue.
fn run(director: &mut Director, snap: &mut Snapshot, frames: usize) -> Vec<Cue> {
    let mut cues = Vec::new();
    for _ in 0..frames {
        snap.time += DT;
        cues.extend(director.step(snap).cues.iter().copied());
    }
    cues
}

fn count(cues: &[Cue], sound: Sound) -> usize {
    cues.iter().filter(|c| c.sound == sound).count()
}

#[test]
fn standing_still_is_silent_apart_from_the_ambience() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    let cues = run(&mut director, &mut snap, 600);
    assert!(cues.is_empty(), "{cues:?}");
    assert_eq!(
        director.mix.beds[0], 1.0,
        "the zone's bed from the first frame"
    );
    assert!(director.mix.loops.iter().all(|l| l.gain == 0.0));
}

#[test]
fn walking_plays_footsteps_of_the_floor_at_a_walking_cadence() {
    let mut director = Director::default();
    let mut snap = walking(2, "cinema");
    run(&mut director, &mut snap, 1);
    snap.velocity = Vec3::new(0.0, 0.0, -2.8);
    let cues = run(&mut director, &mut snap, 600);
    let steps = count(&cues, Sound::StepWood);
    assert!((21..=25).contains(&steps), "{steps} steps in 10 s");
    assert_eq!(steps, cues.len(), "only footsteps");
    // Variants never repeat back to back.
    assert!(cues.windows(2).all(|w| w[0].variant != w[1].variant));
}

#[test]
fn wading_in_the_greenhouse_and_landing_after_a_jump() {
    let mut director = Director::default();
    let mut snap = walking(1, "greenhouse");
    snap.velocity = Vec3::new(2.8, 0.0, 0.0);
    let cues = run(&mut director, &mut snap, 120);
    assert!(count(&cues, Sound::StepWater) >= 3);
    snap.grounded = false;
    snap.velocity.y = 5.4;
    let cues = run(&mut director, &mut snap, 1);
    assert_eq!(count(&cues, Sound::Jump), 1);
    snap.velocity.y = -5.0;
    assert!(
        run(&mut director, &mut snap, 20).is_empty(),
        "no steps in the air"
    );
    snap.grounded = true;
    snap.velocity.y = 0.0;
    let cues = run(&mut director, &mut snap, 1);
    assert_eq!(count(&cues, Sound::LandWater), 1);
}

#[test]
fn changing_zone_crossfades_the_ambience_without_a_cut() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    run(&mut director, &mut snap, 2);
    snap.place = Where::Ride(Ride {
        link: 0,
        tram: false,
        under: false,
        speed: 6.0,
        max_speed: 15.0,
        s: 10.0,
        remaining: 100.0,
        splash: 9.0,
        office: 0.0,
        called: false,
        heard: "hall",
    });
    run(&mut director, &mut snap, 1);
    let beds = director.mix.beds;
    assert!(beds[0] > 0.9 && beds[HILLSIDE_BED] > 0.0, "{beds:?}");
    run(&mut director, &mut snap, (BED_FADE / DT) as usize + 2);
    let beds = director.mix.beds;
    assert_eq!(beds[0], 0.0);
    assert!((beds[HILLSIDE_BED] - TUBE_HILLSIDE).abs() < 1e-4);
    let flume = director.mix.loops[0];
    assert!(flume.gain > 0.35 && flume.rate > 0.85);
}

#[test]
fn puzzle_steps_play_from_the_part_used_and_the_solve_follows_in_time() {
    let mut director = Director::default();
    let mut snap = walking(3, "depot");
    let switch = Vec3::new(2.0, 1.2, -1.0);
    snap.aimed = Some(Aimed {
        kind: PartKind::Fixture,
        verb: "Throw",
        focus: switch,
        hold: 0.0,
    });
    snap.done = 1;
    run(&mut director, &mut snap, 2);
    snap.done = 2;
    snap.solved = true;
    snap.aimed = None;
    let cues = run(&mut director, &mut snap, 180);
    let knife: Vec<_> = cues
        .iter()
        .filter(|c| c.sound == Sound::KnifeSwitch)
        .collect();
    assert_eq!(knife.len(), 1);
    assert_eq!(knife[0].at, Some(switch));
    assert_eq!(count(&cues, Sound::PowerOn), 1);
    assert_eq!(count(&cues, Sound::GateSlide), 1);
    // And the hum keeps going at the machine.
    let hum = director
        .mix
        .loop_mut(Sound::LoopHum)
        .copied()
        .unwrap_or_default();
    assert!(hum.gain > 0.0 && hum.at == Some(snap.machine));
}

#[test]
fn a_solved_zone_hums_on_return_without_replaying_the_solve() {
    let mut director = Director::default();
    let mut snap = walking(2, "cinema");
    snap.solved = true;
    snap.done = 2;
    let cues = run(&mut director, &mut snap, 30);
    assert!(cues.is_empty(), "{cues:?}");
    let projector = director
        .mix
        .loop_mut(Sound::LoopProjector)
        .copied()
        .unwrap_or_default();
    assert!(projector.gain > 0.0);
}

#[test]
fn holding_the_valve_squeals_only_while_it_turns() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    snap.aimed = Some(Aimed {
        kind: PartKind::Fixture,
        verb: "Turn",
        focus: Vec3::new(1.0, 1.0, 1.0),
        hold: 0.0,
    });
    run(&mut director, &mut snap, 2);
    assert_eq!(director.mix.loops[4].gain, 0.0);
    for _ in 0..10 {
        if let Some(a) = &mut snap.aimed {
            a.hold += 0.05;
        }
        run(&mut director, &mut snap, 1);
        assert!(director.mix.loops[4].gain > 0.0);
    }
    run(&mut director, &mut snap, 1);
    assert_eq!(director.mix.loops[4].gain, 0.0, "let go");
}

#[test]
fn a_falling_item_thuds_once_when_it_lands_and_carrying_is_silent() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    let mut at = Vec3::new(0.0, 2.0, 0.0);
    snap.items[0] = Some(ItemPos {
        name: "handwheel",
        at,
    });
    run(&mut director, &mut snap, 2);
    // Carried about briskly: no impacts.
    snap.carrying = Some(0);
    let mut cues = run(&mut director, &mut snap, 1);
    for k in 0..60 {
        at.x = (k as f32 * 0.3).sin() * 0.5;
        snap.items[0] = Some(ItemPos {
            name: "handwheel",
            at,
        });
        cues.extend(run(&mut director, &mut snap, 1));
    }
    assert_eq!(count(&cues, Sound::Pickup), 1);
    assert_eq!(count(&cues, Sound::ImpactMetal), 0);
    // Dropped: it falls and stops on the floor.
    snap.carrying = None;
    let mut vy = 0.0;
    let mut cues = Vec::new();
    for _ in 0..120 {
        vy -= 9.8 * DT;
        at.y = (at.y + vy * DT).max(0.1);
        if at.y <= 0.1 {
            vy = 0.0;
        }
        snap.items[0] = Some(ItemPos {
            name: "handwheel",
            at,
        });
        cues.extend(run(&mut director, &mut snap, 1));
    }
    let impacts: Vec<_> = cues
        .iter()
        .filter(|c| c.sound == Sound::ImpactMetal)
        .collect();
    assert_eq!(impacts.len(), 1, "{cues:?}");
    assert!(impacts[0].at.is_some());
    assert_eq!(count(&cues, Sound::Throw), 0, "a drop is not a throw");
}

#[test]
fn the_title_has_a_sting_and_the_start_a_whoosh() {
    let mut director = Director::default();
    let mut snap = Snapshot {
        place: Where::Title {
            zone: 0,
            starting: false,
        },
        zone_name: "observatory",
        ..Snapshot::default()
    };
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!(count(&cues, Sound::TitleSting), 1);
    snap.place = Where::Title {
        zone: 0,
        starting: true,
    };
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!(count(&cues, Sound::TitleWhoosh), 1);
    assert_eq!(cues.len(), 1);
}

#[test]
fn the_goggles_click_on_and_off_and_hiss_in_between() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    snap.viewer = Viewer::Now;
    assert!(run(&mut director, &mut snap, 10).is_empty());
    snap.viewer = Viewer::Then;
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!(count(&cues, Sound::GogglesOn), 1);
    let hiss = |d: &mut Director| d.mix.loop_mut(Sound::LoopStatic).map_or(0.0, |l| l.gain);
    assert!(hiss(&mut director) > 0.0);
    snap.viewer = Viewer::Now;
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!(count(&cues, Sound::GogglesOff), 1);
    assert_eq!(hiss(&mut director), 0.0);
}

#[test]
fn a_bell_rings_once_for_each_hit_and_a_new_room_is_quiet() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    run(&mut director, &mut snap, 2);
    snap.heard.strikes = 1;
    snap.heard.struck = ("bell", Vec3::Y);
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!((cues.len(), count(&cues, Sound::BellRing)), (1, 1));
    // Another room has its own count, which says nothing about this moment.
    snap = Snapshot {
        time: snap.time,
        ..walking(1, "greenhouse")
    };
    snap.heard.strikes = 5;
    assert_eq!(
        count(&run(&mut director, &mut snap, 60), Sound::BellRing),
        0
    );
}

#[test]
fn the_hooter_is_answered_a_moment_later() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    run(&mut director, &mut snap, 2);
    snap.heard.strikes = 1;
    snap.heard.struck = ("hooter", Vec3::Y);
    let cues = run(&mut director, &mut snap, 30);
    let heard = |cues: &[Cue]| {
        (
            count(cues, Sound::SiteHooter),
            count(cues, Sound::WhaleAnswer),
        )
    };
    assert_eq!(heard(&cues), (1, 0));
    let cues = run(&mut director, &mut snap, 120);
    assert_eq!(heard(&cues), (0, 1));
}

#[test]
fn water_on_its_way_is_heard_until_it_arrives() {
    let mut director = Director::default();
    let mut snap = walking(0, "observatory");
    let run_off = |d: &mut Director| d.mix.loop_mut(Sound::LoopWater).map_or(0.0, |l| l.gain);
    run(&mut director, &mut snap, 2);
    assert_eq!(run_off(&mut director), 0.0);
    snap.heard.flows = 1;
    snap.heard.flowing = Some(Vec3::Y);
    let cues = run(&mut director, &mut snap, 60);
    assert_eq!(count(&cues, Sound::PoolDrain), 1);
    assert!(run_off(&mut director) > 0.0);
    snap.heard.flowing = None;
    assert!(run(&mut director, &mut snap, 60).is_empty());
    assert_eq!(run_off(&mut director), 0.0);
}

#[test]
fn somebody_walks_in_after_the_counter_and_nobody_twice_at_once() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    run(&mut director, &mut snap, 2);
    snap.heard.uses = 1;
    snap.heard.used = ("visitor counter", Vec3::Y);
    let mut cues = run(&mut director, &mut snap, 300);
    // A second push while they are on their way only clicks.
    snap.heard.uses = 2;
    cues.extend(run(&mut director, &mut snap, 1200));
    let steps: Vec<_> = cues
        .iter()
        .filter(|c| matches!(c.sound, Sound::StepBare | Sound::StepWater))
        .collect();
    assert_eq!(count(&cues, Sound::ToyClick), 2);
    // All but the last, which is the one up into the tenth slide.
    assert_eq!(steps.len() + 1, footfalls().len());
    assert!(cues.iter().any(|c| c.sound == Sound::ImpactPlastic));
    // From the door to the water, where the last of them are.
    let (first, last) = (steps[0], steps[steps.len() - 1]);
    assert!(first.sound == Sound::StepBare && last.sound == Sound::StepWater);
    assert!(first.at.zip(last.at).is_some_and(|(a, b)| b.x - a.x > 15.0));
}

#[test]
fn what_was_to_come_in_a_room_is_not_heard_in_the_next() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    run(&mut director, &mut snap, 2);
    snap.heard.strikes = 1;
    snap.heard.struck = ("sign", Vec3::Y);
    assert_eq!(
        count(&run(&mut director, &mut snap, 30), Sound::ImpactMetal),
        1
    );
    snap = Snapshot {
        time: snap.time,
        ..walking(5, "whale")
    };
    let cues = run(&mut director, &mut snap, 240);
    assert_eq!(count(&cues, Sound::WetSlap), 0, "{cues:?}");
}

#[test]
fn the_bucket_is_heard_each_time_it_goes_over() {
    let mut director = Director::default();
    let mut snap = walking(6, "cistern");
    let mut cues = Vec::new();
    for over in [false, true, true, false, true, false] {
        snap.pail = Some((Vec3::Y, over));
        cues.extend(run(&mut director, &mut snap, 60));
    }
    assert_eq!(count(&cues, Sound::BucketTip), 2);
    assert_eq!(count(&cues, Sound::WetSlap), 2);
}

#[test]
fn the_last_look_is_heard_by_the_clock_of_the_show_whatever_the_goggles_do() {
    let mut director = Director::default();
    let mut snap = walking(1, "greenhouse");
    snap.feet.y = 0.4;
    snap.home = true;
    let mut hear = |snap: &mut Snapshot, at: fn(f32) -> Ending, from: f32, to: f32| {
        let mut cues = Vec::new();
        for tick in 0..((to - from) * 60.0) as u32 {
            snap.ending = at(from + tick as f32 * DT);
            cues.extend(run(&mut director, snap, 1));
        }
        [
            Sound::WhaleAnswer,
            Sound::WashPast,
            Sound::IronGroan,
            Sound::PoolDrain,
        ]
        .map(|sound| count(&cues, sound))
    };
    let sea = |t| Ending::Sea { t };
    // Her shadow alone, before anybody has looked.
    assert_eq!(
        hear(&mut snap, |t| Ending::Ahead { t }, 0.0, 10.0),
        [0, 1, 0, 0]
    );
    snap.viewer = Viewer::Then;
    assert_eq!(hear(&mut snap, sea, 0.0, 15.0), [1, 1, 1, 0]);
    // She comes back for who has taken them off.
    snap.viewer = Viewer::Now;
    assert_eq!(hear(&mut snap, sea, 15.0, EBB.0), [2, 2, 2, 0]);
    assert_eq!(hear(&mut snap, sea, EBB.0, EBB.1), [0, 0, 1, 2]);
    // The evening after it is quiet: she does not come round again.
    let evening = |t| Ending::Evening { t };
    assert_eq!(hear(&mut snap, evening, 0.0, 80.0), [0; 4]);
    assert_eq!(hear(&mut snap, |_| Ending::Over, 0.0, 10.0), [0; 4]);
    // And goes by high up for who puts them on again.
    assert_eq!(
        hear(&mut snap, |t| Ending::Again { t }, 0.0, 60.0),
        [1, 1, 1, 0]
    );
}

#[test]
fn a_tap_runs_until_it_is_shut() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    let runs = |d: &mut Director| d.mix.loop_mut(Sound::LoopWater).map_or(0.0, |l| l.gain);
    run(&mut director, &mut snap, 2);
    assert_eq!(runs(&mut director), 0.0);
    snap.heard.pouring = Some(Vec3::Y);
    run(&mut director, &mut snap, 2);
    assert!(runs(&mut director) > 0.0);
    snap.heard.pouring = None;
    run(&mut director, &mut snap, 2);
    assert_eq!(runs(&mut director), 0.0);
}

#[test]
fn the_hall_drips_only_once_it_has_run_dry_and_never_in_1988() {
    let drips = |pick: usize, viewer: Viewer| {
        let mut director = Director::default();
        let mut snap = walking(4, "hall");
        snap.pick = Some(pick);
        snap.viewer = viewer;
        run(&mut director, &mut snap, 2);
        count(&run(&mut director, &mut snap, 1200), Sound::Drip)
    };
    assert_eq!(drips(0, Viewer::Now), 0);
    assert!((4..20).contains(&drips(3, Viewer::Now)));
    assert_eq!(drips(3, Viewer::Then), 0);
}

#[test]
fn what_goes_up_in_the_full_hall_bumps_once_against_the_surface() {
    let mut director = Director::default();
    let mut snap = walking(4, "hall");
    snap.pick = Some(2);
    let item = |y: f32| {
        Some(ItemPos {
            name: "beach ball",
            at: Vec3::new(1.0, y, 2.0),
        })
    };
    snap.items[0] = item(1.2);
    run(&mut director, &mut snap, 2);
    let mut cues = Vec::new();
    for k in 0..200 {
        snap.items[0] = item((1.2 + 0.7 * DT * k as f32).min(2.2));
        cues.extend(run(&mut director, &mut snap, 1));
    }
    assert_eq!(count(&cues, Sound::SplashSmall), 1);
}

#[test]
fn the_plant_room_drips_and_the_turtle_passes_only_while_there_is_water() {
    let heard = |feet: Vec3, solved: bool, viewer: Viewer| {
        let mut director = Director::default();
        let mut snap = walking(7, "deep-end");
        snap.feet = Vec3::new(5.0, 0.0, 6.5);
        snap.solved = solved;
        snap.viewer = viewer;
        run(&mut director, &mut snap, 2);
        snap.feet = feet;
        let cues = run(&mut director, &mut snap, 60 * 50);
        (count(&cues, Sound::WashPast), count(&cues, Sound::Drip))
    };
    let down = Vec3::new(5.0, -2.55, 0.0);
    assert_eq!(heard(down, false, Viewer::Now).0, 2);
    assert!(heard(down, false, Viewer::Now).1 > 10);
    assert_eq!(heard(down, true, Viewer::Now).0, 0);
    assert_eq!(heard(down, false, Viewer::Then), (0, 0));
    // The pump runs in 1988; today there is only the wireless, lower.
    let hum = |feet: Vec3, viewer: Viewer| {
        let mut director = Director::default();
        let mut snap = walking(7, "deep-end");
        (snap.feet, snap.viewer) = (feet, viewer);
        run(&mut director, &mut snap, 3);
        director
            .mix
            .loop_mut(Sound::LoopHum)
            .map_or(0.0, |l| l.gain)
    };
    let (then, now) = (hum(down, Viewer::Then), hum(down, Viewer::Now));
    assert!(then > now && now > 0.0, "{then} {now}");
    assert_eq!(hum(Vec3::ZERO, Viewer::Then), 0.0);
    // On the floor of the drained pool one is as deep, but not in there.
    assert_eq!(heard(Vec3::new(1.0, -2.4, 0.0), true, Viewer::Now), (0, 0));
}
