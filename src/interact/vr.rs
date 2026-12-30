//! Direct VR hand interaction hooks on [`Play`].
//!
//! Desktop and scripted runs use [`Play::walk`] exclusively. A VR runtime enables
//! [`Play::enable_vr_mode`] and drives per-hand picking, carrying, socket placement, fixture
//! operation, and outlines through these methods while letting [`Play::walk`] keep stepping
//! rigid-body physics, puzzle effects, exit triggers, and HUD/audio state.

mod film;
mod geom;
mod mechanisms;

use relic::prelude::*;

pub use film::{THROWN, VrUsed};
pub use mechanisms::{VrLeverPreview, VrMechanism};

use super::Play;
use super::runtime::{ItemState, Place, ZoneRuntime};
use super::spec::{Pose3, Trigger};
use crate::puzzle::Outcome;
use crate::world::World;

impl Play {
    /// Enables VR hand-driven highlights and fixture progress overrides. Desktop and scripted
    /// sessions never call this and keep gaze-driven highlighting unchanged.
    pub fn enable_vr_mode(&mut self) {
        self.vr_mode = true;
    }

    /// Returns the runtime item states for `zone`, if loaded.
    pub fn vr_items(&self, zone: usize) -> Option<&[ItemState]> {
        self.zones
            .get(zone)
            .and_then(Option::as_ref)
            .map(|rt| rt.items.as_slice())
    }

    /// Whether item `index` in `zone` can be targeted by a VR hand (loose and not flying fast,
    /// or riding on a carrier such as Phase Two's whale).
    pub fn vr_item_is_loose(&self, zone: usize, index: usize) -> bool {
        let Some(rt) = self.zones.get(zone).and_then(Option::as_ref) else {
            return false;
        };
        if rt.flies(index) {
            return false;
        }
        rt.items.get(index).is_some_and(ItemState::lies)
    }

    /// Whether item `index` in `zone` is in a hand.
    pub fn vr_item_is_held(&self, zone: usize, index: usize) -> bool {
        (self.vr_items(zone).and_then(|items| items.get(index))).is_some_and(ItemState::is_held)
    }

    /// Why item `index` in `zone` cannot be taken yet by a player whose eyes are at `eye` (for
    /// example, while riding out of reach under the whale).
    pub fn vr_item_withheld(
        &self,
        zone: usize,
        world: &World,
        index: usize,
        eye: Vec3,
    ) -> Option<&'static str> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let rt = self.zones.get(zone)?.as_ref()?;
        rt.withheld(gameplay, index, eye)
    }

    /// Whether the then-and-now goggles are currently lying in `zone` waiting to be picked up.
    pub fn vr_goggles_waiting(&self, zone: usize, world: &World) -> bool {
        self.signals.waiting()
            && world
                .zone(zone)
                .is_some_and(|loaded| loaded.zone.gameplay.goggles.is_some())
    }

    /// Whether puzzle `step` of `zone` is already completed.
    pub fn vr_is_step_done(&self, zone: usize, step: usize) -> bool {
        self.session.puzzle(zone).is_done(step)
    }

    /// Whether `fixture` of `zone` is there to be used now: a room need not have all of them on every lap.
    pub fn vr_has_fixture(&self, zone: usize, fixture: usize) -> bool {
        (self.zones.get(zone).and_then(Option::as_ref)).is_some_and(|rt| rt.has_fixture(fixture))
    }

    /// Whether `toy` of `zone` is there to be used now: see [`Self::vr_has_fixture`].
    pub fn vr_has_toy(&self, zone: usize, toy: usize) -> bool {
        (self.zones.get(zone).and_then(Option::as_ref)).is_some_and(|rt| rt.has_toy(toy))
    }

    /// Why `step` in `zone` is currently blocked, or `None` if available (or already done).
    pub fn vr_step_blocked(&self, zone: usize, world: &World, step: usize) -> Option<&'static str> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        self.session.puzzle(zone).blocked(&gameplay.puzzle, step)
    }

    /// Current normalized progress (`0.0..=1.0`) of `fixture` in `zone` (retains ratchet teeth on
    /// pawled wheels when released mid-turn).
    pub fn vr_fixture_worked(&self, zone: usize, fixture: usize) -> f32 {
        self.zones
            .get(zone)
            .and_then(Option::as_ref)
            .map_or(0.0, |rt| rt.worked(fixture))
    }

    /// Whether `zone`'s exit(s) are unlocked and ready to ride.
    pub fn vr_can_ride(&self, zone: usize, world: &World) -> bool {
        let Some(loaded) = world.zone(zone) else {
            return false;
        };
        let opening = self
            .zones
            .get(zone)
            .and_then(Option::as_ref)
            .is_some_and(|rt| rt.opening());
        let way = (self.zones.get(zone).and_then(Option::as_ref)).and_then(ZoneRuntime::way);
        way.unwrap_or_else(|| self.session.can_ride(zone, &loaded.zone.gameplay.puzzle))
            && self.bar(&loaded.zone.gameplay).is_none()
            && !opening
    }

    /// Takes loose `item` in `zone` out of rigid-body simulation into a VR hand.
    pub fn vr_pick_up(&mut self, zone: usize, item: usize) -> Option<Pose3> {
        let runtime = self.zones.get_mut(zone)?.as_mut()?;
        runtime.pick_up(item)
    }

    /// Updates the world-space pose of a VR-held `item` in `zone`.
    pub fn vr_set_held_pose(&mut self, zone: usize, item: usize, pose: Pose3) {
        if let Some(state) = self
            .zones
            .get_mut(zone)
            .and_then(Option::as_mut)
            .and_then(|rt| rt.items.get_mut(item))
            && matches!(state.place, Place::Held)
        {
            state.pose = pose;
            state.tracked = true;
        }
    }

    /// Releases a VR-held `item` in `zone` back into rigid-body physics with tracked velocity.
    pub fn vr_release(
        &mut self,
        zone: usize,
        world: &World,
        item: usize,
        pose: Pose3,
        linear: Vec3,
        angular: Vec3,
    ) {
        let assisted = self.vr_throw(zone, world, item, pose, linear);
        let thrown = linear.length() > 1.8;
        let (Some(loaded), Some(runtime)) = (
            world.zone(zone),
            self.zones.get_mut(zone).and_then(Option::as_mut),
        ) else {
            return;
        };
        let linear = assisted.unwrap_or(linear);
        let angular = if thrown {
            loaded
                .zone
                .gameplay
                .items
                .get(item)
                .and_then(|def| super::float::spin(def, pose.rotation))
                .unwrap_or(angular)
        } else {
            angular
        };
        runtime.release(&loaded.zone.gameplay, item, pose, linear, angular);
        if !thrown {
            self.vr_tell_weight(zone, &loaded.zone.gameplay, item);
        }
    }

    /// Places VR-held `item` into `socket` in `zone` if accepted and unblocked. Returns `true`
    /// when the item was seated and its puzzle step completed.
    pub fn vr_place(&mut self, zone: usize, world: &mut World, item: usize, socket: usize) -> bool {
        let Some(loaded) = world.zones.get_mut(zone).and_then(Option::as_mut) else {
            return false;
        };
        let gameplay = &loaded.zone.gameplay;
        let Some(def) = gameplay.sockets.get(socket) else {
            return false;
        };
        let puzzle = self.session.puzzle(zone);
        if !def.accepts.contains(&item)
            || puzzle.is_done(def.step)
            || puzzle.blocked(&gameplay.puzzle, def.step).is_some()
        {
            return false;
        }
        let step = def.step;
        let Some(runtime) = self.zones.get_mut(zone).and_then(Option::as_mut) else {
            return false;
        };
        runtime.place(gameplay, item, socket, &mut loaded.physics);
        self.vr_complete_step(zone, world, step)
    }

    /// Directly commits `progress` (`0.0..=1.0`) onto `fixture` in `zone`'s [`super::runtime::ZoneRuntime`],
    /// preserving intermediate pawl ratchet teeth across VR wrist-reset releases and latching `1.0`
    /// on completion.
    pub fn vr_set_fixture_worked(
        &mut self,
        zone: usize,
        world: &World,
        fixture: usize,
        progress: f32,
    ) {
        let (Some(loaded), Some(runtime)) = (
            world.zone(zone),
            self.zones.get_mut(zone).and_then(Option::as_mut),
        ) else {
            return;
        };
        runtime.set_worked(&loaded.zone.gameplay, fixture, progress);
    }

    /// Completes `fixture`'s puzzle step in `zone` if unblocked. Returns `true` if completed.
    pub fn vr_complete_fixture(&mut self, zone: usize, world: &mut World, fixture: usize) -> bool {
        let Some(loaded) = world.zone(zone) else {
            return false;
        };
        let Some(def) = loaded.zone.gameplay.fixtures.get(fixture) else {
            return false;
        };
        let step = def.step;
        let done = self.vr_complete_step(zone, world, step);
        if done {
            self.vr_set_fixture_worked(zone, world, fixture, 1.0);
        }
        done
    }

    /// Steps `toy` in `zone` to its next state (taps, switches, whistle, hooter, dials) and
    /// completes any dial combination (`Code`) that has come right.
    pub fn vr_use_toy(&mut self, zone: usize, world: &mut World, toy: usize) -> bool {
        let step_to_complete = {
            let (Some(loaded), Some(runtime)) = (
                world.zone(zone),
                self.zones.get_mut(zone).and_then(Option::as_mut),
            ) else {
                return false;
            };
            let gameplay = &loaded.zone.gameplay;
            if toy >= gameplay.toys.len() || !runtime.has_toy(toy) {
                return false;
            }
            runtime.play(gameplay, toy);
            let puzzle = self.session.puzzle(zone);
            runtime.cracked(gameplay, |step| puzzle.is_done(step))
        };
        if let Some(step) = step_to_complete {
            self.vr_complete_step(zone, world, step);
        }
        true
    }

    /// Sets the active VR fixture hold progress (`(fixture_index, 0.0..=1.0)`) for animations
    /// driven by [`Trigger::Holding`].
    pub fn vr_set_holding_fixture(&mut self, holding: Option<(usize, f32)>) {
        self.vr_holding = holding;
    }

    /// Marks whether a VR hand is currently turning a rotary `Toy` dial/wheel so dial combinations
    /// (`Code`) only crack once the wheel is released, matching desktop behavior.
    pub fn vr_set_holding_toy(&mut self, active: bool) {
        self.vr_holding_toy = active;
    }

    /// Replaces the VR-outlined node list in place (zero allocations after first fill).
    pub fn vr_set_highlights(&mut self, nodes: &[NodeId]) {
        self.vr_mode = true;
        self.vr_highlights.clear();
        self.vr_highlights.extend_from_slice(nodes);
    }

    /// Requests starting `exit` (default `0`) of `zone` on the next [`Play::walk`] tick.
    pub fn vr_request_exit(&mut self, exit: usize) {
        self.vr_exit_requested = Some(exit);
    }

    /// Requests picking up the then-and-now goggles on the next [`Play::walk`] tick.
    pub fn vr_request_find_goggles(&mut self) {
        self.vr_found_goggles = true;
    }

    pub(super) fn vr_complete_step(&mut self, zone: usize, world: &mut World, step: usize) -> bool {
        let (Some(loaded), Some(runtime)) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone).and_then(Option::as_mut),
        ) else {
            return false;
        };
        let gameplay = &loaded.zone.gameplay;
        match self.session.complete(zone, &gameplay.puzzle, step) {
            Outcome::Done { solved } => {
                runtime.fire(gameplay, Trigger::Step(step));
                if let Some(toast) = gameplay.puzzle.steps.get(step).map(|s| s.toast)
                    && !toast.is_empty()
                {
                    self.hud.push_toast(toast);
                }
                if solved {
                    runtime.fire(gameplay, Trigger::Solved);
                    runtime.unlock(gameplay);
                    if !gameplay.puzzle.solved_toast.is_empty() {
                        self.hud.push_toast(gameplay.puzzle.solved_toast);
                    }
                }
                true
            }
            Outcome::Blocked(why) => {
                self.hud.push_toast(why);
                false
            }
            Outcome::Nothing => false,
        }
    }

    /// Rebinds `ZoneRuntime` and replays completed [`Session`] puzzle steps, socketed items, and
    /// gate state onto a freshly streamed-in `zone` scene. A room of the film goes on from where it
    /// was when it was unloaded; its state is put aside when `zone` is gone.
    pub fn rebind_streamed_zone(&mut self, zone: usize, world: &mut World) {
        self.vr_highlights.clear();
        if self.zones.len() <= zone {
            self.zones.resize_with(zone + 1, || None);
        }
        let Some(loaded) = world.zones.get_mut(zone).and_then(Option::as_mut) else {
            if let Some(kept) = self.zones[zone].take().and_then(ZoneRuntime::keep) {
                self.kept.push((zone, kept));
            }
            return;
        };
        let gameplay = &loaded.zone.gameplay;
        let mut rt = ZoneRuntime::new(gameplay, &mut loaded.physics);
        let puzzle_state = self.session.puzzle(zone);
        for (socket_idx, socket) in gameplay.sockets.iter().enumerate() {
            if puzzle_state.is_done(socket.step)
                && let Some(&item) = socket.accepts.first()
            {
                rt.place(gameplay, item, socket_idx, &mut loaded.physics);
            }
        }
        for (fix_idx, fix) in gameplay.fixtures.iter().enumerate() {
            if puzzle_state.is_done(fix.step) {
                rt.set_worked(gameplay, fix_idx, 1.0);
            }
        }
        for step in 0..gameplay.puzzle.len() {
            if puzzle_state.is_done(step) {
                rt.fire(gameplay, Trigger::Step(step));
            }
        }
        let solved = puzzle_state.solved(&gameplay.puzzle);
        if solved {
            rt.fire(gameplay, Trigger::Solved);
            rt.open_gate(&mut loaded.physics);
        }
        let (done, story) = (puzzle_state.mask(), self.signals.story);
        if let Some(at) = self.kept.iter().position(|(kept, _)| *kept == zone) {
            let (_, kept) = self.kept.swap_remove(at);
            rt.resume(gameplay, kept, &mut loaded.physics, (done, story));
        } else {
            rt.restore_film(gameplay, done, story);
        }
        if let Some(slot) = self.hud.puzzles.get_mut(zone) {
            let total = gameplay.puzzle.len();
            slot.done = (0..total).filter(|&s| puzzle_state.is_done(s)).count() as u8;
            slot.total = total as u8;
            slot.solved = solved;
        }
        self.signals_synced = false;
        self.zones[zone] = Some(rt);
    }
}
