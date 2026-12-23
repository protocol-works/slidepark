//! Half-Life: Alyx style gravity-glove distance lock, wrist-flick impulse detection, and
//! analytic ballistic parabolic flight (`DistanceLock -> InFlight -> HoldingItem`).

use std::f32::consts::PI;

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::game::Game;
use slidepark::interact::THROWN;
use slidepark::interact::spec::Pose3;

use super::grasp::{GraspPose, grasp_pose_for, grasp_pose_of};
use super::motion::{HapticQueue, PoseRing};
use super::slot::FeedbackCue;
use super::target::{
    DISTANCE_CONE_PADDING, DISTANCE_REACH, desktop_item_pick_radius, within_puzzle_envelope,
};
use super::{FlightPayload, GrabButton, HandState, VrTarget};
use crate::visuals::gloved_hand::{GRIP_PALM_OFFSET, grip_to_hand_rotation};

/// World gravity vector (`m/s^2`) governing the gravity-glove parabolic arc.
pub(super) const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);
/// Minimum linear pull+upward flick speed (`m/s`) to launch a locked item.
const FLICK_PULL_SPEED: f32 = 0.72;
/// What nobody catches falls with this speed at most (m/s): so slow that it is no throw.
const DROPPED: f32 = THROWN * 0.8;
/// Minimum upward wrist-pitch angular speed (`rad/s`) to launch a locked item via wrist snap.
const FLICK_WRIST_ANGULAR: f32 = 3.0;
/// Catch sphere radius (`m`) around the catching palm once the item nears the end of its arc.
const CATCH_RADIUS: f32 = 0.26;
/// Maximum mid-flight tracking correction (`m`) if the player shifts their catching hand slightly.
const MAX_HOME_DRIFT: f32 = 0.44;

/// Computes the world-space palm/finger-tunnel centre of `hand` from raw controller `grip`.
pub fn palm_world_pos(hand: XrHand, grip: Pose3) -> Vec3 {
    let side = match hand {
        XrHand::Left => -1.0_f32,
        XrHand::Right => 1.0_f32,
    };
    let hand_rot = (grip.rotation * grip_to_hand_rotation(side)).normalize();
    grip.position + hand_rot * (GRIP_PALM_OFFSET + Vec3::new(0.0, -0.022, -0.042))
}

/// Flight duration `T` (seconds) scaled smoothly with launch distance `dist` (metres).
pub(super) fn flight_duration(dist: f32) -> f32 {
    (0.30 + 0.072 * dist.max(0.0)).clamp(0.34, 0.68)
}

/// Exact initial ballistic velocity `v0` launching from `start` to `catch` in `duration` seconds
/// under constant downward [`GRAVITY`].
pub(super) fn ballistic_initial_velocity(start: Vec3, catch: Vec3, duration: f32) -> Vec3 {
    let t = duration.max(1e-3);
    (catch - start - 0.5 * GRAVITY * (t * t)) / t
}

/// Evaluates the parabolic trajectory at `elapsed` seconds, applying smooth cubic homing toward
/// `live_catch - launch_catch` (clamped to [`MAX_HOME_DRIFT`]) so natural hand movement catches
/// cleanly without flattening the vertical gravity parabola.
pub(super) fn ballistic_position(
    start: Vec3,
    vel0: Vec3,
    duration: f32,
    elapsed: f32,
    launch_catch: Vec3,
    live_catch: Vec3,
) -> Vec3 {
    let t = elapsed.clamp(0.0, duration);
    let s = (t / duration.max(1e-3)).clamp(0.0, 1.0);
    let base = start + vel0 * t + 0.5 * GRAVITY * (t * t);
    let drift = (live_catch - launch_catch).clamp_length_max(MAX_HOME_DRIFT);
    let smooth = s * s * (3.0 - 2.0 * s);
    base + drift * smooth
}

/// Returns `true` when `ring` exhibits a brisk backward/upward gravity-glove flick toward the
/// player's hand (`palm_pos`) relative to the locked item at `anchor`.
pub(super) fn detect_flick_impulse(
    grip: Pose3,
    palm_pos: Vec3,
    anchor: Vec3,
    ring: &PoseRing,
) -> bool {
    let (linear, angular) = ring.flick_velocity();
    let to_hand = (palm_pos - anchor).normalize_or(Vec3::Z);
    let pull_up = (to_hand * 0.72 + Vec3::Y * 0.69).normalize_or(Vec3::Y);
    let pull_speed = linear.dot(pull_up);
    if pull_speed >= FLICK_PULL_SPEED {
        return true;
    }
    // Upward wrist pitch around controller local `+X` rotates `-Z` (aim nose) toward `+Y` (up).
    let controller_right = grip.rotation * Vec3::X;
    let wrist_pitch_up = angular.dot(controller_right);
    wrist_pitch_up >= FLICK_WRIST_ANGULAR && (pull_speed >= 0.10 || linear.y >= 0.18)
}

/// Enters [`HandState::DistanceLock`] when the player squeezes Grip or Trigger while aiming at a
/// distant loose `Item` or waiting `Goggles` inside Slidepark's puzzle-reach and LOS envelope.
pub(super) fn enter_distance_lock(
    hand: XrHand,
    target: VrTarget,
    button: GrabButton,
    aim_origin: Vec3,
    zone: usize,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    let player_eye = game.player().eye();
    match target {
        VrTarget::Item(item) => {
            let Some((anchor, half)) = game
                .world
                .zone(zone)
                .and_then(|loaded| {
                    let def = loaded.zone.gameplay.items.get(item)?;
                    let st = game.play().vr_items(zone)?.get(item)?;
                    let cone_r =
                        (def.half.length() * 0.80).clamp(0.12, 0.32) + DISTANCE_CONE_PADDING;
                    let ok = st.pose.position.distance(aim_origin) - cone_r <= DISTANCE_REACH
                        && within_puzzle_envelope(
                            player_eye,
                            aim_origin,
                            st.pose.position,
                            desktop_item_pick_radius(def.half),
                            &loaded.physics,
                        );
                    ok.then_some((st.pose.position, def.half))
                })
            else {
                return (HandState::Empty, None);
            };
            if let Some(why) = game
                .play()
                .vr_item_withheld(zone, &game.world, item, player_eye)
            {
                let cue = Some(FeedbackCue::blocked(anchor, half.length().clamp(0.08, 0.26)));
                game.play_mut().hud_mut().push_toast(why);
                haptics.push(hand, 0.18, 0.05, 60.0);
                return (HandState::Empty, cue);
            }
            haptics.push(hand, 0.18, 0.022, 175.0);
            (
                HandState::DistanceLock {
                    target,
                    anchor,
                    button,
                    elapsed: 0.0,
                },
                None,
            )
        }
        VrTarget::Goggles => {
            let Some(anchor) = game
                .world
                .zone(zone)
                .and_then(|loaded| {
                    let g = loaded.zone.gameplay.goggles.as_ref()?;
                    let cone_r = g.radius.max(0.12) + DISTANCE_CONE_PADDING;
                    let ok = g.focus.distance(aim_origin) - cone_r <= DISTANCE_REACH
                        && within_puzzle_envelope(
                            player_eye,
                            aim_origin,
                            g.focus,
                            g.radius,
                            &loaded.physics,
                        );
                    ok.then_some(g.focus)
                })
            else {
                return (HandState::Empty, None);
            };
            haptics.push(hand, 0.18, 0.022, 175.0);
            (
                HandState::DistanceLock {
                    target,
                    anchor,
                    button,
                    elapsed: 0.0,
                },
                None,
            )
        }
        _ => (HandState::Empty, None),
    }
}

/// Steps [`HandState::DistanceLock`]: tracks the live target anchor, cancels cleanly on button
/// release, and launches [`HandState::InFlight`] upon a brisk wrist flick.
#[expect(
    clippy::too_many_arguments,
    reason = "explicitly borrows per-hand pose history, zone state, and haptic queue"
)]
pub(super) fn step_distance_lock(
    hand: XrHand,
    dt: f32,
    zone: usize,
    grip: Pose3,
    target: VrTarget,
    button: GrabButton,
    elapsed: f32,
    button_held: bool,
    ring: &PoseRing,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> HandState {
    if !button_held {
        return HandState::Empty;
    }
    let live_anchor = match target {
        VrTarget::Item(item) => {
            if !game.play().vr_item_is_loose(zone, item) {
                return HandState::Empty;
            }
            game.play()
                .vr_items(zone)
                .and_then(|it| it.get(item))
                .map(|s| s.pose.position)
        }
        VrTarget::Goggles => game
            .play()
            .vr_goggles_waiting(zone, &game.world)
            .then(|| {
                game.world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.goggles.as_ref())
                    .map(|g| g.focus)
            })
            .flatten(),
        _ => None,
    };
    let Some(anchor) = live_anchor else {
        return HandState::Empty;
    };

    let palm = palm_world_pos(hand, grip);
    if detect_flick_impulse(grip, palm, anchor, ring) {
        return launch_flight(hand, zone, grip, target, button, game, haptics);
    }

    HandState::DistanceLock {
        target,
        anchor,
        button,
        elapsed: elapsed + dt.max(0.0),
    }
}

fn launch_flight(
    hand: XrHand,
    zone: usize,
    grip: Pose3,
    target: VrTarget,
    button: GrabButton,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> HandState {
    match target {
        VrTarget::Item(item) => {
            let Some(from) = game.play_mut().vr_pick_up(zone, item) else {
                return HandState::Empty;
            };
            let grasp = (game.world.zone(zone))
                .and_then(|z| z.zone.gameplay.items.get(item))
                .map_or_else(|| grasp_pose_for(""), grasp_pose_of)
                .for_hand(hand);
            let catch = grasp.item_world_pose(hand, grip, 1.0).position;
            let duration = flight_duration(from.position.distance(catch));
            let vel0 = ballistic_initial_velocity(from.position, catch, duration);
            haptics.push(hand, 0.34, 0.032, 135.0);
            HandState::InFlight {
                payload: FlightPayload::Item(item),
                start_pos: from.position,
                start_rot: from.rotation,
                launch_catch_pos: catch,
                vel0,
                duration,
                elapsed: 0.0,
                grasp,
                button,
            }
        }
        VrTarget::Goggles => {
            let Some(from_pos) = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.goggles.as_ref())
                .map(|g| g.focus)
            else {
                return HandState::Empty;
            };
            let from_rot = game
                .world
                .zone(zone)
                .and_then(|z| {
                    let part = *z.zone.gameplay.goggles.as_ref()?.parts.first()?;
                    if z.zone.scene.graph().is_live(part) {
                        Some(z.zone.scene.world_matrix(part).to_scale_rotation_translation().1)
                    } else {
                        None
                    }
                })
                .unwrap_or(Quat::IDENTITY);
            let grasp = grasp_pose_for("goggles").for_hand(hand);
            let catch = grasp.item_world_pose(hand, grip, 1.0).position;
            let duration = flight_duration(from_pos.distance(catch));
            let vel0 = ballistic_initial_velocity(from_pos, catch, duration);
            haptics.push(hand, 0.34, 0.032, 135.0);
            HandState::InFlight {
                payload: FlightPayload::Goggles,
                start_pos: from_pos,
                start_rot: from_rot,
                launch_catch_pos: catch,
                vel0,
                duration,
                elapsed: 0.0,
                grasp,
                button,
            }
        }
        _ => HandState::Empty,
    }
}

/// Steps [`HandState::InFlight`] along its gravity parabola, catching smoothly into
/// [`HandState::HoldingItem`] when close to the catching hand (with Grip/Trigger held) or dropping
/// safely back into zone rigid-body physics if missed.
#[expect(
    clippy::too_many_arguments,
    reason = "advances parabolic flight state machine without packing transient borrow structs"
)]
pub(super) fn step_in_flight(
    hand: XrHand,
    dt: f32,
    zone: usize,
    grip: Pose3,
    payload: FlightPayload,
    start_pos: Vec3,
    start_rot: Quat,
    launch_catch_pos: Vec3,
    vel0: Vec3,
    duration: f32,
    mut elapsed: f32,
    grasp: GraspPose,
    button: GrabButton,
    any_grab_held: (bool, bool),
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    elapsed += dt.max(0.0);
    let s = (elapsed / duration.max(1e-3)).clamp(0.0, 1.0);
    let live_target = grasp.item_world_pose(hand, grip, 1.0);
    let pos = ballistic_position(
        start_pos,
        vel0,
        duration,
        elapsed,
        launch_catch_pos,
        live_target.position,
    );
    let rot_s = s * s * (3.0 - 2.0 * s);
    let tumble = Quat::from_rotation_x((PI * s).sin() * 0.28);
    let rot = (start_rot.slerp(live_target.rotation, rot_s) * tumble).normalize();
    let pose = Pose3::new(pos, rot);

    match payload {
        FlightPayload::Item(item) => game.play_mut().vr_set_held_pose(zone, item, pose),
        FlightPayload::Goggles => game.play_mut().vr_set_goggles_flight_pose(Some(pose)),
    }

    let catch_held = any_grab_held.0 || any_grab_held.1;
    let active_btn = if any_grab_held.0 {
        GrabButton::Grip
    } else if any_grab_held.1 {
        GrabButton::Trigger
    } else {
        button
    };
    let near_hand = pos.distance(live_target.position) <= CATCH_RADIUS;

    if s >= 0.72 && near_hand && catch_held {
        haptics.push(hand, 0.54, 0.045, 80.0);
        return match payload {
            FlightPayload::Item(item) => {
                game.play_mut().vr_set_held_pose(zone, item, live_target);
                (
                    HandState::HoldingItem {
                        item,
                        pickup_from: live_target,
                        grasp,
                        pull_t: 1.0,
                        pull_duration: 0.12,
                        caught: true,
                        button: active_btn,
                    },
                    None,
                )
            }
            FlightPayload::Goggles => {
                game.play_mut().vr_set_goggles_flight_pose(None);
                game.play_mut().vr_request_find_goggles();
                (
                    HandState::Empty,
                    Some(FeedbackCue::success(live_target.position, 0.16)),
                )
            }
        };
    }

    if elapsed >= duration {
        // Missed catch (player released grab or pulled their hand aside): drop safely to physics!
        match payload {
            FlightPayload::Item(item) => {
                let v_end = dropped((vel0 + GRAVITY * duration) * 0.38);
                let (play, world) = game.split_mut();
                play.vr_release(zone, world, item, pose, v_end, Vec3::ZERO);
            }
            FlightPayload::Goggles => {
                game.play_mut().vr_set_goggles_flight_pose(None);
            }
        }
        haptics.push(hand, 0.14, 0.02, 70.0);
        return (HandState::Empty, None);
    }

    (
        HandState::InFlight {
            payload,
            start_pos,
            start_rot,
            launch_catch_pos,
            vel0,
            duration,
            elapsed,
            grasp,
            button,
        },
        None,
    )
}

/// The velocity of a thing that arrives with `velocity` where no hand is.
fn dropped(velocity: Vec3) -> Vec3 {
    velocity.clamp_length_max(DROPPED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nobody_catches_is_never_a_throw() {
        for k in 0..200 {
            let k = k as f32;
            let velocity = Vec3::new((k * 1.7).sin(), (k * 0.9).cos(), (k * 2.3).sin()) * 6.0;
            assert!(dropped(velocity).length() < THROWN, "{velocity}");
        }
    }
}
