//! The telescope on the lookout: whoever turns it is shown where one of the missing stars is, and the next time where
//! another one is. It swings there by itself; whoever stands at it goes on looking where they look.

use relic::prelude::*;

use super::super::plan::{CAUGHT, SCOPE};
use super::STARS;
use super::thing::{At, Thing};
use crate::interact::film::Acts;

/// Where it points before anybody has turned it: up at the stars.
const RESTS: Vec3 = Vec3::new(-0.30, 0.86, -0.40);
/// How fast it swings, in radians per second.
const SWINGS: f32 = 1.5;
/// Seconds its light takes to the star, seconds it shines, and seconds it takes to go out.
const REACHES: f32 = 0.7;
const SHINES: f32 = 9.0;
const FADES: f32 = 1.5;
/// It looks over the edge of the island: what lies lower than this is shown by the thread of light over it.
const LOWEST: f32 = SCOPE.y - 0.4;

/// By star: what is read as soon as it points there.
const FINDS: [&str; STARS] = [
    "A star, down through the cloud",
    "A star, on the lamp post",
    "A star, in the butterfly net on the small rock",
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Does {
    #[default]
    Rests,
    /// On its way to that star.
    Swings(usize),
    /// Shines at it, since so many seconds.
    Shows(usize, f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Scope {
    /// The way it points, of length one.
    pub way: Vec3,
    does: Does,
    /// The star it was turned to last.
    last: usize,
}

impl Default for Scope {
    fn default() -> Self {
        Self {
            way: RESTS.normalize(),
            does: Does::Rests,
            last: STARS - 1,
        }
    }
}

/// Whether `star` is still to be found.
fn missing(star: &Thing) -> bool {
    star.hole().is_none() && star.at != At::Held && !star.leaves()
}

/// What the telescope points at to show `star`.
pub fn shown_at(star: &Thing) -> Vec3 {
    let at = match star.at {
        // It comes back there, wherever it is by now.
        At::Falls(_) => CAUGHT,
        _ => star.pose.position,
    };
    at.with_y(at.y.max(LOWEST))
}

impl Scope {
    /// Moves on by `dt`; `used` is whether somebody has just turned it.
    pub fn step(&mut self, dt: f32, used: bool, stars: &[Thing], acts: &mut Acts) {
        if used {
            let next = (1..=STARS)
                .map(|k| (self.last + k) % STARS)
                .find(|star| missing(&stars[*star]));
            if let Some(star) = next {
                (self.last, self.does) = (star, Does::Swings(star));
            } else {
                acts.toast = Some(if stars.iter().any(|star| star.at == At::Held) {
                    "Nothing. The last one is in your hand"
                } else {
                    "Nothing. None of her stars is missing"
                });
            }
        }
        self.does = match self.does {
            Does::Swings(star) | Does::Shows(star, _) if !missing(&stars[star]) => Does::Rests,
            Does::Swings(star) => {
                if self.turns(shown_at(&stars[star]), dt) {
                    acts.toast = Some(FINDS[star]);
                    acts.cue("sky-tink", SCOPE, 0.7);
                    Does::Shows(star, 0.0)
                } else {
                    Does::Swings(star)
                }
            }
            Does::Shows(star, since) if since < SHINES => {
                self.turns(shown_at(&stars[star]), dt);
                Does::Shows(star, since + dt)
            }
            _ => Does::Rests,
        };
    }

    /// Turns it towards `to`. Returns whether it points there.
    fn turns(&mut self, to: Vec3, dt: f32) -> bool {
        let to = (to - SCOPE).normalize_or(self.way);
        let (off, most) = (self.way.angle_between(to), SWINGS * dt);
        if off <= most {
            self.way = to;
            return true;
        }
        let about = (self.way.cross(to)).normalize_or(self.way.any_orthonormal_vector());
        self.way = (Quat::from_axis_angle(about, most) * self.way).normalize();
        false
    }

    /// The star it shines at, how far its light has come on the way there, and how bright it is.
    pub fn shines(&self) -> Option<(usize, f32, f32)> {
        let Does::Shows(star, since) = self.does else {
            return None;
        };
        let left = ((SHINES - since) / FADES).clamp(0.0, 1.0);
        Some((star, (since / REACHES).min(1.0), left))
    }
}
