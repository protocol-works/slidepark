//! What a wheel answers to the hand on it, from the first touch on and at both of its ends: what stands still in its
//! take trembles, and its needle knocks against its stop.

use std::f32::consts::TAU;

use super::super::plan::{Bay, HUBS, ease};
use super::super::take::LONG;
use super::{Cutting, Reel};
use crate::interact::film::Acts;

/// How far what trembles is off its moment at most, in seconds of the take, how often it goes to and fro in a second,
/// and how fast that is over.
const MOST: f32 = 0.030;
const OFTEN: f32 = 4.5;
const CALMS: f32 = 6.0;
/// How much a hand has to turn, in seconds of the take, for all of that.
const MOVES: f32 = 0.08;
/// How far the needle springs back from its stop, in radians, how long that takes, and how long a hand has to push on
/// for it to knock once more.
const SPRINGS: f32 = 0.16;
const KNOCKS: f32 = 0.45;

/// What one of the wheels answers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Feel {
    /// How much it trembles, `0.0..=1.0`, and where in that it is, in rounds.
    much: f32,
    round: f32,
    /// How fast its take goes by.
    speed: f32,
    /// From which of its ends the needle springs back, and for how long it has: from the first up, from the last down.
    knock: Option<(f32, f32)>,
}

impl Feel {
    /// Goes on by `dt`, in which the hand has turned the wheel by `hand` and its take stood at `reel` before, and now
    /// goes by at `speed`. Returns whether the needle has knocked.
    pub fn step(&mut self, dt: f32, hand: f32, reel: &Reel, speed: f32) -> bool {
        self.much = (self.much * (-CALMS * dt).exp() + hand.abs() / MOVES).min(1.0);
        self.round = if self.much > 0.01 {
            (self.round + OFTEN * dt).fract()
        } else {
            0.0
        };
        self.speed = speed;
        self.knock = self
            .knock
            .map(|(from, since)| (from, since + dt))
            .filter(|(_, since)| *since < KNOCKS);
        let at = reel.turned();
        let from = if hand < -1e-5 && at <= 1e-4 {
            1.0
        } else if hand > 1e-5 && at >= LONG - 1e-4 {
            -1.0
        } else {
            return false;
        };
        let knocks = self.knock.is_none();
        if knocks {
            self.knock = Some((from, 0.0));
        }
        knocks
    }

    /// How far off its moment the take is drawn: only while it hardly moves.
    fn off(&self) -> f32 {
        let slow = 1.0 - ease(self.speed.abs(), 0.3, 1.6);
        MOST * self.much * slow * (TAU * self.round).sin()
    }

    /// How far the needle is off its place, clockwise.
    fn springs(&self) -> f32 {
        self.knock.map_or(0.0, |(from, since)| {
            let k = since / KNOCKS;
            // Twice, the second time not as far.
            from * SPRINGS * (1.0 - k) * (1.0 - k) * (TAU * k).sin().abs()
        })
    }
}

impl Cutting {
    /// Lets the wheels answer the hands on them.
    pub(super) fn feel(&mut self, index: usize, dt: f32, hand: f32, speed: f32, acts: &mut Acts) {
        // Where whoever cuts the film turns it nobody has to be answered.
        let hand = if self.used[index] { hand } else { 0.0 };
        if self.feels[index].step(dt, hand, &self.reels[index], speed) {
            acts.note("cutting-moment", HUBS[index], 0.7, 0.62);
        }
    }

    /// The moment that is drawn in `bay`: the one on show, or next to it where it trembles.
    pub fn shown(&self, bay: Bay) -> f32 {
        (self.t(bay) + self.feels[bay as usize].off()).clamp(0.0, LONG)
    }

    /// How far what lies still in `bay` is off its place for that, `-1.0..=1.0`.
    pub fn trembles(&self, bay: Bay) -> f32 {
        self.feels[bay as usize].off() / MOST
    }

    /// The moment the needle of `bay` is at, and how far it has sprung back from its stop, clockwise in radians.
    pub fn needle(&self, bay: Bay) -> (f32, f32) {
        let index = bay as usize;
        (
            super::reel::moment(self.needles[index], bay.moments()),
            self.feels[index].springs(),
        )
    }
}
