//! The way out of the room, and what is said of it.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, WAY_OUT};
use super::super::{slide, take, tower};
use super::{CHAIN, Cutting, KEY};
use crate::interact::film::{Acts, Drive, Facts, Remark};

/// How much water there has to be in the slide.
const ENOUGH: f32 = 0.5;
/// For how long after the padlock there is more to look at than the slide.
const LOOKS: f32 = 7.0;

impl Cutting {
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
        let early = t < tower::MOMENTS[0];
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
        // Water that stands high in the air, to whoever has not been up it.
        let splash = self.used[0]
            && self.stands(Bay::Pool)
            && [take::CROWN, take::SPRING]
                .iter()
                .any(|at| (self.t(Bay::Pool) - at).abs() < 0.3)
            && self.feet.is_some_and(|feet| feet.y < LEDGE - 0.3);
        acts.objective = Some(match (open, wet, kept) {
            // First there is something to be seen.
            (true, true, _) if self.unlocked && self.lets_go < LOOKS => "The afternoon lets go.",
            (true, true, _) => "The slide is open.",
            (true, false, _) if early => "The slide runs a little later.",
            (true, false, _) => "The slide ran earlier.",
            _ if splash => "The splash stands there like a stair.",
            (false, _, true) => "A key, and a chain up by the slide.",
            _ if self.used == [false; 3] => "The way out is up in the picture.",
            _ => "Somebody had a key to that chain.",
        });
        if !open {
            acts.remarks.push(Remark {
                of: "chain",
                says: "Locked. Somebody took it off before they went home",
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
