//! Tests of the director with hand-made snapshots.

use super::super::observe::{Aimed, ItemPos, PartKind};
use super::*;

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
        speed: 6.0,
        max_speed: 15.0,
        s: 10.0,
        remaining: 100.0,
        splash: 9.0,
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
fn a_slide_splashes_once_into_its_pool_and_the_tram_rings_its_bell() {
    let mut director = Director::default();
    let mut ride = Ride {
        link: 0,
        tram: false,
        speed: 10.0,
        max_speed: 15.0,
        s: 0.0,
        remaining: 20.0,
        splash: 9.0,
    };
    let mut snap = Snapshot {
        place: Where::Ride(ride),
        ..Snapshot::default()
    };
    let mut splashes = 0;
    for _ in 0..200 {
        ride.s += 0.1;
        ride.remaining = (ride.remaining - 0.1).max(0.0);
        snap.place = Where::Ride(ride);
        splashes += count(&run(&mut director, &mut snap, 1), Sound::RideSplash);
    }
    assert_eq!(splashes, 1);
    assert_eq!(
        director.mix.loops[0].gain, 0.0,
        "the flume is quiet in the pool"
    );

    let mut director = Director::default();
    let mut snap = walking(3, "depot");
    run(&mut director, &mut snap, 2);
    snap.place = Where::Ride(Ride {
        tram: true,
        speed: 0.2,
        max_speed: 8.0,
        ..ride
    });
    let cues = run(&mut director, &mut snap, 120);
    assert_eq!(count(&cues, Sound::TramDoor), 1);
    assert_eq!(count(&cues, Sound::TramBell), 1);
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
    snap.carrying = Some("handwheel");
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
