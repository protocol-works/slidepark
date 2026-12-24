//! The director against the real game: the scripted full route, observed frame by frame as
//! the window would, with no audio device. Checks that every moment the route goes through
//! cues its sound, and that nothing fires every frame.

use std::collections::HashMap;

use super::cue::{LATE_LOOPS, LOOPS, Sound};
use super::director::Director;
use super::observe::{MAX_ITEMS, snapshot};
use super::tape::{Scene, Tape};
use crate::app::playthrough::{Playthrough, Route};
use crate::bake::BakeQuality;
use crate::game::Stage;
use crate::links::MATINEE;
use crate::world::{LoadOptions, World};

#[test]
fn the_full_route_cues_every_moment_once_and_nothing_every_frame() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: None,
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("every zone and link builds");
    for (index, zone) in crate::zones::ZONES.iter().enumerate() {
        let items = world.zone(index).map_or(0, |z| z.zone.gameplay.items.len());
        assert!(
            items <= MAX_ITEMS,
            "{items} things in {}, some unheard",
            zone.name
        );
    }
    let mut run = Playthrough::new(world, Route::Full).expect("starts");
    let mut director = Director::default();
    let mut counts: HashMap<Sound, usize> = HashMap::new();
    let mut loudest = [0.0_f32; LOOPS.len()];
    let mut busiest: (usize, Vec<Sound>, &str) = (0, Vec::new(), "");
    let mut frames = 0;
    loop {
        let tick = run.advance().expect("the route does not get stuck");
        // As the window does: the frame is prepared (items written into the scene), then heard.
        run.game.prepare_frame();
        let snap = snapshot(&run.game);
        let mix = director.step(&snap);
        if mix.cues.len() > busiest.1.len() {
            let sounds = mix.cues.iter().map(|cue| cue.sound).collect();
            busiest = (frames, sounds, snap.zone_name);
        }
        for cue in &mix.cues {
            *counts.entry(cue.sound).or_default() += 1;
        }
        for (max, level) in loudest.iter_mut().zip(&mix.loops) {
            *max = max.max(level.gain);
        }
        frames += 1;
        // The third lap has tests of its own.
        if tick.done || run.game.stage() == Stage::Link(MATINEE) {
            break;
        }
    }
    println!("{frames} frames, busiest {busiest:?}: {counts:?}");
    let n = |s: Sound| counts.get(&s).copied().unwrap_or(0);
    // The title and the start.
    assert_eq!(n(Sound::TitleSting), 1, "{counts:?}");
    assert_eq!(n(Sound::TitleWhoosh), 1, "{counts:?}");
    // Each puzzle's own sounds, as often as the route makes them.
    for (sound, times) in [
        // The wheels of the observatory, the cistern and the Deep End's sluice, and the whale hall's
        // three pipes.
        (Sound::SocketClunk, 6),
        // The observatory's, again when the goggles are found, and the whale hall's.
        (Sound::ValveOpen, 3),
        // The observatory's barrier both times, the cistern's gate, the whale hall's ladder, the
        // whale's pallet as she lies down and as she goes, the taps of the hall and the Deep End,
        // the boards jumped on and the hall's tenth slide.
        (Sound::BarrierCreak, 10),
        // The greenhouse's flume and the whale hall's slide, the hatch on the way back from the
        // Cistern and its gate, and twice what runs off the greenhouse behind the sea.
        // Once more when the greenhouse's slide opens again after the goodbye, and so its chain.
        (Sound::WaterStart, 7),
        // The greenhouse's chain, the hall's sign and its tenth slide, a lamp in the whale hall,
        // the whale's straps, twice, and the lamp on the slide back from there, twice.
        (Sound::ChainSwing, 9),
        (Sound::FilmCan, 1),
        // The cinema's hoist, the whale hall's mixer and the hoists over its three pipes.
        (Sound::HoistChain, 5),
        (Sound::ProjectorStart, 1),
        (Sound::ShutterUp, 1),
        (Sound::FuseSeat, 1),
        // The depot's, the one for the cistern's far lamps and the hall's light switch.
        (Sound::KnifeSwitch, 3),
        (Sound::PowerOn, 1),
        // The depot's gate and the whale hall's; the Deep End's is dragged.
        (Sound::GateSlide, 2),
        // The greenhouse lays two flume sections.
        (Sound::TimberLaid, 2),
        // The greenhouse's sluice and the cinema's hoist.
        (Sound::LeverClank, 2),
        // The cistern's water coming down and going up again, and the sea over the greenhouse,
        // which takes two; then the Deep End's pool.
        (Sound::PoolDrain, 4),
        (Sound::PoolWhirl, 1),
        (Sound::GrateDrag, 1),
    ] {
        assert_eq!(n(sound), times, "{sound:?}: {counts:?}");
    }
    // What answers under the hill: each is heard somewhere on the way.
    for sound in [
        Sound::WetSlap,
        Sound::StepBare,
        Sound::Drip,
        Sound::Slosh,
        Sound::TubeCatch,
        Sound::ImpactTin,
        Sound::LadderOver,
        Sound::PipeKnock,
        Sound::WaterCough,
        Sound::GlassClink,
        Sound::PaperWhirl,
        Sound::BellToll,
        Sound::DuckSqueak,
        Sound::BoardTwang,
        Sound::Flakes,
        Sound::LockerSlosh,
        Sound::BucketTip,
        Sound::IronGroan,
        Sound::WashPast,
        Sound::WhaleLook,
        Sound::GlassBrush,
        Sound::PoolWhistle,
    ] {
        assert!(n(sound) > 0, "{sound:?} is never heard: {counts:?}");
    }
    // Carrying the puzzle pieces.
    assert!(n(Sound::Pickup) >= 4, "{counts:?}");
    // Three slides round the park and nine under the hill end in their pools; the tram's door
    // shuts and opens, its bell rings.
    assert_eq!(n(Sound::RideSplash), 12, "{counts:?}");
    assert_eq!(n(Sound::TramDoor), 2, "{counts:?}");
    assert_eq!(n(Sound::TramBell), 1, "{counts:?}");
    // Footsteps on every kind of floor the route crosses, at a walking pace.
    let steps = n(Sound::StepStone) + n(Sound::StepWood) + n(Sound::StepWater);
    assert!(
        n(Sound::StepStone) > 0 && n(Sound::StepWood) > 0,
        "{counts:?}"
    );
    let seconds = frames as f32 / 60.0;
    assert!(
        steps > 20 && (steps as f32) < seconds * 3.5,
        "{steps} steps in {seconds:.0} s"
    );
    // The rides' loops and the valve's squeal were heard.
    // Those of the last lap are heard there: see below.
    for (sound, max) in LOOPS.iter().zip(loudest).take(LATE_LOOPS) {
        let heard = match sound {
            Sound::LoopProjector => n(Sound::ProjectorStart) > 0,
            // The script does not go on into the third lap: see below.
            Sound::LoopGloves
            | Sound::LoopApplause
            | Sound::LoopGate
            | Sound::LoopRoll
            | Sound::LoopWaltz => false,
            _ => true,
        };
        if heard {
            assert!(max > 0.0, "{sound:?} never played");
        }
    }
    // A handful of cues in the busiest frame, never a flood.
    assert!(busiest.1.len() <= 4, "too many in one frame: {busiest:?}");
}

/// Every evening at the picture house, played by its script: whatever its machine calls out is heard,
/// and on the last one they clap until the picture closes.
#[test]
fn the_evenings_at_the_picture_house_are_heard_and_the_last_has_its_applause() {
    use crate::route::Later;
    use crate::zones::HOUSE;
    for reels in 0..=3 {
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(HOUSE),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the zone builds");
        let mut run = Playthrough::new(world, Route::Zone(HOUSE))
            .expect("starts")
            .at_later(Some(Later::Summer(reels)));
        let mut director = Director::default();
        let mut called: Vec<&str> = Vec::new();
        let (mut count, mut busiest, mut film_on) = (0, 0, 0);
        // By second: how loud the few and all of them are.
        let mut claps: Vec<(f32, f32)> = Vec::new();
        for frame in 0.. {
            let tick = run.advance().expect("it does not get stuck");
            run.game.prepare_frame();
            let snap = snapshot(&run.game);
            if snap.zone_name == "house" {
                called.extend(snap.heard.score.since(count).map(|cue| cue.name));
                count = snap.heard.score.count;
            }
            let mix = director.step(&snap);
            busiest = busiest.max(mix.cues.len());
            film_on += mix.cues.iter().filter(|c| c.sound == Sound::FilmOn).count();
            if frame % 60 == 0 {
                let level = |sound| {
                    let index = LOOPS.iter().position(|s| *s == sound);
                    index.map_or(0.0, |i| mix.loops[i].gain)
                };
                claps.push((level(Sound::LoopGloves), level(Sound::LoopApplause)));
            }
            if tick.done {
                break;
            }
        }
        called.dedup();
        println!("{reels} reels, busiest {busiest}: {called:?}");
        assert!(film_on > 0 && !called.is_empty());
        assert!(busiest <= 8, "{busiest} in one frame");
        let loudest = claps.iter().map(|c| c.1).fold(0.0, f32::max);
        if reels < 3 {
            assert_eq!(loudest, 0.0, "nobody claps yet");
            continue;
        }
        println!("{claps:.1?}");
        assert!(loudest > 0.9, "{claps:?}");
        for name in ["colour-comes", "applause", "flowers-fly", "iris"] {
            assert!(called.contains(&name), "{name}: {called:?}");
        }
        assert_eq!(claps.last(), Some(&(0.0, 0.0)), "it ends");
    }
}

/// One ride of the last lap and the room before it, `SOUND_LAP` constellations lit, for listening to it.
#[test]
#[ignore = "for whoever works on the sound: SOUND_RIDE=<link> SOUND_LIT=<n>"]
fn one_ride() {
    use crate::route::Later;
    let options = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    };
    let name = std::env::var("SOUND_RIDE").expect("which ride");
    let lit = std::env::var("SOUND_LIT").map_or(0, |lit| lit.parse().expect("a number"));
    let link = crate::world::link_index(&name).expect("a ride");
    let from = crate::links::LINKS[link].from;
    let world = World::load_ride(&options, link).expect("it builds");
    let run = Playthrough::new(world, Route::Zone(from)).expect("starts");
    let mut run = run.at_later(Some(Later::Late(lit)));
    let mut tape = Tape::new(&format!("{name}-{lit}"));
    let mut director = Director::default();
    loop {
        let tick = run.advance().expect("it does not get stuck");
        listen(&mut run, &mut director, &mut tape);
        if tick.done {
            break;
        }
    }
    for scene in &tape.scenes {
        println!("{}\n  {:?}", scene.line(), scene.called);
    }
}

/// Hears one frame of `run`, as the window does: it is prepared (items written into the scene), then heard.
fn listen(run: &mut Playthrough, director: &mut Director, tape: &mut Tape) {
    run.game.prepare_frame();
    let snap = snapshot(&run.game);
    let line = run.game.hud().subtitle.map(|line| line.id);
    let mix = director.step(&snap);
    tape.hear(run.scene_name(), &snap, mix, line);
}

/// What has to be heard in a scene of the last lap: which visit it is, what its room calls out, and which loops and beds
/// go on.
type Musts = (
    &'static str,
    usize,
    &'static [&'static str],
    &'static [Sound],
);

const MUSTS: [Musts; 16] = [
    (
        "depot",
        0,
        &["late-breath", "late-part", "late-note", "late-hum"],
        &[
            Sound::SummerSong,
            Sound::SummerThin,
            Sound::LoopGlass,
            Sound::TramMotor,
        ],
    ),
    (
        "tram-depot-terminus",
        0,
        &[],
        &[Sound::AmbHigh, Sound::LoopGlass, Sound::TramClatter],
    ),
    (
        "terminus",
        0,
        &["late-under", "late-out"],
        &[Sound::AmbHigh, Sound::LoopHum],
    ),
    (
        "slide-terminus-deep-sky",
        0,
        &[],
        &[Sound::AmbDeepEnd, Sound::AmbHigh],
    ),
    (
        "deep-sky",
        0,
        &[
            "late-hum",
            "late-wash",
            "sky-rises",
            "sky-falls",
            "sky-streak",
        ],
        &[Sound::AmbHigh, Sound::AmbDeepEnd],
    ),
    ("slide-deep-sky-terminus", 0, &[], &[Sound::ToneGlass]),
    (
        "terminus",
        1,
        &["late-chord", "late-breath", "terminus-lid"],
        &[Sound::ToneGlass, Sound::ToneGlass1],
    ),
    ("slide-terminus-cutting", 0, &[], &[Sound::AmbCinema]),
    (
        "cutting",
        0,
        &[
            "cutting-moment",
            "cutting-fan",
            "cutting-gust",
            "late-ball",
            "late-paper",
            "late-note",
            "late-chord",
        ],
        &[Sound::RideFlume, Sound::LoopGate, Sound::LoopWater],
    ),
    (
        "slide-cutting-terminus",
        0,
        &[],
        &[Sound::LoopGate, Sound::LoopProjector],
    ),
    ("terminus", 2, &["terminus-tips", "terminus-iris"], &[]),
    (
        "yous",
        0,
        &[
            "yous-shutter",
            "yous-open",
            "late-chain",
            "late-iris",
            "late-pours",
            "late-under",
        ],
        &[Sound::AmbBath, Sound::AmbDeepEnd, Sound::LoopRobes],
    ),
    ("slide-yous-terminus", 0, &[], &[Sound::LoopRobes]),
    (
        "terminus",
        3,
        &["late-far", "late-arch", "late-chord", "late-toll"],
        &[],
    ),
    (
        "slide-terminus-last-door",
        0,
        &[],
        &[Sound::LoopGlass, Sound::AmbShallows],
    ),
    (
        "last-door",
        0,
        &["late-wood", "late-click"],
        &[
            Sound::AmbShallows,
            Sound::AmbObservatory,
            Sound::ToneGlass,
            Sound::ToneGlass2,
        ],
    ),
];

/// The whole story: the first three laps sound as they did before there was a last one, and on that every room and every
/// ride is heard, nothing is mute and nothing is a flood.
#[test]
fn the_whole_story_is_heard_and_its_first_three_laps_as_ever() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    })
    .expect("every zone and link builds");
    let mut run = Playthrough::new(world, Route::Full).expect("starts");
    let mut tape = Tape::new("story");
    let mut director = Director::default();
    loop {
        let tick = run.advance().expect("it does not get stuck");
        listen(&mut run, &mut director, &mut tape);
        if tick.done {
            break;
        }
    }
    for scene in &tape.scenes {
        println!("{}\n  {:?}", scene.line(), scene.called);
    }
    // By scene, as they were written down on the day before the sound of the last lap was built. If a room of theirs is
    // changed on purpose, its line is printed above.
    let mut differ = Vec::new();
    for (scene, before) in tape
        .scenes
        .iter()
        .zip(include_str!("first_laps.txt").lines())
    {
        if scene.line() != before {
            differ.push(format!("was {before}\nnow {}", scene.line()));
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));

    let begins = include_str!("first_laps.txt").lines().count();
    let last = &tape.scenes[begins..];
    let mut missing = Vec::new();
    for (name, visit, called, heard) in MUSTS {
        let scene = (last.iter().filter(|scene| scene.name == name))
            .nth(visit)
            .expect("the route comes through it");
        for cue in called.iter().filter(|cue| !scene.has_called(cue)) {
            missing.push(format!("{name} {visit}: {cue}"));
        }
        for sound in heard.iter().filter(|sound| scene.loudest(**sound) <= 0.0) {
            missing.push(format!("{name} {visit}: {sound:?}"));
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
    // The air of the shed goes with the shed.
    let on = |scene: &Scene| scene.loudest(Sound::AmbDepot);
    assert!(last.iter().skip(1).all(|scene| on(scene) < 0.05), "{}", last[1].line());
    for scene in last {
        assert!(scene.busiest <= 16, "{}: {}", scene.name, scene.busiest);
        assert!(scene.count(Sound::RideSplash) == 0, "{}", scene.name);
    }
    // Back in the first room nothing of all that goes on.
    for (sound, level) in LOOPS.iter().zip(&director.mix.loops).skip(LATE_LOOPS) {
        assert_eq!(level.gain, 0.0, "{sound:?} is still heard");
    }
}
