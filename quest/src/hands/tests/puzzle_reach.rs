//! Headless Cistern puzzle-reach regression test and left/right flashlight runtime parity test.

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::input::Input;
use slidepark::interact::spec::Pose3;

use super::load_zone_game;
use crate::hands::{GrabButton, HandState, VrHands, VrTarget};
use crate::toolbelt::Toolbelt;

#[test]
fn cistern_handwheel_is_unreachable_across_gap_or_jumping_until_water_lowers() {
    let cistern = slidepark::zones::ZONES
        .iter()
        .position(|z| z.name == "cistern")
        .expect("cistern zone registered");
    let mut game = load_zone_game(cistern);
    let mut hands = VrHands::default();

    assert_eq!(
        game.world.zone(cistern).expect("cistern").zone.gameplay.items[0].name,
        "handwheel"
    );
    let wheel_high = game.play().vr_items(cistern).expect("items")[0].pose.position;
    assert!(
        wheel_high.y > 4.90,
        "Cistern handwheel starts in upside-down ceiling boat at HIGH (~4.95 m), got {wheel_high:?}"
    );

    let mk_aim = |pos: Vec3, target: Vec3, squeeze: f32| {
        let rot = Quat::from_rotation_arc(Vec3::NEG_Z, (target - pos).normalize());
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
    };

    // 1. Pre-solve: verify `handwheel` cannot be hovered or locked from spawn/entry, across the
    // cistern gap, directly underneath with arm overhead, OR at peak jump + overhead arm stretch!
    let spawn_feet = game.player().feet;
    let pre_solve_attempts = [
        (spawn_feet, Vec3::new(0.0, 0.35, -0.45), "spawn / entry walkway"),
        (Vec3::new(-3.2, 0.0, 4.5), Vec3::new(0.45, 0.30, -0.35), "across cistern gap"),
        (
            Vec3::new(wheel_high.x, 0.0, wheel_high.z),
            Vec3::new(0.0, 0.75, 0.0),
            "standing underneath with overhead arm",
        ),
        (
            Vec3::new(wheel_high.x, 0.81, wheel_high.z),
            Vec3::new(0.0, 0.75, 0.0),
            "peak jump apex (eye=2.43 m) + 0.75 m overhead controller stretch",
        ),
    ];
    for (feet, hand_offset, label) in pre_solve_attempts {
        game.teleport_player(feet);
        let eye = game.player().eye();
        let mut belt = Toolbelt::new(eye, 0.0);
        let hand_pos = eye + hand_offset;
        hands.step(
            1.0 / 72.0,
            cistern,
            eye,
            &mk_aim(hand_pos, wheel_high, 0.0),
            &mut game,
            &mut belt,
        );
        assert!(
            matches!(hands.state(XrHand::Right), HandState::Empty),
            "Cistern handwheel must NOT be hoverable from {label}, got {:?}",
            hands.state(XrHand::Right)
        );
        hands.step(
            1.0 / 72.0,
            cistern,
            eye,
            &mk_aim(hand_pos, wheel_high, 1.0),
            &mut game,
            &mut belt,
        );
        assert!(
            matches!(hands.state(XrHand::Right), HandState::Empty),
            "Cistern handwheel must NOT lock on Grip squeeze from {label}, got {:?}",
            hands.state(XrHand::Right)
        );
        hands.step(
            1.0 / 72.0,
            cistern,
            eye,
            &mk_aim(hand_pos, wheel_high, 0.0),
            &mut game,
            &mut belt,
        );
    }

    // 2. Dial both Cistern water-level gauges (`codes[0]`) to the boatman's bands and step until
    // the ceiling water descends from `HIGH` (`5.06 m`) to `LOW` (`2.78 m`).
    let dials: Vec<(usize, u8, u8, u8)> = {
        let gp = &game.world.zone(cistern).expect("cistern").zone.gameplay;
        gp.codes[0]
            .dials
            .iter()
            .map(|&(toy, want)| (toy, want, gp.toys[toy].start, gp.toys[toy].states))
            .collect()
    };
    for (toy, want, start, states) in dials {
        let clicks = (want + states - start) % states;
        for _ in 0..clicks {
            let (play, world) = game.split_mut();
            assert!(play.vr_use_toy(cistern, world, toy));
        }
    }
    for _ in 0..240 {
        game.step(1.0 / 30.0, &Input::default());
    }
    let wheel_low = game.play().vr_items(cistern).expect("items")[0].pose.position;
    assert!(
        wheel_low.y < 2.80,
        "Cistern handwheel should descend with water to ~2.75 m, got {wheel_low:?}"
    );

    // 3. Standing on the platform underneath the lowered boat, the handwheel is now cleanly
    // flick-targetable, locks on Grip, launches its parabola on flick, and catches into palm!
    game.teleport_player(Vec3::new(wheel_low.x, 0.0, wheel_low.z + 0.55));
    let eye = game.player().eye();
    let mut belt = Toolbelt::new(eye, 0.0);
    let mut hand_pos = eye + Vec3::new(0.14, -0.22, -0.18);
    hands.step(
        1.0 / 72.0,
        cistern,
        eye,
        &mk_aim(hand_pos, wheel_low, 0.0),
        &mut game,
        &mut belt,
    );
    assert!(
        matches!(
            hands.state(XrHand::Right),
            HandState::HoverDistance {
                target: VrTarget::Item(0),
                ..
            }
        ),
        "lowered Cistern handwheel should enter HoverDistance, got {:?}",
        hands.state(XrHand::Right)
    );
    hands.step(
        1.0 / 72.0,
        cistern,
        eye,
        &mk_aim(hand_pos, wheel_low, 1.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::DistanceLock {
            target: VrTarget::Item(0),
            ..
        }
    ));
    for _ in 0..3 {
        hand_pos += Vec3::new(0.0, -0.008, 0.024);
        hands.step(
            1.0 / 72.0,
            cistern,
            eye,
            &mk_aim(hand_pos, wheel_low, 1.0),
            &mut game,
            &mut belt,
        );
    }
    for _ in 0..45 {
        hands.step(
            1.0 / 72.0,
            cistern,
            eye,
            &mk_aim(hand_pos, wheel_low, 1.0),
            &mut game,
            &mut belt,
        );
        if matches!(hands.state(XrHand::Right), HandState::HoldingItem { item: 0, .. }) {
            break;
        }
    }
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::HoldingItem { item: 0, .. }
    ));
}

#[test]
fn flashlight_left_and_right_hands_match_authored_grasp_and_toggle_beam() {
    let mut game = load_zone_game(0);
    let eye = game.player().eye();
    for (hand, button) in [
        (XrHand::Right, GrabButton::Grip),
        (XrHand::Left, GrabButton::Trigger),
    ] {
        let mut hands = VrHands::default();
        let mut belt = Toolbelt::new(eye, 0.0);
        let dock_pos = belt.pose().position;
        let mk = |pos: Vec3, squeeze: f32, trigger: f32| {
            let ctrl = XrControllerState::new(hand)
                .with_grip_pose(Some(XrPose {
                    position: pos,
                    orientation: Quat::IDENTITY,
                }))
                .with_squeeze(squeeze)
                .with_trigger(trigger);
            match hand {
                XrHand::Left => XrActions {
                    left: ctrl,
                    ..XrActions::default()
                },
                XrHand::Right => XrActions {
                    right: ctrl,
                    ..XrActions::default()
                },
            }
        };

        // 1. Hover & grab chest flashlight with either hand and either Grip or Trigger.
        hands.step(1.0 / 72.0, 0, eye, &mk(dock_pos, 0.0, 0.0), &mut game, &mut belt);
        let (hold_s, hold_t) = match button {
            GrabButton::Grip => (1.0, 0.0),
            GrabButton::Trigger => (0.0, 1.0),
        };
        hands.step(1.0 / 72.0, 0, eye, &mk(dock_pos, hold_s, hold_t), &mut game, &mut belt);
        assert!(matches!(hands.state(hand), HandState::HoldingFlashlight { .. }));

        // 2. Step through float-in (`0.25 s`) to `k = 1.0` at a forward pointing grip pose.
        let point_pos = eye + Vec3::new(0.18, -0.28, -0.42);
        for _ in 0..20 {
            hands.step(1.0 / 72.0, 0, eye, &mk(point_pos, hold_s, hold_t), &mut game, &mut belt);
        }
        let expected = crate::hands::grasp::flashlight_grasp_pose()
            .for_hand(hand)
            .item_world_pose(hand, Pose3::new(point_pos, Quat::IDENTITY), 1.0);
        assert!(
            belt.pose().position.distance(expected.position) < 1e-5
                && belt.pose().rotation.dot(expected.rotation).abs() > 1.0 - 1e-5,
            "{hand:?} runtime torch pose {:?} drifted from authored GraspPose {:?}",
            belt.pose(),
            expected
        );
        let beam = belt.light_override().direction;
        assert!(
            beam.z < -0.98 && beam.y.abs() < 0.12,
            "{hand:?} flashlight beam should shine straight ahead along -Z, got {beam:?}"
        );

        // 3. Clicking the complementary button (`Trigger` when held by `Grip`, or `Grip` when held
        // by `Trigger`) toggles the beam cleanly!
        assert!(!belt.is_on());
        hands.step(1.0 / 72.0, 0, eye, &mk(point_pos, 1.0, 1.0), &mut game, &mut belt);
        assert!(belt.is_on());
    }
}
