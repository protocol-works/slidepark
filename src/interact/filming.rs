//! What the player's hands do on the film set of 1936, with the mouse and in VR alike.

use relic::prelude::*;

use super::Play;
use super::aim::{ONLY_THEN, Target};
use super::carry::HoldView;
use super::film::state::{Taker, Unlike};
use super::film::{Cue, Leak, MOST_LEAKS, Remark, Year};
use super::runtime::ZoneRuntime;
use super::spec::Gameplay;
use crate::hud_state::Prompt;
use crate::puzzle::PuzzleState;
use crate::world::World;

/// What came of using a thing on the film set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Done {
    /// The puzzle step it completes.
    pub step: Option<usize>,
    /// The item that is in the hand now, if that has changed; `Some(None)` is an empty hand.
    pub holds: Option<Option<usize>>,
    /// Why nothing happened.
    pub why: Option<&'static str>,
}

/// Why a grey thing that was let go of does not come down.
pub(super) const WEIGHTLESS: &str = "Without its colour it weighs nothing";

/// Why nothing happens.
const PLAIN: &str = "Its colour is gone. Today gives it back";
const TOO_BRIGHT: &str = "The colour gives it away. Leave that somewhere first";
const NOT_ALIKE: &str = "They look nothing alike";

/// Seconds it takes to hold something up to its double, and to look at it for a moment.
const COVERS: f32 = 0.62;
/// How near and how far from the eye it is held.
const ARM: (f32, f32) = (0.55, 1.6);
/// What is held up looks a little larger than its double.
const HIDES: f32 = 0.94;
/// Share of the way to the double at which it is held at most.
const BEFORE: f32 = 0.68;
/// How far one may look away from the middle of the double meanwhile, in radians, or else beside it.
const LOOKS_AWAY: f32 = 0.7;

/// What comes of holding an item up for one more tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Cover {
    /// It is on its way: here, and so many metres from the eye.
    Rises(Vec3, f32),
    /// It covers its double.
    Covers,
    /// The player looks elsewhere, or there is nothing left to cover.
    Lowered,
}

/// How it goes with the held item `held`, of the half extents `half`, held up to swap `index` for
/// `t` seconds.
pub(super) fn cover(
    runtime: &ZoneRuntime,
    gameplay: &Gameplay,
    (index, held): (usize, usize),
    half: Vec3,
    view: &HoldView,
    t: f32,
) -> Cover {
    let set = gameplay.film.as_ref();
    let Some(swap) = set.and_then(|set| set.swaps.get(index)) else {
        return Cover::Lowered;
    };
    let alike = set.zip(runtime.film.as_ref()).is_some_and(|(set, film)| {
        film.year() == Year::Film && film.unlike(set, index, held).is_none()
    });
    let to = swap.centre - view.eye;
    let distance = to.length();
    // Close to something large one may look at its edge, and that is far from its middle.
    let along = to.dot(view.dir);
    let beside = (to - view.dir * along).length();
    let on_it = along > 0.0 && beside <= swap.radius + 0.03 * distance;
    let away = !on_it && to.angle_between(view.dir) > LOOKS_AWAY;
    if !alike || distance > swap.reach + swap.radius || away {
        return Cover::Lowered;
    }
    if t >= COVERS {
        return Cover::Covers;
    }
    // As far off as makes it hide the other, as far as the arm goes, and well before it.
    let hides = HIDES * distance * half.max_element() / swap.size.max(1e-3);
    let out = hides.clamp(ARM.0, ARM.1).min(BEFORE * distance);
    Cover::Rises(swap.centre, out)
}

/// Uses the held item `held` on `target`.
pub(super) fn work(
    runtime: &mut ZoneRuntime,
    gameplay: &Gameplay,
    puzzle: PuzzleState,
    target: Target,
    held: usize,
) -> Done {
    let mut done = Done::default();
    let Some(set) = &gameplay.film else {
        return done;
    };
    match target {
        Target::Item(item) => {
            if runtime.pass_colour(held, Taker::Item(item)).is_none() {
                done.why = Some(ONLY_THEN);
            }
        }
        Target::Spot(index) => {
            let Some(spot) = set.spots.get(index) else {
                return done;
            };
            if let Some(why) = refusal(runtime, gameplay, puzzle, index, held) {
                done.why = Some(why);
            } else if runtime.pass_colour(held, Taker::Spot(index)) == Some(true) {
                done.step = spot.step;
            }
        }
        Target::Cradle(index) => {
            if runtime.cradle(gameplay, index, held) {
                done.holds = Some(None);
            } else {
                let now = (runtime.film.as_ref()).map_or(Year::Today, |f| f.year());
                let cradle = set.cradles.get(index);
                done.why = cradle.and_then(|c| c.refusal(c.takes(held), now));
            }
        }
        Target::Swap(index) => {
            let step = set.swaps.get(index).and_then(|swap| swap.step);
            if let Some(why) = mismatch(runtime, gameplay, puzzle, index, held) {
                done.why = Some(why);
            } else if let Some(other) = runtime.swap(gameplay, index, held) {
                done.holds = Some(Some(other));
                done.step = step;
            }
        }
        _ => {}
    }
    done
}

/// What the room has to say about `target`, if it plays no part now.
pub(super) fn remark(runtime: &ZoneRuntime, gameplay: &Gameplay, target: Target) -> Option<Remark> {
    let remarks = &runtime.film.as_ref()?.acts.remarks;
    match target {
        Target::Remark(index) => remarks.get(index).copied(),
        Target::Spot(index) => {
            let at = gameplay.film.as_ref()?.spots.get(index)?.focus;
            remarks.iter().find(|remark| remark.at == at).copied()
        }
        _ => None,
    }
}

/// What there is to be said about whoever is at `target`, who takes what is in the hand.
pub(super) fn about(runtime: &ZoneRuntime, target: Target) -> &'static str {
    let Target::Cradle(index) = target else {
        return "";
    };
    let film = runtime.film.as_ref();
    film.and_then(|film| film.acts.hand(index))
        .map_or("", |hand| hand.says)
}

impl Remark {
    /// It as a prompt, for something that cannot be used.
    pub(super) fn prompt(self) -> Prompt {
        Prompt {
            verb: "Touch",
            object: self.of,
            available: false,
            reason: self.says,
            hold: 0.0,
            wheel: None,
        }
    }
}

/// Why the held item `held` gives no colour to spot `index` and takes none from it.
pub(super) fn refusal(
    runtime: &ZoneRuntime,
    gameplay: &Gameplay,
    puzzle: PuzzleState,
    index: usize,
    held: usize,
) -> Option<&'static str> {
    let spot = gameplay.film.as_ref()?.spots.get(index)?;
    let film = runtime.film.as_ref()?;
    if spot.step.is_some_and(|step| puzzle.is_done(step)) && !film.has_colour(held) {
        // What it did stays done.
        return Some("It is real now");
    }
    if !film.passes(held, Taker::Spot(index)) {
        return Some(PLAIN);
    }
    let step = spot.step.filter(|_| !film.given(index))?;
    puzzle.blocked(&gameplay.puzzle, step)
}

/// Why the held item `held` does not change places with what swap `index` shows.
pub(super) fn mismatch(
    runtime: &ZoneRuntime,
    gameplay: &Gameplay,
    puzzle: PuzzleState,
    index: usize,
    held: usize,
) -> Option<&'static str> {
    let set = gameplay.film.as_ref()?;
    let film = runtime.film.as_ref()?;
    let swap = set.swaps.get(index)?;
    match film.unlike(set, index, held) {
        Some(Unlike::Colour) => film.acts.bright.or(Some(TOO_BRIGHT)),
        Some(Unlike::Shape) if swap.wants.is_empty() => Some(NOT_ALIKE),
        Some(Unlike::Shape) => Some(swap.wants),
        None => puzzle.blocked(&gameplay.puzzle, swap.step?),
    }
}

impl Play {
    /// How far the floor has carried the player since this was last asked.
    pub fn take_drift(&mut self) -> Vec3 {
        std::mem::take(&mut self.drift)
    }

    /// The patches of colour in `zone` while it shows 1936, for an eye at `eye`, and how many.
    pub fn patches(&self, zone: usize, eye: Vec3) -> ([Leak; MOST_LEAKS], usize) {
        self.film(zone)
            .map_or(([Leak::default(); MOST_LEAKS], 0), |film| film.patches(eye))
    }

    /// The two years of `zone`, if it has them.
    pub fn film(&self, zone: usize) -> Option<&super::film::FilmState> {
        self.zones.get(zone)?.as_ref()?.film.as_ref()
    }

    /// Tells the machine of `zone` that the switch of the goggles has been held down for a second.
    pub fn hold(&mut self, zone: usize) {
        let runtime = self.zones.get_mut(zone).and_then(Option::as_mut);
        if let Some(film) = runtime.and_then(|runtime| runtime.film.as_mut()) {
            film.hold();
        }
    }

    /// Where item `index` of `zone` is.
    pub fn item_at(&self, zone: usize, index: usize) -> Option<Vec3> {
        let runtime = self.zones.get(zone)?.as_ref()?;
        Some(runtime.items.get(index)?.pose.position)
    }

    /// What there was to hear on the film set of `zone` in the last tick.
    pub fn cues(&self, zone: usize) -> &[Cue] {
        self.film(zone).map_or(&[], |film| &film.acts.cues)
    }

    /// Why the goggles cannot be switched by somebody who stands at `feet` in `zone`.
    pub fn no_switching(&self, zone: usize, feet: Vec3) -> Option<&'static str> {
        let runtime = self.zones.get(zone)?.as_ref()?;
        if runtime.in_passage(feet) {
            return Some("Not while you are in the wall");
        }
        let film = runtime.film.as_ref()?;
        film.acts.refuses
    }

    /// What of the film set of `zone` the hand at `at`, which holds `held`, would pass colour to
    /// or take it from: the nearest within `reach` metres.
    pub fn vr_taker(
        &self,
        zone: usize,
        world: &World,
        held: usize,
        at: Vec3,
        reach: f32,
    ) -> Option<Taker> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let set = gameplay.film.as_ref()?;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let film = runtime.film.as_ref()?;
        let puzzle = self.session.puzzle(zone);
        let items = (runtime.items.iter().zip(&gameplay.items).enumerate())
            .filter(|(index, (state, _))| *index != held && (state.lies() || state.is_held()))
            .map(|(index, (state, item))| {
                let gap = state.pose.position.distance(at) - item.half.abs().max_element();
                (gap, Taker::Item(index))
            });
        let spots = (set.spots.iter().enumerate())
            .filter(|(index, _)| refusal(runtime, gameplay, puzzle, *index, held).is_none())
            .map(|(index, spot)| (spot.focus.distance(at) - spot.radius, Taker::Spot(index)));
        items
            .chain(spots)
            .filter(|(gap, taker)| *gap < reach && film.passes(held, *taker))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, taker)| taker)
    }

    /// Passes colour across between the held item `held` and `other`. Returns whether anything
    /// happened.
    pub fn vr_pass_colour(
        &mut self,
        zone: usize,
        world: &mut World,
        held: usize,
        other: Taker,
    ) -> bool {
        let target = match other {
            Taker::Item(item) => Target::Item(item),
            Taker::Spot(spot) => Target::Spot(spot),
        };
        self.vr_work(zone, world, target, held)
            .is_some_and(|d| d.why.is_none())
    }

    /// What the held item `held` would change places with, seen from `eye` past the hand at `at`:
    /// roughly the same way is near enough, for either eye.
    pub fn vr_lookalike(
        &self,
        zone: usize,
        world: &World,
        held: usize,
        eye: Vec3,
        at: Vec3,
    ) -> Option<usize> {
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let set = gameplay.film.as_ref()?;
        let runtime = self.zones.get(zone)?.as_ref()?;
        let film = runtime
            .film
            .as_ref()
            .filter(|film| film.year() == Year::Film)?;
        let puzzle = self.session.puzzle(zone);
        let way = (at - eye).normalize_or_zero();
        let off = |centre: Vec3, radius: f32| {
            let to = centre - eye;
            to.angle_between(way) - (radius / to.length().max(0.1)).atan()
        };
        (set.swaps.iter().enumerate())
            .filter(|(index, swap)| {
                film.unlike(set, *index, held).is_none()
                    && mismatch(runtime, gameplay, puzzle, *index, held).is_none()
                    && swap.centre.distance(eye) < swap.reach
                    && off(swap.centre, swap.radius) < 0.16
            })
            .min_by(|(_, a), (_, b)| off(a.centre, a.radius).total_cmp(&off(b.centre, b.radius)))
            .map(|(index, _)| index)
    }

    /// Changes the held item `held` for what swap `index` shows. Returns the item in the hand now.
    pub fn vr_swap(
        &mut self,
        zone: usize,
        world: &mut World,
        index: usize,
        held: usize,
    ) -> Option<usize> {
        self.vr_work(zone, world, Target::Swap(index), held)?
            .holds?
    }

    /// Puts the held item `held` in the cradle within `reach` of `at`, if there is one that takes
    /// it. Returns whether it is in it now.
    pub fn vr_cradle(
        &mut self,
        zone: usize,
        world: &mut World,
        held: usize,
        at: Vec3,
        reach: f32,
    ) -> bool {
        let near = world.zone(zone).and_then(|loaded| {
            let set = loaded.zone.gameplay.film.as_ref()?;
            let acts = self.film(zone).map(|film| &film.acts);
            let focus = |index| acts.and_then(|acts| acts.hand(index)).map(|hand| hand.at);
            (set.cradles.iter().enumerate())
                .position(|(k, c)| focus(k).unwrap_or(c.focus).distance(at) < c.radius + reach)
        });
        near.and_then(|index| self.vr_work(zone, world, Target::Cradle(index), held))
            .is_some_and(|done| done.holds == Some(None))
    }

    fn vr_work(
        &mut self,
        zone: usize,
        world: &mut World,
        target: Target,
        held: usize,
    ) -> Option<Done> {
        let puzzle = self.session.puzzle(zone);
        let gameplay = &world.zone(zone)?.zone.gameplay;
        let runtime = self.zones.get_mut(zone)?.as_mut()?;
        let done = work(runtime, gameplay, puzzle, target, held);
        if let Some(step) = done.step {
            self.vr_complete_step(zone, world, step);
        }
        Some(done)
    }
}
