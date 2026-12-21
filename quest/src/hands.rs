//! Two-handed VR interaction state machine: proximity grab, aim-ray distance grab with
//! spring pull, physical throwing from tracked hand velocity, socket snap placement, fixture
//! operation (instant and hold-to-turn), waist toolbelt flashlight, and Touch Plus haptic cues.

pub mod grasp;
mod hud_sync;
mod motion;
mod slot;
mod target;

use relic::prelude::*;
use relic_xr::{XrActions, XrHand};
use slidepark::game::Game;
use slidepark::interact::spec::Pose3;

use crate::toolbelt::Toolbelt;
pub use grasp::{FingerPose, GraspPose, HandVisualBlend};
pub use motion::{HapticPulse, HapticQueue};
pub use slot::HoverHint;
use slot::HandSlot;
use target::{SOCKET_SNAP_MARGIN, pose_of, target_hover_hint};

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

        if self.left.step(
            XrHand::Left,
            dt,
            zone,
            head_eye,
            &actions_world.left,
            game,
            toolbelt,
            &mut haptics,
        ) {
            self.goggles_toggle_requested = true;
        }
        if self.right.step(
            XrHand::Right,
            dt,
            zone,
            head_eye,
            &actions_world.right,
            game,
            toolbelt,
            &mut haptics,
        ) {
            self.goggles_toggle_requested = true;
        }

        // Sync outline highlights, hold-fixture progress, and VR hand HUD prompts/carried item.
        self.sync_highlights_and_holding(zone, game);
        self.sync_vr_hud(zone, head_eye, game);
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

    /// Returns per-hand diegetic hover/feedback halo rings for `Finish::Direct` where screen-space
    /// `EffectComposer` outlines and 2D HUD toasts do not run.
    pub fn hover_hints(&self, zone: usize, head_eye: Vec3, game: &Game) -> [Option<HoverHint>; 2] {
        [XrHand::Left, XrHand::Right].map(|hand| {
            let slot = self.slot(hand);
            if let Some(flash) = slot.feedback.hint() {
                return Some(flash);
            }
            match slot.state {
                HandState::HoverProximity { target }
                | HandState::HoverDistance { target, .. } => {
                    target_hover_hint(zone, target, head_eye, game)
                }
                _ => None,
            }
        })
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

#[cfg(test)]
mod tests {
    use super::motion::PoseRing;
    use super::slot::{FeedbackCue, HandSlot, is_at_temple};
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
}
