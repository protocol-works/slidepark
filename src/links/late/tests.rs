//! The ride as it is played: from its first moment to its last, by the scripted passenger.

use relic::prelude::*;

use super::*;
use crate::app::playthrough::{Playthrough, Route, TICK};
use crate::bake::BakeQuality;
use crate::game::Mode;
use crate::links::LATE_TRAM;
use crate::world::{LoadOptions, World};

fn started() -> Playthrough {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: None,
        only_link: Some(LATE_TRAM),
        ..LoadOptions::default()
    })
    .expect("the ride builds");
    Playthrough::new(world, Route::Link(LATE_TRAM)).expect("starts")
}

/// How often the cord was pulled so far, and how far the ride is.
fn told(run: &Playthrough) -> Option<(u32, f32)> {
    let link = &run.game.world().link(LATE_TRAM)?.link;
    let aboard = *link.cord.as_ref()?.aboard.borrow();
    Some((aboard.pulls, aboard.progress))
}

/// The scripted passenger pulls the bell cord each time it is due, and the car answers. Meanwhile the
/// view never tilts, and turns no faster than a head does.
#[test]
fn the_scripted_passenger_pulls_the_bell_cord_and_the_view_stays_level() {
    let mut run = started();
    let clock = Clock::of(line::seat(), &spec());
    let mut pulled = Vec::new();
    let mut before: Option<Vec3> = None;
    let mut fastest = (0.0_f32, 0.0_f32);

    loop {
        let done = run.advance().expect("it arrives").done;
        run.game.prepare_frame();
        if let Some((pulls, progress)) = told(&run)
            && pulls as usize > pulled.len()
        {
            pulled.push(clock.seconds(progress));
        }
        // From one scene to the next the view is told in other coordinates.
        let rides = matches!(run.game.mode(), Mode::Ride { .. });
        if !rides {
            before = None;
        } else if let Some(view) = run.game.view(16.0 / 9.0) {
            let camera = view.camera;
            let way = (camera.target - camera.eye).normalize();
            let tilt = way.cross(camera.up).normalize().y;
            assert!(
                tilt.abs() < 1e-3,
                "tilted by {tilt} at {} s",
                run.game.time()
            );
            if let Some(before) = before {
                let turned = before.angle_between(way).to_degrees() / TICK;
                if turned > fastest.0 {
                    fastest = (turned, run.game.time());
                }
            }
            before = Some(way);
        }
        // There is no room to arrive in here, and the ride would start over.
        if done || told(&run).is_some_and(|(_, progress)| progress > 0.998) {
            break;
        }
    }
    assert_eq!(pulled.len(), PULLS.len(), "pulled at {pulled:?}");
    for (at, due) in pulled.iter().zip(PULLS) {
        assert!((at - due).abs() < 0.2, "pulled at {at} s, due at {due} s");
    }
    assert!(
        fastest.0 < 50.0,
        "{} degrees a second at {} s",
        fastest.0,
        fastest.1
    );
    assert!(run.warnings().is_empty(), "{:?}", run.warnings());
}

/// What is said to have been pulled sends as many rings as pulls that far apart can.
#[test]
fn every_scripted_pull_gets_its_ring() {
    let mut rings = rings::Rings::default();
    let mut lit = 0;
    let mut last = [[0.0_f32; 4]; 3];
    for tick in 0..5400 {
        let ride = tick as f32 / 60.0;
        let pulls = PULLS.iter().filter(|at| **at <= ride).count() as u32;
        rings.step(ride, pulls);
        let now = rings.uniforms();
        lit += u32::from(last[0] == [0.0; 4] && now[0] != last[0]);
        last = now;
    }
    assert_eq!(lit as usize, PULLS.len());
}

/// The glances of the script are in order, and the ride has all of them.
#[test]
fn the_looks_and_the_marks_are_in_order() {
    let clock = Clock::of(line::seat(), &spec());
    assert!(LOOKS.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert!(LOOKS[LOOKS.len() - 1].0 < clock.lasts());
    assert!(MARKS.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert!(MARKS[MARKS.len() - 1].0 < clock.lasts());
}
