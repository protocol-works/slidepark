//! Two-handed VR interaction state machine: direct proximity grab (`<= 0.34 m`), Half-Life: Alyx
//! style gravity-glove distance lock + wrist-flick parabolic flight, physical hand attachment onto
//! rotary valve wheels and hinged levers, direct push-button pokes, physical throwing from tracked
//! hand velocity, socket snap placement, waist toolbelt flashlight, and Touch Plus haptic cues.

mod attach;
mod feedback;
mod film;
mod flick;
pub mod grasp;
mod hold;
mod hud_sync;
mod lessons;
mod mate;
mod motion;
mod slot;
mod target;

use relic::prelude::*;
use relic_xr::{XrActions, XrHand};
use slidepark::game::Game;
use slidepark::interact::Target;
use slidepark::interact::film::Year;
use slidepark::interact::spec::Pose3;
use slidepark::zones::HOUSE;

use crate::toolbelt::Toolbelt;
pub use grasp::{FingerPose, GraspPose, HandVisualBlend};
use lessons::{Holding, Lesson, Lessons};
use mate::Mate;
pub use film::COVERS;
pub use flick::palm_world_pos;
pub use lessons::Cue;
pub use motion::{HapticPulse, HapticQueue};
pub use slot::HoverHint;
use slot::{HandSlot, PASSED_SECONDS};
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

/// Payload launched by a gravity-glove distance wrist flick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightPayload {
    /// Loose carryable item by index in `Gameplay::items`.
    Item(usize),
    /// Then-and-now goggles waiting on the Observatory desk at the start of Lap 2.
    Goggles,
}

/// Which zone target an attached rotary wheel belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelOwner {
    /// Hold-to-turn wheel fixture (`Gameplay::fixtures[index]`).
    Fixture(usize),
    /// Rotary gauge valve / dial / tap toy (`Gameplay::toys[index]`).
    Toy(usize),
}

/// Which zone target an attached hinged lever belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverOwner {
    /// Puzzle lever / knife switch fixture (`Gameplay::fixtures[index]`).
    Fixture(usize),
    /// Hinged 2-state switch / locker door toy (`Gameplay::toys[index]`).
    Toy {
        /// Toy index in `Gameplay::toys`.
        index: usize,
        /// State (`0` or `1`) at the moment the hand grabbed the handle.
        start_state: u8,
    },
}

/// Explicit per-hand interaction state machine.
#[derive(Clone, Copy, Debug, Default)]
pub enum HandState {
    /// Nothing hovered or held.
    #[default]
    Empty,
    /// Hand palm sphere overlaps an interactive target within direct reach (`<= 0.34 m`).
    HoverProximity {
        /// Target in direct reach.
        target: VrTarget,
    },
    /// Aim ray points at a distant loose graspable item or waiting goggles (`<= 5.5 m`).
    HoverDistance {
        /// Distant graspable target.
        target: VrTarget,
        /// World-space aim hit point for rendering the subtle aim ray.
        hit: Vec3,
    },
    /// Gravity-glove tether locked onto a distant graspable target; waiting for a brisk
    /// backward/upward wrist flick to launch it along a ballistic parabola.
    DistanceLock {
        /// Locked distant target.
        target: VrTarget,
        /// Live world-space centre of the locked target.
        anchor: Vec3,
        /// Which button holds the lock.
        button: GrabButton,
        /// Seconds locked so far (drives subtle golden tether breathing).
        elapsed: f32,
    },
    /// Item launched by a wrist flick, flying along an analytic ballistic parabola under gravity.
    InFlight {
        /// Which item (or goggles) is airborne.
        payload: FlightPayload,
        /// World-space launch position (`t = 0`).
        start_pos: Vec3,
        /// World-space launch orientation (`t = 0`).
        start_rot: Quat,
        /// Catch target position sampled at launch (`t = 0`).
        launch_catch_pos: Vec3,
        /// Initial ballistic velocity `v0` (`m/s`).
        vel0: Vec3,
        /// Total flight duration `T` (`s`).
        duration: f32,
        /// Elapsed flight time (`s`).
        elapsed: f32,
        /// Authored grasp pose mirrored for the catching hand.
        grasp: GraspPose,
        /// Button that initiated the flick.
        button: GrabButton,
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
        /// Float-in duration in seconds.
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
    /// Rendered leather glove is physically locked onto a rotary handwheel, sluice valve, clamp,
    /// or tap rim and turns it 1:1 with the player's real hand rotation around `axis`.
    AttachedWheel {
        /// Which fixture or toy owns this wheel.
        owner: WheelOwner,
        /// World-space wheel hub centre.
        hub: Vec3,
        /// Unit world-space wheel rotation axis.
        axis: Vec3,
        /// Signed `axis` pointing toward the player's hand side of the wheel plane.
        out_to_player: Vec3,
        /// Physical radius from `hub` to the rim centerline (`m`).
        rim_radius: f32,
        /// Signed radians around `axis` per unit of fixture progress or toy state.
        angle_per_unit: f32,
        /// Fixture progress or toy turns at grab start.
        start_unit: f32,
        /// Unit radial vector from `hub` to the initial rim grab point.
        grab_radial: Vec3,
        /// Previous frame's projected hand radial vector.
        prev_radial: Vec3,
        /// Accumulated signed hand rotation around `axis` (`rad`).
        accum_angle: f32,
        /// Seconds attached so far.
        held_seconds: f32,
        /// Last quantized ratchet haptic tick index.
        last_tick: i32,
        /// World-space pose locking the rendered leather glove onto the rotating wheel rim.
        attached_glove: Pose3,
        /// Which button holds the wheel rim.
        button: GrabButton,
    },
    /// Rendered leather glove is physically locked onto a hinged lever, knife switch, or locker
    /// handle and pulls it 1:1 along its travel arc around `axis`.
    AttachedLever {
        /// Which fixture or toy owns this lever.
        owner: LeverOwner,
        /// World-space hinge pivot.
        pivot: Vec3,
        /// Unit world-space hinge rotation axis.
        axis: Vec3,
        /// Signed total sweep angle (`rad`) from `k = 0.0` to `k = 1.0`.
        angle: f32,
        /// World-space vector from `pivot` to the handle grip point at `k = 0.0`.
        grip_offset: Vec3,
        /// Current normalized lever travel (`0.0..=1.0`).
        current_k: f32,
        /// Last quantized detent haptic tick index.
        last_tick: i32,
        /// World-space pose locking the rendered leather glove onto the moving handle grip.
        attached_glove: Pose3,
        /// Which button holds the lever.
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
    /// What the player has learnt of the summer of 1936, and the room and the year they were in.
    lessons: Lessons,
    was_in: Option<(usize, Year)>,
    /// What the prompt and the line under the objective say about the hands.
    told: Told,
}

/// What the HUD says about the player's hands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// The word on the prompt's cap.
    pub cue: Cue,
    /// How something is done that the player has not done yet.
    pub lesson: Option<&'static str>,
}

impl Default for VrHands {
    fn default() -> Self {
        Self {
            left: HandSlot::default(),
            right: HandSlot::default(),
            goggles_toggle_requested: false,
            highlights: Vec::with_capacity(8),
            lessons: Lessons::default(),
            was_in: None,
            told: Told::default(),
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

    /// What the other button of `hand` would use the thing in it on.
    pub fn uses(&self, hand: XrHand) -> Option<Target> {
        self.slot(hand).uses
    }

    /// What the HUD says about the hands.
    pub fn told(&self) -> Told {
        self.told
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
            if let Some(zone) = zone {
                slot.drop_item(zone, game);
            }
            slot.poked_toy = None;
            slot.state = HandState::Empty;
        }
        toolbelt.dock_immediately(eye);
        game.play_mut().vr_set_holding_fixture(None);
        game.play_mut().vr_set_holding_toy(false);
        game.play_mut().vr_set_lever_preview(None);
        game.play_mut().vr_set_goggles_flight_pose(None);
        game.play_mut().vr_set_held(None);
        self.told = Told::default();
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

        for (slot, pose) in [(&mut self.left, left_pose), (&mut self.right, right_pose)] {
            match pose {
                Some(pose) => slot.ring.record(pose, dt),
                None => slot.ring.clear(),
            }
        }

        // Update chest holster yaw & pose first so torch grab checks see this frame's dock pose.
        let head_yaw = game.player().yaw;
        toolbelt.step(dt, head_eye, head_yaw, left_pose, right_pose);

        // What that hand turned in the last frame, this one went along with.
        self.right.turned = 0.0;
        let mate = Mate::of(&self.right, right_pose.is_some());
        if self.left.step(
            XrHand::Left,
            dt,
            zone,
            head_eye,
            &actions_world.left,
            mate,
            game,
            toolbelt,
            &mut haptics,
        ) {
            self.goggles_toggle_requested = true;
        }
        // Both hold something and one has just given its colour to the other: that is done.
        if std::mem::take(&mut self.left.passed) {
            self.right.spent = PASSED_SECONDS;
        }
        self.right.carry_along(&self.left);
        let mate = Mate::of(&self.left, left_pose.is_some());
        if self.right.step(
            XrHand::Right,
            dt,
            zone,
            head_eye,
            &actions_world.right,
            mate,
            game,
            toolbelt,
            &mut haptics,
        ) {
            self.goggles_toggle_requested = true;
        }

        self.left.carry_along(&self.right);
        if std::mem::take(&mut self.right.passed) {
            self.left.spent = PASSED_SECONDS;
        }

        // Sync outline highlights, hold-fixture progress, and VR hand HUD prompts/carried item.
        self.sync_highlights_and_holding(zone, game);
        let holding = self.holding(zone, game);
        game.play_mut().vr_set_held(holding.map(|holds| holds.item));
        self.learn(zone, game);
        self.told = Told {
            cue: self.sync_vr_hud(zone, head_eye, game),
            lesson: self
                .lessons
                .say(zone, holding, game.play().vr_looks_at(), game),
        };
        haptics
    }

    /// A frame in which the hands do nothing: the menu is open, or the player rides. What the
    /// buttons do meanwhile is not meant for them, and how the hands move is no throw.
    pub fn rest(&mut self, actions: &XrActions) {
        for (slot, ctrl) in [(&mut self.left, &actions.left), (&mut self.right, &actions.right)] {
            let _ = slot.sample_buttons(ctrl);
            slot.ring.clear();
        }
    }

    /// What the hands hold. With something in each, it is what goes with the thing the player looks at,
    /// or else what the right one has.
    fn holding(&self, zone: usize, game: &Game) -> Option<Holding> {
        let held = [XrHand::Right, XrHand::Left].map(|hand| match self.state(hand) {
            HandState::HoldingItem { item, button, .. } => Some(Holding { item, button }),
            _ => None,
        });
        let [Some(right), Some(left)] = held else {
            return held.into_iter().flatten().next();
        };
        let ray = Ray::new(game.player().eye(), game.player().look_dir());
        let suits = |held: Holding| game.play().vr_suits(zone, &game.world, held.item, &ray);
        Some(if suits(left) && !suits(right) { left } else { right })
    }

    /// Takes note of what the player has just done for the first time.
    fn learn(&mut self, zone: usize, game: &Game) {
        for hand in [XrHand::Left, XrHand::Right] {
            if let Some(lesson) = self.slot_mut(hand).taught.take() {
                self.lessons.learn(lesson);
            }
        }
        let now = game.play().film(zone).map(|film| (zone, film.year()));
        if let (Some((was, year)), Some((here, shows))) = (self.was_in, now)
            && zone >= HOUSE
            && was == here
            && year != shows
        {
            self.lessons.learn(Lesson::Goggles);
        }
        self.was_in = now;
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
                HandState::DistanceLock {
                    target, elapsed, ..
                } => target_hover_hint(zone, target, head_eye, game).map(|mut h| {
                    h.radius *= 0.96 + 0.08 * (elapsed * 9.0).sin();
                    h.tint = [1.0, 0.88, 0.44];
                    h
                }),
                HandState::HoldingItem { item, .. } => slot.held_hint(zone, item, game),
                _ => None,
            }
        })
    }

    /// Returns active hold-fixture progress (Observatory / Whale / Cistern / Deep End valve wheels)
    /// if either hand is physically turning it.
    pub fn valve_progress(&self, zone: usize, game: &Game) -> Option<ValveProgress> {
        let gameplay = &game.world.zone(zone)?.zone.gameplay;
        for hand in [XrHand::Left, XrHand::Right] {
            if let HandState::AttachedWheel {
                owner: WheelOwner::Fixture(fixture),
                start_unit,
                accum_angle,
                angle_per_unit,
                ..
            } = self.state(hand)
                && let Some(def) = gameplay.fixtures.get(fixture)
            {
                let per = if angle_per_unit.abs() > 1e-3 {
                    angle_per_unit
                } else {
                    1.0
                };
                return Some(ValveProgress {
                    position: def.focus,
                    progress: (start_unit + accum_angle / per).clamp(0.0, 1.0),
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
        let mut holding_toy = false;
        if let Some(loaded) = game.world.zone(zone) {
            let gameplay = &loaded.zone.gameplay;
            for hand in [XrHand::Left, XrHand::Right] {
                match self.state(hand) {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. }
                    | HandState::DistanceLock { target, .. } => match target {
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
                    HandState::AttachedWheel {
                        owner,
                        start_unit,
                        accum_angle,
                        angle_per_unit,
                        ..
                    } => match owner {
                        WheelOwner::Fixture(fixture) => {
                            let per = if angle_per_unit.abs() > 1e-3 {
                                angle_per_unit
                            } else {
                                1.0
                            };
                            holding =
                                Some((fixture, (start_unit + accum_angle / per).clamp(0.0, 1.0)));
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                        WheelOwner::Toy(toy) => {
                            holding_toy = true;
                            if let Some(def) = gameplay.toys.get(toy) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                    },
                    HandState::AttachedLever { owner, .. } => match owner {
                        LeverOwner::Fixture(fixture) => {
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                        LeverOwner::Toy { index, .. } => {
                            if let Some(def) = gameplay.toys.get(index) {
                                self.highlights.extend_from_slice(&def.parts);
                            }
                        }
                    },
                    _ => {}
                }
            }
        }
        game.play_mut().vr_set_holding_fixture(holding);
        game.play_mut().vr_set_holding_toy(holding_toy);
        game.play_mut().vr_set_highlights(&self.highlights);
    }
}

#[cfg(test)]
pub(crate) mod tests;
