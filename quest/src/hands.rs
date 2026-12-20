//! Two-handed VR interaction state machine: proximity grab, aim-ray distance grab with
//! spring pull, physical throwing from tracked hand velocity, socket snap placement, fixture
//! operation (instant and hold-to-turn), waist toolbelt flashlight, and Touch Plus haptic cues.

pub mod grasp;
mod motion;
mod target;

use relic::prelude::*;
use relic_xr::{XrActions, XrControllerState, XrHand};
use slidepark::game::Game;
use slidepark::interact::spec::Pose3;

use crate::toolbelt::Toolbelt;
use crate::visuals::gloved_hand::{GRIP_PALM_OFFSET, grip_to_hand_rotation};
pub use grasp::{FingerPose, GraspPose, HandVisualBlend};
use grasp::ease_out_cubic;
pub use motion::{HapticPulse, HapticQueue};
use motion::PoseRing;
use target::{SOCKET_SNAP_MARGIN, activate_target, find_hover, find_matching_socket, pose_of};

/// Seconds for the glove offset & finger pose to relax smoothly back to live tracking on release.
const RELEASE_BLEND_SECONDS: f32 = 0.12;
/// Analog press / release thresholds (with hysteresis).
const PRESS_ON: f32 = 0.62;
const PRESS_OFF: f32 = 0.42;

/// Maximum distance from eye centre (metres) for the temple/brow goggles-toggle gesture.
const TEMPLE_GESTURE_RADIUS: f32 = 0.24;
/// Minimum vertical offset relative to eye centre (metres) for the temple/brow gesture.
const TEMPLE_MIN_DY: f32 = -0.12;

/// What a VR hand can target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VrTarget {
    /// A loose (or carrier-riding) carryable item in the current zone.
    Item(usize),
    /// A fixture to press or hold-operate (valve, sluice lever, hoist lever, knife switch).
    Fixture(usize),
    /// A multi-state world toy (light switch, tap, lifeguard whistle, site hooter, dial).
    Toy(usize),
    /// The then-and-now goggles waiting on the Observatory desk at the start of Lap 2.
    Goggles,
    /// The chest-holstered flashlight.
    Flashlight,
    /// One of the zone's unlocked exits (slide mouth / tram doorway), by index in `Zone::exits`.
    Exit(usize),
}

/// Which controller button initiated a hold so releasing that same button lets go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrabButton {
    /// Side grip (`squeeze`).
    Grip,
    /// Index trigger (`trigger`).
    Trigger,
}

/// Explicit per-hand interaction state machine.
#[derive(Clone, Copy, Debug, Default)]
pub enum HandState {
    /// Nothing hovered or held.
    #[default]
    Empty,
    /// Hand grip sphere overlaps an interactive target.
    HoverProximity {
        /// Target in direct reach.
        target: VrTarget,
    },
    /// Aim ray points at a distant interactive target.
    HoverDistance {
        /// Distant target.
        target: VrTarget,
        /// World-space aim hit point for rendering the ray.
        hit: Vec3,
    },
    /// Holding a loose puzzle/fun item with smooth float-in and authored [`GraspPose`].
    HoldingItem {
        /// Item index in `Gameplay::items`.
        item: usize,
        /// World-space pose of the item at the instant it was grabbed.
        pickup_from: Pose3,
        /// Authored grasp pose mirrored for this hand.
        grasp: GraspPose,
        /// Normalized float-in progress (`0.0 -> 1.0`).
        pull_t: f32,
        /// Float-in duration in seconds (`0.16 s` proximity, `0.24 s` distance).
        pull_duration: f32,
        /// Whether the arrival haptic catch-thump has fired.
        caught: bool,
        /// Which button holds the item.
        button: GrabButton,
    },
    /// Holding the chest-holstered flashlight (trigger toggles beam while held).
    HoldingFlashlight {
        /// World-space pose of the flashlight at the instant it was grabbed.
        pickup_from: Pose3,
        /// Authored flashlight grasp pose mirrored for this hand.
        grasp: GraspPose,
        /// Normalized float-in progress (`0.0 -> 1.0`).
        pull_t: f32,
        /// Float-in duration in seconds.
        pull_duration: f32,
        /// Whether the arrival haptic catch-thump has fired.
        caught: bool,
        /// Which button holds the flashlight.
        button: GrabButton,
    },
    /// Operating a hold-to-turn fixture (Observatory valve).
    OperatingFixture {
        /// Fixture index in `Gameplay::fixtures`.
        fixture: usize,
        /// Seconds held so far.
        held: f32,
        /// Required hold seconds.
        duration: f32,
        /// Last quantized haptic tick index.
        last_tick: u32,
        /// Which button holds the fixture.
        button: GrabButton,
    },
}

/// Release fade-out state so the glove smoothly relaxes back to live controller tracking.
#[derive(Clone, Copy, Debug)]
struct ReleaseBlend {
    from_pos: Vec3,
    from_rot: Quat,
    from_fingers: FingerPose,
    from_weight: f32,
    t: f32,
}

/// Per-hand button hysteresis + state + pose history + smooth visual blend.
#[derive(Clone, Copy, Debug, Default)]
struct HandSlot {
    state: HandState,
    grip_down: bool,
    trigger_down: bool,
    in_temple_zone: bool,
    ring: PoseRing,
    release_blend: Option<ReleaseBlend>,
}

impl HandSlot {
    fn start_release_blend(&mut self, grasp: GraspPose, weight: f32) {
        let w = weight.clamp(0.0, 1.0);
        if w > 0.01 {
            self.release_blend = Some(ReleaseBlend {
                from_pos: grasp.hand_offset_pos * w,
                from_rot: Quat::IDENTITY.slerp(grasp.hand_offset_rot, w),
                from_fingers: grasp.fingers,
                from_weight: w,
                t: 0.0,
            });
        }
    }

    fn step_release_blend(&mut self, dt: f32) {
        if let Some(rb) = &mut self.release_blend {
            rb.t += dt.max(0.0);
            if rb.t >= RELEASE_BLEND_SECONDS {
                self.release_blend = None;
            }
        }
    }

    fn visual_blend(&self) -> HandVisualBlend {
        match self.state {
            HandState::HoldingItem { grasp, pull_t, .. }
            | HandState::HoldingFlashlight { grasp, pull_t, .. } => {
                let k = ease_out_cubic(pull_t);
                HandVisualBlend {
                    hand_offset_pos: grasp.hand_offset_pos * k,
                    hand_offset_rot: Quat::IDENTITY.slerp(grasp.hand_offset_rot, k).normalize(),
                    fingers: Some((grasp.fingers, k)),
                }
            }
            _ => {
                if let Some(rb) = self.release_blend {
                    let rem = 1.0 - ease_out_cubic(rb.t / RELEASE_BLEND_SECONDS);
                    HandVisualBlend {
                        hand_offset_pos: rb.from_pos * rem,
                        hand_offset_rot: Quat::IDENTITY.slerp(rb.from_rot, rem).normalize(),
                        fingers: Some((rb.from_fingers, rb.from_weight * rem)),
                    }
                } else {
                    HandVisualBlend {
                        hand_offset_pos: Vec3::ZERO,
                        hand_offset_rot: Quat::IDENTITY,
                        fingers: None,
                    }
                }
            }
        }
    }
    fn sample_buttons(&mut self, ctrl: &XrControllerState) -> (bool, bool, bool, bool) {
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
}

/// Socket highlight hint for world-space diegetic rings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SocketHint {
    /// World-space socket focus centre.
    pub position: Vec3,
    /// Socket radius.
    pub radius: f32,
    /// Whether a held item is currently within snap range of this socket.
    pub in_snap_range: bool,
}

/// Active hold-fixture progress hint (Observatory valve).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValveProgress {
    /// World-space valve focus centre.
    pub position: Vec3,
    /// Normalized progress `0.0..=1.0`.
    pub progress: f32,
}

/// Two-handed VR interaction controller.
pub struct VrHands {
    left: HandSlot,
    right: HandSlot,
    /// Pending temple/brow gesture toggle for the then-and-now goggles.
    goggles_toggle_requested: bool,
    /// Reusable buffer for outlined nodes (zero per-frame allocations).
    highlights: Vec<NodeId>,
}

impl Default for VrHands {
    fn default() -> Self {
        Self {
            left: HandSlot::default(),
            right: HandSlot::default(),
            goggles_toggle_requested: false,
            highlights: Vec::with_capacity(8),
        }
    }
}

impl VrHands {
    /// Current state of `hand`.
    pub fn state(&self, hand: XrHand) -> HandState {
        match hand {
            XrHand::Left => self.left.state,
            XrHand::Right => self.right.state,
        }
    }

    /// Current smoothly blended visual glove offset and finger curl target for `hand`.
    pub fn visual_blend(&self, hand: XrHand) -> HandVisualBlend {
        self.slot(hand).visual_blend()
    }

    /// Consumes a pending temple/brow gesture request to toggle the then-and-now goggles.
    pub fn take_goggles_toggle(&mut self) -> bool {
        std::mem::take(&mut self.goggles_toggle_requested)
    }

    /// Releases any held items (returning them to physics) and docks the flashlight. Call when
    /// leaving `Mode::Walk` for a slide or tram ride.
    pub fn release_all(&mut self, zone: Option<usize>, game: &mut Game, toolbelt: &mut Toolbelt) {
        let eye = game.player().eye();
        for hand in [XrHand::Left, XrHand::Right] {
            let slot = self.slot_mut(hand);
            if let HandState::HoldingItem { item, .. } = slot.state
                && let Some(z) = zone
                && let Some(pose) = game
                    .play()
                    .vr_items(z)
                    .and_then(|items| items.get(item))
                    .map(|s| s.pose)
            {
                let (play, world) = game.split_mut();
                play.vr_release(z, world, item, pose, Vec3::ZERO, Vec3::ZERO);
            }
            slot.state = HandState::Empty;
        }
        toolbelt.dock_immediately(eye);
        game.play_mut().vr_set_holding_fixture(None);
        self.highlights.clear();
        game.play_mut().vr_set_highlights(&self.highlights);
    }

    /// Advances both hands for one frame while walking in `zone`. Returns haptic pulses to fire.
    pub fn step(
        &mut self,
        dt: f32,
        zone: usize,
        head_eye: Vec3,
        actions_world: &XrActions,
        game: &mut Game,
        toolbelt: &mut Toolbelt,
    ) -> HapticQueue {
        let mut haptics = HapticQueue::default();
        let left_pose = actions_world.left.grip_pose.map(pose_of);
        let right_pose = actions_world.right.grip_pose.map(pose_of);

        if let Some(p) = left_pose {
            self.left.ring.record(p, dt);
        }
        if let Some(p) = right_pose {
            self.right.ring.record(p, dt);
        }

        // Update chest holster yaw & pose first so torch grab checks see this frame's dock pose.
        let head_yaw = game.player().yaw;
        toolbelt.step(dt, head_eye, head_yaw, left_pose, right_pose);

        self.step_hand(
            XrHand::Left,
            dt,
            zone,
            head_eye,
            &actions_world.left,
            game,
            toolbelt,
            &mut haptics,
        );
        self.step_hand(
            XrHand::Right,
            dt,
            zone,
            head_eye,
            &actions_world.right,
            game,
            toolbelt,
            &mut haptics,
        );

        // Sync outline highlights and hold-fixture progress into `Play` (zero allocations).
        self.sync_highlights_and_holding(zone, game);
        haptics
    }

    /// Returns up to 2 matching open sockets for items currently held by either hand.
    pub fn socket_hints(&self, zone: usize, game: &Game) -> [Option<SocketHint>; 2] {
        let mut out = [None; 2];
        let mut count = 0;
        let Some(loaded) = game.world.zone(zone) else {
            return out;
        };
        let gameplay = &loaded.zone.gameplay;
        let Some(items) = game.play().vr_items(zone) else {
            return out;
        };
        for hand in [XrHand::Left, XrHand::Right] {
            if let HandState::HoldingItem { item, .. } = self.state(hand)
                && let Some(item_state) = items.get(item)
            {
                for socket in &gameplay.sockets {
                    if count >= out.len() {
                        break;
                    }
                    if socket.accepts.contains(&item)
                        && !game.play().vr_is_step_done(zone, socket.step)
                        && game
                            .play()
                            .vr_step_blocked(zone, &game.world, socket.step)
                            .is_none()
                    {
                        let dist = item_state.pose.position.distance(socket.focus);
                        out[count] = Some(SocketHint {
                            position: socket.focus,
                            radius: socket.radius,
                            in_snap_range: dist <= socket.radius + SOCKET_SNAP_MARGIN,
                        });
                        count += 1;
                    }
                }
            }
        }
        out
    }

    /// Returns active hold-fixture progress (Observatory valve) if either hand is turning it.
    pub fn valve_progress(&self, zone: usize, game: &Game) -> Option<ValveProgress> {
        let gameplay = &game.world.zone(zone)?.zone.gameplay;
        for hand in [XrHand::Left, XrHand::Right] {
            if let HandState::OperatingFixture {
                fixture,
                held,
                duration,
                ..
            } = self.state(hand)
                && let Some(def) = gameplay.fixtures.get(fixture)
            {
                return Some(ValveProgress {
                    position: def.focus,
                    progress: (held / duration.max(1e-3)).clamp(0.0, 1.0),
                });
            }
        }
        None
    }

    fn slot(&self, hand: XrHand) -> &HandSlot {
        match hand {
            XrHand::Left => &self.left,
            XrHand::Right => &self.right,
        }
    }

    fn slot_mut(&mut self, hand: XrHand) -> &mut HandSlot {
        match hand {
            XrHand::Left => &mut self.left,
            XrHand::Right => &mut self.right,
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "per-hand step borrows zone gameplay, toolbelt, and haptic queue explicitly"
    )]
    fn step_hand(
        &mut self,
        hand: XrHand,
        dt: f32,
        zone: usize,
        head_eye: Vec3,
        ctrl: &XrControllerState,
        game: &mut Game,
        toolbelt: &mut Toolbelt,
        haptics: &mut HapticQueue,
    ) {
        let (grip_pressed, _grip_released, trig_pressed, _trig_released) =
            self.slot_mut(hand).sample_buttons(ctrl);
        self.slot_mut(hand).step_release_blend(dt);
        let Some(grip_xr) = ctrl.grip_pose else {
            return;
        };
        let grip = pose_of(grip_xr);
        let aim = ctrl.aim_pose.unwrap_or(grip_xr);
        let state = self.slot(hand).state;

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
                let target = target_item_world_pose(hand, grip, grasp, k);
                let pose = Pose3::new(
                    pickup_from.position.lerp(target.position, k),
                    pickup_from.rotation.slerp(target.rotation, k).normalize(),
                );
                toolbelt.set_held_pose(hand, pose);

                if trig_pressed && button == GrabButton::Grip {
                    toolbelt.toggle();
                    haptics.push(hand, 0.35, 0.03, 180.0);
                }
                if !self.slot(hand).button_held(button) {
                    let snapped = toolbelt.release(hand, head_eye);
                    haptics.push(
                        hand,
                        if snapped { 0.45 } else { 0.2 },
                        0.04,
                        if snapped { 80.0 } else { 140.0 },
                    );
                    let slot = self.slot_mut(hand);
                    slot.start_release_blend(grasp, k);
                    slot.state = HandState::Empty;
                } else {
                    self.slot_mut(hand).state = HandState::HoldingFlashlight {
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
                let target = target_item_world_pose(hand, grip, grasp, k);
                let pose = Pose3::new(
                    pickup_from.position.lerp(target.position, k),
                    pickup_from.rotation.slerp(target.rotation, k).normalize(),
                );
                game.play_mut().vr_set_held_pose(zone, item, pose);

                if !self.slot(hand).button_held(button) {
                    let snapped_socket = find_matching_socket(zone, item, pose.position, game);
                    if let Some(socket) = snapped_socket {
                        let (play, world) = game.split_mut();
                        if play.vr_place(zone, world, item, socket) {
                            haptics.push(hand, 0.55, 0.06, 80.0);
                        }
                    } else {
                        let (linear, angular) = self.slot(hand).ring.velocity();
                        let (play, world) = game.split_mut();
                        play.vr_release(zone, world, item, pose, linear, angular);
                        haptics.push(hand, 0.2, 0.025, 120.0);
                    }
                    let slot = self.slot_mut(hand);
                    slot.start_release_blend(grasp, k);
                    slot.state = HandState::Empty;
                } else {
                    self.slot_mut(hand).state = HandState::HoldingItem {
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
            HandState::OperatingFixture {
                fixture,
                mut held,
                duration,
                mut last_tick,
                button,
            } => {
                let still_in_range = game
                    .world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
                    .is_some_and(|def| grip.position.distance(def.focus) <= def.radius + 0.65);
                if !self.slot(hand).button_held(button) || !still_in_range {
                    self.slot_mut(hand).state = HandState::Empty;
                } else {
                    held += dt;
                    let tick = ((held / duration.max(1e-3)) * 8.0) as u32;
                    if tick > last_tick {
                        last_tick = tick;
                        haptics.push(hand, 0.22, 0.025, 110.0);
                    }
                    if held >= duration {
                        let (play, world) = game.split_mut();
                        if play.vr_complete_fixture(zone, world, fixture) {
                            haptics.push(hand, 0.65, 0.08, 75.0);
                        }
                        self.slot_mut(hand).state = HandState::Empty;
                    } else {
                        self.slot_mut(hand).state = HandState::OperatingFixture {
                            fixture,
                            held,
                            duration,
                            last_tick,
                            button,
                        };
                    }
                }
            }
            HandState::Empty | HandState::HoverProximity { .. } | HandState::HoverDistance { .. } => {
                let action_btn = if grip_pressed {
                    Some(GrabButton::Grip)
                } else if trig_pressed {
                    Some(GrabButton::Trigger)
                } else {
                    None
                };

                // Physical VR Goggles gesture: once the then-and-now goggles are worn, raising an
                // empty gloved hand to either temple/brow gives a subtle tactile frame-touch cue
                // and clicking Grip/Trigger pulls the 1988 goggles down or flips them back up.
                let at_temple = game.goggles_found() && is_at_temple(grip.position, head_eye);
                let was_at_temple = std::mem::replace(&mut self.slot_mut(hand).in_temple_zone, at_temple);
                if at_temple {
                    if !was_at_temple {
                        haptics.push(hand, 0.10, 0.015, 200.0);
                    }
                    if action_btn.is_some() {
                        self.goggles_toggle_requested = true;
                        haptics.push(hand, 0.48, 0.045, 105.0);
                    }
                    self.slot_mut(hand).state = HandState::Empty;
                    return;
                }

                let prev_target = match state {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => Some(target),
                    _ => None,
                };
                let next_hover = find_hover(zone, grip, aim, game, toolbelt);
                let next_target = match next_hover {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => Some(target),
                    _ => None,
                };
                if next_target.is_some() && next_target != prev_target {
                    haptics.push(hand, 0.14, 0.018, 180.0);
                }

                if let (Some(button), Some(target)) = (action_btn, next_target) {
                    let is_distance = matches!(next_hover, HandState::HoverDistance { .. });
                    let new_state = activate_target(
                        hand,
                        target,
                        button,
                        is_distance,
                        grip,
                        head_eye,
                        zone,
                        game,
                        toolbelt,
                        haptics,
                    );
                    self.slot_mut(hand).state = new_state;
                } else {
                    self.slot_mut(hand).state = next_hover;
                }
            }
        }
    }

    fn sync_highlights_and_holding(&mut self, zone: usize, game: &mut Game) {
        self.highlights.clear();
        let mut holding = None;
        if let Some(loaded) = game.world.zone(zone) {
            let gameplay = &loaded.zone.gameplay;
            for hand in [XrHand::Left, XrHand::Right] {
                match self.state(hand) {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => match target {
                        VrTarget::Item(i) => {
                            if let Some(def) = gameplay.items.get(i) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                        VrTarget::Fixture(f) => {
                            if let Some(def) = gameplay.fixtures.get(f) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                        VrTarget::Toy(t) => {
                            if let Some(def) = gameplay.toys.get(t) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                        VrTarget::Goggles => {
                            if let Some(found) = &gameplay.goggles {
                                self.highlights.extend_from_slice(&found.parts);
                            }
                        }
                        VrTarget::Flashlight | VrTarget::Exit(_) => {}
                    },
                    HandState::OperatingFixture {
                        fixture,
                        held,
                        duration,
                        ..
                    } => {
                        holding = Some((fixture, (held / duration.max(1e-3)).clamp(0.0, 1.0)));
                        if let Some(def) = gameplay.fixtures.get(fixture) {
                            self.highlights.extend_from_slice(&def.parts);
                        }
                    }
                    _ => {}
                }
            }
        }
        game.play_mut().vr_set_holding_fixture(holding);
        game.play_mut().vr_set_highlights(&self.highlights);
    }
}

/// Returns `true` when `grip_pos` is raised beside the player's temple or brow (`head_eye`).
fn is_at_temple(grip_pos: Vec3, head_eye: Vec3) -> bool {
    grip_pos.y >= head_eye.y + TEMPLE_MIN_DY
        && grip_pos.distance(head_eye) <= TEMPLE_GESTURE_RADIUS
}

/// Computes the world-space pose of an object seated in `hand`'s gloved palm at blend factor `k`.
fn target_item_world_pose(hand: XrHand, grip: Pose3, grasp: GraspPose, k: f32) -> Pose3 {
    let side = match hand {
        XrHand::Left => -1.0_f32,
        XrHand::Right => 1.0_f32,
    };
    let hand_offset_rot = Quat::IDENTITY.slerp(grasp.hand_offset_rot, k);
    let hand_rot = (grip.rotation * grip_to_hand_rotation(side) * hand_offset_rot).normalize();
    let hand_pos = grip.position + hand_rot * (GRIP_PALM_OFFSET + grasp.hand_offset_pos * k);
    Pose3::new(
        hand_pos + hand_rot * grasp.item_pos,
        (hand_rot * grasp.item_rot).normalize(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_ring_estimates_throw_velocity() {
        let mut ring = PoseRing::default();
        for i in 0..6 {
            let p = Vec3::new(0.0, 1.0, -0.05 * i as f32);
            ring.record(Pose3::new(p, Quat::IDENTITY), 1.0 / 60.0);
        }
        let (lin, ang) = ring.velocity();
        assert!((lin.z + 3.0).abs() < 0.05, "expected -3 m/s, got {lin:?}");
        assert!(ang.length() < 1e-3);
    }

    #[test]
    fn temple_gesture_zone_detects_hand_near_brow_and_rejects_chest_or_reach() {
        let eye = Vec3::new(0.0, 1.65, 0.0);
        assert!(is_at_temple(Vec3::new(0.14, 1.64, -0.04), eye));
        assert!(is_at_temple(Vec3::new(-0.14, 1.60, -0.04), eye));
        // Chest flashlight holster (-0.25 m Y) must never collide with the temple gesture.
        assert!(!is_at_temple(Vec3::new(-0.14, 1.40, -0.17), eye));
        // Outstretched hand (> 0.24 m) must never trigger the temple gesture.
        assert!(!is_at_temple(Vec3::new(0.0, 1.65, -0.35), eye));
    }
}
