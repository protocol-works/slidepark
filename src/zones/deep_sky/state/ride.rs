//! Whoever is on her back when she sets out goes with her: a floor that moves, which one can walk about on
//! and leap from. At the jetty she breathes out, and that lifts them over her head onto the lawn.

use relic::prelude::*;

use super::super::plan::SET_DOWN;
use super::air::{WEIGHT, Walks};
use super::hull::Hull;
use crate::interact::film::Acts;

/// How far over her back somebody still goes with her, and how far into it they may be when they come
/// down on it.
const OVER: f32 = 14.0;
const INTO: f32 = 2.5;
/// Seconds she lies at the jetty before she breathes out, and how fast that carries one, metres per
/// second and seconds at least and at most.
const RESTS: f32 = 1.7;
const BLOWS: (f32, f32, f32) = (8.5, 2.6, 4.6);
/// How fast what is left of her pace wears off who has fallen from her, per second.
const WEARS: f32 = 0.9;

/// How she carries the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ride {
    /// Not at all, but for the pace they still have from her.
    Off { drift: Vec3 },
    /// Along: whether they stand, and for how many seconds she has lain still.
    On { stands: bool, rests: f32 },
    /// Through the air on her breath, for so many seconds more.
    Blown { left: f32 },
}

impl Default for Ride {
    fn default() -> Self {
        Self::Off { drift: Vec3::ZERO }
    }
}

impl Ride {
    /// Whether they are on her.
    #[cfg(test)]
    pub fn on(&self) -> bool {
        matches!(self, Self::On { .. })
    }

    /// Whether nothing else has a say in how they move.
    pub fn has(&self) -> bool {
        matches!(self, Self::On { stands: true, .. } | Self::Blown { .. })
    }

    /// Whether they stand on her.
    pub fn stands(&self) -> bool {
        matches!(self, Self::On { stands: true, .. })
    }

    /// Moves on by `dt` seconds. `was` and `now` are her a tick ago and now, if her back is a floor, and
    /// `moored` whether she lies at the jetty.
    pub fn step(
        &mut self,
        dt: f32,
        hulls: Option<(Hull, Hull)>,
        moored: bool,
        walks: &Walks,
        acts: &mut Acts,
    ) {
        let Walks { feet, velocity, .. } = *walks;
        *self = match (*self, hulls) {
            (_, None) => Self::default(),
            (Self::Blown { left }, _) if velocity.y == 0.0 || left < -1.5 => Self::default(),
            (Self::Blown { left }, _) => {
                let left = left - dt;
                let want = (SET_DOWN - feet).with_y(0.0) / left.max(0.25);
                let eased = velocity.lerp(want, 1.0 - (-dt * 4.0).exp());
                acts.speed = Some(eased.with_y(velocity.y));
                Self::Blown { left }
            }
            (Self::Off { drift }, Some((was, _)))
                if !was.back(feet).is_some_and(|(high, _)| {
                    velocity.y <= 0.3 && (-INTO..0.05).contains(&(feet.y - high))
                }) =>
            {
                let drift = drift * (-dt * WEARS).exp();
                acts.carry = drift * dt;
                Self::Off { drift }
            }
            (Self::Off { .. } | Self::On { .. }, Some((was, now))) => {
                let (stood, rests) = match *self {
                    Self::On { stands, rests } => (stands, rests),
                    _ => (false, 0.0),
                };
                let there = now.place(was.own(feet));
                let along = there - feet;
                let gap = now
                    .back(there)
                    .map(|(high, out)| (high, there.y - high, out))
                    .filter(|(_, gap, _)| *gap < OVER);
                acts.carry = along;
                let Some((high, gap, out)) = gap else {
                    return *self = Self::Off {
                        drift: along / dt.max(1e-4),
                    };
                };
                // Down a slope the feet stay on her.
                let near = if stood { 0.35 } else { 0.03 };
                let stands = velocity.y <= 0.3 && gap < near;
                if stands {
                    if !stood && velocity.y < -2.0 {
                        acts.cue("sky-flank", feet, (velocity.y * -0.09).min(1.0));
                    }
                    acts.stands = Some(high);
                    acts.carry += out.with_y(0.0) * ((0.74 - out.y).max(0.0) * 7.0 * dt);
                }
                let rests = if moored { rests + dt } else { 0.0 };
                if stands && rests > RESTS {
                    let way = SET_DOWN - there;
                    let left = (way.with_y(0.0).length() / BLOWS.0).clamp(BLOWS.1, BLOWS.2);
                    let up = way.y / left + WEIGHT * left * 0.5;
                    acts.stands = None;
                    acts.speed = Some(way.with_y(0.0) / left + Vec3::Y * up);
                    acts.cue("sky-throw", feet, 1.0);
                    Self::Blown { left }
                } else {
                    Self::On { stands, rests }
                }
            }
        };
    }
}
