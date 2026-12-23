//! What goes on in the Deep Sky: pure state, stepped by the game and read by the animation.
//!
//! Two worlds share one place. Without the diamond it is night air, in which one weighs a third and
//! clouds throw one up; with it, it is the sea. Everything that lies about is in both. A thing falls as
//! things do in the world it was last taken hold of in: up if that was the sea, down if it was the air.

use relic::prelude::*;

use super::plan::{self, BEACH, Berth, PUFFS};
use crate::interact::film::{Acts, Facts, Machine, Story, Year};

pub mod air;
pub mod show;
pub mod thing;

use air::{Flight, Walks};
use show::Show;
pub use thing::SOON;
use thing::Thing;

/// The items, by index. The stars come first.
pub const STARS: usize = 3;
/// The star that falls.
pub const FALLING: usize = 2;
pub const BALL: usize = 3;
pub const BUOY: usize = 4;
pub const PARASOL: usize = 5;
pub const ITEMS: usize = 6;

/// Where each item starts.
pub fn home(item: usize) -> Vec3 {
    let island =
        |index: usize, x: f32, y: f32, z: f32| plan::ISLANDS[index].at + Vec3::new(x, y, z);
    match item {
        0 => plan::PEDALO + Vec3::new(0.0, 1.25, 0.0),
        1 => plan::LAMP + Vec3::Y * plan::LAMP_STAR,
        // Where the falling star comes from: nobody ever sees it there.
        FALLING => plan::streak(0.0),
        BALL => island(plan::LAWN, 3.6, 0.17, -3.2),
        BUOY => island(plan::VIEW, 1.9, 0.12, 1.7),
        _ => island(BEACH, -2.6, 1.0, -1.6),
    }
}

/// What the player hears and nobody else decides.
const LINES: [&str; 4] = [
    "A whale, drawn in stars. Three of them are missing.",
    "Two of her stars are missing.",
    "One of her stars is missing.",
    "She is awake.",
];

/// The state of the room.
#[derive(Debug)]
pub struct Sky {
    /// Seconds since the room was new.
    pub time: f32,
    /// Whether this is the sea.
    pub wet: bool,
    pub things: [Thing; ITEMS],
    pub show: Show,
    pub flight: Flight,
    /// How far each cloud is pressed in under the player, in metres.
    pub sag: [f32; PUFFS.len()],
    /// How far the parasol is open, and its beat in the water.
    pub opens: f32,
    beat: f32,
    /// Where the player is, for whoever looks at them.
    pub eye: Vec3,
    pub feet: Vec3,
    pub look: Vec3,
    /// How fast they go.
    pub pace: Vec3,
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            time: 0.0,
            wet: false,
            things: std::array::from_fn(Thing::new),
            show: Show::Hangs,
            flight: Flight::Own,
            sag: [0.0; PUFFS.len()],
            opens: 0.0,
            beat: 0.0,
            eye: plan::ARRIVAL + Vec3::Y * 1.62,
            feet: plan::ARRIVAL,
            look: Vec3::NEG_Z,
            pace: Vec3::ZERO,
        }
    }
}

impl Sky {
    /// Where she is now.
    pub fn berth(&self) -> Berth {
        self.show.berth()
    }

    /// How many of her holes have a star.
    pub fn lit(&self) -> usize {
        self.things[..STARS].iter().filter(|t| t.shines()).count()
    }

    /// Which holes have a star that has settled in them.
    pub fn alight(&self) -> [bool; STARS] {
        std::array::from_fn(|hole| {
            (self.things[..STARS].iter()).any(|t| t.shines() && t.hole() == Some(hole))
        })
    }

    /// Which holes have a star, or one on its way in.
    pub fn filled(&self) -> [bool; STARS] {
        let mut filled = [false; STARS];
        for hole in self.things[..STARS].iter().filter_map(Thing::hole) {
            filled[hole] = true;
        }
        filled
    }
}

impl Machine for Sky {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _story: Story) {
        *self = Self::default();
        for (index, thing) in self.things[..STARS].iter_mut().enumerate() {
            if done & (1 << index) != 0 {
                thing.shine(index);
            }
        }
        if self.lit() == STARS {
            self.show = Show::Waits;
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        let wet = facts.year == Year::Beside;
        let crossed = std::mem::replace(&mut self.wet, wet) != wet;
        acts.footing = if wet {
            crate::player::Footing::water()
        } else {
            crate::player::Footing::air(air::PULL)
        };

        // The things.
        let berth = self.berth();
        let mut filled = self.filled();
        for index in 0..ITEMS {
            let around = thing::Around {
                wet,
                crossed,
                berth: matches!(self.show, Show::Hangs).then_some(berth),
                filled,
            };
            self.things[index].step(dt, index, facts, acts, &around);
            if let Some(hole) = self.things[index].hole() {
                filled[hole] = true;
                if self.things[index].shines() {
                    acts.step(hole);
                }
            }
        }

        // The whale.
        self.show.step(dt, self.lit() == STARS, acts);
        acts.way = Some(self.show.open());
        acts.objective = Some(LINES[self.lit()]);
        acts.shut = Some("There is nothing at the end of the jetty yet");

        // The player.
        let held = facts.holds(PARASOL);
        let open = held && (wet && self.beat < 0.55 || !wet && facts.velocity.y < -0.6);
        let towards = f32::from(u8::from(open));
        self.opens += (towards - self.opens).clamp(-dt * 3.4, dt * 3.4);
        self.beat = if held && wet {
            (self.beat + dt / 1.9).fract()
        } else {
            0.0
        };
        for sag in &mut self.sag {
            *sag -= *sag * (1.0 - (-dt * 5.0).exp());
        }
        let Some(feet) = facts.feet else {
            self.flight = Flight::Own;
            return;
        };
        (self.eye, self.feet, self.look) = (facts.eye, feet, facts.look);
        self.pace = facts.velocity;
        let walks = Walks {
            feet,
            velocity: facts.velocity,
            look: facts.look,
            wet,
            whale: matches!(self.show, Show::Hangs).then_some(berth),
            parasol: held.then_some(self.beat),
        };
        let was = self.flight;
        acts.speed = self.flight.step(dt, &walks, &mut self.sag);
        self.flight.sound(was, &walks, acts);
        if wet {
            acts.cue("sky-under", self.eye, 0.22);
        }
    }
}
