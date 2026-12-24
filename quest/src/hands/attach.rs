//! Physical VR hand attachment onto rotary handwheels/valves (`AttachedWheel`), hinged
//! levers/switches (`AttachedLever`), and direct fingertip push-button pokes (`VrMechanism::Button`).

mod lever;

use std::f32::consts::TAU;

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::game::Game;
use slidepark::interact::VrMechanism;
use slidepark::interact::spec::Pose3;

pub(super) use lever::{check_button_poke, is_thrown, lever_pull, step_attached_lever};
use lever::begin_lever_attach;

use super::flick::palm_world_pos;
use super::grasp::FingerPose;
use super::mate::{Mate, joint};
use super::motion::HapticQueue;
use super::slot::FeedbackCue;
use super::{GrabButton, HandState, LeverOwner, WheelOwner};

/// Maximum separation (`m`) between the real tracked palm and the attached rim/handle before the
/// glove cleanly auto-detaches.
pub(super) const AUTO_DETACH_DISTANCE: f32 = 0.45;

/// Curled finger wrap around a circular valve/handwheel rim (`r ≈ 1.4..1.8 cm`).
pub(super) const WHEEL_FINGERS: FingerPose = FingerPose {
    thumb: 0.68,
    index: 0.94,
    middle: 0.98,
    ring: 1.00,
    pinky: 0.96,
    thumb_oppose: 0.75,
};

/// Firm cylindrical fist wrap around a lever shaft, crossbar, or switch handle.
pub(super) const LEVER_FINGERS: FingerPose = FingerPose {
    thumb: 0.66,
    index: 0.92,
    middle: 0.98,
    ring: 1.02,
    pinky: 1.04,
    thumb_oppose: 0.74,
};

/// Computes the world-space glove [`Pose3`] locked onto `rim_point` (`hub + rim_radial * rim_r`)
/// so the palm hollow (`-Y`) faces radially inward, fingers (`-Z`) curl over the rim into the
/// wheel plane, and thumb runs naturally along the rim tangent.
pub(super) fn wheel_glove_pose(rim_point: Vec3, rim_radial: Vec3, out_to_player: Vec3) -> Pose3 {
    let y = rim_radial.normalize_or(Vec3::Y);
    let z = (out_to_player - y * out_to_player.dot(y)).normalize_or(Vec3::Z);
    let x = y.cross(z).normalize_or(Vec3::X);
    let rot = Quat::from_mat3(&relic::glam::Mat3::from_cols(x, y, z)).normalize();
    let tunnel_local = Vec3::new(0.0, -0.028, -0.046);
    Pose3::new(rim_point - rot * tunnel_local, rot)
}

/// Activates a directly-reached `Fixture` (`<= 0.34 m`), attaching the glove physically if it is a
/// wheel or lever.
pub(super) fn activate_fixture_direct(
    hand: XrHand,
    fixture: usize,
    button: GrabButton,
    grip: Pose3,
    zone: usize,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    let Some(def) = game
        .world
        .zone(zone)
        .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
        .cloned()
    else {
        return (HandState::Empty, None);
    };
    let halo_r = def.radius.clamp(0.09, 0.28);
    if let Some(why) = game.play().vr_step_blocked(zone, &game.world, def.step) {
        game.play_mut().hud_mut().push_toast(why);
        haptics.push(hand, 0.18, 0.05, 60.0);
        return (
            HandState::Empty,
            Some(FeedbackCue::blocked(def.focus, halo_r)),
        );
    }

    match game.play().vr_fixture_mechanism(zone, &game.world, fixture) {
        Some(VrMechanism::Wheel {
            hub,
            axis,
            rim_radius,
            angle_per_unit,
            current_unit,
            ..
        }) => {
            let state = begin_wheel_attach(
                hand,
                WheelOwner::Fixture(fixture),
                hub,
                axis,
                rim_radius,
                angle_per_unit,
                current_unit,
                grip,
                button,
                haptics,
            );
            (state, None)
        }
        Some(VrMechanism::Lever {
            pivot,
            axis,
            angle,
            grip_offset,
            current_k,
            ..
        }) => {
            let state = begin_lever_attach(
                hand,
                LeverOwner::Fixture(fixture),
                pivot,
                axis,
                angle,
                grip_offset,
                current_k,
                grip,
                button,
                game,
                haptics,
            );
            (state, None)
        }
        _ => {
            let (play, world) = game.split_mut();
            let cue = if play.vr_complete_fixture(zone, world, fixture) {
                haptics.push(hand, 0.55, 0.06, 80.0);
                Some(FeedbackCue::success(def.focus, halo_r))
            } else {
                None
            };
            (HandState::Empty, cue)
        }
    }
}

/// Activates a directly-reached `Toy` (`<= 0.34 m`), attaching the glove physically if it is a
/// rotary valve/tap or hinged switch/locker, or pressing it immediately if it is a button.
pub(super) fn activate_toy_direct(
    hand: XrHand,
    toy: usize,
    button: GrabButton,
    grip: Pose3,
    zone: usize,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    match game.play().vr_toy_mechanism(zone, &game.world, toy) {
        Some(VrMechanism::Wheel {
            hub,
            axis,
            rim_radius,
            angle_per_unit,
            current_unit,
            ..
        }) => {
            let state = begin_wheel_attach(
                hand,
                WheelOwner::Toy(toy),
                hub,
                axis,
                rim_radius,
                angle_per_unit,
                current_unit,
                grip,
                button,
                haptics,
            );
            (state, None)
        }
        Some(VrMechanism::Lever {
            pivot,
            axis,
            angle,
            grip_offset,
            current_k,
            ..
        }) => {
            let start_state = if current_k >= 0.5 { 1 } else { 0 };
            let state = begin_lever_attach(
                hand,
                LeverOwner::Toy {
                    index: toy,
                    start_state,
                },
                pivot,
                axis,
                angle,
                grip_offset,
                current_k,
                grip,
                button,
                game,
                haptics,
            );
            (state, None)
        }
        _ => {
            let focus = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.toys.get(toy))
                .map(|t| (t.focus, t.radius.clamp(0.07, 0.24)));
            let (play, world) = game.split_mut();
            let cue = if play.vr_use_toy(zone, world, toy) {
                haptics.push(hand, 0.38, 0.03, 175.0);
                focus.map(|(pos, r)| FeedbackCue::success(pos, r))
            } else {
                None
            };
            (HandState::Empty, cue)
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "initializes all phase-valid AttachedWheel fields cleanly from extracted kinematics"
)]
fn begin_wheel_attach(
    hand: XrHand,
    owner: WheelOwner,
    hub: Vec3,
    axis: Vec3,
    rim_radius: f32,
    angle_per_unit: f32,
    start_unit: f32,
    grip: Pose3,
    button: GrabButton,
    haptics: &mut HapticQueue,
) -> HandState {
    let palm = palm_world_pos(hand, grip);
    let rel = palm - hub;
    let out_to_player = if rel.dot(axis) >= 0.0 { axis } else { -axis };
    let grab_radial = (rel - axis * rel.dot(axis)).normalize_or(ortho(axis));
    let rim_point = hub + grab_radial * rim_radius;
    let attached_glove = wheel_glove_pose(rim_point, grab_radial, out_to_player);
    haptics.push(hand, 0.32, 0.03, 110.0);
    HandState::AttachedWheel {
        owner,
        hub,
        axis,
        out_to_player,
        rim_radius,
        angle_per_unit,
        start_unit,
        grab_radial,
        prev_radial: grab_radial,
        accum_angle: 0.0,
        held_seconds: 0.0,
        last_tick: 0,
        attached_glove,
        button,
    }
}

/// Steps [`HandState::AttachedWheel`] for one frame: measures 1:1 hand rotation around `axis`,
/// rotates the valve/dial, rides the rendered leather glove around the rim, and auto-detaches if
/// pulled `> 0.45 m` away or released. `mate` is the other hand: on the same wheel, the two of them
/// turn it as far as the one that turns it further.
#[expect(
    clippy::too_many_arguments,
    reason = "steps phase-valid AttachedWheel fields directly without heap indirection"
)]
pub(super) fn step_attached_wheel(
    hand: XrHand,
    dt: f32,
    zone: usize,
    grip: Pose3,
    owner: WheelOwner,
    hub: Vec3,
    axis: Vec3,
    out_to_player: Vec3,
    rim_radius: f32,
    angle_per_unit: f32,
    start_unit: f32,
    grab_radial: Vec3,
    mut prev_radial: Vec3,
    mut accum_angle: f32,
    mut held_seconds: f32,
    mut last_tick: i32,
    button: GrabButton,
    button_held: bool,
    mate: Mate,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    let shared = mate.turns(owner);
    held_seconds += dt.max(0.0);
    let palm = palm_world_pos(hand, grip);
    let rel = palm - hub;
    let planar = rel - axis * rel.dot(axis);
    if planar.length() >= 0.025 {
        let now_radial = planar.normalize_or(prev_radial);
        let sin_a = prev_radial.cross(now_radial).dot(axis);
        let cos_a = prev_radial.dot(now_radial);
        let delta = sin_a.atan2(cos_a);
        if delta.abs() < 1.2 {
            accum_angle += shared.map_or(delta, |other| joint(delta, other));
        }
        prev_radial = now_radial;
    }

    let per_unit = if angle_per_unit.abs() > 1e-3 {
        angle_per_unit
    } else {
        TAU
    };

    let visual_wheel_delta = match owner {
        WheelOwner::Fixture(fixture) => {
            let raw_unit = start_unit + accum_angle / per_unit;
            let clamped_unit = raw_unit.clamp(0.0, 1.0);
            // Clamp accumulated angle against mechanical hard stops (`0.0` and `1.0`).
            accum_angle = (clamped_unit - start_unit) * per_unit;
            let tick = (accum_angle / (TAU / 12.0)).round() as i32;
            if tick != last_tick {
                last_tick = tick;
                haptics.push(hand, 0.24, 0.022, 115.0);
            }
            if clamped_unit >= 1.0 - 1e-3 {
                let focus = game
                    .world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
                    .map(|f| (f.focus, f.radius.clamp(0.09, 0.28)));
                let (play, world) = game.split_mut();
                play.vr_set_fixture_worked(zone, world, fixture, 1.0);
                let done = play.vr_complete_fixture(zone, world, fixture);
                if done {
                    haptics.push(hand, 0.65, 0.08, 75.0);
                }
                return (
                    HandState::Empty,
                    done.then(|| focus.map(|(p, r)| FeedbackCue::success(p, r)))
                        .flatten(),
                );
            }
            {
                let (play, world) = game.split_mut();
                play.vr_set_fixture_worked(zone, world, fixture, clamped_unit);
            }
            (clamped_unit - start_unit) * per_unit
        }
        WheelOwner::Toy(toy) => {
            let target_unit = start_unit + accum_angle / per_unit;
            let cur_turns = game.play().vr_toy_turns(zone, toy);
            let delta_states = target_unit - cur_turns;
            if delta_states.abs() > 1e-4 {
                let (play, world) = game.split_mut();
                play.vr_turn_toy_wheel(zone, world, toy, delta_states);
            }
            let tick = (accum_angle / (per_unit.abs() * 0.5).max(0.22)).round() as i32;
            if tick != last_tick {
                last_tick = tick;
                haptics.push(hand, 0.24, 0.022, 125.0);
            }
            let shown = game.play().vr_toy_shown(zone, toy);
            (shown - start_unit) * per_unit
        }
    };

    let rim_radial = (Quat::from_axis_angle(axis, visual_wheel_delta) * grab_radial)
        .normalize_or(grab_radial);
    let rim_point = hub + rim_radial * rim_radius;
    let attached_glove = wheel_glove_pose(rim_point, rim_radial, out_to_player);

    if !button_held || palm.distance(rim_point) > AUTO_DETACH_DISTANCE {
        let mut cue = None;
        // The other hand is still on it, and does what there is to do when it lets go.
        if let (WheelOwner::Toy(toy), None) = (owner, shared) {
            let focus = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.toys.get(toy))
                .map(|t| (t.focus, t.radius.clamp(0.07, 0.24)));
            let (play, world) = game.split_mut();
            if accum_angle.abs() < 0.14 && held_seconds < 0.26 {
                play.vr_settle_toy(zone, world, toy);
                if play.vr_use_toy(zone, world, toy) {
                    haptics.push(hand, 0.34, 0.03, 130.0);
                    cue = focus.map(|(p, r)| FeedbackCue::success(p, r));
                }
            } else if play.vr_settle_toy(zone, world, toy) {
                haptics.push(hand, 0.60, 0.07, 80.0);
                cue = focus.map(|(p, r)| FeedbackCue::success(p, r));
            }
        }
        haptics.push(hand, 0.14, 0.02, 110.0);
        return (HandState::Empty, cue);
    }

    (
        HandState::AttachedWheel {
            owner,
            hub,
            axis,
            out_to_player,
            rim_radius,
            angle_per_unit,
            start_unit,
            grab_radial,
            prev_radial,
            accum_angle,
            held_seconds,
            last_tick,
            attached_glove,
            button,
        },
        None,
    )
}

pub(super) fn ortho(axis: Vec3) -> Vec3 {
    let seed = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    axis.cross(seed).normalize_or(Vec3::X)
}
