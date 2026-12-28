//! That nobody is taken along by the slide who only stands there, that every wheel answers from all round it, and that
//! the first turn of the right one shows whom it is about.

use std::f32::consts::TAU;

use super::super::plan::{HUBS, SEAMS, stand};
use super::super::play::wind;
use super::super::state::CHAIN;
use super::*;

/// Walks straight ahead for so long, and then looks round.
fn presses(game: &mut Game, seconds: f32) {
    play(
        game,
        vec![
            Step::LookAt(WAY_OUT + Vec3::Y * 1.6),
            Step::Stride(seconds),
            Step::LookAt(WAY_OUT + Vec3::new(1.2, 0.2, 1.5)),
            Step::LookAt(Vec3::new(0.6, TOP + 1.0, -1.0)),
        ],
    );
}

#[test]
fn the_ride_begins_with_a_step_and_never_by_itself() {
    let mut game = game();
    play(&mut game, until("padlock"));
    // The chain keeps whoever leans against it.
    presses(&mut game, 1.0);
    let before = game.player().feet;
    assert!(before.z > WAY_OUT.z + 0.3, "{before}");
    play(
        &mut game,
        vec![Step::LookAt(tower::PADLOCK), Step::Interact],
    );
    // It is off, and the water runs. For a moment more they are kept. They go as far as they can, and stay there.
    play(&mut game, vec![Step::Wait(1.0)]);
    presses(&mut game, 1.0);
    let there = game.player().feet;
    assert!(there.z > WAY_OUT.z + 0.3, "{there}");
    play(&mut game, vec![Step::Wait(12.0)]);
    presses(&mut game, 0.0);
    assert!(matches!(game.mode(), Mode::Walk { .. }));
    assert!(game.player().feet.distance(there) < 0.05);
    assert_eq!(game.hud().objective, "The slide is open.");
    // One step.
    play(
        &mut game,
        vec![Step::LookAt(WAY_OUT + Vec3::Y * 1.6), Step::Stride(0.6)],
    );
    assert!(!matches!(game.mode(), Mode::Walk { .. }));
}

#[test]
fn whoever_reaches_out_for_the_slide_gets_what_the_prompt_says() {
    let mut game = game();
    play(&mut game, until("padlock"));
    play(
        &mut game,
        vec![Step::LookAt(tower::PADLOCK), Step::Interact],
    );
    let mut offered = false;
    for _ in 0..40 {
        play(
            &mut game,
            vec![Step::LookAt(WAY_OUT + Vec3::Y * 0.9), Step::Wait(0.1)],
        );
        offered |= format!("{:?}", game.hud().prompt).contains("Ride");
        if offered {
            break;
        }
    }
    assert!(offered, "{:?}", game.hud().prompt);
    play(&mut game, vec![Step::Interact, Step::Wait(0.2)]);
    assert!(!matches!(game.mode(), Mode::Walk { .. }));
}

#[test]
fn the_mouth_is_shut_for_as_long_as_the_slide_does_not_run() {
    // To the end, where the chain is down and the water off.
    for (turns, chain) in [(0.0, false), (1.4, false), (4.0, true)] {
        let (room, acts) = wound(&[turns]);
        assert_eq!(room.chain() > 0.6, chain, "{turns}");
        assert_eq!(acts.way, Some(false), "{turns}");
        assert_eq!(acts.open & 1 << CHAIN, 0, "{turns}");
    }
}

#[test]
fn every_wheel_answers_from_all_round_it() {
    for bay in Bay::ALL {
        let hub = HUBS[bay as usize];
        for side in 0..8 {
            let (s, c) = (TAU * side as f32 / 8.0).sin_cos();
            for far in [0.95, 1.9] {
                let from = (hub + Vec3::new(s, 0.0, c) * far).with_y(0.0);
                // What is in the picture is not behind a wheel.
                if from.z < 0.3 || (from.x < SEAMS[0] && from.z < 1.1) {
                    continue;
                }
                // Nor does anybody stand in the awning.
                if from.x > -0.4 && from.z < 0.8 {
                    continue;
                }
                let mut game = game();
                play(
                    &mut game,
                    vec![
                        Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5)),
                        Step::WalkTo(Vec3::new(1.0, 0.0, 5.6)),
                    ],
                );
                // Round it, and not through it.
                let round = Vec3::new(hub.x + 1.3 * s.signum(), 0.0, hub.z + 1.3);
                play(&mut game, vec![Step::WalkTo(round), Step::WalkTo(from)]);
                for high in [0.0, 0.45, 0.75] {
                    play(
                        &mut game,
                        vec![Step::LookAt(hub + Vec3::Y * high), Step::Wait(0.1)],
                    );
                    let prompt = format!("{:?}", game.hud().prompt);
                    let winds = ["dive", "gust", "throw"][bay as usize];
                    assert!(
                        prompt.contains("wheel") && prompt.contains(winds),
                        "{bay:?} {from} {high}: {prompt}"
                    );
                }
            }
        }
    }
}

#[test]
fn whoever_turns_the_right_wheel_is_told_of_the_lifeguard_and_the_key() {
    let mut game = game();
    assert_eq!(game.hud().leads_to, Some("ONLY IN THE PICTURE"));
    let mut steps = vec![
        Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5)),
        Step::WalkTo(Vec3::new(5.0, 0.0, 6.0)),
        Step::WalkTo(stand(Bay::Tower)),
    ];
    steps.extend(wind(Bay::Tower, tower::WATER, 9.0));
    play(&mut game, steps);
    // An ice cream has fallen and both arms are up, and that is not all of it.
    let says = game.hud().objective;
    assert!(
        says.contains("right wheel") && says.contains("very end"),
        "{says}"
    );
    let first = game.hud().hint.as_ref().map(|hint| format!("{hint:?}"));
    assert!(
        !first.unwrap_or_default().contains(says),
        "the hint says more than the line"
    );
    // With them on, it is the way back that is on offer.
    play(&mut game, vec![Step::Goggles, Step::Wait(1.0)]);
    assert_eq!(game.hud().leads_to, None);
}
