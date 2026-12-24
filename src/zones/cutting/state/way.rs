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

/// For how long the slide holds its breath for that.
const HOLDS: f32 = 4.0;

/// How long somebody looks at a splash that stands there, and stands on the last lump of it, before
/// anything is said of it; and how long on the airbed that has come down on that.
const LOOKS_AT_IT: f32 = 25.0;
const TRIES: f32 = 8.0;
const WAITS: f32 = 6.0;

impl Cutting {
    /// Goes by what whoever is here does about the splash. Returns what there is to say of it, once they
    /// have not found out for themselves.
    fn climbs(&mut self, dt: f32) -> Option<&'static str> {
        let feet = self.feet?;
        let near = |bay: Bay, at: f32| self.stands(bay) && (self.t(bay) - at).abs() < 0.3;
        let splash = near(Bay::Pool, take::CROWN) || near(Bay::Pool, take::SPRING);
        let all = splash && near(Bay::Deck, gust::GUST);
        let on = self.stood_on(feet).filter(|index| *index < take::CLOTS);
        self.climb = match (self.climb, on) {
            (Climb::Done, _) => Climb::Done,
            _ if feet.y > LEDGE - 0.3 => Climb::Done,
            // Only the last of them is as far as one gets.
            (Climb::Tries(since), Some(index)) if index + 1 == take::RIM => {
                Climb::Tries(since + dt)
            }
            (Climb::Tries(since), Some(_)) => Climb::Tries(since),
            (_, Some(_)) => Climb::Tries(0.0),
            // It is not said again and again to whoever has gone to do something else.
            (Climb::Tries(_), None) => Climb::Tries(0.0),
            (Climb::Unseen(since), None) if all => Climb::Unseen(since + dt),
            (Climb::Unseen(since), None) => Climb::Unseen(since),
        };
        if self.waits > WAITS {
            return Some("It came down from up there.");
        }
        match self.climb {
            Climb::Unseen(since) if all && since > LOOKS_AT_IT => {
                Some("The splash stands there like a stair.")
            }
            Climb::Tries(since) if since > TRIES => Some("Something might come down on it."),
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
        // First there is something to be seen.
        let holds = self.unlocked && self.lets_go < HOLDS;
        acts.way = Some(open && wet && !holds);
        acts.shut = Some(match (open, wet) {
            (true, true) => "The water holds its breath",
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
            _ if self.waits > WAITS => climb.unwrap_or_default(),
            (false, _, true) => "A key, and a chain up by the slide.",
            _ if self.used == [false; 3] => "The way out is up in the picture.",
            _ => climb.unwrap_or("Somebody had a key to that chain."),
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
