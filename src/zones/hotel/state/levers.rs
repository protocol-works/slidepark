//! The three levers: what each does to its door, and who has a say in that.

use relic::prelude::*;

use super::super::fall::{End, smooth};
use super::super::plan::{Cell, GALLERY, LEVERS, knob};
use super::{Hotel, Piano, STAGE, STEP_PATH, STEP_PIANO, Small, TOY_CORD};
use crate::interact::film::{Acts, Facts, Year};

/// How often the conductor stamps his foot for somebody who has an eye on lever 3, and how long they
/// have to have it there.
const STAMPS: f32 = 3.4;
const EYES: f32 = 0.35;

/// How many toys the rest of each of those two levers is, one after the other after all others.
const MORE: usize = 3;

/// Which lever toy `toy` is a part of, if any.
pub fn lever_of(toy: usize) -> Option<usize> {
    match toy {
        0 | 1 => Some(toy),
        _ => (toy.checked_sub(TOY_CORD + 1))
            .map(|more| more / MORE)
            .filter(|lever| *lever < 2),
    }
}

impl Hotel {
    /// Where the next fall ends once the doors are as the levers have them.
    pub fn next_end(&self) -> End {
        if self.waltzed {
            return End::Safe;
        }
        End::with([self.wish[0], self.wish[1], false])
    }

    /// Whatever is falling through the house just now.
    pub fn on_its_way(&self) -> Option<Vec3> {
        if matches!(self.piano, Piano::Falls { .. }) {
            return Some(self.piano_at.position);
        }
        (self.small.iter().zip(self.was))
            .find(|(small, _)| matches!(small, Some(Small::Falls { .. })))
            .map(|(_, at)| at)
    }

    /// How far lever `index` is over: with its door, but for a jolt where that does not give.
    pub fn lever(&self, index: usize) -> f32 {
        let t = self.jolts[index];
        let jolt = 0.3 * (-t * 6.0).exp() * (t * 26.0).sin().abs();
        let shut = self.doors[index] < 0.5;
        (self.doors[index] + if shut { jolt } else { -jolt }).clamp(0.0, 1.0)
    }

    /// How far down the two halves of the stage hang: open or not, but for the moment in which they
    /// give under somebody's feet before he stamps them shut.
    pub fn leaf(&self, door: usize) -> f32 {
        let t = self.jolts[door];
        let sags = if door == STAGE && self.doors[door] < 0.02 {
            0.26 * smooth(t / 0.22) * (1.0 - smooth((t - 0.34) / 0.1))
        } else {
            0.0
        };
        self.doors[door] + sags
    }

    /// The levers: whoever pulls one gets the other half of what its door can do, but there is a man
    /// on the third, and by today they have all rusted fast.
    pub(super) fn levers(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for t in &mut self.jolts {
            *t += dt;
        }
        self.moved = self.moved.map(|(door, t)| (door, t + dt));
        let film = facts.year == Year::Film;
        // The third is pulled once, and only while nobody stands on its door.
        self.wish[STAGE] = facts.is_done(STEP_PIANO);
        let stands = !facts.is_done(STEP_PATH) && self.aside <= 0.0;
        let to = knob(STAGE) - facts.eye;
        let eyed = film
            && stands
            && facts.feet.is_some_and(|feet| feet.y > GALLERY - 0.3)
            && to.length() < 2.4
            && to.angle_between(facts.look) < 0.13;
        self.eyed = if eyed { self.eyed + dt } else { 0.0 };
        if self.eyed > EYES && self.jolts[STAGE] > STAMPS && !self.busy() {
            // Whoever is about to pull it sees what comes of that: the door gives, and he stamps it
            // shut again.
            self.jolts[STAGE] = 0.0;
            acts.cue("hotel-lever-stuck", LEVERS[STAGE], 0.7);
            let stage = Cell::Band.at(0.0, 0.3, 1.25);
            acts.cue("hotel-conductor-stamps", stage, 0.9);
        }
        let Some(index) = facts.used.and_then(lever_of) else {
            return;
        };
        if film {
            self.wish[index] = !self.wish[index];
            self.pulled = Some(0.0);
            self.moved = Some((index, 0.0));
            acts.toast = Some(match (index, self.wish[index]) {
                (1, true) if !self.wish[0] => "Door 2 opens. Nothing has got that far yet",
                (1, _) if !self.wish[0] => "Door 2 shuts. Nothing has got that far yet",
                (0, true) => "Door 1 opens",
                (0, _) => "Door 1 shuts",
                (_, true) => "Door 2 opens",
                _ => "Door 2 shuts",
            });
        } else {
            self.jolts[index] = 0.0;
            acts.cue("hotel-lever-stuck", LEVERS[index], 0.9);
            acts.toast = Some("Rusted fast. In 1936 they were new");
        }
    }
}
