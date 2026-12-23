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
        BALL => island(plan::LAWN, 4.072, 0.180, -3.435),
        BUOY => island(plan::VIEW, 1.9, 0.12, 1.7),
        _ => island(BEACH, -2.5155, 0.1429, -2.0925),
    }
}

/// How each of them lies there: the parasol on its side, with its top up the beach.
pub fn lies(item: usize) -> Quat {
    if item == PARASOL {
        Quat::from_xyzw(0.213_95, -0.218_06, -0.676_48, 0.670_11).normalize()
    } else {
        Quat::IDENTITY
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
    /// How far it leans back over the shoulder of whoever holds it.
    pub leans: f32,
    beat: f32,
    /// Where the player is, for whoever looks at them.
    pub eye: Vec3,
    pub feet: Vec3,
    pub look: Vec3,
    /// How fast they go.
    pub pace: Vec3,
    /// How much more than usual the next bounce throws them.
    lift: f32,
    /// By hole: seconds since a star came to it from the wrong side.
    pub refused: [f32; STARS],
}

/// Longer ago than anybody remembers.
const LONG_AGO: f32 = 1000.0;
/// How long a hole takes over saying no, and how often a star has to be lost before somebody says why.
pub const REFUSES: f32 = 1.6;
const LOSSES: u8 = 2;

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
            leans: 0.0,
            beat: 0.0,
            eye: plan::ARRIVAL + Vec3::Y * 1.62,
            feet: plan::ARRIVAL,
            look: Vec3::NEG_Z,
            pace: Vec3::ZERO,
            lift: 1.0,
            refused: [LONG_AGO; STARS],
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

impl Sky {
    /// Whether the player has just come through a hoop, from `before` to where they are.
    fn leaps(&mut self, before: Vec3, acts: &mut Acts) {
        let up = Vec3::Y * 0.9;
        for (at, way) in plan::hoops() {
            let (from, to) = (before + up - at, self.feet + up - at);
            let through = from.dot(way) * to.dot(way) <= 0.0 && from.distance(to) < 2.0;
            if !self.wet && through && to != from && to.length() < plan::HOOP && self.lift == 1.0 {
                self.lift = air::LIFTS;
                acts.cue("sky-hoop", at, 0.8);
            }
        }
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
        for since in &mut self.refused {
            *since += dt;
        }
        for index in 0..ITEMS {
            let around = thing::Around {
                wet,
                crossed,
                berth: matches!(self.show, Show::Hangs).then_some(berth),
                filled,
            };
            self.things[index].step(dt, index, facts, acts, &around);
            if let Some(hole) = self.things[index].knocks.take()
                && self.refused[hole] > REFUSES * 2.0
            {
                self.refused[hole] = 0.0;
                acts.cue("sky-not-so", self.things[index].pose.position, 0.8);
            }
            if let Some(hole) = self.things[index].hole() {
                filled[hole] = true;
                if self.things[index].shines() {
                    acts.step(hole);
                }
            }
        }

        acts.puzzled = self.things[..STARS].iter().any(|t| t.losses >= LOSSES);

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
        let leans = f32::from(u8::from(held));
        self.leans += (leans - self.leans) * (1.0 - (-dt * 7.0).exp());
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
        let before = std::mem::replace(&mut self.feet, feet);
        (self.eye, self.look) = (facts.eye, facts.look);
        self.pace = facts.velocity;
        self.leaps(before, acts);
        let walks = Walks {
            feet,
            velocity: facts.velocity,
            look: facts.look,
            wet,
            whale: matches!(self.show, Show::Hangs).then_some(berth),
            lift: self.lift,
            parasol: held.then_some(self.beat),
        };
        let was = self.flight;
        acts.speed = self.flight.step(dt, &walks, &mut self.sag);
        self.flight.sound(was, &walks, acts);
        // It is good for one bounce, and for none after both feet were on the ground.
        let stands = facts.velocity.y == 0.0 && self.flight == Flight::Own;
        if wet || stands || matches!((was, self.flight), (Flight::Own, Flight::Sunk { .. })) {
            self.lift = 1.0;
        }
        if wet {
            acts.cue("sky-under", self.eye, 0.22);
        }
    }
}
