//! The way out of the room, and what is said of it.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, WAY_OUT};
use super::super::{slide, tower};
use super::leads::Climb;
use super::loans::Whose;
use super::{CHAIN, Cutting, KEY, TOY};
use crate::interact::film::{Acts, Drive, Facts, Remark};

/// How much water there has to be in the slide.
const ENOUGH: f32 = 0.5;
/// For how long the slide holds its breath for that.
const HOLDS: f32 = 4.0;

/// The edge of the deck, for whoever stands before it.
const EDGE: Vec3 = Vec3::new(1.6, LEDGE - 0.3, -0.5);

impl Cutting {
    /// Whether there is water in the slide.
    pub(super) fn runs(&self) -> bool {
        tower::water(self.t(Bay::Tower)) > ENOUGH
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
        let wet = self.runs();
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
        let hold = facts.holds(KEY);
        self.next = self.next(hold);
        acts.objective = Some(self.says(hold));
        acts.hints = self.feet.is_some().then(|| self.next.hints());
        // In the picture the goggles lead to no other place, but back.
        let inside = self.feet.is_some_and(|feet| Bay::at(feet).is_some());
        acts.leads_to = (inside && !self.beside).then_some("BEFORE");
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
        let key = tower::key(t).filter(|_| self.loans.key == Whose::Offered);
        if let Some(key) = key.filter(|_| facts.holds(TOY)) {
            // Nobody can take it like that, and it says nothing by itself.
            acts.remarks.push(Remark {
                of: "key",
                says: "Our hands are full",
                at: key.position,
                radius: 0.25,
                reach: 3.0,
            });
        }
        if self.leads.climb != Climb::Done {
            acts.remarks.push(Remark {
                of: "deck",
                says: "No steps on this side",
                at: EDGE,
                radius: 0.45,
                reach: 3.5,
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
