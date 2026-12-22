//! The third lap, to the ear.

use super::super::super::cue::FILM_BED;
use super::super::super::observe::Ride;
use super::super::super::voices;
use super::super::super::zones::bed;
use super::*;
use crate::goggles::Viewer;
use crate::interact::film;
use crate::links::LINKS;

/// Somebody in `name` who looks at 1936.
fn watching(name: &'static str) -> Snapshot {
    let index = (crate::zones::ZONES.iter()).position(|z| z.name == name);
    Snapshot {
        viewer: Viewer::Film,
        ..walking(index.expect("a room"), name)
    }
}

/// The machine of the room calls out `name` from `at`, and nothing for `seconds` after that.
fn call(
    director: &mut Director,
    snap: &mut Snapshot,
    name: &'static str,
    at: Vec3,
    seconds: f32,
) -> Vec<Cue> {
    let gain = 1.0;
    snap.heard.score.note(film::Cue { name, at, gain });
    run(director, snap, (seconds / DT) as usize)
}

/// How loud `sound` is now.
fn loudness(director: &mut Director, sound: Sound) -> f32 {
    director.mix.loop_mut(sound).expect("a loop").gain
}

/// What the picture house calls out.
const HOUSE: [&str; 27] = [
    "bags-sink",
    "shutter-rises",
    "lamps-down",
    "new-scenes",
    "shutter-top",
    "shutter-slam",
    "popcorn",
    "door-opens",
    "reel-falls",
    "hoist-goes",
    "projector-starts",
    "door-grows",
    "ball-caught",
    "applause",
    "colour-comes",
    "flowers-fly",
    "iris",
    "ball-drains",
    "colour-back",
    "sand-runs",
    "reel-handed",
    "flower-caught",
    "reel-rolls",
    "reel-lies-down",
    "flower-thrown",
    "held-up",
    "lookalikes-cut",
];

#[test]
fn everything_the_house_calls_out_is_heard_once_from_where_it_is() {
    let at = Vec3::new(-7.0, 1.1, -5.3);
    for name in HOUSE {
        let mut director = Director::default();
        let mut snap = watching("house");
        assert!(run(&mut director, &mut snap, 30).is_empty(), "{name}");
        let heard = call(&mut director, &mut snap, name, at, 4.6);
        let (_, voice) = voices::find(name).expect("it has a voice");
        assert_eq!(heard.len(), voice.list.len(), "{name}: {heard:?}");
        for (cue, timed) in heard.iter().zip(voice.list) {
            assert_eq!(cue.sound, timed.sound, "{name}");
            let place = (timed.anchor != super::super::zones::Anchor::Head).then_some(at);
            assert_eq!((cue.at, cue.size), (place, voice.size), "{name}");
        }
    }
}

#[test]
fn a_name_nobody_knows_is_silent() {
    let mut director = Director::default();
    let mut snap = watching("house");
    run(&mut director, &mut snap, 5);
    let heard = call(&mut director, &mut snap, "nobody-knows", Vec3::ZERO, 2.0);
    assert!(heard.is_empty(), "{heard:?}");
}

#[test]
fn a_cue_is_not_heard_again_by_whoever_draws_faster_or_comes_back() {
    let mut director = Director::default();
    let mut snap = watching("house");
    run(&mut director, &mut snap, 5);
    // Two ticks between two pictures lose nothing.
    for name in ["shutter-top", "shutter-slam"] {
        let (at, gain) = (Vec3::X, 1.0);
        snap.heard.score.note(film::Cue { name, at, gain });
    }
    let heard = run(&mut director, &mut snap, 60);
    assert_eq!(count(&heard, Sound::ImpactMetal), 2);
    assert_eq!(count(&heard, Sound::LeverClank), 1);
    // The room is loaded anew, or left and entered: what was heard there is over.
    snap.heard = Default::default();
    assert!(run(&mut director, &mut snap, 60).is_empty());
    snap.place = Where::Nowhere;
    run(&mut director, &mut snap, 5);
    let mut snap = watching("house");
    snap.heard.score.note(film::Cue {
        name: "shutter-slam",
        at: Vec3::X,
        gain: 1.0,
    });
    assert!(run(&mut director, &mut snap, 60).is_empty());
}

#[test]
fn the_bed_of_1936_comes_and_goes_with_the_goggles() {
    for name in ["house", "pier", "hotel", "miniature"] {
        let mut director = Director::default();
        let mut snap = watching(name);
        snap.viewer = Viewer::Now;
        run(&mut director, &mut snap, 120);
        let today = director.mix.beds[bed(name)];
        assert!(today > 0.99, "{name}");
        assert_eq!(director.mix.beds[FILM_BED], 0.0, "{name}");

        // At once, and with a sound of its own.
        snap.viewer = Viewer::Film;
        let heard = run(&mut director, &mut snap, 15);
        assert_eq!(count(&heard, Sound::FilmOn), 1, "{name}");
        assert_eq!(count(&heard, Sound::GogglesOn), 0, "{name}");
        assert!(director.mix.beds[FILM_BED] > 0.8, "{name}");
        assert!(director.mix.beds[bed(name)] < 0.5 * today, "{name}");
        assert_eq!(loudness(&mut director, Sound::LoopStatic), 0.0);

        snap.viewer = Viewer::Now;
        let heard = run(&mut director, &mut snap, 40);
        assert_eq!(count(&heard, Sound::FilmOff), 1, "{name}");
        assert_eq!(director.mix.beds[FILM_BED], 0.0, "{name}");
        assert_eq!(director.mix.beds[bed(name)], today, "{name}");
    }
}

#[test]
fn the_gramophone_plays_in_the_hotel_of_1936_and_nowhere_else() {
    for (name, viewer, plays) in [
        ("hotel", Viewer::Film, true),
        ("hotel", Viewer::Now, false),
        ("house", Viewer::Film, false),
    ] {
        let mut director = Director::default();
        let mut snap = watching(name);
        snap.viewer = viewer;
        run(&mut director, &mut snap, 5);
        let gain = loudness(&mut director, Sound::LoopWaltz);
        assert_eq!(gain > 0.0, plays, "{name} {viewer:?}");
    }
}

#[test]
fn the_piano_plays_its_phrase_once_for_all_its_beats() {
    let mut director = Director::default();
    let mut snap = watching("hotel");
    run(&mut director, &mut snap, 5);
    let mut heard = Vec::new();
    for _ in 0..7 {
        let at = Vec3::new(0.0, 5.0, -6.0);
        heard.extend(call(&mut director, &mut snap, "hotel-waltz", at, 0.62));
    }
    assert_eq!(count(&heard, Sound::PianoWaltz), 1);
}

#[test]
fn the_giant_ball_is_heard_for_as_long_as_it_rolls() {
    let mut director = Director::default();
    let mut snap = watching("miniature");
    run(&mut director, &mut snap, 5);
    for _ in 0..20 {
        let at = Vec3::new(1.0, 0.0, -20.0);
        call(&mut director, &mut snap, "giant-roll", at, 0.25);
        assert!(loudness(&mut director, Sound::LoopRoll) > 0.9);
    }
    run(&mut director, &mut snap, 90);
    assert_eq!(loudness(&mut director, Sound::LoopRoll), 0.0);
}

#[test]
fn the_applause_begins_with_one_pair_of_gloves_grows_waits_for_the_bow_and_ends() {
    let mut director = Director::default();
    let mut snap = watching("house");
    run(&mut director, &mut snap, 5);
    let level = |director: &mut Director| {
        (
            loudness(director, Sound::LoopGloves),
            loudness(director, Sound::LoopApplause),
        )
    };
    let from = Vec3::new(-1.1, 4.5, -10.2);
    let early = call(&mut director, &mut snap, "colour-comes", from, 4.5);
    assert_eq!(count(&early, Sound::ClapGlove), 0);
    assert_eq!(level(&mut director), (0.0, 0.0), "the colour is not there");
    let one = run(&mut director, &mut snap, 110);
    assert!(count(&one, Sound::ClapGlove) >= 3, "{one:?}");
    assert_eq!(level(&mut director), (0.0, 0.0), "one pair of gloves");
    // It never gets less until all of them stand.
    let mut last = 0.0;
    for _ in 0..370 {
        run(&mut director, &mut snap, 1);
        let (_, house) = level(&mut director);
        assert!(house >= last && house - last < 0.02, "{last} {house}");
        last = house;
    }
    assert!(last > 0.8, "{last}");
    call(&mut director, &mut snap, "applause", from, 3.0);
    assert!(level(&mut director).1 > 0.8);

    // Without the goggles there is nobody; with them it goes on.
    snap.viewer = Viewer::Now;
    run(&mut director, &mut snap, 60);
    assert_eq!(level(&mut director), (0.0, 0.0));
    snap.viewer = Viewer::Film;
    run(&mut director, &mut snap, 2);
    assert!(level(&mut director).1 > 0.8);

    call(&mut director, &mut snap, "flowers-fly", from, 1.5);
    assert_eq!(level(&mut director), (0.0, 0.0), "they bow back");
    run(&mut director, &mut snap, 150);
    assert!(level(&mut director).1 > 0.9);

    call(&mut director, &mut snap, "iris", from, 1.0);
    assert!(level(&mut director).1 < 0.8);
    run(&mut director, &mut snap, 150);
    assert_eq!(level(&mut director), (0.0, 0.0));
}

#[test]
fn somebody_who_comes_in_late_finds_them_clapping_and_leaves_it_behind() {
    let mut director = Director::default();
    let mut snap = watching("house");
    run(&mut director, &mut snap, 5);
    call(&mut director, &mut snap, "applause", Vec3::ZERO, 1.0);
    assert!(loudness(&mut director, Sound::LoopApplause) > 0.8);
    snap = Snapshot {
        time: snap.time,
        ..walking(0, "observatory")
    };
    run(&mut director, &mut snap, 2);
    assert_eq!(loudness(&mut director, Sound::LoopApplause), 0.0);
    assert_eq!(director.film.ovation, super::super::film::Ovation::None);
}

#[test]
fn a_thing_that_gives_its_colour_or_becomes_another_is_heard() {
    let mut director = Director::default();
    let mut snap = watching("house");
    snap.carrying = Some(0);
    snap.coloured = true;
    run(&mut director, &mut snap, 5);
    snap.coloured = false;
    let gives = run(&mut director, &mut snap, 10);
    assert_eq!((gives.len(), count(&gives, Sound::GlassClink)), (1, 1));
    snap.carrying = Some(3);
    let swaps = run(&mut director, &mut snap, 10);
    assert_eq!(count(&swaps, Sound::ToyClick), 1, "{swaps:?}");
    // The goggles are heard for themselves.
    snap.viewer = Viewer::Now;
    snap.coloured = true;
    let off = run(&mut director, &mut snap, 10);
    assert_eq!(off.len(), 1, "{off:?}");
}

#[test]
fn the_sea_is_heard_where_it_is_one() {
    let mut director = Director::default();
    let mut snap = watching("pier");
    snap.done = 0b11;
    run(&mut director, &mut snap, 200);
    assert!(director.mix.beds[bed("sea")] > 0.0);
    assert_eq!(director.mix.beds[bed("pier")], 0.0);
    snap.viewer = Viewer::Now;
    run(&mut director, &mut snap, 200);
    assert_eq!(director.mix.beds[bed("sea")], 0.0, "a dry tank");
}

#[test]
fn on_the_rides_of_film_the_slide_gives_way_to_what_is_there() {
    let ride = |name: &str, at: f32| {
        Where::Ride(Ride {
            link: LINKS.iter().position(|l| l.name == name).expect("a link"),
            tram: false,
            under: true,
            speed: 8.0,
            max_speed: 9.0,
            s: 100.0 * at,
            remaining: 100.0 * (1.0 - at),
            splash: 0.0,
            office: 0.0,
            called: false,
            heard: "hall",
        })
    };
    let levels = |name: &str, at: f32| {
        let mut director = Director::default();
        let mut snap = watching("house");
        snap.place = ride(name, at);
        run(&mut director, &mut snap, 200);
        assert_eq!(director.mix.beds[bed("hall")], 0.0, "{name}");
        assert!(director.mix.beds[FILM_BED] > 0.0, "{name}");
        [
            Sound::RideFlume,
            Sound::LoopGate,
            Sound::LoopProjector,
            Sound::LoopWaltz,
        ]
        .map(|sound| loudness(&mut director, sound))
    };
    let [flume, gate, ..] = levels("film-house-pier", 0.02);
    assert!(flume > 0.8 && gate == 0.0);
    let [flume, gate, ..] = levels("film-house-pier", 0.5);
    assert!(flume < 0.2 && gate > 0.5);
    let [.., projector, _] = levels("beam-hotel-house", 0.7);
    assert!(projector > 0.5);
    let [.., projector, _] = levels("beam-miniature-house", 0.55);
    assert_eq!(projector, 0.0, "the film has jammed");
    let [.., waltz] = levels("corridor-house-hotel", 0.8);
    assert!(waltz > 0.2);
}
