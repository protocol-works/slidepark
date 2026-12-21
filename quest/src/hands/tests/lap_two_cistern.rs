//! End-to-end headless VR hand integration test for Lap 2 `cistern` (The Cistern): North & South
//! pier gauge handwheels (`Toy(0..2)`), ceiling-boat descent & gravity-glove handwheel catch,
//! lamp knife switch (`Toy(3)`), tap (`Toy(2)`), winding-gear socket, and 3-turn penstock gate.

use std::f32::consts::PI;

use relic::glam::{Quat, Vec3};
use relic_xr::XrHand;
use slidepark::input::Input;
use slidepark::interact::VrMechanism;

use super::lap_two_whale::{multi_stroke_turn_fixture_wheel, right_ctrl, zone_idx};
use super::load_zone_game;
use crate::hands::{HandState, LeverOwner, VrHands, VrTarget, WheelOwner};
use crate::toolbelt::Toolbelt;

#[test]
fn cistern_pier_gauge_handwheels_lower_boat_and_wind_penstock_gate_end_to_end() {
    let cistern = zone_idx("cistern");
    let mut game = load_zone_game(cistern);
    let mut hands = VrHands::default();

    // 1. Both pier gauge wheels (`Toy(0)` inlet, `Toy(1)` outlet) must sit at their real pier
    // focus positions (`~2.2 m` from origin, NEVER `Vec3::ZERO`!), with world `±X` axles and `-PI` travel.
    let dials = game.world.zone(cistern).expect("cistern").zone.gameplay.codes[0]
        .dials
        .clone();
    for &(toy_idx, want_band) in &dials {
        let def = game.world.zone(cistern).expect("cistern").zone.gameplay.toys[toy_idx].clone();
        let Some(VrMechanism::Wheel {
            hub,
            axis,
            rim_radius,
            angle_per_unit,
            ..
        }) = game.play().vr_toy_mechanism(cistern, &game.world, toy_idx)
        else {
            panic!("Cistern gauge toy {toy_idx} must expose VrMechanism::Wheel");
        };
        assert!(
            hub.length() > 1.5 && hub.distance(def.focus) < 0.06,
            "Cistern gauge {toy_idx} hub {hub:?} must sit on pier focus {:?}, not Vec3::ZERO",
            def.focus
        );
        assert!(
            axis.x.abs() > 0.99,
            "Cistern gauge {toy_idx} axle should face ±X out of pier, got {axis:?}"
        );
        assert!(rim_radius > 0.14 && (angle_per_unit + PI).abs() < 1e-3);

        // Stand in front of the pier face (`hub + axis * 0.78`), hover, grab rim, and physically
        // turn clockwise (`-PI` per band) to `want_band`, then release!
        game.teleport_player(Vec3::new(hub.x + axis.x * 0.78, 0.0, hub.z));
        game.step(1.0 / 72.0, &Input::default());
        let head = game.player().eye();
        let mut belt = Toolbelt::new(head, 0.0);
        let clicks = i32::from((want_band + def.states - def.start) % def.states);
        for _ in 0..clicks {
            let rim_top = hub + Vec3::Y * rim_radius;
            hands.step(
                1.0 / 72.0,
                cistern,
                head,
                &right_ctrl(rim_top, hub, 0.0),
                &mut game,
                &mut belt,
            );
            assert!(
                matches!(
                    hands.state(XrHand::Right),
                    HandState::HoverProximity {
                        target: VrTarget::Toy(t)
                    } if t == toy_idx
                ),
                "Cistern gauge wheel {toy_idx} failed to hover at pier: {:?}",
                hands.state(XrHand::Right)
            );
            hands.step(
                1.0 / 72.0,
                cistern,
                head,
                &right_ctrl(rim_top, hub, 1.0),
                &mut game,
                &mut belt,
            );
            assert!(matches!(
                hands.state(XrHand::Right),
                HandState::AttachedWheel {
                    owner: WheelOwner::Toy(t),
                    ..
                } if t == toy_idx
            ));
            let mut end_pos = rim_top;
            for step in 1..=20 {
                let theta = angle_per_unit * (step as f32 / 20.0);
                end_pos = hub + (Quat::from_axis_angle(axis, theta) * Vec3::Y) * rim_radius;
                hands.step(
                    1.0 / 72.0,
                    cistern,
                    head,
                    &right_ctrl(end_pos, hub, 1.0),
                    &mut game,
                    &mut belt,
                );
            }
            hands.step(
                1.0 / 72.0,
                cistern,
                head,
                &right_ctrl(end_pos, hub, 0.0),
                &mut game,
                &mut belt,
            );
            game.step(1.0 / 72.0, &Input::default());
        }
    }
    assert!(
        game.play().vr_is_step_done(cistern, 0),
        "setting both Cistern pier gauge handwheels to target bands must crack step 0"
    );

    // 2. Verify Cistern's `tap` (`Toy(2)`) and `lamp switch` (`Toy(3)` lever) work via VR hands.
    let Some(VrMechanism::Wheel {
        hub: tap_hub,
        axis: tap_axis,
        rim_radius: tap_r,
        angle_per_unit: tap_per,
        ..
    }) = game.play().vr_toy_mechanism(cistern, &game.world, 2)
    else {
        panic!("Cistern tap should expose VrMechanism::Wheel");
    };
    game.teleport_player(Vec3::new(tap_hub.x + 0.72, 0.0, tap_hub.z));
    game.step(1.0 / 72.0, &Input::default());
    let tap_eye = game.player().eye();
    let mut tap_belt = Toolbelt::new(tap_eye, 0.0);
    let tap_before = game.play().vr_toy_turns(cistern, 2);
    let tap_start = tap_hub + Vec3::Y * tap_r;
    hands.step(1.0 / 72.0, cistern, tap_eye, &right_ctrl(tap_start, tap_hub, 0.0), &mut game, &mut tap_belt);
    hands.step(1.0 / 72.0, cistern, tap_eye, &right_ctrl(tap_start, tap_hub, 1.0), &mut game, &mut tap_belt);
    let mut tap_end = tap_start;
    for s in 1..=10 {
        let theta = tap_per * (s as f32 / 10.0);
        tap_end = tap_hub + (Quat::from_axis_angle(tap_axis, theta) * Vec3::Y) * tap_r;
        hands.step(1.0 / 72.0, cistern, tap_eye, &right_ctrl(tap_end, tap_hub, 1.0), &mut game, &mut tap_belt);
    }
    hands.step(1.0 / 72.0, cistern, tap_eye, &right_ctrl(tap_end, tap_hub, 0.0), &mut game, &mut tap_belt);
    assert!((game.play().vr_toy_turns(cistern, 2) - (tap_before + 1.0)).abs() < 1e-3);

    let Some(VrMechanism::Lever {
        pivot,
        axis,
        angle,
        grip_offset,
        ..
    }) = game.play().vr_toy_mechanism(cistern, &game.world, 3)
    else {
        panic!("Cistern lamp switch should expose VrMechanism::Lever");
    };
    game.teleport_player(Vec3::new(pivot.x + 0.72, 0.0, pivot.z));
    game.step(1.0 / 72.0, &Input::default());
    let sw_eye = game.player().eye();
    let mut sw_belt = Toolbelt::new(sw_eye, 0.0);
    let sw_start = pivot + grip_offset;
    let sw_end = pivot + Quat::from_axis_angle(axis, angle * 0.90) * grip_offset;
    hands.step(1.0 / 72.0, cistern, sw_eye, &right_ctrl(sw_start, pivot, 0.0), &mut game, &mut sw_belt);
    hands.step(1.0 / 72.0, cistern, sw_eye, &right_ctrl(sw_start, pivot, 1.0), &mut game, &mut sw_belt);
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::AttachedLever {
            owner: LeverOwner::Toy { index: 3, .. },
            ..
        }
    ));
    hands.step(1.0 / 72.0, cistern, sw_eye, &right_ctrl(sw_end, pivot, 1.0), &mut game, &mut sw_belt);
    assert!((game.play().vr_toy_turns(cistern, 3) - 1.0).abs() < 1e-3);

    // 3. Let ceiling water descend to `LOW`, flick-grab `handwheel` from boat, snap into `winding gear`,
    // and multi-stroke wind `gate` (`Fixture(0)`) to completion!
    for _ in 0..240 {
        game.step(1.0 / 30.0, &Input::default());
    }
    let wheel_low = game.play().vr_items(cistern).expect("items")[0].pose.position;
    assert!(wheel_low.y < 2.80);
    game.teleport_player(Vec3::new(wheel_low.x, 0.0, wheel_low.z + 0.55));
    game.step(1.0 / 72.0, &Input::default());
    let eye = game.player().eye();
    let mut belt = Toolbelt::new(eye, 0.0);
    let mut hand_pos = eye + Vec3::new(0.14, -0.22, -0.18);
    hands.step(1.0 / 72.0, cistern, eye, &right_ctrl(hand_pos, wheel_low, 0.0), &mut game, &mut belt);
    hands.step(1.0 / 72.0, cistern, eye, &right_ctrl(hand_pos, wheel_low, 1.0), &mut game, &mut belt);
    for _ in 0..3 {
        hand_pos += Vec3::new(0.0, -0.008, 0.024);
        hands.step(1.0 / 72.0, cistern, eye, &right_ctrl(hand_pos, wheel_low, 1.0), &mut game, &mut belt);
    }
    for _ in 0..45 {
        hands.step(1.0 / 72.0, cistern, eye, &right_ctrl(hand_pos, wheel_low, 1.0), &mut game, &mut belt);
        if matches!(hands.state(XrHand::Right), HandState::HoldingItem { item: 0, .. }) {
            break;
        }
    }
    assert!(matches!(hands.state(XrHand::Right), HandState::HoldingItem { item: 0, .. }));

    let sock_focus = game.world.zone(cistern).expect("cistern").zone.gameplay.sockets[0].focus;
    game.teleport_player(Vec3::new(-4.70, 0.0, -2.72));
    game.step(1.0 / 72.0, &Input::default());
    let winch_eye = game.player().eye();
    let mut winch_belt = Toolbelt::new(winch_eye, 0.0);
    for _ in 0..15 {
        hands.step(
            1.0 / 72.0,
            cistern,
            winch_eye,
            &right_ctrl(sock_focus + Vec3::X * 0.08, sock_focus, 1.0),
            &mut game,
            &mut winch_belt,
        );
    }
    hands.step(
        1.0 / 72.0,
        cistern,
        winch_eye,
        &right_ctrl(sock_focus + Vec3::X * 0.08, sock_focus, 0.0),
        &mut game,
        &mut winch_belt,
    );
    assert!(game.play().vr_is_step_done(cistern, 1));

    multi_stroke_turn_fixture_wheel(
        cistern,
        0,
        Vec3::new(-4.70, 0.0, -2.72),
        &mut hands,
        &mut game,
    );
    for _ in 0..120 {
        game.step(1.0 / 30.0, &Input::default());
    }
    assert!(
        game.play().vr_can_ride(cistern, &game.world),
        "Cistern exit slide must unlock after pier gauges + boat handwheel + penstock gate"
    );
}
