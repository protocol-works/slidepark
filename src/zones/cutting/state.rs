//! What the hand on the wheel does to the take, and what the take does to whoever climbs about in it:
//! time that stands still bears them, and lets them down gently when it goes on.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::take::{self, CLOTS, LONG, MOMENTS, POOL, RIM, WIDE};
use crate::interact::film::{Acts, Facts, Machine, Story, Year};
use crate::interact::runtime::ToyState;
use crate::player::{Footing, RADIUS};

/// The wheel, among the toys.
pub const WHEEL: usize = 0;
/// The surface of the water, among the barriers.
pub const SURFACE: u32 = 0;
/// The ball, among the decks, after the lumps of water.
pub const BALL: usize = CLOTS;
/// Things in the air that bear somebody.
pub const PERCHES: usize = CLOTS + 1;

/// Seconds of the take for a whole turn of the wheel.
pub const ROUND: f32 = 4.0;
/// Where it stands when somebody comes in: a diver hangs in the air.
const START: f32 = MOMENTS[0];
/// How much slower time goes by at a moment that is worth stopping at, and for how long.
const DWELLS: (f32, f32) = (0.8, 0.6);
/// Seconds of the take that go by in one with the diamond on, backwards.
const DIAMOND: f32 = 0.8;
/// Slower than this, in seconds of the take per second, it stands still, once it has done so for a moment.
const STILL: f32 = 0.012;
const SETS: f32 = 0.10;
/// How much somebody weighs who was let down, against how much they weigh otherwise.
const FLOATS: f32 = 0.14;
/// How far a lump gives under a foot, and how fast.
const GIVES: f32 = 0.045;
const SOFT: f32 = 13.0;

/// The moment the wheel shows when it has been turned by `turned` seconds of the take. It goes by more
/// slowly at the moments that are worth stopping at.
pub fn moment(turned: f32) -> f32 {
    let (slow, wide) = DWELLS;
    let dwell = |at: f32| {
        let u = (turned - at) / wide;
        slow * wide * u * (-u * u).exp()
    };
    turned - MOMENTS.into_iter().map(dwell).sum::<f32>()
}

/// Whoever is in the bay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    /// They stand, walk and jump as anywhere.
    #[default]
    Firm,
    /// Time went on under them, and they sink as the water does; how low they were last, and for how
    /// many seconds they have not got any lower.
    LetDown(f32, f32),
}

/// A lump of water with somebody on it, or not.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spring {
    /// How far it has given, and how fast it does.
    low: f32,
    speed: f32,
    /// Whether somebody stands on it.
    laden: bool,
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct Cutting {
    /// How far the wheel has been turned, in seconds of the take.
    turned: f32,
    /// How far the hand has turned it altogether, when last seen.
    hand: Option<f32>,
    /// Seconds for which time has stood still.
    rests: f32,
    /// Which of [`MOMENTS`] have gone by.
    past: usize,
    hold: Hold,
    springs: [Spring; PERCHES],
    /// Where somebody last landed on a lump, and how long ago.
    rung: (Vec3, f32),
    /// The feet of whoever is in the room.
    feet: Option<Vec3>,
}

impl Default for Cutting {
    fn default() -> Self {
        Self {
            turned: START,
            hand: None,
            rests: 1.0,
            past: 0,
            hold: Hold::Firm,
            springs: [Spring::default(); PERCHES],
            rung: (Vec3::ZERO, f32::INFINITY),
            feet: None,
        }
    }
}

/// Where thing `index` of those that bear somebody has its upper side at `t`, and how far that
/// reaches, if it is over the water.
pub fn perch(index: usize, t: f32) -> Option<(Vec3, f32)> {
    if index == BALL {
        let top = take::ball(t).position + Vec3::Y * take::BALL;
        return Some((top, 0.30));
    }
    let wide = if index < RIM { WIDE.0 } else { WIDE.1 };
    take::clot(index, t)
        .filter(|at| at.y > 0.08)
        .map(|at| (at, wide))
}

impl Cutting {
    /// The moment on show.
    pub fn t(&self) -> f32 {
        moment(self.turned)
    }

    /// How far round the wheel is, clockwise, in radians.
    pub fn wheel(&self) -> f32 {
        self.turned / ROUND * TAU
    }

    /// Whether time stands still.
    pub fn stands(&self) -> bool {
        self.rests >= SETS
    }

    /// How far time has set, `0.0..=1.0`: for the looks of it only.
    pub fn set(&self) -> f32 {
        ((self.rests - SETS) * 4.0).clamp(0.0, 1.0)
    }

    /// How far lump `index` has given.
    pub fn low(&self, index: usize) -> f32 {
        self.springs.get(index).map_or(0.0, |spring| spring.low)
    }

    /// Where a drop is drawn that is at `at`: it makes room for whoever walks through it, and
    /// trembles when they land near by.
    pub fn nudged(&self, at: Vec3) -> Vec3 {
        let mut to = at;
        if let Some(feet) = self.feet {
            const CLEAR: f32 = 0.40;
            const FAR: f32 = 0.85;
            let off = (at - feet).with_y(0.0);
            let (apart, high) = (off.length(), at.y - feet.y);
            if apart < FAR && (-0.05..2.1).contains(&high) {
                let ends = ((2.1 - high) * 3.0).clamp(0.0, 1.0);
                let out = CLEAR + (FAR - CLEAR) * apart / FAR - apart;
                to += off.normalize_or(Vec3::X) * out * ends;
            }
        }
        let (from, since) = self.rung;
        if since < 1.6 {
            let off = at - from;
            let apart = off.length();
            // It runs outwards through them.
            let own = since - apart * 0.12;
            if own > 0.0 {
                let swing = 0.035 * (-3.2 * own).exp() * (-apart * 0.9).exp();
                to += off.normalize_or(Vec3::Y) * (swing * (own * 34.0).sin());
            }
        }
        to
    }

    /// How near the eyes of whoever is in the room are to `at`.
    pub fn near(&self, at: Vec3) -> f32 {
        const EYE: f32 = 1.62;
        let eye = self.feet.map(|feet| feet + Vec3::Y * EYE);
        eye.map_or(f32::INFINITY, |eye| eye.distance(at))
    }

    /// How a lump quivers since somebody landed on it, for the looks of it only.
    pub fn quiver(&self, at: Vec3) -> f32 {
        let (from, since) = self.rung;
        if since > 2.0 || from.distance(at) > 0.6 {
            return 0.0;
        }
        (-3.0 * since).exp() * (since * 21.0).cos()
    }

    /// Moves time on by what the hand did, or by itself with the diamond on. Returns how fast it went.
    fn turn(&mut self, dt: f32, facts: &Facts<'_>) -> f32 {
        let hand = facts.toys.get(WHEEL).map_or(0.0, ToyState::turns);
        let by = self.hand.map_or(0.0, |was| hand - was) * ROUND;
        self.hand = Some(hand);
        let own = if facts.year == Year::Beside {
            -DIAMOND * dt
        } else {
            0.0
        };
        let was = self.t();
        // The take has two ends, and the hand feels the way back at once.
        self.turned = (self.turned + by + own).clamp(0.0, LONG);
        (self.t() - was) / dt
    }

    /// Whether `feet` are over the water, wherever that is.
    fn over_water(feet: Vec3) -> bool {
        let reach = Vec3::new(RADIUS, 0.0, RADIUS) * 0.5;
        let (low, high) = (POOL.0 + reach, POOL.1 - reach);
        feet.x > low.x && feet.x < high.x && feet.z > low.z && feet.z < high.z
    }

    /// Lets down gently whoever stands on what gives way.
    fn let_down(&mut self, dt: f32, moves: bool) {
        self.hold = match (self.hold, self.feet) {
            (_, None) => Hold::Firm,
            (Hold::Firm, Some(feet)) => {
                if moves && Self::over_water(feet) && feet.y > 0.05 - take::DEEP {
                    Hold::LetDown(feet.y, 0.0)
                } else {
                    Hold::Firm
                }
            }
            (Hold::LetDown(low, rests), Some(feet)) => {
                let sinks = feet.y < low - 0.02 * dt;
                let rests = if sinks { 0.0 } else { rests + dt };
                if !Self::over_water(feet) || rests > 0.12 {
                    Hold::Firm
                } else {
                    Hold::LetDown(feet.y, rests)
                }
            }
        };
    }

    /// The lump somebody at `feet` stands on.
    fn stood_on(&self, feet: Vec3) -> Option<usize> {
        let t = self.t();
        let over = |index: usize| {
            let (top, wide) = perch(index, t)?;
            let apart = (feet - top).with_y(0.0).length();
            let high = (feet.y - (top.y - self.low(index))).abs();
            (apart < wide + 0.26 && high < 0.07).then_some((index, apart))
        };
        (0..PERCHES)
            .filter_map(over)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

impl Machine for Cutting {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        *self = Self::default();
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.feet = facts.feet;
        let speed = self.turn(dt, facts);
        let moves = speed.abs() > STILL;
        let stood = self.stands();
        self.rests = if moves { 0.0 } else { self.rests + dt };
        let stands = self.stands();
        let t = self.t();
        self.let_down(dt, !stands);
        acts.footing = match self.hold {
            Hold::Firm => Footing::default(),
            Hold::LetDown(..) => Footing::air(FLOATS),
        };

        // What one hears of the wheel: a click at every moment that is worth it.
        let past = MOMENTS.iter().filter(|at| **at <= t).count();
        let hub = super::HUB;
        if past != self.past && facts.feet.is_some() {
            acts.cue("cutting-moment", hub, 0.8);
        }
        self.past = past;
        if stands && !stood && facts.feet.is_some() {
            acts.cue("cutting-stands", take::ENTRY + Vec3::Y, 0.6);
        }

        // Who lands on a lump makes it ring, higher from one to the next.
        self.rung.1 += dt;
        let on = facts
            .feet
            .filter(|_| stands)
            .and_then(|feet| self.stood_on(feet));
        for (index, spring) in self.springs.iter_mut().enumerate() {
            let laden = on == Some(index);
            if laden && !spring.laden {
                let at = perch(index, t).map_or(Vec3::ZERO, |(top, _)| top);
                self.rung = (at, 0.0);
                let note = match index {
                    0 => "cutting-note-1",
                    1 | 5 => "cutting-note-2",
                    2 | 6 => "cutting-note-3",
                    3 | BALL => "cutting-note-4",
                    _ => "cutting-note-5",
                };
                acts.cue(note, at, 0.9);
            }
            spring.laden = laden;
            // It gives without swinging back, so that nobody is shaken.
            let to = if laden { GIVES } else { 0.0 };
            let pull = SOFT * SOFT * (to - spring.low) - 2.0 * SOFT * spring.speed;
            spring.speed += pull * dt;
            spring.low += spring.speed * dt;
        }

        // What bears them, and where.
        acts.barrier(SURFACE, !stands);
        for index in 0..PERCHES {
            let there = perch(index, t).filter(|_| stands);
            acts.deck(index as u32, there.is_none());
            if let (Some((top, _)), Some(deck)) = (there, acts.decks.get_mut(index)) {
                *deck = top - Vec3::Y * self.low(index);
            }
        }
    }
}
