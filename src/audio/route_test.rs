//! The director against the real game: the scripted full route, observed frame by frame as
//! the window would, with no audio device. Checks that every moment the route goes through
//! cues its sound, and that nothing fires every frame.

use std::collections::HashMap;

use super::cue::{LOOPS, Sound};
use super::director::Director;
use super::observe::snapshot;
use crate::app::playthrough::{Playthrough, Route};
use crate::bake::BakeQuality;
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
    let mut run = Playthrough::new(world, Route::Full).expect("starts");
    let mut director = Director::default();
    let mut counts: HashMap<Sound, usize> = HashMap::new();
    let mut loudest = [0.0_f32; LOOPS.len()];
    let mut busiest = 0;
    let mut frames = 0;
    loop {
        let tick = run.advance().expect("the route does not get stuck");
        // As the window does: the frame is prepared (items written into the scene), then heard.
        run.game.prepare_frame();
        let mix = director.step(&snapshot(&run.game));
        busiest = busiest.max(mix.cues.len());
        for cue in &mix.cues {
            *counts.entry(cue.sound).or_default() += 1;
        }
        for (max, level) in loudest.iter_mut().zip(&mix.loops) {
            *max = max.max(level.gain);
        }
        frames += 1;
        if tick.done {
            break;
        }
    }
    println!("{frames} frames, busiest {busiest}: {counts:?}");
    let n = |s: Sound| counts.get(&s).copied().unwrap_or(0);
    // The title and the start.
    assert_eq!(n(Sound::TitleSting), 1, "{counts:?}");
    assert_eq!(n(Sound::TitleWhoosh), 1, "{counts:?}");
    // Each puzzle's own sounds, once each (the greenhouse lays two flume sections).
    for sound in [
        Sound::SocketClunk,
        Sound::ValveOpen,
        Sound::BarrierCreak,
        Sound::WaterStart,
        Sound::ChainSwing,
        Sound::FilmCan,
        Sound::HoistChain,
        Sound::ProjectorStart,
        Sound::ShutterUp,
        Sound::FuseSeat,
        Sound::KnifeSwitch,
        Sound::PowerOn,
        Sound::GateSlide,
    ] {
        assert_eq!(n(sound), 1, "{sound:?}: {counts:?}");
    }
    assert_eq!(n(Sound::TimberLaid), 2, "{counts:?}");
    assert_eq!(
        n(Sound::LeverClank),
        2,
        "greenhouse sluice and cinema hoist: {counts:?}"
    );
    // Carrying the puzzle pieces.
    assert!(n(Sound::Pickup) >= 4, "{counts:?}");
    // Three slides end in their pools; the tram's door shuts and opens, its bell rings.
    assert_eq!(n(Sound::RideSplash), 3, "{counts:?}");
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
        if *sound != Sound::LoopProjector || n(Sound::ProjectorStart) > 0 {
            assert!(max > 0.0, "{sound:?} never played");
        }
    }
    // A handful of cues in the busiest frame, never a flood.
    assert!(busiest <= 4, "{busiest} cues in one frame");
}
