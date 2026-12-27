//! A thing that nobody holds and that is not on its way anywhere yet: which way it falls, what is in its way, and
//! when somebody has to bring it back.

use relic::prelude::*;

use super::super::super::plan::{self, BED, CLOUD, FUNNEL, FUNNEL_RADIUS, SURFACE};
use super::super::way::Way;
use super::super::{STARS, home};
use super::{Around, At, Thing, Wrong};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive};

/// How heavily things rise that are of the sea, and fall that are of the air, in the air and in the
/// water.
const RISES: f32 = 0.2;
const FALLS_BY: f32 = 0.42;
const SINKS: f32 = 0.12;
/// How fast water takes the speed out of them, per second.
const DRAG: f32 = 1.3;
/// Seconds a star goes its own wrong way before it sails back.
const SHOWS: f32 = 1.1;
/// For how many seconds after a star was let go of in the sea the goggles may still be on their way to the night:
/// they take almost a tenth of a second to let go of a picture, and whoever is as quick as that means the night.
pub const TURNS: f32 = 0.15;
/// How far round the hole in the beach the sand slides, and how fast it takes a thing along.
const SLIDES: f32 = 2.4;
const SLIDE_SPEED: f32 = 1.1;

impl Thing {
    /// A star that has just left a hand at `speed`: with the sea in it, and at night, it goes home to the
    /// open place that is nearest, from wherever that was.
    pub fn lets_go(&mut self, speed: Vec3, around: &Around) {
        let from = self.pose.position;
        self.velocity = speed;
        self.wrong = match (around.wet, self.wet) {
            (false, false) => Some(Wrong::Heavy),
            // In the sea the goggles may be turning yet: see [`TURNS`].
            (true, _) | (false, true) => None,
        };
        let place = around
            .nearest(from)
            .filter(|_| !around.wet && self.wet && around.hangs);
        self.at = match place {
            Some(hole) => {
                let (own, out) = plan::hole(hole);
                let (to, out) = (around.hull.place(own), around.hull.berth.turn * out);
                let way = Way::round(from, speed, to, out, &around.hull);
                At::Goes { hole, way, t: 0.0 }
            }
            None => At::Loose(0.0),
        };
    }

    /// Sets out for where it is found.
    pub(super) fn sails(&mut self, index: usize, around: &Around) {
        let (from, to) = (self.pose.position, home(index));
        let way = if index < STARS {
            Way::round(from, self.velocity, to, Vec3::Y, &around.hull)
        } else {
            Way::over(from, to)
        };
        self.at = At::Returns { way, t: 0.0 };
    }

    /// One tick of a star that does not go home: for a moment one sees which way it wants to go, and then it
    /// sails back. If it gets night right after it was let go of, that was meant for the night. `gone` is how
    /// many seconds ago that was, before this tick and after it.
    pub(super) fn strays(
        &mut self,
        dt: f32,
        index: usize,
        gone: (f32, f32),
        acts: &mut Acts,
        around: &Around,
    ) {
        if around.crossed && !around.wet && self.wet && gone.0 <= TURNS {
            self.lets_go(self.velocity, around);
            if self.goes() {
                acts.cue("sky-drawn", self.pose.position, 0.9);
                return;
            }
        }
        if around.wet && gone.0 < TURNS && gone.1 >= TURNS {
            self.wrong = Some(Wrong::Asleep);
        }
        if around.wet {
            self.velocity *= (-DRAG * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        }
        if gone.1 > SHOWS || self.is_lost(around.wet) {
            acts.cue("sky-lost", self.pose.position, 0.6);
            self.losses = self.losses.saturating_add(1);
            self.sails(index, around);
        }
    }

    /// How it falls.
    pub(super) fn weight(&self, wet: bool) -> Fall {
        match (self.wet, wet) {
            (true, _) => Fall::up(RISES),
            (false, false) => Fall::down(FALLS_BY),
            (false, true) => Fall::down(SINKS),
        }
    }

    /// One tick of anything else on its own in the air or the water: off her skin, down with the sand, or away.
    pub(super) fn flies(
        &mut self,
        dt: f32,
        index: usize,
        acts: &mut Acts,
        around: &Around,
        first: bool,
    ) {
        let at = self.pose.position;
        let off = (at - FUNNEL).with_y(0.0);
        let sand = !around.wet && (FUNNEL.y - 9.0..FUNNEL.y + 0.7).contains(&at.y);
        if !first && sand && off.length() < SLIDES {
            // The sand of the beach runs into its hole and takes along what lies on it; in there a
            // thing falls down the middle.
            let to = if off.length() < FUNNEL_RADIUS * 0.6 {
                -off * 2.0
            } else {
                -off.normalize_or_zero() * SLIDE_SPEED
            };
            let wish = Vec3::new(to.x, self.velocity.y, to.z);
            self.velocity = wish + (self.velocity - wish) * (-7.0 * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        } else if around.hangs
            && let Some((deep, out)) = around.hull.against(at, 0.18)
        {
            let into = self.velocity.dot(out);
            if into < 0.0 || deep > 0.3 {
                if into < -1.2 {
                    acts.cue("sky-tink", at, 0.6);
                }
                self.velocity += out * ((-into).max(0.0) * 1.35 + deep.min(1.0) * 2.0);
                acts.drives.push((index, Drive::Free(self.velocity)));
            }
        } else if around.wet && self.velocity.length() > 0.05 {
            self.velocity *= (-DRAG * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        }
        if self.is_lost(around.wet) {
            acts.cue("sky-lost", at, 0.6);
            self.sails(index, around);
        }
    }

    /// Whether nobody can fetch it from where it is.
    pub(super) fn is_lost(&self, wet: bool) -> bool {
        let at = self.pose.position;
        let off = (at - plan::MIDDLE).with_y(0.0).length();
        let deep = if wet { BED - 0.2 } else { CLOUD - 0.6 };
        at.y < deep || at.y > SURFACE - 0.5 || off > plan::EDGE + 6.0
    }
}
