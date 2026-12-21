//! Per-hand slot state, button hysteresis, release glove blend, and diegetic hover/feedback cues.

use relic::prelude::*;
use relic_xr::{XrControllerState, XrHand};
use slidepark::game::Game;
use slidepark::interact::spec::Pose3;

use super::attach::{
    LEVER_FINGERS, WHEEL_FINGERS, check_button_poke, step_attached_lever, step_attached_wheel,
};
use super::flick::{step_distance_lock, step_in_flight};
use super::grasp::{FingerPose, GraspPose, HandVisualBlend, ease_out_cubic};
use super::motion::{HapticQueue, PoseRing};
use super::target::{activate_target, find_hover, find_matching_socket, pose_of};
use super::{GrabButton, HandState};
use crate::toolbelt::Toolbelt;
use crate::visuals::gloved_hand::{GRIP_PALM_OFFSET, grip_to_hand_rotation};

pub use super::feedback::HoverHint;
pub(super) use super::feedback::FeedbackCue;

/// Seconds for the glove offset & finger pose to relax smoothly back to live tracking on release.
const RELEASE_BLEND_SECONDS: f32 = 0.12;
/// Analog press / release thresholds (with hysteresis).
const PRESS_ON: f32 = 0.62;
const PRESS_OFF: f32 = 0.42;
/// Maximum distance from eye centre (metres) for the temple/brow goggles-toggle gesture.
const TEMPLE_GESTURE_RADIUS: f32 = 0.24;
/// Minimum vertical offset relative to eye centre (metres) for the temple/brow gesture.
const TEMPLE_MIN_DY: f32 = -0.12;

/// Release fade-out state so the glove smoothly relaxes back to live controller tracking.
#[derive(Clone, Copy, Debug)]
struct ReleaseBlend {
    from_world_pose: Option<Pose3>,
    from_pos: Vec3,
    from_rot: Quat,
    from_fingers: FingerPose,
    from_weight: f32,
    t: f32,
}

/// Per-hand button hysteresis + state + pose history + smooth visual blend + feedback flash.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct HandSlot {
    pub(super) state: HandState,
    grip_down: bool,
    trigger_down: bool,
    pub(super) in_temple_zone: bool,
    pub(super) poked_toy: Option<usize>,
    pub(super) ring: PoseRing,
    last_live_glove: Option<Pose3>,
    release_blend: Option<ReleaseBlend>,
    pub(super) feedback: FeedbackCue,
}

impl HandSlot {
    pub(super) fn start_release_blend(&mut self, grasp: GraspPose, weight: f32) {
        let w = weight.clamp(0.0, 1.0);
        if w > 0.01 {
            self.release_blend = Some(ReleaseBlend {
                from_world_pose: None,
                from_pos: grasp.hand_offset_pos * w,
                from_rot: Quat::IDENTITY.slerp(grasp.hand_offset_rot, w),
                from_fingers: grasp.fingers,
                from_weight: w,
                t: 0.0,
            });
        }
    }

    pub(super) fn start_world_release_blend(&mut self, world_pose: Pose3, fingers: FingerPose) {
        self.release_blend = Some(ReleaseBlend {
            from_world_pose: Some(world_pose),
            from_pos: Vec3::ZERO,
            from_rot: Quat::IDENTITY,
            from_fingers: fingers,
            from_weight: 1.0,
            t: 0.0,
        });
    }

    pub(super) fn step_timers(&mut self, dt: f32) {
        if let Some(rb) = &mut self.release_blend {
            rb.t += dt.max(0.0);
            if rb.t >= RELEASE_BLEND_SECONDS {
                self.release_blend = None;
            }
        }
        self.feedback.step(dt);
    }

    pub(super) fn visual_blend(&self) -> HandVisualBlend {
        match self.state {
            HandState::HoldingItem { grasp, pull_t, .. }
            | HandState::HoldingFlashlight { grasp, pull_t, .. } => {
                let k = ease_out_cubic(pull_t);
                HandVisualBlend {
                    world_pose: None,
                    hand_offset_pos: grasp.hand_offset_pos * k,
                    hand_offset_rot: Quat::IDENTITY.slerp(grasp.hand_offset_rot, k).normalize(),
                    fingers: Some((grasp.fingers, k)),
                }
            }
            HandState::AttachedWheel { attached_glove, .. } => HandVisualBlend {
                world_pose: Some(attached_glove),
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::IDENTITY,
                fingers: Some((WHEEL_FINGERS, 1.0)),
            },
            HandState::AttachedLever { attached_glove, .. } => HandVisualBlend {
                world_pose: Some(attached_glove),
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::IDENTITY,
                fingers: Some((LEVER_FINGERS, 1.0)),
            },
            _ => {
                if let Some(rb) = self.release_blend {
                    let ease = ease_out_cubic(rb.t / RELEASE_BLEND_SECONDS);
                    let rem = 1.0 - ease;
                    let world_pose = match (rb.from_world_pose, self.last_live_glove) {
                        (Some(from_w), Some(live_w)) => Some(Pose3::new(
                            from_w.position.lerp(live_w.position, ease),
                            from_w.rotation.slerp(live_w.rotation, ease).normalize(),
                        )),
                        _ => None,
                    };
                    HandVisualBlend {
                        world_pose,
                        hand_offset_pos: rb.from_pos * rem,
                        hand_offset_rot: Quat::IDENTITY.slerp(rb.from_rot, rem).normalize(),
                        fingers: Some((rb.from_fingers, rb.from_weight * rem)),
                    }
                } else {
                    HandVisualBlend::default()
                }
            }
        }
    }

    pub(super) fn sample_buttons(&mut self, ctrl: &XrControllerState) -> (bool, bool, bool, bool) {
        let prev_grip = self.grip_down;
        let prev_trig = self.trigger_down;
        self.grip_down = if prev_grip {
            ctrl.squeeze > PRESS_OFF
        } else {
            ctrl.squeeze > PRESS_ON
        };
        self.trigger_down = if prev_trig {
            ctrl.trigger > PRESS_OFF
        } else {
            ctrl.trigger > PRESS_ON
        };
        (
            self.grip_down && !prev_grip,
            !self.grip_down && prev_grip,
            self.trigger_down && !prev_trig,
            !self.trigger_down && prev_trig,
        )
    }

    fn button_held(&self, button: GrabButton) -> bool {
        match button {
            GrabButton::Grip => self.grip_down,
            GrabButton::Trigger => self.trigger_down,
        }
    }

    /// Steps one hand slot for `dt` seconds. Returns `true` if the temple/brow goggles gesture
    /// requested toggling the then-and-now goggles.
    #[expect(
        clippy::too_many_arguments,
        reason = "per-hand step borrows zone gameplay, toolbelt, and haptic queue explicitly"
    )]
    pub(super) fn step(
        &mut self,
        hand: XrHand,
        dt: f32,
        zone: usize,
        head_eye: Vec3,
        ctrl: &XrControllerState,
        game: &mut Game,
        toolbelt: &mut Toolbelt,
        haptics: &mut HapticQueue,
    ) -> bool {
        let (grip_pressed, _grip_released, trig_pressed, _trig_released) =
            self.sample_buttons(ctrl);
        self.step_timers(dt);
        let Some(grip_xr) = ctrl.grip_pose else {
            return false;
        };
        let grip = pose_of(grip_xr);
        let side = match hand {
            XrHand::Left => -1.0_f32,
            XrHand::Right => 1.0_f32,
        };
        let live_rot = (grip.rotation * grip_to_hand_rotation(side)).normalize();
        self.last_live_glove = Some(Pose3::new(
            grip.position + live_rot * GRIP_PALM_OFFSET,
            live_rot,
        ));
        let aim = ctrl.aim_pose.unwrap_or(grip_xr);
        let state = self.state;

        match state {
            HandState::HoldingFlashlight {
                pickup_from,
                grasp,
                mut pull_t,
                pull_duration,
                mut caught,
                button,
            } => {
                pull_t = (pull_t + dt / pull_duration.max(1e-3)).min(1.0);
                let k = ease_out_cubic(pull_t);
                if !caught && pull_t >= 1.0 {
                    caught = true;
                    haptics.push(hand, 0.45, 0.04, 80.0);
                }
                let target = grasp.item_world_pose(hand, grip, k);
                let pose = Pose3::new(
                    pickup_from.position.lerp(target.position, k),
                    pickup_from.rotation.slerp(target.rotation, k).normalize(),
                );
                toolbelt.set_held_pose(hand, pose);

                let toggle_pressed = (button == GrabButton::Grip && trig_pressed)
                    || (button == GrabButton::Trigger && grip_pressed);
                if toggle_pressed {
                    toolbelt.toggle();
                    haptics.push(hand, 0.35, 0.03, 180.0);
                }
                if !self.button_held(button) {
                    let snapped = toolbelt.release(hand, head_eye);
                    haptics.push(
                        hand,
                        if snapped { 0.45 } else { 0.2 },
                        0.04,
                        if snapped { 80.0 } else { 140.0 },
                    );
                    self.start_release_blend(grasp, k);
                    self.state = HandState::Empty;
                } else {
                    self.state = HandState::HoldingFlashlight {
                        pickup_from,
                        grasp,
                        pull_t,
                        pull_duration,
                        caught,
                        button,
                    };
                }
            }
            HandState::HoldingItem {
                item,
                pickup_from,
                grasp,
                mut pull_t,
                pull_duration,
                mut caught,
                button,
            } => {
                pull_t = (pull_t + dt / pull_duration.max(1e-3)).min(1.0);
                let k = ease_out_cubic(pull_t);
                if !caught && pull_t >= 1.0 {
                    caught = true;
                    haptics.push(hand, 0.45, 0.04, 80.0);
                }
                let target = grasp.item_world_pose(hand, grip, k);
                let pose = Pose3::new(
                    pickup_from.position.lerp(target.position, k),
                    pickup_from.rotation.slerp(target.rotation, k).normalize(),
                );
                game.play_mut().vr_set_held_pose(zone, item, pose);

                if !self.button_held(button) {
                    let snapped_socket = find_matching_socket(zone, item, pose.position, game);
                    let mut cue = None;
                    if let Some(socket) = snapped_socket {
                        let focus = game
                            .world
                            .zone(zone)
                            .and_then(|z| z.zone.gameplay.sockets.get(socket))
                            .map(|s| (s.focus, s.radius.clamp(0.10, 0.30)));
                        let (play, world) = game.split_mut();
                        if play.vr_place(zone, world, item, socket) {
                            haptics.push(hand, 0.55, 0.06, 80.0);
                            cue = focus.map(|(pos, r)| FeedbackCue::success(pos, r));
                        }
                    } else {
                        let (linear, angular) = self.ring.velocity();
                        let (play, world) = game.split_mut();
                        play.vr_release(zone, world, item, pose, linear, angular);
                        haptics.push(hand, 0.2, 0.025, 120.0);
                    }
                    if let Some(c) = cue {
                        self.feedback = c;
                    }
                    self.start_release_blend(grasp, k);
                    self.state = HandState::Empty;
                } else {
                    self.state = HandState::HoldingItem {
                        item,
                        pickup_from,
                        grasp,
                        pull_t,
                        pull_duration,
                        caught,
                        button,
                    };
                }
            }
            HandState::DistanceLock {
                target,
                button,
                elapsed,
                ..
            } => {
                self.state = step_distance_lock(
                    hand,
                    dt,
                    zone,
                    grip,
                    target,
                    button,
                    elapsed,
                    self.button_held(button),
                    &self.ring,
                    game,
                    haptics,
                );
            }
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
            } => {
                let (next, cue) = step_in_flight(
                    hand,
                    dt,
                    zone,
                    grip,
                    payload,
                    start_pos,
                    start_rot,
                    launch_catch_pos,
                    vel0,
                    duration,
                    elapsed,
                    grasp,
                    button,
                    (self.grip_down, self.trigger_down),
                    game,
                    haptics,
                );
                if let Some(c) = cue {
                    self.feedback = c;
                }
                self.state = next;
            }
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
            } => {
                let (next, cue) = step_attached_wheel(
                    hand,
                    dt,
                    zone,
                    grip,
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
                    button,
                    self.button_held(button),
                    game,
                    haptics,
                );
                if let Some(c) = cue {
                    self.feedback = c;
                }
                if !matches!(next, HandState::AttachedWheel { .. }) {
                    self.start_world_release_blend(attached_glove, WHEEL_FINGERS);
                }
                self.state = next;
            }
            HandState::AttachedLever {
                owner,
                pivot,
                axis,
                angle,
                grip_offset,
                last_tick,
                attached_glove,
                button,
                ..
            } => {
                let (next, cue) = step_attached_lever(
                    hand,
                    zone,
                    grip,
                    owner,
                    pivot,
                    axis,
                    angle,
                    grip_offset,
                    last_tick,
                    button,
                    self.button_held(button),
                    game,
                    haptics,
                );
                if let Some(c) = cue {
                    self.feedback = c;
                }
                if !matches!(next, HandState::AttachedLever { .. }) {
                    self.start_world_release_blend(attached_glove, LEVER_FINGERS);
                }
                self.state = next;
            }
            HandState::Empty | HandState::HoverProximity { .. } | HandState::HoverDistance { .. } => {
                let action_btn = if grip_pressed {
                    Some(GrabButton::Grip)
                } else if trig_pressed {
                    Some(GrabButton::Trigger)
                } else {
                    None
                };

                let at_temple = game.goggles_found() && is_at_temple(grip.position, head_eye);
                let was_at_temple = std::mem::replace(&mut self.in_temple_zone, at_temple);
                if at_temple {
                    if !was_at_temple {
                        haptics.push(hand, 0.10, 0.015, 200.0);
                    }
                    let toggled = action_btn.is_some();
                    if toggled {
                        haptics.push(hand, 0.48, 0.045, 105.0);
                    }
                    self.state = HandState::Empty;
                    return toggled;
                }

                if let Some(cue) =
                    check_button_poke(hand, zone, grip, &mut self.poked_toy, game, haptics)
                {
                    self.feedback = cue;
                }

                let prev_target = match state {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => Some(target),
                    _ => None,
                };
                let next_hover = find_hover(hand, zone, grip, aim, game, toolbelt);
                let next_target = match next_hover {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => Some(target),
                    _ => None,
                };
                if next_target.is_some() && next_target != prev_target {
                    haptics.push(hand, 0.14, 0.018, 180.0);
                }

                let already_poked = matches!(
                    next_target,
                    Some(super::VrTarget::Toy(t)) if self.poked_toy == Some(t)
                );
                if let (Some(button), Some(target), false) =
                    (action_btn, next_target, already_poked)
                {
                    let is_distance = matches!(next_hover, HandState::HoverDistance { .. });
                    let (new_state, cue) = activate_target(
                        hand,
                        target,
                        button,
                        is_distance,
                        grip,
                        aim.position,
                        head_eye,
                        zone,
                        game,
                        toolbelt,
                        haptics,
                    );
                    if let Some(c) = cue {
                        self.feedback = c;
                    }
                    self.state = new_state;
                } else {
                    self.state = next_hover;
                }
            }
        }
        false
    }
}

/// Returns `true` when `grip_pos` is raised beside the player's temple or brow (`head_eye`).
pub(super) fn is_at_temple(grip_pos: Vec3, head_eye: Vec3) -> bool {
    grip_pos.y >= head_eye.y + TEMPLE_MIN_DY
        && grip_pos.distance(head_eye) <= TEMPLE_GESTURE_RADIUS
}
