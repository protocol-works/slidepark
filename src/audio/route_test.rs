//! The director against the real game: the scripted full route, observed frame by frame as
//! the window would, with no audio device. Checks that every moment the route goes through
//! cues its sound, and that nothing fires every frame.

use std::collections::HashMap;

use super::cue::{LOOPS, Sound};
use super::director::Director;
use super::observe::{MAX_ITEMS, snapshot};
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
    for (sound, max) in LOOPS.iter().zip(loudest) {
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
