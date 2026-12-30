//! The film set of 1936 under a hand in VR.
//!
//! A thing in a hand does nothing by touching something: the player says so with the other button
//! of that hand. What it would do is looked for here, by the same rules as for the reticle.

use relic::prelude::*;

use super::super::aim::{self, Target};
use super::super::carry::{Grip, Hands, HoldView, REACH};
use super::super::film::state::Taker;
use super::super::filming::{self, refusal, work};
use super::super::runtime::ZoneRuntime;
use super::super::spec::{Gameplay, Pose3};
use super::super::{Play, float};
use crate::hud_state::Prompt;
use crate::puzzle::PuzzleState;
use crate::world::World;

/// How near a held thing has to come to another to touch it, from surface to surface, in metres.
const TOUCHES: f32 = 0.06;
/// A thing let go of more slowly than this is put down, not thrown, in metres per second.
pub const THROWN: f32 = 1.8;
/// How far beside and how far above or below a mark a throw may go and still be meant for it,
/// in radians.
const MEANT: (f32, f32) = (0.42, 0.8);
/// How far away something to throw at may be.
const THROW_REACH: f32 = 13.0;

/// What came of using a held thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VrUsed {
    /// Nothing, and the player has been told why.
    Refused,
    /// Colour went across. It is still in the hand.
    Coloured,
    /// It has been put there, and the hand is empty.
    Left,
    /// It has changed places with its double, and this item is in the hand now.
    Became(usize),
}

impl Play {
    /// Says which item of the room the hands hold, so that what the player looks at is named by
    /// what can be done to it.
    pub fn vr_set_held(&mut self, held: Option<usize>) {
        self.vr_held = held;
    }

    /// What the player looks at.
    pub fn vr_looks_at(&self) -> Target {
        self.target
    }

    /// The hands as the reticle has to see them, if they hold something in VR.
    pub(in crate::interact) fn vr_hands(
        held: Option<usize>,
        runtime: &ZoneRuntime,
    ) -> Option<Hands> {
        let item = held?;
        let state = runtime.items.get(item).filter(|state| state.is_held())?;
        let grip = Grip::take(state.pose);
        Some(Hands::Carrying { item, grip })
    }

    /// What the held item `held` would be used on: what it touches, or else what the hand points
    /// at along `ray`, as far from the eyes at `eye` as a reticle reaches.
    pub fn vr_use_target(
        &self,
        zone: usize,
        world: &World,
        held: usize,
        eye: Vec3,
        ray: &Ray,
    ) -> Option<Target> {
        let loaded = world.zone(zone)?;
        let gameplay = &loaded.zone.gameplay;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let puzzle = self.session.puzzle(zone);
        let in_reach = |target: &Target| {
            let arm = match target {
                Target::Cradle(_) => aim::arm(gameplay, runtime).0,
                _ => REACH,
            };
            focus(runtime, gameplay, *target).is_some_and(|(at, r)| at.distance(eye) - r <= arm)
        };
        let touched = touched(runtime, gameplay, puzzle, held).filter(in_reach);
        touched.or_else(|| {
            let pointed = self.vr_pointed(zone, world, held, ray)?;
            let used = matches!(
                pointed,
                Target::Item(_) | Target::Spot(_) | Target::Cradle(_)
            );
            used.then_some(pointed).filter(in_reach)
        })
    }

    /// The double in the picture that the held item `held` stands before, seen from `eye`, whether
    /// the two would change places or not.
    pub fn vr_double(&self, zone: usize, world: &World, held: usize, eye: Vec3) -> Option<Target> {
        let runtime = self.zones.get(zone)?.as_ref()?;
        let at = runtime.items.get(held)?.pose.position;
        let ray = Ray::new(eye, at - eye);
        self.vr_pointed(zone, world, held, &ray)
            .filter(|target| matches!(target, Target::Swap(_)))
    }

    /// What a reticle along `ray` would be on, for somebody who holds `held`.
    fn vr_pointed(&self, zone: usize, world: &World, held: usize, ray: &Ray) -> Option<Target> {
        let loaded = world.zone(zone)?;
        let gameplay = &loaded.zone.gameplay;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let puzzle = self.session.puzzle(zone);
        let view = HoldView {
            eye: ray.origin,
            dir: ray.dir,
            yaw: 0.0,
            stance: Quat::IDENTITY,
            velocity: Vec3::ZERO,
        };
        Some(aim::aim(
            &view,
            gameplay,
            runtime,
            &Self::vr_hands(Some(held), runtime)?,
            &loaded.physics,
            &[],
            |_| false,
            false,
            false,
            |step| puzzle.is_done(step),
            |step| puzzle.blocked(&gameplay.puzzle, step).is_none(),
        ))
    }

    /// Whether the held item `held` is what goes with whatever somebody looks at along `ray`.
    pub fn vr_suits(&self, zone: usize, world: &World, held: usize, ray: &Ray) -> bool {
        let meant = |target: &Target| {
            matches!(
                target,
                Target::Item(_)
                    | Target::Socket(_)
                    | Target::Mark(_)
                    | Target::Spot(_)
                    | Target::Cradle(_)
                    | Target::Swap(_)
            )
        };
        self.vr_pointed(zone, world, held, ray)
            .filter(meant)
            .and_then(|target| self.vr_prompt(zone, world, target, held))
            .is_some_and(|prompt| prompt.available)
    }

    /// Where `target` is, and how large.
    pub fn vr_focus(&self, zone: usize, world: &World, target: Target) -> Option<(Vec3, f32)> {
        let runtime = self.zones.get(zone)?.as_ref()?;
        focus(runtime, &world.zone(zone)?.zone.gameplay, target)
    }

    /// What the HUD says about using the held item `held` on `target`.
    pub fn vr_prompt(
        &self,
        zone: usize,
        world: &World,
        target: Target,
        held: usize,
    ) -> Option<Prompt> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let film = runtime.film.as_ref()?;
        let puzzle = self.session.puzzle(zone);
        let mut prompt = aim::prompt(
            target,
            gameplay,
            &Self::vr_hands(Some(held), runtime)?,
            film.has_colour(held),
            film.year(),
            false,
            "",
            |step| puzzle.blocked(&gameplay.puzzle, step),
            |_| None,
            |fixture| runtime.worked(fixture),
            |target, held| match target {
                Target::Spot(spot) => refusal(runtime, gameplay, puzzle, spot, held),
                Target::Swap(swap) => filming::mismatch(runtime, gameplay, puzzle, swap, held),
                _ => None,
            },
        )?;
        if prompt.available {
            prompt.reason = filming::about(runtime, target);
        }
        prompt.object = gameplay.called(prompt.object, self.signals.then);
        Some(prompt)
    }

    /// Uses the held item `held` on `target`.
    pub fn vr_use(
        &mut self,
        zone: usize,
        world: &mut World,
        target: Target,
        held: usize,
    ) -> Option<VrUsed> {
        let puzzle = self.session.puzzle(zone);
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let runtime = self.zones.get_mut(zone)?.as_mut()?;
        let done = work(runtime, gameplay, puzzle, target, held);
        if let Some(Some(other)) = done.holds
            && let Some(at) = runtime.items.get(other).map(|state| state.pose.position)
        {
            runtime.call_out("lookalikes-cut", at, 0.8);
        }
        if let Some(step) = done.step {
            self.vr_complete_step(zone, world, step);
        }
        if let Some(why) = done.why {
            self.hud.push_toast(why);
        }
        Some(match (done.why, done.holds) {
            (Some(_), _) => VrUsed::Refused,
            (None, None) => VrUsed::Coloured,
            (None, Some(None)) => VrUsed::Left,
            (None, Some(Some(other))) => VrUsed::Became(other),
        })
    }

    /// The cradle that takes the held item `held` where it is let go of, if it is in one.
    pub fn vr_cradle(&self, zone: usize, world: &World, held: usize) -> Option<Target> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let at = runtime.items.get(held)?.pose.position;
        nearest_cradle(runtime, gameplay, held, at, 0.0).map(|(_, target)| target)
    }

    /// Says once why a thing without its colour that was let go of does not come down.
    pub(super) fn vr_tell_weight(&mut self, zone: usize, gameplay: &Gameplay, item: usize) {
        let settles = gameplay.film.as_ref().is_some_and(|set| set.settles);
        let real = (self.zones.get(zone).and_then(Option::as_ref))
            .is_none_or(|runtime| runtime.is_real(item));
        if !(self.told_weight || settles || real) {
            self.told_weight = true;
            self.hud.push_toast(filming::WEIGHTLESS);
        }
    }

    /// The velocity of a thing thrown from `pose` with `linear`: in the rooms of the film the arm
    /// finds the arc to a mark it was roughly thrown at, as it does with the mouse.
    pub(super) fn vr_throw(
        &self,
        zone: usize,
        world: &World,
        item: usize,
        pose: Pose3,
        linear: Vec3,
    ) -> Option<Vec3> {
        let loaded = world.zone(zone)?;
        let gameplay = &loaded.zone.gameplay;
        let film = self.zones.get(zone)?.as_ref()?.film.as_ref()?;
        let fall = self
            .zones
            .get(zone)?
            .as_ref()?
            .falls(item, gameplay.items.get(item)?);
        if linear.length() < THROWN {
            return None;
        }
        let puzzle = self.session.puzzle(zone);
        let from = pose.position;
        let (yaw, pitch) = angles(linear);
        (gameplay.marks.iter().enumerate())
            .filter(|(index, mark)| {
                let early = film.acts.early & 1_u32.checked_shl(*index as u32).unwrap_or(0) != 0;
                let ready = |step| puzzle.blocked(&gameplay.puzzle, step).is_none();
                !early && mark.step.is_none_or(ready)
            })
            .filter_map(|(_, mark)| {
                let to = mark.centre - from;
                let distance = to.length();
                let wide = (mark.radius / distance.max(0.1)).atan();
                let (to_yaw, to_pitch) = angles(to);
                let off = (crate::script::wrap_angle(yaw - to_yaw).abs() - wide).max(0.0);
                let meant = off < MEANT.0 && (pitch - to_pitch).abs() < MEANT.1 + wide;
                let clear = distance - mark.radius - 0.05;
                let seen = clear <= 0.0
                    || (loaded.physics)
                        .raycast(&Ray::new(from, to), clear, None)
                        .is_none();
                (meant && seen && distance - mark.radius < THROW_REACH).then_some((off, mark))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, mark)| float::lob(from, mark.centre, fall))
    }
}

/// Heading and height of a direction, in radians.
fn angles(way: Vec3) -> (f32, f32) {
    let flat = Vec2::new(way.x, way.z).length();
    ((-way.x).atan2(-way.z), way.y.atan2(flat.max(1e-4)))
}

/// Where cradle `index` is now, which starts at `focus`: some are hands of somebody who moves.
fn cradle_at(runtime: &ZoneRuntime, index: usize, focus: Vec3) -> Vec3 {
    let film = runtime.film.as_ref();
    film.and_then(|film| film.acts.hand(index))
        .map_or(focus, |hand| hand.at)
}

/// Where `target` is, and how large.
fn focus(runtime: &ZoneRuntime, gameplay: &Gameplay, target: Target) -> Option<(Vec3, f32)> {
    let set = gameplay.film.as_ref()?;
    match target {
        Target::Item(index) => {
            let radius = gameplay.items.get(index)?.half.length().max(0.1);
            Some((runtime.items.get(index)?.pose.position, radius))
        }
        Target::Spot(index) => set.spots.get(index).map(|s| (s.focus, s.radius)),
        Target::Cradle(index) => {
            let cradle = set.cradles.get(index)?;
            Some((cradle_at(runtime, index, cradle.focus), cradle.radius))
        }
        Target::Swap(index) => set.swaps.get(index).map(|s| (s.centre, s.radius)),
        _ => None,
    }
}

/// What of the film set the held item `held` touches and could be used on, the nearest first.
fn touched(
    runtime: &ZoneRuntime,
    gameplay: &Gameplay,
    puzzle: PuzzleState,
    held: usize,
) -> Option<Target> {
    let set = gameplay.film.as_ref()?;
    let film = runtime.film.as_ref()?;
    let at = runtime.items.get(held)?.pose.position;
    let own = gameplay.items.get(held)?.half.abs().max_element();
    let items = (runtime.items.iter().zip(&gameplay.items).enumerate())
        .filter(|(index, (state, _))| {
            let there = state.lies() || state.is_held();
            *index != held && there && film.passes(held, Taker::Item(*index))
        })
        .map(|(index, (state, item))| {
            let gap = state.pose.position.distance(at) - item.half.abs().max_element();
            (gap, Target::Item(index))
        });
    let spots = (set.spots.iter().enumerate())
        .filter(|(index, _)| {
            film.passes(held, Taker::Spot(*index))
                && refusal(runtime, gameplay, puzzle, *index, held).is_none()
        })
        .map(|(index, spot)| (spot.focus.distance(at) - spot.radius, Target::Spot(index)));
    items
        .chain(spots)
        .chain(nearest_cradle(runtime, gameplay, held, at, own + TOUCHES))
        .filter(|(gap, _)| *gap < own + TOUCHES)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, target)| target)
}

/// The empty cradle of the year on show that takes `held` within `reach` of `at`, and how far off
/// its edge is.
fn nearest_cradle(
    runtime: &ZoneRuntime,
    gameplay: &Gameplay,
    held: usize,
    at: Vec3,
    reach: f32,
) -> Option<(f32, Target)> {
    let film = runtime.film.as_ref()?;
    (gameplay.film.as_ref()?.cradles.iter().enumerate())
        .filter(|(index, cradle)| {
            cradle.year == film.year() && cradle.takes(held) && film.cradled(*index).is_none()
        })
        .map(|(index, cradle)| {
            let gap = cradle_at(runtime, index, cradle.focus).distance(at) - cradle.radius;
            (gap, Target::Cradle(index))
        })
        .filter(|(gap, _)| *gap < reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
}
