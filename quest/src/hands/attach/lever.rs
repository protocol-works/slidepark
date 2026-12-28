//! Hinged lever / switch physical attachment (`AttachedLever`) and debounced push-button pokes.

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::game::Game;
use slidepark::interact::VrLeverPreview;
use slidepark::interact::spec::Pose3;

use super::{AUTO_DETACH_DISTANCE, ortho};
use crate::hands::flick::palm_world_pos;
use crate::hands::mate::Mate;
use crate::hands::motion::HapticQueue;
use crate::hands::slot::FeedbackCue;
use crate::hands::target::within_puzzle_envelope;
use crate::hands::{GrabButton, HandState, LeverOwner};
use crate::visuals::gloved_hand::{GRIP_PALM_OFFSET, grip_to_hand_rotation};

/// Normalized travel (`0.0..=1.0`) at which a pulled puzzle lever latches and fires completion.
const LEVER_LATCH_K: f32 = 0.82;
/// Hysteresis margin (`m`) outside a button's poke sphere required before another poke can fire.
const POKE_EXIT_HYSTERESIS: f32 = 0.045;

/// Computes the world-space glove [`Pose3`] locked onto a hinged lever's current `handle_pos`
/// (`pivot + Quat::from_axis_angle(axis, angle * k) * grip_offset`).
fn lever_glove_pose(
    hand: XrHand,
    pivot: Vec3,
    axis: Vec3,
    handle_pos: Vec3,
    fallback_grip: Pose3,
) -> Pose3 {
    let side = match hand {
        XrHand::Left => -1.0_f32,
        XrHand::Right => 1.0_f32,
    };
    let radial = (handle_pos - pivot).normalize_or(Vec3::Y);
    let tangent = axis.cross(radial).normalize_or(Vec3::NEG_Z);
    let base_hand_rot = (fallback_grip.rotation * grip_to_hand_rotation(side)).normalize();
    let bar_x = if (base_hand_rot * Vec3::X).dot(axis) >= 0.0 {
        axis
    } else {
        -axis
    };
    let approach = (handle_pos - fallback_grip.position).normalize_or(tangent);
    let z = (-approach - bar_x * (-approach).dot(bar_x)).normalize_or(-radial);
    let y = z.cross(bar_x).normalize_or(radial);
    let rot = Quat::from_mat3(&relic::glam::Mat3::from_cols(bar_x, y, z)).normalize();
    let tunnel_local = Vec3::new(0.0, -0.028, -0.046);
    Pose3::new(handle_pos - rot * tunnel_local, rot)
}

#[expect(
    clippy::too_many_arguments,
    reason = "initializes all phase-valid AttachedLever fields cleanly from extracted kinematics"
)]
pub(super) fn begin_lever_attach(
    hand: XrHand,
    owner: LeverOwner,
    pivot: Vec3,
    axis: Vec3,
    angle: f32,
    grip_offset: Vec3,
    current_k: f32,
    grip: Pose3,
    button: GrabButton,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> HandState {
    let handle_pos = pivot + Quat::from_axis_angle(axis, angle * current_k) * grip_offset;
    let attached_glove = lever_glove_pose(hand, pivot, axis, handle_pos, grip);
    match owner {
        LeverOwner::Fixture(fixture) => game
            .play_mut()
            .vr_set_lever_preview(Some(VrLeverPreview::Fixture {
                fixture,
                k: current_k,
            })),
        LeverOwner::Toy { index, .. } => game
            .play_mut()
            .vr_set_lever_preview(Some(VrLeverPreview::Toy {
                toy: index,
                k: current_k,
            })),
    }
    haptics.push(hand, 0.34, 0.03, 105.0);
    HandState::AttachedLever {
        owner,
        pivot,
        axis,
        angle,
        grip_offset,
        current_k,
        last_tick: (current_k * 6.0).round() as i32,
        attached_glove,
        button,
    }
}

/// How far along its travel (`0.0..=1.0`) the hand at `grip` would have the lever.
pub(in crate::hands) fn lever_pull(
    hand: XrHand,
    grip: Pose3,
    pivot: Vec3,
    axis: Vec3,
    angle: f32,
    grip_offset: Vec3,
) -> f32 {
    let palm = palm_world_pos(hand, grip);
    let base_planar = (grip_offset - axis * grip_offset.dot(axis)).normalize_or(ortho(axis));
    let hand_rel = palm - pivot;
    let hand_planar = (hand_rel - axis * hand_rel.dot(axis)).normalize_or(base_planar);
    let sin_a = base_planar.cross(hand_planar).dot(axis);
    let cos_a = base_planar.dot(hand_planar);
    let hand_angle = sin_a.atan2(cos_a);
    if angle.abs() > 1e-3 {
        (hand_angle / angle).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Whether the lever of `owner` has been thrown since the hand took it: there is nothing left to pull.
pub(in crate::hands) fn is_thrown(owner: LeverOwner, zone: usize, game: &Game) -> bool {
    match owner {
        LeverOwner::Fixture(fixture) => (game.world.zone(zone))
            .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
            .is_some_and(|def| game.play().vr_is_step_done(zone, def.step)),
        LeverOwner::Toy { index, start_state } => {
            let state = game.play().vr_toy_turns(zone, index).round().rem_euclid(2.0);
            (state > 0.5) != (start_state == 1)
        }
    }
}

/// Steps [`HandState::AttachedLever`] for one frame: takes the lever along its arc around `pivot` to
/// `current_k`, as far as the hands on it have pulled it, previews the 3D scene mesh 1:1, latches at
/// completion, and springs back cleanly if released early.
#[expect(
    clippy::too_many_arguments,
    reason = "steps phase-valid AttachedLever fields directly without heap indirection"
)]
pub(in crate::hands) fn step_attached_lever(
    hand: XrHand,
    zone: usize,
    grip: Pose3,
    owner: LeverOwner,
    pivot: Vec3,
    axis: Vec3,
    angle: f32,
    grip_offset: Vec3,
    current_k: f32,
    last_tick: i32,
    button: GrabButton,
    button_held: bool,
    mate: Mate,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    let palm = palm_world_pos(hand, grip);
    // The other hand would show it where it has it: only the last one lets it spring back.
    let alone = mate.pulls(owner).is_none();

    let mut next_tick = last_tick;
    let tick = (current_k * 6.0).round() as i32;
    if tick != next_tick {
        next_tick = tick;
        haptics.push(hand, 0.20, 0.02, 110.0);
    }

    let handle_pos = pivot + Quat::from_axis_angle(axis, angle * current_k) * grip_offset;
    let attached_glove = lever_glove_pose(hand, pivot, axis, handle_pos, grip);

    match owner {
        LeverOwner::Fixture(fixture) => {
            if current_k >= LEVER_LATCH_K {
                let focus = game
                    .world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
                    .map(|f| (f.focus, f.radius.clamp(0.09, 0.28)));
                let (play, world) = game.split_mut();
                let done = play.vr_complete_lever_fixture(zone, world, fixture, current_k);
                if done {
                    haptics.push(hand, 0.65, 0.075, 75.0);
                }
                return (
                    HandState::Empty,
                    done.then(|| focus.map(|(p, r)| FeedbackCue::success(p, r)))
                        .flatten(),
                );
            }
            if !button_held || palm.distance(handle_pos) > AUTO_DETACH_DISTANCE {
                if alone {
                    game.play_mut().vr_set_lever_preview(None);
                }
                haptics.push(hand, 0.16, 0.02, 95.0);
                return (HandState::Empty, None);
            }
            game.play_mut()
                .vr_set_lever_preview(Some(VrLeverPreview::Fixture {
                    fixture,
                    k: current_k,
                }));
        }
        LeverOwner::Toy { index, start_state } => {
            let want_toggle =
                (start_state == 0 && current_k >= 0.72) || (start_state == 1 && current_k <= 0.28);
            if want_toggle {
                let want_state = 1 - start_state;
                let focus = game
                    .world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.toys.get(index))
                    .map(|t| (t.focus, t.radius.clamp(0.07, 0.24)));
                let (play, world) = game.split_mut();
                let changed = play.vr_set_toy_binary_state(zone, world, index, want_state, current_k);
                if changed {
                    haptics.push(hand, 0.50, 0.05, 85.0);
                }
                return (
                    HandState::Empty,
                    changed
                        .then(|| focus.map(|(p, r)| FeedbackCue::success(p, r)))
                        .flatten(),
                );
            }
            if !button_held || palm.distance(handle_pos) > AUTO_DETACH_DISTANCE {
                if alone {
                    game.play_mut().vr_set_lever_preview(None);
                }
                haptics.push(hand, 0.14, 0.02, 100.0);
                return (HandState::Empty, None);
            }
            game.play_mut()
                .vr_set_lever_preview(Some(VrLeverPreview::Toy {
                    toy: index,
                    k: current_k,
                }));
        }
    }

    (
        HandState::AttachedLever {
            owner,
            pivot,
            axis,
            angle,
            grip_offset,
            current_k,
            last_tick: next_tick,
            attached_glove,
            button,
        },
        None,
    )
}

/// Checks whether an empty/pointing gloved fingertip physically pokes into any `VrMechanism::Button`
/// in `zone`, debounced with exit hysteresis (`poked_toy`) so holding inside never rapid-fires.
pub(in crate::hands) fn check_button_poke(
    hand: XrHand,
    zone: usize,
    grip: Pose3,
    poked_toy: &mut Option<usize>,
    game: &mut Game,
    haptics: &mut HapticQueue,
) -> Option<FeedbackCue> {
    let side = match hand {
        XrHand::Left => -1.0_f32,
        XrHand::Right => 1.0_f32,
    };
    let hand_rot = (grip.rotation * grip_to_hand_rotation(side)).normalize();
    let fingertip =
        grip.position + hand_rot * (GRIP_PALM_OFFSET + Vec3::new(-side * 0.022, -0.012, -0.095));

    if let Some(prev) = *poked_toy {
        let still_inside =
            if let Some((focus, radius)) = game.play().vr_toy_button_target(zone, &game.world, prev)
            {
                let poke_r = (radius * 0.72).clamp(0.055, 0.11);
                fingertip.distance(focus) <= poke_r + POKE_EXIT_HYSTERESIS
            } else {
                false
            };
        if still_inside {
            return None;
        }
        *poked_toy = None;
    }

    let player_eye = game.player().eye();
    let toy_count = game
        .world
        .zone(zone)
        .map_or(0, |z| z.zone.gameplay.toys.len());
    for idx in 0..toy_count {
        if let Some((focus, radius)) = game.play().vr_toy_button_target(zone, &game.world, idx) {
            let poke_r = (radius * 0.72).clamp(0.055, 0.11);
            let in_envelope = game
                .world
                .zone(zone)
                .is_some_and(|loaded| {
                    within_puzzle_envelope(player_eye, fingertip, focus, radius, &loaded.physics)
                });
            if fingertip.distance(focus) <= poke_r && in_envelope {
                *poked_toy = Some(idx);
                let (play, world) = game.split_mut();
                if play.vr_use_toy(zone, world, idx) {
                    haptics.push(hand, 0.38, 0.028, 180.0);
                    return Some(FeedbackCue::success(focus, radius.clamp(0.07, 0.22)));
                }
            }
        }
    }
    None
}
