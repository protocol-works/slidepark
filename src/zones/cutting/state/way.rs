//! The way out of the room, and what is said of it.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, WAY_OUT};
use super::super::{gust, slide, take, tower};
use super::{CHAIN, Climb, Cutting, KEY};
use crate::interact::film::{Acts, Drive, Facts, Remark};

/// How much water there has to be in the slide.
const ENOUGH: f32 = 0.5;
/// For how long after the padlock there is more to look at than the slide.
const LOOKS: f32 = 7.0;

/// How long somebody looks at a splash that stands there, and tries to get up on it, before anything is
/// said of it.
const LOOKS_AT_IT: f32 = 25.0;
const TRIES: f32 = 45.0;

impl Cutting {
    /// Goes by what whoever is here does about the splash. Returns what there is to say of it, once they
    /// have not found out for themselves.
    fn climbs(&mut self, dt: f32) -> Option<&'static str> {
        let feet = self.feet?;
        let near = |bay: Bay, at: f32| self.stands(bay) && (self.t(bay) - at).abs() < 0.3;
        let splash = near(Bay::Pool, take::CROWN) || near(Bay::Pool, take::SPRING);
        let all = splash && near(Bay::Deck, gust::GUST);
        self.climb = match self.climb {
            Climb::Done => Climb::Done,
            _ if feet.y > LEDGE - 0.3 => Climb::Done,
            Climb::Unseen(_) if Self::over_nothing(feet) == Some(Bay::Pool) => Climb::Tries(0.0),
            Climb::Unseen(since) if all => Climb::Unseen(since + dt),
            Climb::Unseen(since) => Climb::Unseen(since),
            Climb::Tries(since) => Climb::Tries(since + dt),
        };
        match self.climb {
            Climb::Unseen(since) if all && since > LOOKS_AT_IT => {
                Some("The splash stands there like a stair.")
            }
            Climb::Tries(since) if since > TRIES && self.used[0] => {
                Some("That water was higher a moment ago.")
            }
            _ => None,
        }
    }

    /// The way out: its chain, its water, and what is said of them.
    pub(super) fn way(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if !self.unlocked && facts.cradled.first() == Some(&Some(KEY)) {
            self.unlocked = true;
            acts.cue("cutting-chain", tower::PADLOCK, 0.9);
        }
        if self.unlocked {
            self.dropped = (self.dropped + dt / 0.7).min(1.0);
            // The key stays in the lock, and goes down with it.
            let key = tower::locked(self.chain());
            acts.drives.push((KEY, Drive::To(key)));
        }
        let open = self.chain() > 0.6;
        let t = self.t(Bay::Tower);
        let wet = tower::water(t) > ENOUGH;
        // It has not run yet, or it has.
        let early = t < tower::WATER;
        let dry = if early {
            "Dry. It has not been turned on yet"
        } else {
            "Dry. It ran earlier"
        };
        acts.barrier(CHAIN, open);
        acts.way = Some(open && wet);
        acts.shut = Some(match (open, wet) {
            (false, true) => "There is a chain across it",
            (false, false) => "Dry, and there is a chain across it",
            _ => dry,
        });
        let kept = self.loans.key.is_kept();
        let climb = self.climbs(dt);
        acts.objective = Some(match (open, wet, kept) {
            // First there is something to be seen.
            (true, true, _) if self.unlocked && self.lets_go < LOOKS => "The afternoon lets go.",
            (true, true, _) => "The slide is open.",
            (true, false, _) if early => "The slide runs a little later.",
            (true, false, _) => "The slide ran earlier.",
            _ if climb.is_some() => climb.unwrap_or_default(),
            (false, _, true) => "A key, and a chain up by the slide.",
            _ if self.used == [false; 3] => "The way out is up in the picture.",
            _ => "Somebody had a key to that chain.",
        });
        if !open {
            acts.remarks.push(Remark {
                of: "chain",
                says: if kept {
                    "Locked, with a padlock in the middle of it"
                } else {
                    "Locked. Somebody took it off before they went home"
                },
                at: tower::PADLOCK,
                radius: 0.55,
                reach: 9.0,
            });
        } else if !wet {
            acts.remarks.push(Remark {
                of: "slide",
                says: dry,
                at: WAY_OUT + Vec3::new(0.0, 0.9, -0.2),
                radius: 0.8,
                reach: 9.0,
            });
        }
        acts.remarks.push(Remark {
            of: "steps",
            says: "The rest of them is off the picture",
            at: slide::STAIRS,
            radius: 0.7,
            reach: 9.0,
        });
    }
}
