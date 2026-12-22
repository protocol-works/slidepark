//! What the two years of a room have come to: which year is on show, where the colour is, what
//! has changed places, and what the room's machine wants.

use relic::physics::{PhysicsWorld, RigidBody, RigidBodyId};
use relic::prelude::*;

use super::trace::Traces;
use super::{Acts, Drive, Facts, FilmSet, Leak, MOST_LEAKS, Year};
use crate::hud_state::Chapter;
use crate::interact::bodies::{fixed_body, loose_body};
use crate::interact::float::MOST_WATERS;
use crate::interact::runtime::{ItemState, Passage, Place, ToyState, Walker};
use crate::interact::spec::{Gameplay, Item, Pose3, Trigger};
use crate::zone::Collider;

/// Seconds colour takes to spread and to drain.
const SPREAD: f32 = 0.45;
/// How high over the floor a thing without weight comes to hang, and how gently.
const HANG: f32 = 1.15;
const DRIFT: f32 = 0.05;
/// How the air holds back what weighs nothing: along, and turning.
const DRIFTS: (f32, f32) = (1.1, 0.7);

/// How many things that have given their colour away are kept grey next to other colour, and how large
/// they may be: the patch is a sphere, and a long thing would take the wall beside it along.
const MOST_SPENT: usize = 2;
const BULKY: f32 = 0.55;

/// The year of an item and whether it has its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    /// The year it is in.
    pub year: Year,
    /// Whether it has colour of its own.
    pub colour: bool,
    /// How much of that is to be seen, `0.0..=1.0`.
    pub shown: f32,
}

/// Something colour can be passed to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taker {
    /// An item, by index.
    Item(usize),
    /// A part of the set, by index.
    Spot(usize),
}

/// Why two things do not change places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlike {
    /// The one in the hand is in colour, and the other is not.
    Colour,
    /// They do not have the same shape.
    Shape,
}

/// The state of a room's two years.
pub struct FilmState {
    /// The year on show.
    year: Year,
    /// By item.
    pub tints: Vec<Tint>,
    /// By spot: whether it was given colour, and how much there is, its own or leaked.
    given: Vec<bool>,
    own: Vec<f32>,
    warmth: Vec<f32>,
    /// By swap.
    swapped: Vec<bool>,
    /// By cradle.
    cradled: Vec<Option<usize>>,
    barriers: Vec<Passage>,
    /// By deck: its bodies in the player's world and among the loose things, where they stand at
    /// the start, and how far they have come.
    decks: Vec<DeckState>,
    /// All the colour there is.
    leaks: Vec<Leak>,
    /// By item: the radius of the sphere round it if it is one of today's, which stays grey next to
    /// other colour once it has given its own away.
    today: Vec<Option<f32>>,
    /// Those that have, as patches that take colour away.
    spent: Vec<Leak>,
    /// Where the things of today show through.
    pub traces: Traces,
    /// What the machine last wanted.
    pub acts: Acts,
    /// Seconds since the player last got any further, and how far that was.
    stuck: (f32, u8),
    struck: Option<usize>,
    used: Option<usize>,
}

/// One moving floor.
struct DeckState {
    bodies: Vec<(RigidBodyId, RigidBodyId, Vec3)>,
    /// The box to stand on, at the start.
    top: (Vec3, Vec3),
    at: Vec3,
}

/// What the game knows of the story that a machine may want to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Story {
    /// How far it has come.
    pub chapter: Chapter,
    /// Reels brought back.
    pub reels: u8,
}

impl FilmState {
    /// A room at the start of a new game. `walkers` is the world the player moves in and `props`
    /// that of the loose things.
    pub fn new(
        set: &FilmSet,
        gameplay: &Gameplay,
        items: &mut [ItemState],
        walkers: &mut PhysicsWorld,
        props: &mut PhysicsWorld,
    ) -> Self {
        if let Some(machine) = &set.machine {
            machine.borrow_mut().reset();
        }
        let tints: Vec<Tint> = (0..gameplay.items.len())
            .map(|index| Tint::at_home(set, index))
            .collect();
        let decks = set
            .decks
            .iter()
            .map(|deck| DeckState::new(&deck.solids, walkers, props))
            .collect();
        let film = Self {
            year: Year::Today,
            tints,
            given: vec![false; set.spots.len()],
            own: vec![0.0; set.spots.len()],
            warmth: vec![0.0; set.spots.len()],
            swapped: vec![false; set.swaps.len()],
            cradled: vec![None; set.cradles.len()],
            barriers: (set.barriers.iter())
                .map(|wall| Passage::walled_up(wall, walkers, props))
                .collect(),
            decks,
            leaks: Vec::with_capacity(gameplay.items.len() + set.spots.len() + 16),
            today: (gameplay.items.iter().enumerate())
                .map(|(index, item)| {
                    (set.thing(index).year == Year::Today).then(|| {
                        if item.nature.ball {
                            item.half.x * 1.12
                        } else {
                            item.half.length()
                        }
                    })
                })
                .collect(),
            spent: Vec::with_capacity(gameplay.items.len()),
            traces: Traces::with_room(gameplay.items.len()),
            acts: Acts::default(),
            stuck: (0.0, 0),
            struck: None,
            used: None,
        };
        for (index, state) in items.iter_mut().enumerate() {
            if set.thing(index).waits {
                state.take_away(props);
            }
        }
        film.sort_years(gameplay, items, props);
        film
    }

    /// The year on show.
    pub fn year(&self) -> Year {
        self.year
    }

    /// Seconds since the player last got any further.
    #[cfg(test)]
    pub fn stuck(&self) -> f32 {
        self.stuck.0
    }

    /// Whether item `index`, wherever it is, is to be seen in the year on show.
    pub fn present(&self, index: usize) -> bool {
        self.tints.get(index).is_none_or(|t| t.year == self.year)
    }

    /// Shows `year`. What is held comes along, and today gives it its colour back.
    pub fn show(
        &mut self,
        year: Year,
        gameplay: &Gameplay,
        items: &mut [ItemState],
        props: &mut PhysicsWorld,
    ) {
        if self.year == year {
            return;
        }
        self.year = year;
        for (tint, state) in self.tints.iter_mut().zip(items.iter()) {
            if state.is_held() {
                tint.year = year;
                if year == Year::Today {
                    tint.colour = true;
                    tint.shown = 1.0;
                }
            }
        }
        self.sort_years(gameplay, items, props);
    }

    /// Takes the bodies of what lies in the other year out of the world, and brings those of this
    /// one back.
    fn sort_years(&self, gameplay: &Gameplay, items: &mut [ItemState], props: &mut PhysicsWorld) {
        for (index, (state, item)) in items.iter_mut().zip(&gameplay.items).enumerate() {
            let here = self.present(index);
            match state.place {
                Place::Loose(_) if !here => {
                    state.take_away(props);
                    state.place = Place::Elsewhen;
                }
                Place::Elsewhen if here => state.put_down(item, props),
                _ => {}
            }
        }
    }

    /// How much colour there is at `point`, `0.0..=1.0`. Today everything has it.
    pub fn colour_at(&self, point: Vec3) -> f32 {
        if self.year == Year::Today {
            return 1.0;
        }
        (self.leaks.iter()).fold(0.0, |most: f32, leak| most.max(leak.colour_at(point)))
    }

    /// Whether item `index` is one of today's that has given its colour away: in 1936 it is grey, and
    /// weighs nothing, whatever it lies next to.
    fn is_spent(&self, index: usize) -> bool {
        self.today.get(index).is_some_and(Option::is_some)
            && self.tints.get(index).is_some_and(|t| !t.colour)
    }

    /// Whether item `index`, at `point`, has its weight.
    pub fn real(&self, index: usize, point: Vec3) -> bool {
        self.year == Year::Today
            || self.tints.get(index).is_none_or(|t| t.colour)
            || (!self.is_spent(index) && self.colour_at(point) > 0.5)
    }

    /// The patches to draw for an eye at `eye`, those that fill most of its view first, and how
    /// many there are.
    pub fn patches(&self, eye: Vec3) -> ([Leak; MOST_LEAKS], usize) {
        let mut best = [Leak::default(); MOST_LEAKS];
        let mut count = 0;
        let weight = |leak: &Leak| {
            leak.radius * leak.strength.max(0.05) / (leak.at.distance(eye) - leak.radius).max(0.5)
        };
        // What has to stay grey comes first, or the one patch that is left out gives it away.
        for leak in self.spent.iter().filter(|l| l.strength < -0.004) {
            if count < MOST_SPENT {
                best[count] = *leak;
                count += 1;
            }
        }
        let first = count;
        for leak in (self.leaks.iter().chain(self.traces.leaks())).filter(|l| l.strength > 0.004) {
            let place = best[first..count]
                .iter()
                .position(|other| weight(other) < weight(leak))
                .map_or(count, |place| place + first);
            if place < MOST_LEAKS {
                count = (count + 1).min(MOST_LEAKS);
                best[place..count].rotate_right(1);
                best[place] = *leak;
            }
        }
        (best, count)
    }

    /// Whether item `index` has a colour to give.
    pub fn has_colour(&self, index: usize) -> bool {
        self.tints.get(index).is_some_and(|tint| tint.colour)
    }

    /// Whether colour would go across between the held item `held` and `other`.
    pub fn passes(&self, held: usize, other: Taker) -> bool {
        let Some(mine) = self.tints.get(held).filter(|_| self.year == Year::Film) else {
            return false;
        };
        let theirs = match other {
            Taker::Item(item) => self.present(item).then(|| self.tints.get(item)),
            // One can always leave a colour with something painted, whether it needs it or not.
            Taker::Spot(spot) => return self.given.get(spot).is_some_and(|g| mine.colour || *g),
        };
        theirs.flatten().is_some_and(|t| t.colour != mine.colour)
    }

    /// Passes colour across between the held item `held` and `other`, whichever has it. Returns
    /// whether `other` has it now, or `None` if nothing happened.
    pub fn pass(&mut self, held: usize, other: Taker) -> Option<bool> {
        if !self.passes(held, other) {
            return None;
        }
        let gives = self.tints.get(held)?.colour;
        match other {
            Taker::Item(item) => self.tints.get_mut(item)?.colour = gives,
            Taker::Spot(spot) => *self.given.get_mut(spot)? = gives,
        }
        self.tints.get_mut(held)?.colour = !gives;
        Some(gives)
    }

    /// Whether spot `index` has colour of its own.
    pub fn given(&self, index: usize) -> bool {
        self.given.get(index).copied().unwrap_or_default()
    }

    /// Whether spot `index` is in colour, its own or leaked.
    pub fn warm(&self, index: usize) -> bool {
        self.warmth.get(index).is_some_and(|w| *w > 0.5)
    }

    /// Whether the two of swap `index` have changed places.
    pub fn swapped(&self, index: usize) -> bool {
        self.swapped.get(index).copied().unwrap_or_default()
    }

    /// The item in cradle `index`.
    pub fn cradled(&self, index: usize) -> Option<usize> {
        self.cradled.get(index).copied().flatten()
    }

    /// Why the held item `held` does not change places with what swap `index` shows now.
    pub fn unlike(&self, set: &FilmSet, index: usize, held: usize) -> Option<Unlike> {
        let swap = set.swaps.get(index)?;
        let kept = self.acts.kept & 1_u32.checked_shl(index as u32).unwrap_or(0) != 0;
        let fits = if self.swapped(index) {
            held == swap.gives && !kept
        } else {
            swap.alike.contains(&held)
        };
        if !fits {
            Some(Unlike::Shape)
        } else if self.tints.get(held).is_some_and(|t| t.colour) {
            Some(Unlike::Colour)
        } else {
            None
        }
    }

    /// Changes places: what was held is where the other was, and the other is returned, to be held.
    pub fn swap(
        &mut self,
        set: &FilmSet,
        index: usize,
        held: usize,
        items: &mut [ItemState],
    ) -> Option<usize> {
        if self.year != Year::Film || self.unlike(set, index, held).is_some() {
            return None;
        }
        let swap = set.swaps.get(index)?;
        let other = if self.swapped(index) {
            // Back again: what took its place is the one of the lookalikes that is away.
            let gone = |item: &&usize| {
                (items.get(**item)).is_some_and(|state| matches!(state.place, Place::Away))
            };
            *swap.alike.iter().find(gone)?
        } else {
            swap.gives
        };
        let pose = items.get(held)?.pose;
        items.get_mut(held)?.place = Place::Away;
        let state = items.get_mut(other)?;
        state.pose = pose;
        state.place = Place::Held;
        if let Some(tint) = self.tints.get_mut(other) {
            *tint = Tint {
                year: Year::Film,
                colour: false,
                shown: 0.0,
            };
        }
        let flag = self.swapped.get_mut(index)?;
        *flag = !*flag;
        Some(other)
    }

    /// Puts the held item `held` in cradle `index`.
    pub fn cradle(
        &mut self,
        set: &FilmSet,
        index: usize,
        held: usize,
        items: &mut [ItemState],
    ) -> bool {
        let (Some(cradle), Some(slot)) = (set.cradles.get(index), self.cradled.get_mut(index))
        else {
            return false;
        };
        let takes = cradle.accepts.is_empty() || cradle.accepts.contains(&held);
        if slot.is_some() || !takes || cradle.year != self.year {
            return false;
        }
        let Some(state) = items.get_mut(held) else {
            return false;
        };
        *slot = Some(held);
        state.place = Place::Resting {
            from: state.pose,
            t: 0.0,
        };
        true
    }

    /// Item `held` has been taken out of whatever cradle it was in.
    pub fn uncradle(&mut self, held: usize) {
        for slot in &mut self.cradled {
            if *slot == Some(held) {
                *slot = None;
            }
        }
    }

    /// Where a thing in a cradle lies.
    pub fn rest(&self, set: &FilmSet, item: usize) -> Option<Pose3> {
        let index = self.cradled.iter().position(|slot| *slot == Some(item))?;
        Some(set.cradles.get(index)?.rest)
    }

    /// Makes a note for the machine that mark `struck` was hit or toy `used` was used.
    pub fn note(&mut self, struck: Option<usize>, used: Option<usize>) {
        self.struck = struck.or(self.struck);
        self.used = used.or(self.used);
    }

    /// How `item`, whose body is `body`, falls now. A grey thing has no weight, and drifts until it
    /// hangs in the air at the height of a hand over the `floor`.
    pub fn weigh(&self, item: &Item, body: &mut RigidBody, real: bool, floor: Option<f32>) {
        if real {
            if body.linear_damping == DRIFTS.0 {
                // It has just got its weight back.
                let was = loose_body(item, Pose3::new(body.position, body.rotation));
                (body.linear_damping, body.angular_damping) =
                    (was.linear_damping, was.angular_damping);
                body.wake_up();
            }
            return;
        }
        (body.linear_damping, body.angular_damping) = DRIFTS;
        let clear = HANG.max(item.half.abs().max_element() + 0.05);
        let over = floor.map_or(0.0, |floor| body.position.y - floor - clear);
        body.gravity_scale = (over * 0.6).clamp(-1.0, 1.0) * DRIFT;
        if over.abs() > 0.15 && body.sleeping {
            body.wake_up();
        }
    }

    /// Takes the painted water out of `tides` for a thing that is not `real`, and today for all.
    pub fn dry(&self, set: &FilmSet, real: bool, tides: &mut [f32; MOST_WATERS]) {
        if real && self.year == Year::Film {
            return;
        }
        for water in &set.painted {
            if let Some(tide) = tides.get_mut(*water) {
                *tide = -1e4;
            }
        }
    }

    /// Whether `trigger`, a state of the film set, holds.
    pub fn holds(&self, trigger: Trigger) -> bool {
        match trigger {
            Trigger::Flag(index) => self.acts.flags & 1_u32.checked_shl(index).unwrap_or(0) != 0,
            Trigger::Warm(spot) => self.warm(spot),
            Trigger::Given(spot) => self.given(spot),
            Trigger::Swapped(swap) => self.swapped(swap),
            _ => false,
        }
    }

    /// Item `index` has been put back where it starts: it is only there if its year is on show. That
    /// goes for what was brought, too: once here, it can always be found again.
    pub fn settle_years(&self, index: usize, state: &mut ItemState, props: &mut PhysicsWorld) {
        if !self.present(index) && matches!(state.place, Place::Loose(_)) {
            state.take_away(props);
            state.place = Place::Elsewhen;
        }
    }

    /// One tick: the colour spreads and drains, and the machine moves on.
    #[allow(clippy::too_many_arguments, reason = "one caller, and all of it facts")]
    pub fn step(
        &mut self,
        dt: f32,
        set: &FilmSet,
        items: &[ItemState],
        toys: &[ToyState],
        walker: Option<(Walker, Vec3, Vec3)>,
        done: u8,
        story: Story,
    ) {
        let toward = |value: &mut f32, on: bool| {
            let to = f32::from(u8::from(on));
            *value += (to - *value).clamp(-dt / SPREAD, dt / SPREAD);
        };
        self.leaks.clear();
        self.spent.clear();
        for (index, (tint, state)) in self.tints.iter_mut().zip(items).enumerate() {
            toward(&mut tint.shown, tint.colour);
            let there = tint.year == self.year && !matches!(state.place, Place::Away);
            if self.year == Year::Film && there && tint.shown > 0.0 {
                let glow = set.thing(index).glow;
                self.leaks
                    .push(Leak::new(state.pose.position, glow).with_strength(tint.shown));
            }
            // The colour runs out of it as fast as it did into the other.
            let radius = self.today.get(index).copied().flatten();
            if let Some(radius) = radius.filter(|r| *r < BULKY && self.year == Year::Film && there)
                && tint.shown < 1.0
            {
                let grey = Leak::new(state.pose.position, radius).with_strength(tint.shown - 1.0);
                if state.is_held() {
                    self.spent.insert(0, grey);
                } else {
                    self.spent.push(grey);
                }
            }
        }
        let drained = self.acts.drained;
        let has = |index: usize, given: bool| {
            given && drained & 1_u32.checked_shl(index as u32).unwrap_or(0) == 0
        };
        for (index, spot) in set.spots.iter().enumerate() {
            let (Some(own), Some(given)) = (self.own.get_mut(index), self.given.get(index)) else {
                continue;
            };
            toward(own, has(index, *given));
            if self.year == Year::Film && *own > 0.0 {
                self.leaks
                    .push(Leak::new(spot.focus, spot.glow).with_strength(*own));
            }
        }
        if self.year == Year::Film {
            self.leaks.extend_from_slice(&self.acts.leaks);
        }
        for (index, spot) in set.spots.iter().enumerate() {
            // Today there is nothing to warm: the set is long gone, but what was given stays given.
            let now = if self.year == Year::Film {
                self.colour_at(spot.focus)
            } else {
                f32::from(u8::from(has(index, self.given(index))))
            };
            if let Some(warmth) = self.warmth.get_mut(index) {
                *warmth = now;
            }
        }
        self.traces.step(dt, self.year, set, &self.tints, items);
        self.stuck = if self.stuck.1 == done && walker.is_some() {
            (self.stuck.0 + dt, done)
        } else {
            (0.0, done)
        };
        let Some(machine) = &set.machine else {
            return;
        };
        self.acts.turn_over();
        let facts = Facts {
            year: self.year,
            feet: walker.map(|(walker, _, _)| walker.feet),
            eye: walker.map_or(Vec3::ZERO, |(_, eye, _)| eye),
            look: walker.map_or(Vec3::NEG_Z, |(_, _, look)| look),
            items,
            tints: &self.tints,
            warmth: &self.warmth,
            given: &self.given,
            swapped: &self.swapped,
            cradled: &self.cradled,
            toys,
            done,
            chapter: story.chapter,
            reels: story.reels,
            struck: self.struck.take(),
            used: self.used.take(),
            stuck: self.stuck.0,
        };
        machine.borrow_mut().step(dt, &facts, &mut self.acts);
    }

    /// Does to the items what the machine wanted.
    pub fn drive(
        &mut self,
        set: &FilmSet,
        gameplay: &Gameplay,
        items: &mut [ItemState],
        props: &mut PhysicsWorld,
    ) {
        for &(index, drive) in &self.acts.drives {
            let (Some(state), Some(item)) = (items.get_mut(index), gameplay.items.get(index))
            else {
                continue;
            };
            if state.is_held() {
                // Out of a hand nothing is taken.
                continue;
            }
            let brought = matches!(state.place, Place::Away);
            if let (true, Some(tint)) = (brought, self.tints.get_mut(index)) {
                tint.year = self.year;
                tint.colour = self.year == Year::Today;
            }
            match drive {
                Drive::To(pose) => {
                    state.take_away(props);
                    state.place = Place::Driven;
                    state.pose = pose;
                }
                Drive::Free(velocity) => {
                    if !matches!(state.place, Place::Loose(_)) {
                        state.put_down(item, props);
                    }
                    if let Place::Loose(id) = state.place
                        && let Some(body) = props.body_mut(id)
                    {
                        body.wake_up();
                        body.linear_velocity = velocity;
                    }
                }
                Drive::Home => {
                    state.take_away(props);
                    state.pose = item.home;
                    state.put_down(item, props);
                    // What belongs to today goes back there, whichever year is on show.
                    if let (Year::Today, Some(tint)) =
                        (set.thing(index).year, self.tints.get_mut(index))
                    {
                        *tint = Tint::at_home(set, index);
                        if self.year != Year::Today {
                            state.take_away(props);
                            state.place = Place::Elsewhen;
                        }
                    }
                }
                Drive::Away => state.take_away(props),
            }
            for slot in &mut self.cradled {
                if *slot == Some(index) {
                    *slot = None;
                }
            }
        }
    }

    /// Moves the walls and the floors to where the machine wants them. Returns how far whoever
    /// stands at `feet` is carried along.
    pub fn attend(
        &mut self,
        set: &FilmSet,
        gameplay: &Gameplay,
        items: &[ItemState],
        walkers: &mut PhysicsWorld,
        props: &mut PhysicsWorld,
        feet: Vec3,
    ) -> Vec3 {
        for (index, (passage, wall)) in self.barriers.iter_mut().zip(&set.barriers).enumerate() {
            let open = self.acts.open & 1_u32.checked_shl(index as u32).unwrap_or(0) != 0;
            passage.keep(open, wall, gameplay, items, walkers, props, feet);
        }
        let mut carried = Vec3::ZERO;
        for (deck, to) in self.decks.iter_mut().zip(self.acts.decks) {
            let by = to - deck.at;
            if by.length_squared() < 1e-12 {
                continue;
            }
            if deck.bears(feet) {
                carried += by;
            }
            deck.at = to;
            for &(walk, prop, home) in &deck.bodies {
                for (world, id) in [(&mut *walkers, walk), (&mut *props, prop)] {
                    if let Some(body) = world.body_mut(id) {
                        body.position = home + to;
                    }
                }
            }
        }
        carried
    }

    /// Takes everything this state added to the player's world out of it.
    pub fn retire(&mut self, walkers: &mut PhysicsWorld) {
        for passage in &mut self.barriers {
            passage.clear(walkers);
        }
        for deck in self.decks.drain(..) {
            for (walk, _, _) in deck.bodies {
                walkers.remove_body(walk);
            }
        }
    }

    /// Whether somebody at `feet` stands in a wall that is out of the way just now.
    pub fn in_barrier(&self, feet: Vec3) -> bool {
        self.barriers.iter().any(|passage| passage.stands(feet))
    }

    /// Item `index` was lost and is back where it started.
    pub fn went_home(&mut self, set: &FilmSet, index: usize) {
        if let Some(tint) = self.tints.get_mut(index) {
            *tint = Tint::at_home(set, index);
        }
    }

    /// Brings the room to where a player who has done `done` would find it, after it was unloaded.
    pub fn restore(&mut self, set: &FilmSet, done: u8, reels: u8) {
        for (index, spot) in set.spots.iter().enumerate() {
            if let (Some(step), Some(given)) = (spot.step, self.given.get_mut(index)) {
                *given |= step < 8 && done & (1 << step) != 0;
            }
        }
        if let Some(machine) = &set.machine {
            machine.borrow_mut().restore(done, reels);
        }
    }
}

impl Tint {
    /// How item `index` starts.
    fn at_home(set: &FilmSet, index: usize) -> Self {
        let year = set.thing(index).year;
        let colour = year == Year::Today;
        Self {
            year,
            colour,
            shown: f32::from(u8::from(colour)),
        }
    }
}

impl DeckState {
    fn new(solids: &[Collider], walkers: &mut PhysicsWorld, props: &mut PhysicsWorld) -> Self {
        let mut top = (Vec3::ZERO, Vec3::ZERO);
        let bodies = solids
            .iter()
            .enumerate()
            .map(|(index, solid)| {
                let body = fixed_body(solid);
                if index == 0 {
                    let bounds = body.world_aabb();
                    top = (bounds.min, bounds.max);
                }
                let home = body.position;
                (walkers.add_body(body.clone()), props.add_body(body), home)
            })
            .collect();
        Self {
            bodies,
            top,
            at: Vec3::ZERO,
        }
    }

    /// Whether somebody at `feet` stands on it.
    fn bears(&self, feet: Vec3) -> bool {
        let (low, high) = (self.top.0 + self.at, self.top.1 + self.at);
        let over = feet.x > low.x && feet.x < high.x && feet.z > low.z && feet.z < high.z;
        over && (feet.y - high.y).abs() < 0.12
    }
}
