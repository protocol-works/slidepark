//! What there is to be said about whatever plays no part, or not yet.

use relic::prelude::*;

use super::*;
use crate::interact::carry::REACH;
use crate::zones::house::cord;
use crate::zones::house::walks::DOOR_IN_FILM;

/// Where the bags hang once they have pulled the shutter up.
const HANGS: Vec3 = Vec3::new(BAGS.x, 1.5, BAGS.z);

impl House {
    /// What there is to be said about whatever plays no part on this visit.
    pub(super) fn remark(&self, facts: &Facts<'_>, acts: &mut Acts) {
        // Somebody comes before anything.
        acts.remarks.extend(self.introduce(facts));
        let mut remark = |of, says, at, radius, reach| {
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius,
                reach,
            });
        };
        if facts.year == Year::Today {
            remark("bowl", "Empty for ninety years", DISH, 0.3, REACH);
            remark("film cans", "Empty, every one of them", CANS, 0.5, REACH);
            let stuck = "Rusted fast. In 1936 it takes a film reel up to the booth";
            remark("film hoist", stuck, TRAY, 0.4, REACH);
            return;
        }
        remark(
            "popcorn",
            "It weighs nothing, and tastes of as much",
            corn::FOCUS,
            0.5,
            REACH,
        );
        let hoist = match self.feed {
            Feed::Rising(_) => "Up it goes, to the booth",
            Feed::Empty(_) if self.reels > 0 => "The reel is up in the booth",
            _ => "It takes a film reel up to the booth",
        };
        remark("film hoist", hoist, TRAY, 0.4, REACH);
        let other = "Not in use tonight. The steps on the left are";
        remark("cord", other, cord::CORD, 0.45, REACH);
        if self.reels == 0 {
            let empty = "Something could lie in it, right under the bags";
            remark("bowl", empty, DISH, 0.3, REACH);
            return;
        }
        remark("bowl", "It has done its part", DISH, 0.3, REACH);
        let bags = "They have done their part. All they do now is hold the shutter up";
        remark("sandbags", bags, HANGS, 0.5, 5.0);
        if self.pass == Pass::Waiting && !facts.holds(BALL) {
            let why = "They are in no hurry. They wait for something to look at";
            remark("crowd", why, Vec3::new(-5.6, 1.3, -5.1), 0.9, 6.0);
        }
        if self.reels == 1 && self.hang == Hang::Bare {
            let paper = PROGRAMMES.into_iter().any(|index| facts.holds(index));
            let why = if paper {
                "A paper door will not do. The real one is in the film"
            } else if self.swapped {
                "The small door out of the film goes here"
            } else {
                "Something hung here once"
            };
            remark("hook", why, HOOK, 0.8, REACH);
            if self.leaflet.item().is_some() || paper {
                let alike = if paper {
                    "Only something that looks just like it could take its place"
                } else {
                    "It is only a picture. Somebody in front has a smaller one"
                };
                remark("door in the film", alike, DOOR_IN_FILM, 0.9, 16.0);
            }
        }
        if self.reels > 2 {
            let seat = premiere::free_seat() + Vec3::Y * 0.55;
            remark(
                "free seat",
                "It is yours. Tonight you are needed up there",
                seat,
                0.4,
                REACH,
            );
        }
    }
}
