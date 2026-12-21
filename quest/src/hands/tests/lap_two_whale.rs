//! End-to-end headless VR hand integration test for Lap 2 `whale` (Phase Two): 3 pipe lengths,
//! sun-deck railing chest-height flick off the whale's pallet, 3 pipe-clamp handwheels beside
//! active `Socket::solid` colliders, multi-stroke wrist-reset re-gripping, `worked == 1.0`
//! latching, world toys (`lamp`, `mixer`, `ladder`), and the main riser valve.

use std::f32::consts::TAU;

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::input::Input;
use slidepark::interact::VrMechanism;

use super::load_zone_game;
use crate::hands::{FlightPayload, HandState, VrHands, VrTarget, WheelOwner};
use crate::toolbelt::Toolbelt;

pub(super) fn zone_idx(name: &str) -> usize {
    slidepark::zones::ZONES
        .iter()
        .position(|z| z.name == name)
        .unwrap_or_else(|| panic!("zone {name} not registered"))
}

pub(super) fn right_ctrl(pos: Vec3, aim_target: Vec3, squeeze: f32) -> XrActions {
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

/// Physically turns a `Fixture` handwheel through `VrHands::step` using realistic multi-stroke
/// wrist resets (`<= 0.9` turns per grip stroke, releasing Grip between strokes to verify ratchet
/// persistence) until the step completes and `worked == 1.0` latches.
pub(super) fn multi_stroke_turn_fixture_wheel(
    zone: usize,
    fixture: usize,
    player_feet: Vec3,
    hands: &mut VrHands,
    game: &mut slidepark::game::Game,
) {
    let Some(VrMechanism::Wheel {
        hub,
        axis,
        rim_radius,
        angle_per_unit,
        ..
    }) = game.play().vr_fixture_mechanism(zone, &game.world, fixture)
    else {
        panic!("zone {zone} fixture {fixture} must expose VrMechanism::Wheel");
    };

    game.teleport_player(player_feet);
    game.step(1.0 / 72.0, &Input::default());
    let head = game.player().eye();
    let mut belt = Toolbelt::new(head, 0.0);

    let up_ortho = if axis.y.abs() < 0.9 {
        (Vec3::Y - axis * axis.y).normalize()
    } else {
        (Vec3::X - axis * axis.x).normalize()
    };
    let sign = angle_per_unit.signum();
    let total_turns = (angle_per_unit.abs() / TAU).max(1.0);
    let strokes = (total_turns / 0.80).ceil() as usize + 1;
    let stroke_rad = sign * (0.88 * TAU);

    for stroke in 0..strokes {
        let step_id = game.world.zone(zone).expect("zone").zone.gameplay.fixtures[fixture].step;
        if game.play().vr_is_step_done(zone, step_id) {
            break;
        }
        let rim_start = hub + up_ortho * rim_radius;
        hands.step(
            1.0 / 72.0,
            zone,
            head,
            &right_ctrl(rim_start, hub, 0.0),
            game,
            &mut belt,
        );
        assert!(
            matches!(
                hands.state(XrHand::Right),
                HandState::HoverProximity {
                    target: VrTarget::Fixture(f)
                } if f == fixture
            ),
            "stroke {stroke}: expected HoverProximity(Fixture({fixture})), got {:?} (hub={hub:?}, head={head:?})",
            hands.state(XrHand::Right)
        );
        hands.step(
            1.0 / 72.0,
            zone,
            head,
            &right_ctrl(rim_start, hub, 1.0),
            game,
            &mut belt,
        );
        assert!(
            matches!(
                hands.state(XrHand::Right),
                HandState::AttachedWheel {
                    owner: WheelOwner::Fixture(f),
                    ..
                } if f == fixture
            ),
            "stroke {stroke}: expected AttachedWheel(Fixture({fixture})), got {:?}",
            hands.state(XrHand::Right)
        );

        let substeps = 28;
        let mut last_pos = rim_start;
        for i in 1..=substeps {
            let theta = stroke_rad * (i as f32 / substeps as f32);
            let radial = Quat::from_axis_angle(axis, theta) * up_ortho;
            last_pos = hub + radial * rim_radius;
            hands.step(
                1.0 / 72.0,
                zone,
                head,
                &right_ctrl(last_pos, hub, 1.0),
                game,
                &mut belt,
            );
            game.step(1.0 / 72.0, &Input::default());
            if game.play().vr_is_step_done(zone, step_id) {
                break;
            }
        }

        // Release Grip between strokes to simulate a real player resetting their wrist!
        hands.step(
            1.0 / 72.0,
            zone,
            head,
            &right_ctrl(last_pos, hub, 0.0),
            game,
            &mut belt,
        );
        game.step(1.0 / 72.0, &Input::default());
        if stroke == 0 && !game.play().vr_is_step_done(zone, step_id) {
            let mid = game.play().vr_fixture_worked(zone, fixture);
            assert!(
                mid > 0.20,
                "zone {zone} fixture {fixture} lost progress on wrist-reset release (worked={mid:.3})"
            );
        }
    }

    let step_id = game.world.zone(zone).expect("zone").zone.gameplay.fixtures[fixture].step;
    assert!(
        game.play().vr_is_step_done(zone, step_id),
        "zone {zone} fixture {fixture} (step {step_id}) did not complete"
    );
    for _ in 0..5 {
        game.step(1.0 / 72.0, &Input::default());
    }
    let final_worked = game.play().vr_fixture_worked(zone, fixture);
    assert!(
        (final_worked - 1.0).abs() < 1e-4,
        "zone {zone} fixture {fixture} worked must latch at 1.0 after completion, got {final_worked:.4}"
    );
}

#[test]
fn phase_two_whale_pipes_clamps_main_valve_and_whale_pallet_solve_end_to_end() {
    let whale = zone_idx("whale");
    let mut game = load_zone_game(whale).on_lap_two(1).with_goggles_settled();
    game.play_mut().enable_vr_mode();
    let mut hands = VrHands::default();

    for clamp_idx in 0..3 {
        let focus = game.world.zone(whale).expect("whale").zone.gameplay.fixtures[clamp_idx].focus;
        let Some(VrMechanism::Wheel {
            hub,
            axis,
            rim_radius,
            angle_per_unit,
            ..
        }) = game.play().vr_fixture_mechanism(whale, &game.world, clamp_idx)
        else {
            panic!("Phase Two clamp {clamp_idx} must expose VrMechanism::Wheel");
        };
        assert!(
            hub.distance(focus) < 1e-4,
            "Phase Two clamp {clamp_idx} hub {hub:?} drifted from clamp wheel focus {focus:?}"
        );
        assert!((axis - Vec3::Z).length() < 1e-4);
        assert!((rim_radius - 0.112).abs() < 0.01);
        assert!((angle_per_unit + 1.5 * TAU).abs() < 1e-3);
    }

    for toy_idx in 0..3 {
        let focus = game.world.zone(whale).expect("whale").zone.gameplay.toys[toy_idx].focus;
        game.teleport_player(Vec3::new(focus.x, 0.0, focus.z + 0.68));
        game.step(1.0 / 72.0, &Input::default());
        let eye = game.player().eye();
        let mut belt = Toolbelt::new(eye, 0.0);
        let hand_on_toy = focus + Vec3::new(0.0, 0.0, 0.24);
        hands.step(
            1.0 / 72.0,
            whale,
            eye,
            &right_ctrl(hand_on_toy, focus, 0.0),
            &mut game,
            &mut belt,
        );
        assert!(matches!(
            hands.state(XrHand::Right),
            HandState::HoverProximity {
                target: VrTarget::Toy(t)
            } if t == toy_idx
        ));
        hands.step(
            1.0 / 72.0,
            whale,
            eye,
            &right_ctrl(hand_on_toy, focus, 1.0),
            &mut game,
            &mut belt,
        );
        hands.step(
            1.0 / 72.0,
            whale,
            eye,
            &right_ctrl(hand_on_toy, focus, 0.0),
            &mut game,
            &mut belt,
        );
    }

    let deck_rail_feet = Vec3::new(-10.66, 3.10, 2.50);
    game.teleport_player(deck_rail_feet);
    let mut berthed = false;
    for _ in 0..1200 {
        game.step(1.0 / 30.0, &Input::default());
        let eye = game.player().eye();
        if game
            .play()
            .vr_item_withheld(whale, &game.world, 1, eye)
            .is_none()
        {
            berthed = true;
            break;
        }
    }
    assert!(berthed, "whale should berth beside sun deck after ladder knocks hooter");

    let rail_eye = game.player().eye();
    let mut belt = Toolbelt::new(rail_eye, 0.0);
    let pallet_pipe = game.play().vr_items(whale).expect("items")[1].pose.position;
    let mut chest_hand = Vec3::new(-10.48, 4.16, 2.50);
    hands.step(
        1.0 / 72.0,
        whale,
        rail_eye,
        &right_ctrl(chest_hand, pallet_pipe, 0.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::HoverDistance {
            target: VrTarget::Item(1),
            ..
        }
    ));
    hands.step(
        1.0 / 72.0,
        whale,
        rail_eye,
        &right_ctrl(chest_hand, pallet_pipe, 1.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::DistanceLock {
            target: VrTarget::Item(1),
            ..
        }
    ));
    for _ in 0..3 {
        chest_hand += Vec3::new(-0.018, 0.014, 0.0);
        hands.step(
            1.0 / 72.0,
            whale,
            rail_eye,
            &right_ctrl(chest_hand, pallet_pipe, 1.0),
            &mut game,
            &mut belt,
        );
    }
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::InFlight {
            payload: FlightPayload::Item(1),
            ..
        }
    ));
    for _ in 0..50 {
        hands.step(
            1.0 / 72.0,
            whale,
            rail_eye,
            &right_ctrl(chest_hand, pallet_pipe, 1.0),
            &mut game,
            &mut belt,
        );
        if matches!(hands.state(XrHand::Right), HandState::HoldingItem { item: 1, .. }) {
            break;
        }
    }
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::HoldingItem { item: 1, .. }
    ));

    for (gap_k, item_idx, socket_idx) in [(1_usize, 1_usize, 2_usize), (0, 0, 0), (2, 2, 4)] {
        if !matches!(
            hands.state(XrHand::Right),
            HandState::HoldingItem { item, .. } if item == item_idx
        ) {
            let item_pos = game.play().vr_items(whale).expect("items")[item_idx].pose.position;
            game.teleport_player(Vec3::new(item_pos.x, (item_pos.y - 0.19).max(-0.4), item_pos.z + 0.55));
            game.step(1.0 / 72.0, &Input::default());
            let eye = game.player().eye();
            let mut b = Toolbelt::new(eye, 0.0);
            hands.step(
                1.0 / 72.0,
                whale,
                eye,
                &right_ctrl(item_pos + Vec3::Y * 0.06, item_pos, 0.0),
                &mut game,
                &mut b,
            );
            hands.step(
                1.0 / 72.0,
                whale,
                eye,
                &right_ctrl(item_pos + Vec3::Y * 0.06, item_pos, 1.0),
                &mut game,
                &mut b,
            );
            assert!(
                matches!(hands.state(XrHand::Right), HandState::HoldingItem { item, .. } if item == item_idx)
            );
        }

        let sock_focus = game.world.zone(whale).expect("whale").zone.gameplay.sockets[socket_idx].focus;
        let sock_step = game.world.zone(whale).expect("whale").zone.gameplay.sockets[socket_idx].step;
        game.teleport_player(Vec3::new(sock_focus.x, 0.0, sock_focus.z + 0.95));
        game.step(1.0 / 72.0, &Input::default());
        let eye = game.player().eye();
        let mut b = Toolbelt::new(eye, 0.0);
        for _ in 0..15 {
            hands.step(
                1.0 / 72.0,
                whale,
                eye,
                &right_ctrl(sock_focus + Vec3::Z * 0.12, sock_focus, 1.0),
                &mut game,
                &mut b,
            );
        }
        hands.step(
            1.0 / 72.0,
            whale,
            eye,
            &right_ctrl(sock_focus + Vec3::Z * 0.12, sock_focus, 0.0),
            &mut game,
            &mut b,
        );
        assert!(game.play().vr_is_step_done(whale, sock_step));

        let clamp_hub = game.world.zone(whale).expect("whale").zone.gameplay.fixtures[gap_k].focus;
        let stand = Vec3::new(clamp_hub.x - 0.35, 0.0, clamp_hub.z + 0.72);
        multi_stroke_turn_fixture_wheel(whale, gap_k, stand, &mut hands, &mut game);
    }

    let valve_hub = game.world.zone(whale).expect("whale").zone.gameplay.fixtures[3].focus;
    multi_stroke_turn_fixture_wheel(
        whale,
        3,
        Vec3::new(valve_hub.x - 0.25, 0.0, valve_hub.z + 0.75),
        &mut hands,
        &mut game,
    );
    for _ in 0..420 {
        game.step(1.0 / 30.0, &Input::default());
    }
    assert!(game.play().vr_can_ride(whale, &game.world));
}
