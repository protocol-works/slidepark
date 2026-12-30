//! The airbed that the gust has carried down to the pool. One gets onto it from every side, it gives under a foot and
//! keeps whoever stands on it, and it goes back up with them when time does.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, ease};
use super::super::{gust, take};
use super::{Cutting, FLYERS, Hold};
use crate::interact::film::{Acts, Facts};
use crate::interact::spec::Pose3;
use crate::player::{RADIUS, STEP_HEIGHT};
use crate::zone::yaw_towards;

/// The toy it is for whoever stands next to it.
pub const AIRBED: usize = 4;
/// From how far away one can climb onto it, by the ground, from its middle, and how long that takes.
const NEAR: f32 = 2.6;
const CLIMBS: f32 = 0.55;
/// How long before it is down it is as good as that: a hand's breadth from where it comes to lie.
const LIES: f32 = 0.8;
/// How high over the straight way one goes there.
const OVER: f32 = 0.22;
/// How far it gives under whoever stands on it out there.
pub(super) const SAGS: f32 = 0.06;
/// How near to its edge one gets, and for how many seconds one has to go on walking to be let off it: nobody walks
/// over it without having noticed it.
const EDGE: Vec2 = Vec2::new(0.14, 0.10);
const INSISTS: f32 = 0.9;

impl Cutting {
    /// Where the airbed is: on its way, on the water, or on what stands up out of that.
    pub fn bed(&self) -> Pose3 {
        gust::bed(self.t(Bay::Deck), take::holds(self.t(Bay::Pool)))
    }

    /// The same as it is drawn at the moment `t` of its take.
    pub fn bed_at(&self, t: f32) -> Pose3 {
        gust::bed(t, take::holds(self.t(Bay::Pool)))
    }

    /// Whether it lies there: from the moment when it is as good as down on, however far past that the take is wound.
    pub(super) fn bed_is_down(&self) -> bool {
        self.stands(Bay::Deck) && Self::lies_at(self.t(Bay::Deck))
    }

    /// Whether it lies there at the moment `t` of its take.
    pub(super) fn lies_at(t: f32) -> bool {
        t > gust::DOWN - LIES
    }

    /// Whether it flies with somebody and has not come to a stop yet.
    fn is_on_its_way(&self) -> bool {
        self.hold == Hold::Flies && !self.stands(Bay::Deck)
    }

    /// Whether `feet` stand on the airbed that the gust has carried out over the pool.
    pub(super) fn aboard(&self, feet: Vec3) -> bool {
        let off = self.off_bed(feet);
        (self.is_on_its_way() || self.t(Bay::Deck) > gust::GUST + 0.02)
            && Self::within(off, RADIUS * 0.7)
            && off.y.abs() < 0.07
    }

    /// Whether `feet` are on that airbed or in a leap over it, once it has left the deck.
    pub(super) fn over_bed(&self, feet: Vec3) -> bool {
        let off = self.off_bed(feet);
        self.t(Bay::Deck) > gust::GUST + 0.3
            && Self::within(off, RADIUS * 0.7)
            && (-0.07..1.2).contains(&off.y)
    }

    /// Whether it still has whoever flies with it at `feet`.
    pub(super) fn has(&self, feet: Vec3) -> bool {
        let off = self.off_bed(feet);
        Self::within(off, RADIUS * 0.7) && (-0.25..1.2).contains(&off.y)
    }

    /// Where `feet` are, seen from the middle of its upper side as it has given, along its length and across it.
    fn off_bed(&self, feet: Vec3) -> Vec3 {
        let off = feet - self.bed().position + Vec3::Y * self.low(FLYERS + gust::CARPET);
        Self::turned().inverse() * off
    }

    fn turned() -> Quat {
        Quat::from_rotation_y(gust::heading(gust::CARPET))
    }

    /// Whether `off` is over it, or no more than `beside` next to it.
    fn within(off: Vec3, beside: f32) -> bool {
        off.x.abs() < gust::BED.x + beside && off.z.abs() < gust::BED.y + beside
    }

    /// Whether whoever is here can climb onto it from where they stand.
    pub(super) fn can_board(&self) -> bool {
        self.feet.is_some_and(|feet| {
            let far = (feet - self.bed().position).with_y(0.0).length();
            let stands = matches!(self.hold, Hold::Firm | Hold::Treads);
            stands
                && !self.beside
                && self.bed_is_down()
                && far < NEAR
                && feet.y < LEDGE - 0.3
                && !self.over_bed(feet)
        })
    }

    /// Whether it has come back to where it hangs round the shins of whoever stands on the deck there. It takes them up:
    /// it bears nobody who is in the middle of it.
    fn comes_round(&self, feet: Vec3) -> bool {
        let off = self.off_bed(feet);
        self.hold == Hold::Firm
            && self.stands_at(Bay::Deck, gust::GUST)
            && Self::within(off, 0.2)
            && (-STEP_HEIGHT..-0.2).contains(&off.y)
    }

    /// Takes whoever has reached out for the airbed onto it, and holds whoever is on it.
    pub(super) fn board(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if !self.can_board() {
            acts.absent_toys |= 1 << AIRBED;
        } else {
            acts.absent_toys &= !(1 << AIRBED);
            if let Some(feet) = self.feet.filter(|_| facts.used == Some(AIRBED)) {
                self.hold = Hold::Boards(feet, 0.0);
                acts.note("late-breath", self.bed().position, 0.4, 0.9);
            }
        }
        if let Some(feet) = self.feet.filter(|feet| self.comes_round(*feet)) {
            self.hold = Hold::Boards(feet, 0.0);
        }
        if let Hold::Boards(from, since) = self.hold {
            let since = since + dt;
            // As far in as it takes to stand on it well, or straight up through it.
            let through = from.y > LEDGE - 0.3;
            let (most, over) = if through {
                (gust::BED - EDGE, 0.0)
            } else {
                (Vec2::new(0.55, 0.15), OVER)
            };
            let off = Self::turned().inverse() * (from - self.bed().position);
            let own = Vec3::new(
                off.x.clamp(-most.x, most.x),
                0.0,
                off.z.clamp(-most.y, most.y),
            );
            let to = self.bed().position + Self::turned() * own;
            let k = ease(since, 0.0, CLIMBS);
            let feet = from.lerp(to, k) + Vec3::Y * (over * (PI * k).sin());
            let yaw = yaw_towards(Vec3::ZERO, facts.look.with_y(0.0));
            acts.put = Some((feet, yaw, facts.look.y.clamp(-1.0, 1.0).asin()));
            self.hold = if since < CLIMBS {
                Hold::Boards(from, since)
            } else {
                Hold::Firm
            };
            self.pushes = 0.0;
            return;
        }
        self.keeps(dt, facts, acts);
    }

    /// Nobody walks off it by accident out there: they have to mean it, or to jump.
    fn keeps(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let out = self.feet.filter(|feet| self.aboard(*feet)).map(|feet| {
            let off = self.off_bed(feet);
            let goes = Self::turned().inverse() * facts.velocity;
            let past = |off: f32, half: f32, goes: f32| {
                let out = goes * off.signum();
                if off.abs() + out * dt > half && out > 0.0 {
                    goes
                } else {
                    0.0
                }
            };
            Vec3::new(
                past(off.x, gust::BED.x - EDGE.x, goes.x),
                0.0,
                past(off.z, gust::BED.y - EDGE.y, goes.z),
            )
        });
        // Over the deck, where it has come from, anybody may get off it, but not before the next step is there.
        let flies = self.is_on_its_way() || self.t(Bay::Deck) > gust::GUST + 0.3;
        let out = out.filter(|_| flies);
        let Some(out) = out else {
            self.pushes = 0.0;
            return;
        };
        let pushed = out.length() > 0.2;
        self.pushes = if pushed { self.pushes + dt } else { 0.0 };
        if self.pushes < INSISTS || self.hold == Hold::Flies {
            acts.carry -= Self::turned() * out * dt;
        }
    }
}
