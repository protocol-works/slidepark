//! End-to-end headless VR hand integration tests for Lap 2 `hall` (Landing Hall) and `deep-end`
//! (The Deep End), covering the visitor counter button, taps, switches, whistle, waiting goggles,
//! 3 tiled-wall depth valves, plant-room sluice wheel, multi-stroke sluice winding, and lockers.

use std::f32::consts::TAU;

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::input::Input;
use slidepark::interact::VrMechanism;

use super::load_zone_game;
use crate::hands::{HandState, LeverOwner, VrHands, VrTarget, WheelOwner};
use crate::toolbelt::Toolbelt;

fn zone_idx(name: &str) -> usize {
    slidepark::zones::ZONES
        .iter()
        .position(|z| z.name == name)
        .unwrap_or_else(|| panic!("zone {name} not registered"))
}

fn right_ctrl(pos: Vec3, aim_target: Vec3, squeeze: f32) -> XrActions {
    let dir = (aim_target - pos).try_normalize().unwrap_or(Vec3::NEG_Z);
    let rot = Quat::from_rotation_arc(Vec3::NEG_Z, dir);
    XrActions {
        right: XrControllerState::new(XrHand::Right)
            .with_grip_pose(Some(XrPose {
                position: pos,
                orientation: rot,
            }))
            .with_aim_pose(Some(XrPose {
                position: pos,
                orientation: rot,
            }))
            .with_squeeze(squeeze),
        ..XrActions::default()
    }
}

#[test]
fn landing_hall_visitor_counter_taps_whistle_and_observatory_goggles_work_end_to_end() {
    let hall = zone_idx("hall");
    let mut game = load_zone_game(hall);
    let mut hands = VrHands::default();

    // 1. All 4 Landing Hall toys (`light switch`, `tap`, `visitor counter`, `whistle`) must expose
    // `VrMechanism::Button` (visitor counter's internal 0.45 s digit drum must NOT hijack it as a Wheel!).
    for toy_idx in 0..4 {
        let mech = game
            .play()
            .vr_toy_mechanism(hall, &game.world, toy_idx)
            .expect("hall toy mechanism");
        let name = game.world.zone(hall).expect("hall").zone.gameplay.toys[toy_idx].name;
        assert!(
            matches!(mech, VrMechanism::Button { .. }),
            "Landing Hall toy {toy_idx} ({name:?}) must expose VrMechanism::Button, got {mech:?}"
        );
        assert!(
            game.play().vr_toy_button_target(hall, &game.world, toy_idx).is_some(),
            "Landing Hall toy {toy_idx} ({name:?}) must be finger-pokeable"
        );
    }

    // 2. Hover & click every Landing Hall toy (`light switch`, `tap`, `visitor counter` twice, `whistle`)
    // through `VrHands::step` standing inside the hall!
    for &(toy_idx, clicks) in &[(0_usize, 1_u32), (1, 1), (2, 2), (3, 1)] {
        let focus = game.world.zone(hall).expect("hall").zone.gameplay.toys[toy_idx].focus;
        let inward = -Vec3::new(focus.x, 0.0, focus.z).normalize_or(Vec3::Z);
        let stand = Vec3::new(focus.x, 0.0, focus.z) + inward * 0.72;
        game.teleport_player(stand);
        game.step(1.0 / 72.0, &Input::default());
        let eye = game.player().eye();
        let mut belt = Toolbelt::new(eye, 0.0);
        let before = game.play().vr_toy_turns(hall, toy_idx);
        let hand_pos = focus + inward * 0.24;
        for _ in 0..clicks {
            hands.step(
                1.0 / 72.0,
                hall,
                eye,
                &right_ctrl(hand_pos, focus, 0.0),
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
                "Landing Hall toy {toy_idx} failed to hover from {stand:?}: {:?}",
                hands.state(XrHand::Right)
            );
            hands.step(
                1.0 / 72.0,
                hall,
                eye,
                &right_ctrl(hand_pos, focus, 1.0),
                &mut game,
                &mut belt,
            );
            hands.step(
                1.0 / 72.0,
                hall,
                eye,
                &right_ctrl(hand_pos, focus, 0.0),
                &mut game,
                &mut belt,
            );
            game.step(1.0 / 72.0, &Input::default());
        }
        let after = game.play().vr_toy_turns(hall, toy_idx);
        assert!(
            (after - (before + clicks as f32)).abs() < 1e-3,
            "Landing Hall toy {toy_idx} turns should advance by {clicks}, got {before} -> {after}"
        );
    }

    // 3. Lap 2 Observatory waiting `Goggles` on desk: bars the slide until picked up by VR hand!
    let mut obs_lap2 = load_zone_game(0).on_lap_two(0);
    obs_lap2.play_mut().enable_vr_mode();
    assert!(obs_lap2.play().vr_goggles_waiting(0, &obs_lap2.world));
    assert!(
        !obs_lap2.play().vr_can_ride(0, &obs_lap2.world),
        "Observatory slide must stay barred until waiting Lap 2 goggles are picked up"
    );
    let goggles_focus = obs_lap2
        .world
        .zone(0)
        .expect("obs")
        .zone
        .gameplay
        .goggles
        .as_ref()
        .expect("goggles")
        .focus;
    obs_lap2.teleport_player(Vec3::new(goggles_focus.x - 0.55, 0.0, goggles_focus.z + 0.55));
    obs_lap2.step(1.0 / 72.0, &Input::default());
    let obs_eye = obs_lap2.player().eye();
    let mut obs_belt = Toolbelt::new(obs_eye, 0.0);
    let mut obs_hands = VrHands::default();
    obs_hands.step(
        1.0 / 72.0,
        0,
        obs_eye,
        &right_ctrl(goggles_focus + Vec3::Y * 0.08, goggles_focus, 0.0),
        &mut obs_lap2,
        &mut obs_belt,
    );
    assert!(matches!(
        obs_hands.state(XrHand::Right),
        HandState::HoverProximity {
            target: VrTarget::Goggles
        }
    ));
    obs_hands.step(
        1.0 / 72.0,
        0,
        obs_eye,
        &right_ctrl(goggles_focus + Vec3::Y * 0.08, goggles_focus, 1.0),
        &mut obs_lap2,
        &mut obs_belt,
    );
    obs_lap2.step(1.0 / 72.0, &Input::default());
    assert!(!obs_lap2.play().vr_goggles_waiting(0, &obs_lap2.world));
    assert!(obs_lap2.play().vr_can_ride(0, &obs_lap2.world));
}

#[test]
fn deep_end_wall_valves_sluice_wheel_lockers_and_tap_solve_end_to_end() {
    let deep = zone_idx("deep-end");
    let mut game = load_zone_game(deep).on_lap_two(2).with_goggles_settled();
    game.play_mut().enable_vr_mode();
    let mut hands = VrHands::default();

    // 1. Turn all 3 tiled-wall depth valves (`codes[0].dials`) via physical VR rim attachment!
    let dials = game.world.zone(deep).expect("deep").zone.gameplay.codes[0]
        .dials
        .clone();
    for &(toy_idx, want_state) in &dials {
        let def = game.world.zone(deep).expect("deep").zone.gameplay.toys[toy_idx].clone();
        let Some(VrMechanism::Wheel {
            hub,
            axis,
            rim_radius,
            angle_per_unit,
            ..
        }) = game.play().vr_toy_mechanism(deep, &game.world, toy_idx)
        else {
            panic!("Deep End valve {toy_idx} must expose VrMechanism::Wheel");
        };
        game.teleport_player(Vec3::new(hub.x + axis.x * 0.80, 0.0, hub.z + axis.z * 0.80));
        game.step(1.0 / 72.0, &Input::default());
        let eye = game.player().eye();
        let mut belt = Toolbelt::new(eye, 0.0);
        let clicks = i32::from((want_state + def.states - def.start) % def.states);
        for _ in 0..clicks {
            let rim_top = hub + Vec3::Y * rim_radius;
            hands.step(1.0 / 72.0, deep, eye, &right_ctrl(rim_top, hub, 0.0), &mut game, &mut belt);
            assert!(matches!(
                hands.state(XrHand::Right),
                HandState::HoverProximity {
                    target: VrTarget::Toy(t)
                } if t == toy_idx
            ));
            hands.step(1.0 / 72.0, deep, eye, &right_ctrl(rim_top, hub, 1.0), &mut game, &mut belt);
            assert!(matches!(
                hands.state(XrHand::Right),
                HandState::AttachedWheel {
                    owner: WheelOwner::Toy(t),
                    ..
                } if t == toy_idx
            ));
            let mut end_pos = rim_top;
            for s in 1..=14 {
                let theta = angle_per_unit * (s as f32 / 14.0);
                end_pos = hub + (Quat::from_axis_angle(axis, theta) * Vec3::Y) * rim_radius;
                hands.step(1.0 / 72.0, deep, eye, &right_ctrl(end_pos, hub, 1.0), &mut game, &mut belt);
            }
            hands.step(1.0 / 72.0, deep, eye, &right_ctrl(end_pos, hub, 0.0), &mut game, &mut belt);
            game.step(1.0 / 72.0, &Input::default());
        }
    }
    assert!(
        game.play().vr_is_step_done(deep, 0),
        "turning all 3 Deep End wall valves to depth marks must crack step 0"
    );

    // 2. Operate Deep End's `tap` (quarter-turn wrist twist) and `locker 48` (hinged door lever)!
    let tap_idx = game
        .world
        .zone(deep)
        .expect("deep")
        .zone
        .gameplay
        .toys
        .iter()
        .position(|t| t.name == "tap")
        .expect("tap");
    let Some(VrMechanism::Wheel {
        hub: tap_hub,
        axis: tap_axis,
        rim_radius: tap_r,
        angle_per_unit: tap_per,
        ..
    }) = game.play().vr_toy_mechanism(deep, &game.world, tap_idx)
    else {
        panic!("Deep End tap must expose VrMechanism::Wheel");
    };
    game.teleport_player(Vec3::new(2.45, 0.0, 11.5));
    game.step(1.0 / 72.0, &Input::default());
    let tap_eye = game.player().eye();
    let mut tap_belt = Toolbelt::new(tap_eye, 0.0);
    let tap_radial = Vec3::X;
    let tap_start = tap_hub + tap_radial * tap_r;
    hands.step(1.0 / 72.0, deep, tap_eye, &right_ctrl(tap_start, tap_hub, 0.0), &mut game, &mut tap_belt);
    hands.step(1.0 / 72.0, deep, tap_eye, &right_ctrl(tap_start, tap_hub, 1.0), &mut game, &mut tap_belt);
    let mut tap_end = tap_start;
    for s in 1..=10 {
        let theta = tap_per * (s as f32 / 10.0);
        tap_end = tap_hub + (Quat::from_axis_angle(tap_axis, theta) * tap_radial) * tap_r;
        hands.step(1.0 / 72.0, deep, tap_eye, &right_ctrl(tap_end, tap_hub, 1.0), &mut game, &mut tap_belt);
    }
    hands.step(1.0 / 72.0, deep, tap_eye, &right_ctrl(tap_end, tap_hub, 0.0), &mut game, &mut tap_belt);
    assert!((game.play().vr_toy_turns(deep, tap_idx) - 1.0).abs() < 1e-3);

    let locker_idx = game
        .world
        .zone(deep)
        .expect("deep")
        .zone
        .gameplay
        .toys
        .iter()
        .position(|t| t.name == "locker 48")
        .expect("locker 48");
    let Some(VrMechanism::Lever {
        pivot,
        axis,
        angle,
        grip_offset,
        ..
    }) = game.play().vr_toy_mechanism(deep, &game.world, locker_idx)
    else {
        panic!("Deep End locker 48 must expose VrMechanism::Lever");
    };
    let handle_closed = pivot + grip_offset;
    assert!(
        handle_closed.y > 0.85 && handle_closed.y < 1.25,
        "locker door handle grip should sit at waist/lock height (~1.05 m), got {handle_closed:?}"
    );
    game.teleport_player(Vec3::new(2.75, 0.0, handle_closed.z));
    game.step(1.0 / 72.0, &Input::default());
    let l_eye = game.player().eye();
    let mut l_belt = Toolbelt::new(l_eye, 0.0);
    hands.step(1.0 / 72.0, deep, l_eye, &right_ctrl(handle_closed, pivot, 0.0), &mut game, &mut l_belt);
    hands.step(1.0 / 72.0, deep, l_eye, &right_ctrl(handle_closed, pivot, 1.0), &mut game, &mut l_belt);
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::AttachedLever {
            owner: LeverOwner::Toy { index, .. },
            ..
        } if index == locker_idx
    ));
    let handle_open = pivot + Quat::from_axis_angle(axis, angle * 0.85) * grip_offset;
    hands.step(1.0 / 72.0, deep, l_eye, &right_ctrl(handle_open, pivot, 1.0), &mut game, &mut l_belt);
    assert!((game.play().vr_toy_turns(deep, locker_idx) - 1.0).abs() < 1e-3);

    // 3. Grab `wheel of the sluice` from the plant room hook, fit it onto `sluice` (`Socket(0)`),
    // and multi-stroke wind `Fixture(0)` (`3.0` turns) to drain the pool and unlock the slide!
    let wheel_item = game.world.zone(deep).expect("deep").zone.gameplay.sockets[0].accepts[0];
    let wheel_pos = game.play().vr_items(deep).expect("items")[wheel_item].pose.position;
    game.teleport_player(Vec3::new(5.9, wheel_pos.y - 1.45, -0.4));
    for _ in 0..8 {
        game.step(1.0 / 60.0, &Input::default());
    }
    let plant_eye = game.player().eye();
    let mut plant_belt = Toolbelt::new(plant_eye, 0.0);
    hands.step(
        1.0 / 72.0,
        deep,
        plant_eye,
        &right_ctrl(wheel_pos, wheel_pos, 0.0),
        &mut game,
        &mut plant_belt,
    );
    hands.step(
        1.0 / 72.0,
        deep,
        plant_eye,
        &right_ctrl(wheel_pos, wheel_pos, 1.0),
        &mut game,
        &mut plant_belt,
    );
    assert!(
        matches!(hands.state(XrHand::Right), HandState::HoldingItem { item, .. } if item == wheel_item),
        "expected HoldingItem(wheel of the sluice), got {:?}",
        hands.state(XrHand::Right)
    );

    let sluice_focus = game.world.zone(deep).expect("deep").zone.gameplay.sockets[0].focus;
    let Some(VrMechanism::Wheel {
        axis: sluice_axis,
        rim_radius: sluice_r,
        angle_per_unit: sluice_per,
        ..
    }) = game.play().vr_fixture_mechanism(deep, &game.world, 0)
    else {
        panic!("Deep End sluice must expose VrMechanism::Wheel");
    };
    let sluice_stand = Vec3::new(
        sluice_focus.x + sluice_axis.x * 0.85,
        0.0,
        sluice_focus.z + sluice_axis.z * 0.85,
    );
    game.teleport_player(sluice_stand);
    game.step(1.0 / 72.0, &Input::default());
    let s_eye = game.player().eye();
    let mut s_belt = Toolbelt::new(s_eye, 0.0);
    for _ in 0..15 {
        hands.step(
            1.0 / 72.0,
            deep,
            s_eye,
            &right_ctrl(sluice_focus + sluice_axis * 0.08, sluice_focus, 1.0),
            &mut game,
            &mut s_belt,
        );
    }
    hands.step(
        1.0 / 72.0,
        deep,
        s_eye,
        &right_ctrl(sluice_focus + sluice_axis * 0.08, sluice_focus, 0.0),
        &mut game,
        &mut s_belt,
    );
    assert!(game.play().vr_is_step_done(deep, 1));

    // Wind `Fixture(0)` across 4 wrist-reset strokes (`0.88` turns each for `3.0` total turns).
    let sign = sluice_per.signum();
    for _ in 0..5 {
        if game.play().vr_is_step_done(deep, 2) {
            break;
        }
        let rim_top = sluice_focus + Vec3::Y * sluice_r;
        hands.step(1.0 / 72.0, deep, s_eye, &right_ctrl(rim_top, sluice_focus, 0.0), &mut game, &mut s_belt);
        hands.step(1.0 / 72.0, deep, s_eye, &right_ctrl(rim_top, sluice_focus, 1.0), &mut game, &mut s_belt);
        assert!(matches!(
            hands.state(XrHand::Right),
            HandState::AttachedWheel {
                owner: WheelOwner::Fixture(0),
                ..
            }
        ));
        let mut last = rim_top;
        for i in 1..=28 {
            let theta = sign * (0.88 * TAU) * (i as f32 / 28.0);
            last = sluice_focus + (Quat::from_axis_angle(sluice_axis, theta) * Vec3::Y) * sluice_r;
            hands.step(1.0 / 72.0, deep, s_eye, &right_ctrl(last, sluice_focus, 1.0), &mut game, &mut s_belt);
            game.step(1.0 / 72.0, &Input::default());
            if game.play().vr_is_step_done(deep, 2) {
                break;
            }
        }
        hands.step(1.0 / 72.0, deep, s_eye, &right_ctrl(last, sluice_focus, 0.0), &mut game, &mut s_belt);
        game.step(1.0 / 72.0, &Input::default());
    }
    assert!(game.play().vr_is_step_done(deep, 2));
    assert!((game.play().vr_fixture_worked(deep, 0) - 1.0).abs() < 1e-4);

    for _ in 0..1200 {
        game.step(1.0 / 30.0, &Input::default());
    }
    assert!(
        game.play().vr_can_ride(deep, &game.world),
        "Deep End pool should drain and unlock exit slide after valves + sluice wheel + sluice"
    );
}
