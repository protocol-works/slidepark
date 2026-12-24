//! The last lap, to the ear.

use super::super::super::cue::{BATH_BED, CLIMB, DEEP_BED, HIGH_BED, SHALLOWS_BED};
use super::super::super::observe::Ride;
use super::*;
use crate::interact::film;
use crate::links::{LATE_TRAM, LINKS, ONWARD, RETURN};

/// Somebody in the room called `name`.
fn inside(name: &'static str) -> Snapshot {
    let index = (crate::zones::ZONES.iter()).position(|z| z.name == name);
    walking(index.expect("a room"), name)
}

/// The machine of the room says once that `name` goes on, at `gain`.
fn keep(name: &'static str, gain: f32) -> film::Cue {
    film::Cue {
        rate: Some(1.0),
        ..film::Cue::new(name, Vec3::ZERO, gain)
    }
}

fn level(director: &Director, sound: Sound) -> LoopLevel {
    let index = LOOPS.iter().position(|s| *s == sound).expect("a loop");
    director.mix.loops[index]
}

/// The largest step of any bed from one frame to the next within `frames`.
fn steps(director: &mut Director, snap: &mut Snapshot, frames: usize) -> f32 {
    let mut most = 0.0_f32;
    let mut last = director.mix.beds;
    for _ in 0..frames {
        run(director, snap, 1);
        for (now, then) in director.mix.beds.iter().zip(last) {
            most = most.max((now - then).abs());
        }
        last = director.mix.beds;
    }
    most
}

#[test]
fn what_a_room_keeps_going_is_heard_for_as_long_as_it_says_so() {
    let mut director = Director::default();
    let mut snap = inside("last-door");
    run(&mut director, &mut snap, 2);
    snap.heard.kept[0] = Some(keep("late-glass", 0.3));
    run(&mut director, &mut snap, 600);
    assert_eq!(level(&director, Sound::LoopGlass).gain, 0.3);
    assert_eq!(level(&director, Sound::LoopRobes).gain, 0.0);
    // Two say the same: whoever is louder is heard, in whatever order they come.
    snap.heard.kept[1] = Some(keep("late-glass", 0.1));
    run(&mut director, &mut snap, 1);
    assert_eq!(level(&director, Sound::LoopGlass).gain, 0.3);
    snap.heard.kept.swap(0, 1);
    run(&mut director, &mut snap, 1);
    assert_eq!(level(&director, Sound::LoopGlass).gain, 0.3);
    // Nobody says it any more: it fades, and is gone.
    snap.heard.kept = [None; crate::interact::heard::LEVELS];
    let mut last = 0.3;
    for _ in 0..120 {
        run(&mut director, &mut snap, 1);
        let now = level(&director, Sound::LoopGlass).gain;
        assert!(now <= last && last - now < 0.05, "{last} to {now}");
        last = now;
    }
    assert_eq!(last, 0.0);
}

#[test]
fn the_first_room_is_heard_through_the_last_door_and_is_all_there_behind_it() {
    let mut director = Director::default();
    let mut snap = inside("last-door");
    run(&mut director, &mut snap, 200);
    assert_eq!(director.mix.beds[SHALLOWS_BED], 1.0);
    snap.heard.kept[0] = Some(keep("late-home", 0.7));
    run(&mut director, &mut snap, 30);
    let home = crate::audio::zones::bed("observatory");
    assert_eq!(director.mix.beds[home], 0.7);
    assert_eq!(director.mix.beds[SHALLOWS_BED], 1.0);
    // Through it: the sea is not behind anybody any more, and what was heard does not start again.
    let mut back = inside("observatory");
    back.time = snap.time;
    run(&mut director, &mut back, 1);
    assert_eq!(director.mix.beds[SHALLOWS_BED], 0.0);
    assert!(
        (director.mix.beds[home] - 0.7).abs() < 0.05,
        "{:?}",
        director.mix.beds
    );
    assert!(steps(&mut director, &mut back, 90) < 0.05);
    assert_eq!(director.mix.beds[home], 1.0);
}

#[test]
fn silence_takes_the_air_of_a_room_and_the_next_does_not_give_it_back() {
    let mut director = Director::default();
    let mut snap = inside("depot");
    run(&mut director, &mut snap, 200);
    let shed = crate::audio::zones::bed("depot");
    for k in 0..=100 {
        snap.heard.kept[0] = Some(keep("late-hush", k as f32 * 0.01));
        run(&mut director, &mut snap, 1);
    }
    assert!(director.mix.beds[shed] < 0.01);
    snap.place = ride_on("tram-depot-terminus", 0.02, 3.0);
    snap.heard = crate::interact::heard::Heard::default();
    for _ in 0..300 {
        run(&mut director, &mut snap, 1);
        assert!(director.mix.beds[shed] < 0.02, "{:?}", director.mix.beds);
    }
}

/// On the way along the ride called `name`.
fn ride_on(name: &str, at: f32, speed: f32) -> Where {
    let length = 300.0;
    let link = LINKS.iter().position(|l| l.name == name).expect("a link");
    Where::Ride(Ride {
        link,
        tram: link == LATE_TRAM,
        under: link != LATE_TRAM,
        speed,
        max_speed: 9.0,
        s: length * at,
        remaining: length * (1.0 - at),
        splash: if link == LATE_TRAM { 0.0 } else { 9.0 },
        office: 0.0,
        called: false,
        heard: "hall",
    })
}

#[test]
fn whoever_is_carried_away_hears_no_door_and_no_bell() {
    // The late tram has left with the player in it by the time it is a ride.
    let mut director = Director::default();
    let mut snap = inside("depot");
    run(&mut director, &mut snap, 2);
    snap.place = ride_on("tram-depot-terminus", 0.0, 4.0);
    let cues = run(&mut director, &mut snap, 120);
    assert_eq!(
        count(&cues, Sound::TramDoor) + count(&cues, Sound::TramBell),
        0
    );
    assert!(level(&director, Sound::TramMotor).gain > 0.2);
}

#[test]
fn a_slide_of_the_last_lap_ends_without_a_splash_and_without_the_tram() {
    for index in ONWARD.into_iter().chain(RETURN) {
        let name = LINKS[index].name;
        let mut director = Director::default();
        let mut snap = inside("terminus");
        run(&mut director, &mut snap, 2);
        let mut all = Vec::new();
        for k in 0..1800 {
            snap.place = ride_on(name, k as f32 / 1800.0, 7.0);
            // Somebody pulls at whatever there is, too.
            snap.pulls = k / 200;
            all.extend(run(&mut director, &mut snap, 1));
            assert_eq!(level(&director, Sound::TramMotor).gain, 0.0, "{name}");
            assert_eq!(level(&director, Sound::TramClatter).gain, 0.0, "{name}");
        }
        for sound in [Sound::RideSplash, Sound::TramBell, Sound::TramDoor] {
            assert_eq!(count(&all, sound), 0, "{name}: {sound:?}");
        }
        let loud = all.iter().map(|cue| cue.gain).fold(0.0, f32::max);
        assert!(loud <= 0.8, "{name}: {loud}");
    }
}

#[test]
fn a_wall_is_a_floor_to_whoever_walks_on_it() {
    let mut director = Director::default();
    let mut snap = inside("terminus");
    snap.up = Vec3::X;
    run(&mut director, &mut snap, 1);
    // Up along it is a walk, and there is neither a jump nor a fall in it.
    snap.velocity = Vec3::Y * 2.8;
    let cues = run(&mut director, &mut snap, 600);
    let steps = count(&cues, Sound::StepStone);
    assert!(
        (21..=25).contains(&steps) && steps == cues.len(),
        "{cues:?}"
    );
    // And where time stands still, and its air with it, it is a soft one.
    let loud = |cues: &[Cue]| cues.iter().map(|cue| cue.gain).fold(0.0, f32::max);
    let before = loud(&cues);
    snap.heard.kept[0] = Some(keep("late-hush", 0.88));
    run(&mut director, &mut snap, 60);
    let after = loud(&run(&mut director, &mut snap, 120));
    assert!((0.35..0.42).contains(&before) && (0.6..0.66).contains(&(after / before)));
    // Away from it is a jump, and back a landing.
    snap.grounded = false;
    snap.velocity = Vec3::X * 5.0;
    assert_eq!(count(&run(&mut director, &mut snap, 1), Sound::Jump), 1);
    snap.velocity = Vec3::X * -5.0;
    run(&mut director, &mut snap, 5);
    snap.grounded = true;
    snap.velocity = Vec3::ZERO;
    assert_eq!(count(&run(&mut director, &mut snap, 1), Sound::Land), 1);
}

#[test]
fn a_swimmer_hears_the_deep_and_their_own_strokes() {
    let mut director = Director::default();
    let mut snap = inside("yous");
    run(&mut director, &mut snap, 200);
    assert_eq!(director.mix.beds[BATH_BED], 1.0);
    snap.swims = true;
    snap.grounded = false;
    snap.velocity = Vec3::new(1.0, -4.0, 1.0);
    let cues = run(&mut director, &mut snap, 600);
    assert_eq!(director.mix.beds[BATH_BED], 0.0);
    assert!((director.mix.beds[DEEP_BED] - 0.8).abs() < 1e-4);
    let strokes = count(&cues, Sound::Slosh);
    assert!(
        (6..=9).contains(&strokes) && strokes == cues.len(),
        "{cues:?}"
    );
    // Nobody lands who has only sunk.
    snap.swims = false;
    snap.grounded = true;
    snap.velocity = Vec3::ZERO;
    let cues = run(&mut director, &mut snap, 10);
    assert!(cues.is_empty(), "{cues:?}");
}

#[test]
fn the_tone_that_rises_is_there_while_the_room_says_so() {
    let mut director = Director::default();
    let mut snap = inside("terminus");
    run(&mut director, &mut snap, 200);
    assert_eq!(director.mix.beds[HIGH_BED], 1.0);
    let loud = |director: &Director| CLIMB.map(|sound| level(director, sound).gain);
    assert_eq!(loud(&director), [0.0; CLIMB.len()]);
    snap.heard.climb = film::Climb {
        octaves: 0.4,
        gain: 0.16,
    };
    run(&mut director, &mut snap, 1);
    let now = loud(&director);
    assert!(now.iter().all(|gain| *gain <= 0.16) && now.iter().any(|gain| *gain > 0.1));
    snap.heard.climb = film::Climb::default();
    run(&mut director, &mut snap, 1);
    assert_eq!(loud(&director), [0.0; CLIMB.len()]);
}
