//! Where the things of today show through: in 1936 the floor has its colour in the place where one of
//! them lies today, and the thing itself is there too, but for the frames in which it is not, like
//! another film that runs through the same projector; for whoever wonders what to fetch, and from where.

use relic::prelude::*;

use super::state::Tint;
use super::{FilmSet, Leak, Year};
use crate::interact::runtime::{ItemState, Place};

/// How far a patch reaches: as far as the thing's own colour, within these limits.
const REACHES: (f32, f32) = (0.8, 1.25);
/// How strong it is, how much that comes and goes, and how fast: like something breathing.
const BREATH: (f32, f32, f32) = (0.8, 0.2, 1.7);
/// Seconds it takes to come up once the goggles are on.
const COMES: f32 = 1.2;
/// Every so many seconds the things themselves drop out of the picture: from when to when. Longer
/// than a few frames, and it looks as if they were gone.
const SPLICE: f32 = 3.4;
const GAPS: [(f32, f32); 2] = [(0.0, 0.07), (0.2, 0.25)];

/// The patches of one room. They are only to be seen: nothing gets wet or heavy in one.
#[derive(Clone, Debug, Default)]
pub struct Traces {
    seconds: f32,
    /// By the item that lies there.
    places: Vec<(usize, Leak)>,
}

impl Traces {
    /// For a room with so many `items`.
    pub fn with_room(items: usize) -> Self {
        Self {
            seconds: 0.0,
            places: Vec::with_capacity(items),
        }
    }

    /// Looks where everything lies, `dt` later.
    pub fn step(
        &mut self,
        dt: f32,
        year: Year,
        set: &FilmSet,
        tints: &[Tint],
        items: &[ItemState],
    ) {
        self.places.clear();
        if year == Year::Today {
            self.seconds = 0.0;
            return;
        }
        self.seconds += dt;
        let (steady, breath, pace) = BREATH;
        let comes = (self.seconds / COMES).min(1.0);
        let strength = comes * (steady + breath * (self.seconds * pace).sin());
        for (index, (tint, state)) in tints.iter().zip(items).enumerate() {
            let thing = set.thing(index);
            let there = tint.year == Year::Today && matches!(state.place, Place::Elsewhen);
            if there && thing.traces {
                let far = thing.glow.clamp(REACHES.0, REACHES.1);
                let leak = Leak::new(state.pose.position, far).with_strength(strength);
                self.places.push((index, leak));
            }
        }
    }

    /// Whether item `index` is to be seen at this moment, though it lies in today.
    pub fn flickers(&self, index: usize) -> bool {
        let at = self.seconds.rem_euclid(SPLICE);
        !(GAPS.iter()).any(|(from, to)| (*from..*to).contains(&at))
            && self.places.iter().any(|(item, _)| *item == index)
    }

    /// The patches.
    pub fn leaks(&self) -> impl Iterator<Item = &Leak> {
        self.places.iter().map(|(_, leak)| leak)
    }

    /// Which things lie where, today.
    pub fn places(&self) -> impl Iterator<Item = (usize, Vec3)> {
        self.places.iter().map(|(index, leak)| (*index, leak.at))
    }
}
