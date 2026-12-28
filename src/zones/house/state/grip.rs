//! How long the player has had something in the hand, and how long ago they let go of it: what it is
//! for is not said at once, and nobody is told to pick up what is still in the air.

use super::*;

/// How many things there are.
const ITEMS: usize = 6;
/// Seconds something is on its way at most, and those it has to lie still to have got there.
const FLIES: f32 = 6.0;
const LIES: f32 = 1.4;

/// By item, on this visit.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    /// Seconds it was held in 1936.
    held: [f32; ITEMS],
    /// Seconds since it was let go of.
    free: [f32; ITEMS],
}

impl Default for Grip {
    fn default() -> Self {
        Self {
            held: [0.0; ITEMS],
            free: [f32::MAX; ITEMS],
        }
    }
}

impl Grip {
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>) {
        for (index, (held, free)) in self.held.iter_mut().zip(&mut self.free).enumerate() {
            if facts.holds(index) {
                *free = 0.0;
                if facts.year == Year::Film {
                    *held += dt;
                }
            } else {
                *free += dt;
            }
        }
    }

    /// Whether item `index` has been held in 1936 for `seconds`.
    pub fn knows(&self, index: usize, seconds: f32) -> bool {
        self.held.get(index).is_some_and(|held| *held > seconds)
    }

    /// Whether item `index`, which has lain `still` for so many seconds, was thrown and has yet to
    /// arrive.
    pub fn flies(&self, index: usize, still: f32) -> bool {
        still < LIES && (self.free.get(index)).is_some_and(|free| *free > 0.0 && *free < FLIES)
    }
}
