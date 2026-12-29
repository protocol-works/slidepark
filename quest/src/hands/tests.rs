//! Unit and headless zone-integration tests for [`super::VrHands`]: limited direct reach,
//! Half-Life: Alyx gravity-glove flick arc (`DistanceLock -> InFlight -> HoldingItem`), physical
//! wheel rim attachment (`AttachedWheel`), hinged lever drag (`AttachedLever`), and button pokes.

mod both;
mod buttons;
mod lap_two_cistern;
mod lap_two_hall_deep;
mod lap_two_whale;
mod late_parasol;
mod puzzle_reach;

use std::f32::consts::TAU;
use std::path::PathBuf;

use relic::glam::{Quat, Vec3};
use relic_xr::{XrActions, XrControllerState, XrHand, XrPose};
use slidepark::bake::BakeQuality;
use slidepark::files::Files;
use slidepark::game::Game;
use slidepark::input::Input;
use slidepark::interact::VrMechanism;
use slidepark::interact::spec::Pose3;
use slidepark::world::{LoadOptions, World};

use super::flick::{
    ballistic_initial_velocity, ballistic_position, detect_flick_impulse, flight_duration,
};
use super::motion::PoseRing;
use super::slot::{FeedbackCue, HandSlot, is_at_temple};
use super::*;
use crate::toolbelt::Toolbelt;

pub(crate) fn load_zone_world(zone: usize) -> World {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-vr-hands-tests"),
        only_zone: Some(zone),
        max_texels: Some(64 * 64),
        files: Files::disk(&assets),
        ..LoadOptions::default()
    })
    .expect("test zone loads")
}

pub(super) fn load_zone_game(zone: usize) -> Game {
    let world = load_zone_world(zone);
    let mut game = Game::start_in_zone(world, zone).expect("game starts in zone");
    game.play_mut().enable_vr_mode();
    game
}

#[test]
fn pose_ring_estimates_throw_and_flick_velocity() {
    let mut ring = PoseRing::default();
    for i in 0..6 {
        let p = Vec3::new(0.0, 1.0, -0.05 * i as f32);
        ring.record(Pose3::new(p, Quat::IDENTITY), 1.0 / 60.0);
    }
    let (lin, ang) = ring.velocity();
    assert!((lin.z + 3.0).abs() < 0.05, "expected -3 m/s, got {lin:?}");
    assert!(ang.length() < 1e-3);
    let (flick_lin, _) = ring.flick_velocity();
    assert!((flick_lin.z + 3.0).abs() < 0.05);
    // The player snaps round: that moves the hand, but it is no swing.
    ring.record(Pose3::new(Vec3::new(0.6, 1.0, 0.1), Quat::IDENTITY), 1.0 / 60.0);
    ring.record(Pose3::new(Vec3::new(0.6, 1.0, 0.1), Quat::IDENTITY), 1.0 / 60.0);
    assert!(ring.velocity().0.length() < 1e-3);
}

#[test]
fn temple_gesture_zone_detects_hand_near_brow_and_rejects_chest_or_reach() {
    let eye = Vec3::new(0.0, 1.65, 0.0);
    assert!(is_at_temple(Vec3::new(0.14, 1.64, -0.04), eye));
    assert!(is_at_temple(Vec3::new(-0.14, 1.60, -0.04), eye));
    assert!(!is_at_temple(Vec3::new(-0.14, 1.40, -0.17), eye));
    assert!(!is_at_temple(Vec3::new(0.0, 1.65, -0.35), eye));
}

#[test]
fn diegetic_feedback_cues_pulse_and_expire_deterministically() {
    let mut slot = HandSlot::default();
    slot.feedback = FeedbackCue::blocked(Vec3::Y, 0.2);
    assert!(slot.feedback.hint().expect("blocked hint").tint[0] > 0.9);
    slot.step_timers(0.25);
    assert!(slot.feedback.hint().is_some());
    slot.step_timers(0.25);
    assert!(slot.feedback.hint().is_none());
}

#[test]
fn ballistic_parabola_arcs_above_chord_and_lands_on_catch_target() {
    let start = Vec3::new(1.2, 0.05, 2.9);
    let catch = Vec3::new(0.2, 1.25, 0.8);
    let t = flight_duration(start.distance(catch));
    let v0 = ballistic_initial_velocity(start, catch, t);
    let p_start = ballistic_position(start, v0, t, 0.0, catch, catch);
    let p_mid = ballistic_position(start, v0, t, t * 0.5, catch, catch);
    let p_end = ballistic_position(start, v0, t, t, catch, catch);

    assert!(p_start.distance(start) < 1e-4);
    assert!(p_end.distance(catch) < 1e-4);
    let chord_mid_y = (start.y + catch.y) * 0.5;
    assert!(
        p_mid.y > chord_mid_y + 0.14,
        "parabolic apex {:.3} should rise well above linear chord {:.3}",
        p_mid.y,
        chord_mid_y
    );
}

#[test]
fn flick_impulse_detects_pull_and_wrist_snap_but_rejects_forward_push() {
    let anchor = Vec3::new(0.0, 0.1, -2.5);
    let hand_pos = Vec3::new(0.0, 1.2, 0.0);
    let grip = Pose3::new(hand_pos, Quat::IDENTITY);

    // 1. Forward push away from player must NOT trigger flick.
    let mut push_ring = PoseRing::default();
    for i in 0..3 {
        let p = hand_pos + Vec3::new(0.0, -0.01, -0.03) * (i as f32);
        push_ring.record(Pose3::new(p, Quat::IDENTITY), 1.0 / 72.0);
    }
    assert!(!detect_flick_impulse(grip, hand_pos, anchor, &push_ring));

    // 2. Brisk backward/upward pull triggers flick.
    let mut pull_ring = PoseRing::default();
    for i in 0..3 {
        let p = hand_pos + Vec3::new(0.0, 0.012, 0.016) * (i as f32);
        pull_ring.record(Pose3::new(p, Quat::IDENTITY), 1.0 / 72.0);
    }
    assert!(detect_flick_impulse(grip, hand_pos, anchor, &pull_ring));

    // 3. Upward wrist snap around local +X triggers flick.
    let mut snap_ring = PoseRing::default();
    for i in 0..3 {
        let rot = Quat::from_rotation_x(0.065 * i as f32);
        let p = hand_pos + Vec3::new(0.0, 0.003 * i as f32, 0.0);
        snap_ring.record(Pose3::new(p, rot), 1.0 / 72.0);
    }
    assert!(detect_flick_impulse(
        Pose3::new(hand_pos, Quat::from_rotation_x(0.13)),
        hand_pos,
        anchor,
        &snap_ring
    ));
}

#[test]
fn observatory_flick_grab_locks_launches_parabola_and_catches_or_drops_safely() {
    let mut game = load_zone_game(0);
    let mut hands = VrHands::default();
    let wheel_pos = game.play().vr_items(0).expect("items")[0].pose.position;

    let mk_actions = |pos: Vec3, rot: Quat, squeeze: f32| XrActions {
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
    };

    // 0. Aiming from ~3.0 m away (`feet = (0, 0, 0)`, `hand = (0.35, 1.20, 0.65)`) is outside
    // both `DISTANCE_REACH` (`2.15 m`) and `player.eye()`'s `2.20 m` puzzle envelope -> `Empty`.
    game.teleport_player(Vec3::ZERO);
    let far_head = game.player().eye();
    let mut belt = Toolbelt::new(far_head, 0.0);
    let far_hand = Vec3::new(0.35, 1.20, 0.65);
    let far_rot = Quat::from_rotation_arc(Vec3::NEG_Z, (wheel_pos - far_hand).normalize());
    hands.step(
        1.0 / 72.0,
        0,
        far_head,
        &mk_actions(far_hand, far_rot, 0.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(hands.state(XrHand::Right), HandState::Empty));

    // Walk within natural convenience flick range (`feet = (0.85, 0, 1.65)`, ~1.66 m from hand).
    game.teleport_player(Vec3::new(0.85, 0.0, 1.65));
    let head = game.player().eye();
    belt = Toolbelt::new(head, 0.0);
    let hand_pos = Vec3::new(1.00, 1.20, 1.80);
    let aim_dir = (wheel_pos - hand_pos).normalize();
    let aim_rot = Quat::from_rotation_arc(Vec3::NEG_Z, aim_dir);

    // 1. Hover at ~1.66 m enters `HoverDistance`, NOT direct proximity grab.
    hands.step(
        1.0 / 72.0,
        0,
        head,
        &mk_actions(hand_pos, aim_rot, 0.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::HoverDistance {
            target: VrTarget::Item(0),
            ..
        }
    ));

    // 2. Squeezing Grip enters `DistanceLock` (does NOT teleport item instantly!).
    hands.step(
        1.0 / 72.0,
        0,
        head,
        &mk_actions(hand_pos, aim_rot, 1.0),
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

    // 3. Brisk upward/backward wrist flick launches `InFlight`.
    let mut cur_pos = hand_pos;
    for _ in 0..3 {
        cur_pos += Vec3::new(-0.008, 0.016, -0.018);
        hands.step(
            1.0 / 72.0,
            0,
            head,
            &mk_actions(cur_pos, aim_rot, 1.0),
            &mut game,
            &mut belt,
        );
    }
    assert!(
        matches!(
            hands.state(XrHand::Right),
            HandState::InFlight {
                payload: FlightPayload::Item(0),
                ..
            }
        ),
        "expected InFlight after flick, got {:?}",
        hands.state(XrHand::Right)
    );

    // 4. Holding Grip through flight catches smoothly into `HoldingItem`.
    for _ in 0..45 {
        hands.step(
            1.0 / 72.0,
            0,
            head,
            &mk_actions(cur_pos, aim_rot, 1.0),
            &mut game,
            &mut belt,
        );
        if matches!(hands.state(XrHand::Right), HandState::HoldingItem { .. }) {
            break;
        }
    }
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::HoldingItem { item: 0, .. }
    ));

    // 5. Releasing Grip drops item back to loose physics cleanly.
    hands.step(
        1.0 / 72.0,
        0,
        head,
        &mk_actions(cur_pos, aim_rot, 0.0),
        &mut game,
        &mut belt,
    );
    assert!(matches!(hands.state(XrHand::Right), HandState::Empty | HandState::HoverProximity { .. }));
    assert!(game.play().vr_item_is_loose(0, 0));
}

#[test]
fn observatory_valve_attaches_glove_to_rim_turns_1_to_1_and_auto_detaches() {
    let mut game = load_zone_game(0);
    // Fit the handwheel onto socket 0 first so Fixture 0 ("valve") is unlocked!
    let _ = game.play_mut().vr_pick_up(0, 0);
    assert!(
        {
            let (play, world) = game.split_mut();
            play.vr_place(0, world, 0, 0)
        },
        "handwheel fits onto Observatory valve spindle"
    );
    game.step(1.0 / 72.0, &Input::default());

    let Some(VrMechanism::Wheel {
        hub,
        axis,
        rim_radius,
        angle_per_unit,
        ..
    }) = game.play().vr_fixture_mechanism(0, &game.world, 0)
    else {
        panic!("Observatory valve must expose VrMechanism::Wheel");
    };

    let mut hands = VrHands::default();
    let face_out = Vec3::new(axis.x, 0.0, axis.z).normalize_or(Vec3::Z);
    let side_tangent = Vec3::new(-face_out.z, 0.0, face_out.x);
    game.teleport_player(Vec3::new(hub.x, 0.0, hub.z) + face_out * 1.05 + side_tangent * 0.35);
    let head = game.player().eye();
    let mut belt = Toolbelt::new(head, 0.0);

    // Fixed valve at 1.8 m must NOT be targetable via distance ray!
    let far_pos = hub + axis * 1.8;
    let aim_at_hub = Quat::from_rotation_arc(Vec3::NEG_Z, (hub - far_pos).normalize());
    let mk_ctrl = |pos: Vec3, squeeze: f32| XrActions {
        right: XrControllerState::new(XrHand::Right)
            .with_grip_pose(Some(XrPose {
                position: pos,
                orientation: aim_at_hub,
            }))
            .with_aim_pose(Some(XrPose {
                position: pos,
                orientation: aim_at_hub,
            }))
            .with_squeeze(squeeze),
        ..XrActions::default()
    };
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(far_pos, 0.0), &mut game, &mut belt);
    assert!(
        !matches!(
            hands.state(XrHand::Right),
            HandState::HoverDistance {
                target: VrTarget::Fixture(0),
                ..
            }
        ),
        "valves must require direct reach, never distance-ray hover"
    );

    // Place right hand directly on top rim of the wheel and squeeze Grip -> `AttachedWheel`.
    let up_ortho = (Vec3::Y - axis * axis.y).normalize();
    let rim_top = hub + up_ortho * rim_radius;
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(rim_top, 0.0), &mut game, &mut belt);
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(rim_top, 1.0), &mut game, &mut belt);
    assert!(
        matches!(
            hands.state(XrHand::Right),
            HandState::AttachedWheel {
                owner: WheelOwner::Fixture(0),
                ..
            }
        ),
        "expected AttachedWheel, got {:?} (hub={hub:?}, head={head:?}, rim_top={rim_top:?})",
        hands.state(XrHand::Right)
    );
    assert!(hands.visual_blend(XrHand::Right).world_pose.is_some());

    // Sweep hand 1.25 turns in the opening direction -> progress advances ~0.55.
    let sign = angle_per_unit.signum();
    let steps = 40;
    for i in 1..=steps {
        let theta = sign * (1.25 * TAU) * (i as f32 / steps as f32);
        let radial = Quat::from_axis_angle(axis, theta) * up_ortho;
        let p = hub + radial * rim_radius;
        hands.step(1.0 / 72.0, 0, head, &mk_ctrl(p, 1.0), &mut game, &mut belt);
        game.step(1.0 / 72.0, &Input::default());
    }
    let mid_worked = game.play().vr_fixture_worked(0, 0);
    assert!(
        mid_worked > 0.45 && mid_worked < 0.70,
        "expected ~0.55 valve progress after 1.25 physical turns, got {mid_worked:.3}"
    );

    // Pulling hand > 0.45 m away auto-detaches cleanly while preserving pawled progress, and
    // glides the rendered glove back over 120 ms instead of snapping in 1 frame.
    let pull_away = hub + axis * 0.75;
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(pull_away, 1.0), &mut game, &mut belt);
    assert!(matches!(hands.state(XrHand::Right), HandState::Empty));
    assert!(
        hands.visual_blend(XrHand::Right).world_pose.is_some(),
        "world_pose should blend smoothly back over 120 ms upon detach"
    );
    for _ in 0..11 {
        hands.step(1.0 / 72.0, 0, head, &mk_ctrl(pull_away, 0.0), &mut game, &mut belt);
    }
    assert!(hands.visual_blend(XrHand::Right).world_pose.is_none());
}

#[test]
fn cinema_hoist_lever_attaches_glove_previews_arc_and_latches_completion() {
    // Cinema is zone 2: fit film reel (item 0) into hoist cradle (socket 0) first.
    let mut game = load_zone_game(2);
    let _ = game.play_mut().vr_pick_up(2, 0);
    assert!({
        let (play, world) = game.split_mut();
        play.vr_place(2, world, 0, 0)
    });

    let Some(VrMechanism::Lever {
        pivot,
        axis,
        angle,
        grip_offset,
        ..
    }) = game.play().vr_fixture_mechanism(2, &game.world, 0)
    else {
        panic!("Cinema hoist lever must expose VrMechanism::Lever");
    };

    let mut hands = VrHands::default();
    game.teleport_player(pivot + Vec3::new(0.0, 0.35 - slidepark::player::EYE_HEIGHT, -0.65));
    let head = game.player().eye();
    let mut belt = Toolbelt::new(head, 0.0);
    let mk_ctrl = |pos: Vec3, squeeze: f32| XrActions {
        right: XrControllerState::new(XrHand::Right)
            .with_grip_pose(Some(XrPose {
                position: pos,
                orientation: Quat::IDENTITY,
            }))
            .with_squeeze(squeeze),
        ..XrActions::default()
    };

    let start_handle = pivot + grip_offset;
    hands.step(1.0 / 72.0, 2, head, &mk_ctrl(start_handle, 0.0), &mut game, &mut belt);
    hands.step(1.0 / 72.0, 2, head, &mk_ctrl(start_handle, 1.0), &mut game, &mut belt);
    assert!(matches!(
        hands.state(XrHand::Right),
        HandState::AttachedLever {
            owner: LeverOwner::Fixture(0),
            ..
        }
    ));

    // Pull lever halfway (`k = 0.45`): step not yet latched, glove stays attached on handle.
    let half_handle = pivot + Quat::from_axis_angle(axis, angle * 0.45) * grip_offset;
    hands.step(1.0 / 72.0, 2, head, &mk_ctrl(half_handle, 1.0), &mut game, &mut belt);
    assert!(!game.play().vr_is_step_done(2, 1));
    assert!(hands.visual_blend(XrHand::Right).world_pose.is_some());

    // Pull lever past detent (`k = 0.92`): step 1 latches complete and releases cleanly!
    let full_handle = pivot + Quat::from_axis_angle(axis, angle * 0.92) * grip_offset;
    hands.step(1.0 / 72.0, 2, head, &mk_ctrl(full_handle, 1.0), &mut game, &mut belt);
    assert!(game.play().vr_is_step_done(2, 1));
    assert!(matches!(hands.state(XrHand::Right), HandState::Empty));
}

#[test]
fn missed_flick_flight_and_button_poke_hysteresis_behave_safely() {
    // 1. Missed catch (button released while airborne) drops item back to loose rigid-body physics.
    let mut game = load_zone_game(0);
    let mut hands = VrHands::default();
    game.teleport_player(Vec3::new(0.85, 0.0, 1.65));
    let head = game.player().eye();
    let mut belt = Toolbelt::new(head, 0.0);
    let wheel_pos = game.play().vr_items(0).expect("items")[0].pose.position;
    let hand_pos = Vec3::new(1.00, 1.20, 1.80);
    let aim_rot = Quat::from_rotation_arc(Vec3::NEG_Z, (wheel_pos - hand_pos).normalize());
    let mk_ctrl = |pos: Vec3, squeeze: f32| XrActions {
        right: XrControllerState::new(XrHand::Right)
            .with_grip_pose(Some(XrPose {
                position: pos,
                orientation: aim_rot,
            }))
            .with_aim_pose(Some(XrPose {
                position: pos,
                orientation: aim_rot,
            }))
            .with_squeeze(squeeze),
        ..XrActions::default()
    };
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(hand_pos, 0.0), &mut game, &mut belt);
    hands.step(1.0 / 72.0, 0, head, &mk_ctrl(hand_pos, 1.0), &mut game, &mut belt);
    let mut cur = hand_pos;
    for _ in 0..3 {
        cur += Vec3::new(-0.008, 0.016, -0.018);
        hands.step(1.0 / 72.0, 0, head, &mk_ctrl(cur, 1.0), &mut game, &mut belt);
    }
    assert!(matches!(hands.state(XrHand::Right), HandState::InFlight { .. }));
    // Release grip immediately and pull catching hand aside: item finishes parabola and drops loose!
    let aside = cur + Vec3::new(0.9, 0.0, 0.0);
    for _ in 0..60 {
        hands.step(1.0 / 72.0, 0, head, &mk_ctrl(aside, 0.0), &mut game, &mut belt);
    }
    assert!(
        !matches!(
            hands.state(XrHand::Right),
            HandState::InFlight { .. } | HandState::HoldingItem { .. }
        ),
        "missed flight must not stay airborne or catch, got {:?}",
        hands.state(XrHand::Right)
    );
    assert!(game.play().vr_item_is_loose(0, 0));

    // 2. Landing Hall (zone 4) push-button toy 0 ("light switch") fires once on finger poke and
    // does NOT rapid-fire until the finger withdraws outside the hysteresis sphere!
    let mut hall = load_zone_game(4);
    let Some(VrMechanism::Button { focus, .. }) = hall.play().vr_toy_mechanism(4, &hall.world, 0)
    else {
        panic!("Landing Hall light switch must expose VrMechanism::Button");
    };
    let inward_hall = -Vec3::new(focus.x, 0.0, focus.z).normalize_or(Vec3::Z);
    let mut poke_hands = VrHands::default();
    let side = 1.0_f32;
    let hand_rot = crate::visuals::gloved_hand::grip_to_hand_rotation(side);
    let tip_off = hand_rot
        * (crate::visuals::gloved_hand::GRIP_PALM_OFFSET + Vec3::new(-0.022, -0.012, -0.095));
    let grip_on_btn = focus - tip_off;
    let poke_ctrl = |pos: Vec3| XrActions {
        right: XrControllerState::new(XrHand::Right).with_grip_pose(Some(XrPose {
            position: pos,
            orientation: Quat::IDENTITY,
        })),
        ..XrActions::default()
    };
    // Reaching through the solid wall from behind (`-inward_hall`) must be blocked by LOS!
    hall.teleport_player(Vec3::new(focus.x, 0.0, focus.z) - inward_hall * 0.65);
    let behind_wall_eye = hall.player().eye();
    let h_blocked = poke_hands.step(
        1.0 / 72.0,
        4,
        behind_wall_eye,
        &poke_ctrl(grip_on_btn),
        &mut hall,
        &mut belt,
    );
    assert_eq!(h_blocked.iter().count(), 0, "cannot poke switch through a solid wall");

    // Standing inside the room in front of the wall pokes cleanly with exit hysteresis.
    hall.teleport_player(Vec3::new(focus.x, 0.0, focus.z) + inward_hall * 0.70);
    let hall_eye = hall.player().eye();
    let h1 = poke_hands.step(1.0 / 72.0, 4, hall_eye, &poke_ctrl(grip_on_btn), &mut hall, &mut belt);
    assert!(h1.iter().any(|p| (p.frequency_hz - 180.0).abs() < 1.0), "first poke emits 180 Hz click");
    let h2 = poke_hands.step(1.0 / 72.0, 4, hall_eye, &poke_ctrl(grip_on_btn), &mut hall, &mut belt);
    assert_eq!(h2.iter().count(), 0, "holding finger inside button must not rapid-fire");
    let withdrawn = grip_on_btn + Vec3::Z * 0.25;
    let _ = poke_hands.step(1.0 / 72.0, 4, hall_eye, &poke_ctrl(withdrawn), &mut hall, &mut belt);
    let h3 = poke_hands.step(1.0 / 72.0, 4, hall_eye, &poke_ctrl(grip_on_btn), &mut hall, &mut belt);
    assert!(h3.iter().any(|p| (p.frequency_hz - 180.0).abs() < 1.0), "re-entering after withdrawal clicks again");
}
