//! The runtime's side of the film set: which things have weight now, and the hands' way to its
//! rules.

use relic::physics::{PhysicsWorld, RigidBodyId};
use relic::prelude::*;

use super::{ItemState, Place, Walker, ZoneRuntime};
use crate::interact::fall::{self, Fall};
use crate::interact::film::state::{Story, Taker};
use crate::interact::film::{FilmSet, FilmState, Year};
use crate::interact::spec::{Gameplay, Item};

/// How far below a thing the floor is looked for.
const DEPTH: f32 = 14.0;

impl ZoneRuntime {
    /// Whether item `index` has its weight where it is.
    pub fn is_real(&self, index: usize) -> bool {
        let at = self.items.get(index).map(|state| state.pose.position);
        match (&self.film, at) {
            (Some(film), Some(at)) => film.real(index, at),
            _ => true,
        }
    }

    /// How item `index`, which is `item`, falls when it is thrown at something.
    pub fn falls(&self, index: usize, item: &Item) -> Fall {
        (self.items.get(index).and_then(|state| state.fall)).unwrap_or_else(|| fall::of(item))
    }

    /// The height of the floor under item `index`, whose body is `id`.
    pub(super) fn floor_under(&self, index: usize, id: RigidBodyId) -> Option<f32> {
        let from = self.items.get(index)?.pose.position;
        let down = Ray::new(from, Vec3::NEG_Y);
        let hit = self.props.raycast(&down, DEPTH, Some(id))?;
        Some(hit.point.y)
    }

    /// Shows `year`, as far as the room has one.
    pub fn show_year(&mut self, gameplay: &Gameplay, year: Year) {
        if let (Some(state), Some(set)) = (&mut self.film, &gameplay.film) {
            if let Some(machine) = &set.machine {
                machine.borrow_mut().goggles(year);
            }
            let year = set.year(year, state.acts.together);
            state.show(year, gameplay, &mut self.items, &mut self.props);
        }
    }

    /// Shows the summer of 1936 if `film`, and the room as it is if not.
    #[cfg(test)]
    pub fn show_film(&mut self, gameplay: &Gameplay, film: bool) {
        self.show_year(gameplay, if film { Year::Film } else { Year::Today });
    }

    /// Whether item `index` can be seen, as far as the year goes.
    pub fn there(&self, index: usize) -> bool {
        self.film.as_ref().is_none_or(|film| film.present(index))
            && self.items.get(index).is_some_and(|state| !state.gone())
    }

    /// Whether toy `index` is there to be used.
    pub fn has_toy(&self, index: usize) -> bool {
        let bit = 1_u32.checked_shl(index as u32).unwrap_or(0);
        (self.film.as_ref()).is_none_or(|film| film.acts.absent_toys & bit == 0)
    }

    /// Whether fixture `index` is there to be used.
    pub fn has_fixture(&self, index: usize) -> bool {
        let bit = 1_u32.checked_shl(index as u32).unwrap_or(0);
        (self.film.as_ref()).is_none_or(|film| film.acts.absent_fixtures & bit == 0)
    }

    /// The film set and what it has come to.
    fn set<'a>(&'a mut self, gameplay: &'a Gameplay) -> Option<(&'a FilmSet, &'a mut FilmState)> {
        Some((gameplay.film.as_ref()?, self.film.as_mut()?))
    }

    /// Passes colour across between the held item `held` and `other`, unless that has done its
    /// work. Returns whether `other` has it now.
    pub fn pass_colour(&mut self, held: usize, other: Taker) -> Option<bool> {
        self.film.as_mut()?.pass(held, other)
    }

    /// Changes the held item `held` for what swap `index` shows, and returns that.
    pub fn swap(&mut self, gameplay: &Gameplay, index: usize, held: usize) -> Option<usize> {
        let Self { film, items, .. } = self;
        film.as_mut()?
            .swap(gameplay.film.as_ref()?, index, held, items)
    }

    /// Puts the held item `held` in cradle `index`.
    pub fn cradle(&mut self, gameplay: &Gameplay, index: usize, held: usize) -> bool {
        let Self { film, items, .. } = self;
        match (film, &gameplay.film) {
            (Some(film), Some(set)) => film.cradle(set, index, held, items),
            _ => false,
        }
    }

    /// One tick of the film set, before the things move. `walker` is the player on foot in the
    /// room, with their eyes and the way they look.
    pub fn roll(
        &mut self,
        dt: f32,
        gameplay: &Gameplay,
        walker: Option<(Walker, Vec3, Vec3)>,
        done: u8,
        story: Story,
    ) {
        let Self {
            film,
            items,
            toys,
            props,
            heard,
            ..
        } = self;
        if let (Some(film), Some(set)) = (film, &gameplay.film) {
            film.step(dt, set, items, toys, walker, done, story);
            film.drive(set, gameplay, items, props);
            for cue in &film.acts.cues {
                heard.score.note(*cue);
            }
            heard.keep(&film.acts.keeps, film.acts.climb);
        }
    }

    /// Moves the walls and floors of the film set. Returns how far whoever stands at `feet` is
    /// carried along.
    pub fn carry_walker(
        &mut self,
        gameplay: &Gameplay,
        walkers: &mut PhysicsWorld,
        feet: Vec3,
    ) -> Vec3 {
        let Self {
            film, items, props, ..
        } = self;
        match (film, &gameplay.film) {
            (Some(film), Some(set)) => film.attend(set, gameplay, items, walkers, props, feet),
            _ => Vec3::ZERO,
        }
    }

    /// Brings the film set to where a player who has done `done` would find it.
    pub fn restore_film(&mut self, gameplay: &Gameplay, done: u8, story: Story) {
        if let Some((set, film)) = self.set(gameplay) {
            film.restore(set, done, story);
        }
    }

    /// Whether the way out is open, where the room's machine decides that.
    pub fn way(&self) -> Option<bool> {
        self.film.as_ref()?.acts.way
    }

    /// The item the lens for the goggles comes in, if it is in the player's hand.
    pub fn lens(&self, gameplay: &Gameplay) -> Option<usize> {
        let lens = gameplay.film.as_ref()?.lens?;
        let state: &ItemState = self.items.get(lens)?;
        matches!(state.place, Place::Held).then_some(lens)
    }
}
