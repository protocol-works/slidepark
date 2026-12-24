//! What the film sets of 1936 sound like. The machine of a room says that something can be heard,
//! by a name, where and how loud ([`crate::interact::film::Acts::cue`]); here is what that is. A name
//! that is not in the table is silent.
//!
//! The times are those of the rooms' own animations. Where a sound that is already there does at
//! another rate, it is used again: every new one has to be downloaded.

mod cutting;
mod deep_sky;
mod depot;
mod hotel;
mod house;
mod miniature;
mod pier;
mod terminus;
mod yous;

use relic::prelude::Vec3;

use super::cue::Sound;
use super::zones::Timed;

/// What one name stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// The name.
    pub name: &'static str,
    /// What plays, [`super::zones::Anchor::Used`] being where the cue comes from.
    pub list: &'static [Timed],
    /// How far it carries ([`super::cue::Cue::size`]).
    pub size: f32,
    /// Seconds in which it does not start again.
    pub gap: f32,
    /// The loop that goes on for as long as the cue keeps coming.
    pub keeps: Option<Sound>,
}

const fn voice(name: &'static str, size: f32, list: &'static [Timed]) -> Voice {
    Voice {
        name,
        list,
        size,
        gap: 0.0,
        keeps: None,
    }
}

impl Voice {
    /// Not again within `gap` seconds.
    const fn spaced(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

/// The voice called `name` and its index in [`all`].
pub fn find(name: &str) -> Option<(usize, &'static Voice)> {
    all().enumerate().find(|(_, v)| v.name == name)
}

/// Where the gramophone stands: on the tea table of the parlour, which lies on its side.
pub const GRAMOPHONE: Vec3 = Vec3::new(3.1, 5.2, -5.85);
/// The window of the projection booth of the picture house.
pub const BOOTH: Vec3 = Vec3::new(1.2, 5.5, 10.7);
/// Where somebody in its first row starts to clap.
pub const FIRST_ROW: Vec3 = Vec3::new(1.4, 1.2, -3.4);

/// All of them, by room.
const ROOMS: [&[Voice]; 9] = [
    house::VOICES,
    pier::VOICES,
    hotel::VOICES,
    miniature::VOICES,
    deep_sky::VOICES,
    cutting::VOICES,
    yous::VOICES,
    terminus::VOICES,
    depot::VOICES,
];

/// How many there are.
pub const COUNT: usize = {
    let (mut count, mut k) = (0, 0);
    while k < ROOMS.len() {
        count += ROOMS[k].len();
        k += 1;
    }
    count
};

/// All of them, in the order of their indices.
pub fn all() -> impl Iterator<Item = &'static Voice> {
    ROOMS.iter().copied().flatten()
}

#[cfg(test)]
#[path = "voices_tests.rs"]
mod tests;
