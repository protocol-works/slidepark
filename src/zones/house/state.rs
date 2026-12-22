//! What happens in the picture house, as pure state: sandbags that weigh something only while there
//! is colour about, the fire shutter on the other end of their rope, the door that is only painted
//! on, the popcorn, and the guests.

use relic::prelude::*;

use super::corn::{self, Corn};
use super::rig::{BAGS, DOOR};
use crate::interact::film::{Acts, Facts, Leak, Machine, Year};
use crate::zones::guests::{Act, Bearing, Manner};

/// Indices of the things, the spots and the puzzle's steps.
pub const BALL: usize = 0;
pub const SPOT_BAGS: usize = 0;
pub const SPOT_DOOR: usize = 1;
pub const SPOT_CORN: usize = 2;
pub const STEP_SHUTTER: usize = 0;
pub const STEP_DOOR: usize = 1;
/// The flag that is up once the way is open, in both years.
pub const FLAG_OPEN: u32 = 0;

/// How many have come before the doors open, and which seats they took: row, side and number.
pub const GUESTS: usize = 5;
pub const TAKEN: [(u32, f32, u32); GUESTS - 1] =
    [(0, -1.0, 1), (0, 1.0, 2), (3, -1.0, 4), (5, 1.0, 1)];
/// How far the colour of the slide reaches that brought the player here: it is of another time.
const SLIDE: Leak = Leak::new(Vec3::new(3.4, 2.2, -7.7), 2.3);

/// How far the shutter stands open by the one bag that was never quite grey.
const AJAR: f32 = 0.05;
/// How fast the shutter gains speed on its way up and down, in door heights per second squared.
const PULL: (f32, f32) = (2.6, 5.2);
/// Seconds without progress until a guest points, and the time between two tips of a hat.
const PATIENCE: f32 = 60.0;
const POLITE: f32 = 7.0;

/// The state of the room.
#[derive(Clone, Debug)]
pub struct House {
    /// How much the bags weigh, `0.0..=1.0`.
    pub weight: f32,
    /// How far up the shutter is, `0.0..=1.0`, and how fast it moves.
    pub shutter: f32,
    speed: f32,
    /// How much of the painted door is a real one, and how far that is open.
    pub real: f32,
    pub door: f32,
    /// Seconds of the handle's rattling.
    pub rattle: f32,
    /// The popcorn.
    pub corn: Corn,
    /// Everybody who came early.
    pub guests: [Manner; GUESTS],
    /// Seconds until the next hat is lifted.
    manners: f32,
    /// Seconds.
    pub time: f32,
    /// The year on show.
    pub year: Year,
    /// Reels brought back.
    pub reels: u8,
    /// Where the ball is, and how much colour it brings.
    pub shine: (Vec3, f32),
}

impl Default for House {
    fn default() -> Self {
        let seat = |k: usize| {
            let (row, side, index) = TAKEN[k];
            Manner::new(
                crate::zones::cinema::seats::place(row, side, index),
                0.0,
                Bearing::Seated,
            )
        };
        Self {
            weight: 0.0,
            shutter: AJAR,
            speed: 0.0,
            real: 0.0,
            door: 0.0,
            rattle: 0.0,
            corn: Corn::new(),
            guests: [
                Manner::new(
                    Vec3::new(-6.15, 0.0, -3.55),
                    -std::f32::consts::FRAC_PI_2,
                    Bearing::Standing,
                ),
                seat(0),
                seat(1),
                seat(2),
                seat(3),
            ],
            manners: 2.0,
            time: 0.0,
            year: Year::Today,
            reels: 0,
            shine: (Vec3::ZERO, 0.0),
        }
    }
}

impl House {
    /// How much a flower at `at` has opened, `0.0..=1.0`.
    pub fn bloom(&self, at: Vec3) -> f32 {
        let (ball, shine) = self.shine;
        shine * (1.6 - at.distance(ball) / 1.6).clamp(0.0, 1.0)
    }

    /// What everybody looks at: what matters next.
    fn matter(facts: &Facts<'_>) -> Vec3 {
        let ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        if facts.is_done(STEP_SHUTTER) {
            DOOR
        } else if let Some(ball) = ball.filter(|_| facts.warm(SPOT_BAGS)) {
            ball
        } else {
            BAGS
        }
    }

    /// Moves the shutter on the rope of the bags.
    fn haul(&mut self, dt: f32, acts: &mut Acts) {
        let up = self.weight > 0.6;
        self.speed += if up { PULL.0 } else { -PULL.1 } * dt;
        self.shutter += self.speed * dt;
        if self.shutter > 1.0 {
            if self.speed > 0.4 {
                acts.cue("shutter-top", DOOR + Vec3::Y, 0.7);
            }
            self.shutter = 1.0;
            self.speed *= -0.22;
        }
        if self.shutter < AJAR {
            if self.speed < -0.4 {
                acts.cue("shutter-slam", DOOR, 1.0);
            }
            self.shutter = AJAR;
            self.speed *= -0.18;
        }
        if self.speed.abs() < 0.12 && (self.shutter <= AJAR || self.shutter >= 1.0) {
            self.speed = 0.0;
        }
    }

    fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = Self::matter(facts);
        self.manners -= dt;
        let ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        let drained = facts.holds(BALL) && !facts.coloured(BALL);
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(Some(matter));
            let near = ball.is_some_and(|at| at.distance(guest.head()) < 1.7);
            // They greet colour, and to a ball that has lost its own they show where the goggles
            // sit.
            let greets = near && facts.coloured(BALL);
            let nearest = index == 1;
            if self.manners <= 0.0 && (greets || (drained && nearest)) {
                guest.tip();
                self.manners = POLITE;
            } else if facts.stuck > PATIENCE && index == 0 {
                guest.act(Act::Point(matter));
            } else {
                guest.act(Act::Rest);
            }
            guest.step(dt);
        }
    }
}

impl Machine for House {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _reels: u8) {
        let is_done = |step: usize| done & (1 << step) != 0;
        if is_done(STEP_SHUTTER) {
            (self.weight, self.shutter, self.speed) = (1.0, 1.0, 0.0);
        }
        if is_done(STEP_DOOR) {
            (self.real, self.door) = (1.0, 1.0);
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.year = facts.year;
        self.reels = facts.reels;
        let there = facts.coloured(BALL) && facts.year == Year::Film;
        if let Some(ball) = facts.items.get(BALL) {
            let to = f32::from(u8::from(there));
            let ease = 1.0 - (-2.4 * dt).exp();
            self.shine = (
                ball.pose.position,
                self.shine.1 + (to - self.shine.1) * ease,
            );
        }
        if facts.year == Year::Film {
            acts.leaks.push(SLIDE);
        }
        // Today a rope that long is long gone, and the shutter stands as the film left it.
        if facts.year == Year::Film {
            let ease = 1.0 - (-7.0 * dt).exp();
            let warm = |spot: usize| f32::from(u8::from(facts.warm(spot)));
            self.weight += (warm(SPOT_BAGS) - self.weight) * ease;
            let warmth = facts.warmth.get(SPOT_DOOR).copied().unwrap_or_default();
            self.real += (warmth - self.real) * ease;
            self.haul(dt, acts);
            let heavy = facts.warm(SPOT_CORN);
            let landed = self.corn.step(dt, heavy);
            if landed > 0 {
                acts.cue("popcorn", corn::AT, (landed as f32 * 0.08).min(1.0));
            }
            self.receive(dt, facts);
        }
        let open = facts.is_done(STEP_DOOR) && self.shutter > 0.9;
        let was = self.door;
        self.door = (self.door + if open { dt / 1.6 } else { -dt / 1.6 }).clamp(0.0, 1.0);
        if was == 0.0 && self.door > 0.0 {
            acts.cue("door-opens", DOOR, 0.9);
        }
        // The handle turns real and rattles while there is colour near and nothing opens yet.
        self.rattle = if self.real > 0.5 && !open {
            self.rattle + dt
        } else {
            0.0
        };
        acts.way = Some(self.door > 0.7);
        acts.barrier(0, self.door > 0.7);
        acts.flag(FLAG_OPEN, self.door > 0.0);
    }
}
