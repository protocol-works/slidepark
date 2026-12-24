//! What leads whoever is here up into the picture: how far they have got with the splash, the airbed and the gust, and
//! what the picture shows them of the way once they have not found it by themselves.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE};
use super::super::{gust, take};
use super::Cutting;

/// How long a splash stands there with nobody on it, and how long the gust hangs, before anything is said or shown.
pub const STANDS: f32 = 15.0;
pub const HANGS: f32 = 15.0;
/// How long somebody has been on the last lumps of the splash, all in all, and on the airbed that lies on it, before
/// anything is said of that; and after how long, or how many leaps, there it is said more plainly.
pub const TRIES: f32 = 4.0;
pub const WAITS: f32 = 4.0;
pub const LONGER: f32 = 15.0;
pub const LEAPS: u8 = 2;
/// How many of the lumps of the crown count as its end.
const LAST: usize = 3;
/// How near to a moment the take stands there.
const NEAR: f32 = 0.3;

/// What somebody knows of the splash as a way up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Climb {
    /// They have not set foot on it, though it has stood there for so many seconds.
    Unseen(f32),
    /// They have, have been on the last of it for so many seconds, and are not up on the ledge.
    Tries(f32),
    /// They have been up.
    Done,
}

impl Default for Climb {
    fn default() -> Self {
        Self::Unseen(0.0)
    }
}

/// What somebody has made of the airbed on the splash, and what is shown of the way it takes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Leads {
    /// What they have made of the splash.
    pub climb: Climb,
    /// Seconds for which the gust has hung there with nobody up on the deck yet.
    pub hung: f32,
    /// Seconds they have been on the airbed out there, or in a leap over it.
    pub waits: f32,
    /// How often they have leapt from it.
    pub leaps: u8,
    /// Whether they stand on it now.
    aboard: bool,
    /// How much of the way it took shows, how much of the way it will take, and how much of the splash that it would
    /// have to lie on.
    trail: f32,
    ahead: f32,
    missed: f32,
}

impl Cutting {
    /// Whether the take of `bay` stands at `at`.
    pub(super) fn stands_at(&self, bay: Bay, at: f32) -> bool {
        self.stands(bay) && (self.t(bay) - at).abs() < NEAR
    }

    /// Moves on what the room knows of whoever is here, and what it shows them.
    pub(super) fn lead(&mut self, dt: f32) {
        let t = self.t(Bay::Deck);
        let down = self.stands_at(Bay::Deck, gust::DOWN);
        if let Some(feet) = self.feet {
            self.climbs(feet, dt);
        }
        let up = self.leads.climb == Climb::Done;
        if self.feet.is_some() && !up && self.stands_at(Bay::Deck, gust::GUST) {
            self.leads.hung += dt;
        }
        let crown = self.stands_at(Bay::Pool, take::CROWN);

        let shows = t > gust::GUST + 0.6 && self.used[Bay::Deck as usize];
        let trail = down || (shows && self.leads.trail > 0.0);
        // From where it hangs until it is there.
        let goes = (gust::GUST - NEAR..gust::DOWN - NEAR).contains(&t);
        let ahead = goes && !up && self.leads.hung > HANGS;
        let missed = down && !crown && !self.beside;
        let eased = |now: f32, there: bool| {
            let to = if there { 1.0 } else { 0.0 };
            now + (to - now).clamp(-1.2 * dt, 0.45 * dt)
        };
        self.leads.trail = eased(self.leads.trail, trail);
        self.leads.ahead = eased(self.leads.ahead, ahead);
        self.leads.missed = eased(self.leads.missed, missed);
    }

    /// Goes by what somebody at `feet` does about the splash and the airbed.
    fn climbs(&mut self, feet: Vec3, dt: f32) {
        let over = self.over_bed(feet);
        let splash =
            self.stands_at(Bay::Pool, take::CROWN) || self.stands_at(Bay::Pool, take::SPRING);
        let on = self.stood_on(feet).filter(|index| *index < take::CLOTS);
        self.leads.climb = match (self.leads.climb, on) {
            (Climb::Done, _) => Climb::Done,
            // The airbed is that high on its way too.
            _ if feet.y > LEDGE - 0.1 && !over && on.is_none() => Climb::Done,
            // A leap or a step off it does not make them forget what they have tried.
            (Climb::Tries(since), Some(index))
                if (take::RIM - LAST..take::RIM).contains(&index) =>
            {
                Climb::Tries(since + dt)
            }
            (Climb::Tries(since), _) => Climb::Tries(since),
            (Climb::Unseen(_), Some(_)) => Climb::Tries(0.0),
            (Climb::Unseen(since), None) if splash => Climb::Unseen(since + dt),
            (Climb::Unseen(since), None) => Climb::Unseen(since),
        };
        let waits = over && self.stands(Bay::Deck);
        let aboard = waits && self.aboard(feet);
        if waits {
            self.leads.waits += dt;
            if self.leads.aboard && !aboard {
                self.leads.leaps = self.leads.leaps.saturating_add(1);
            }
        }
        self.leads.aboard = aboard;
    }

    /// How much of the way that the airbed has come shows in the air.
    pub fn trail(&self) -> f32 {
        self.leads.trail
    }

    /// How much of the way that it will take does, for whoever has let the gust hang there for long.
    pub fn ahead(&self) -> f32 {
        self.leads.ahead
    }

    /// How much of the splash shows that the airbed would have to lie on.
    pub fn missed(&self) -> f32 {
        self.leads.missed
    }
}
