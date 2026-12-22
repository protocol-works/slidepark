//! What there is to be said about things that play no part, or none any more, so that nobody keeps
//! wondering about them.

use super::super::plan::{DISH, FLOWER, HOLLOW};
use super::Hotel;
use crate::interact::film::{Acts, Facts, Remark, Year};

/// From how far off, in metres.
const REACH: f32 = 2.6;

impl Hotel {
    pub(super) fn remark(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let mut remark = |of, says, at, radius| {
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius,
                reach: REACH,
            });
        };
        let film = facts.year == Year::Film;
        remark("pot", self.pot(film), HOLLOW, 0.42);
        remark(
            "tray",
            "The house throws back here whatever falls through it. It needs nothing",
            DISH,
            0.3,
        );
        if !film {
            let stalk = if self.bloomed {
                "It has had some colour, and ninety years"
            } else {
                "A dry sunflower. The palm goes in the big pot"
            };
            remark("flower pot", stalk, FLOWER.with_y(0.3), 0.3);
        }
    }

    /// What the big pot says to whoever has nothing for it.
    const fn pot(&self, film: bool) -> &'static str {
        match (self.planted, film) {
            (false, true) => "It is watered every day. A coconut palm is to grow in it",
            (false, false) => "Dry earth. In 1936 somebody still waters it",
            (true, true) => "Something grows in it. Give it ninety years",
            (true, false) => "The coconut of 1936, ninety years on. It holds",
        }
    }
}
