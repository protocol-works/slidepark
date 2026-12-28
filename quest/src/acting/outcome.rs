//! What came of playing a room, and what the hands had to get at for it.

use slidepark::game::Game;
use slidepark::interact::film::Year;

/// What a room has come to, as far as it matters for what comes after.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// Steps of the puzzle that are done.
    pub done: Vec<bool>,
    /// Spots that have been given colour, swaps made, and what lies in the cradles.
    pub given: Vec<bool>,
    pub swapped: Vec<bool>,
    pub cradled: Vec<Option<usize>>,
    /// Every item by name, the year it is in, and whether it has colour of its own. Which of two
    /// that are the same does not matter.
    pub items: Vec<(&'static str, bool, bool)>,
}

impl Outcome {
    pub fn of(game: &Game, zone: usize) -> Self {
        let (Some(loaded), Some(film)) = (game.world.zone(zone), game.play().film(zone)) else {
            return Self::default();
        };
        let gameplay = &loaded.zone.gameplay;
        let Some(set) = gameplay.film.as_ref() else {
            return Self::default();
        };
        let mut items: Vec<_> = (gameplay.items.iter().zip(&film.tints))
            .map(|(item, tint)| (item.name, tint.year == Year::Film, tint.colour))
            .collect();
        items.sort_unstable();
        Self {
            done: (0..gameplay.puzzle.len())
                .map(|step| game.play().vr_is_step_done(zone, step))
                .collect(),
            given: (0..set.spots.len()).map(|i| film.given(i)).collect(),
            swapped: (0..set.swaps.len()).map(|i| film.swapped(i)).collect(),
            cradled: (0..set.cradles.len()).map(|i| film.cradled(i)).collect(),
            items,
        }
    }
}

/// Something a hand had to get at.
#[derive(Clone, Debug)]
pub struct Reach {
    pub what: String,
    /// Height over the feet, and how far it is from the eyes and how far across the floor.
    pub height: f32,
    pub away: f32,
    pub across: f32,
    /// How the hand got there.
    pub how: Way,
}

/// How a hand gets at something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It touches it.
    Hand,
    /// It pulls it over from afar with a flick.
    Flick,
    /// It points at it.
    Ray,
    /// It holds something up to it.
    HeldUp,
    /// It points at it and works it from there.
    Over,
}
