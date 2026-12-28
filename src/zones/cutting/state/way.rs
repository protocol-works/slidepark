//! The way out of the room, and what is said of it.

use relic::prelude::*;

use super::super::fittings::LADDER;
use super::super::plan::{Bay, LEDGE, TABLE, TOP, WAY_OUT};
use super::super::{gust, slide, take, tower};
use super::leads::Climb;
use super::loans::Whose;
use super::{CHAIN, Cutting, FLYERS, KEY, TOY};
use crate::interact::film::{Acts, Drive, Facts, Remark};
use crate::player::{FOV_Y, STEP_HEIGHT};

/// How much water there has to be in the slide.
const ENOUGH: f32 = 0.5;
/// For how long after that nobody walks into it by leaning on: first there is something to be seen.
const HOLDS: f32 = 4.0;
/// For how long one is told where the airbed comes from, before one is told how it gets back there.
const FIRST: f32 = 2.0;

/// The edge of the deck for whoever stands before it, and its green wall for whoever is in the pool.
const EDGE: Vec3 = Vec3::new(1.6, LEDGE - 0.3, -0.5);
const WALL: Vec3 = Vec3::new(-0.45, LEDGE - 0.6, -2.4);

/// What hangs over the deck in the gust is the stair to the slide: what each of them is, and what is said to whoever
/// stands on it, with the next one in their picture and with it outside of that. There are two airbeds and two towels, so
/// each has its colour.
const STEPS: [(&str, [&str; 2]); gust::FLYERS] = [
    (
        "airbed",
        [
            "It bears us. The yellow towel is a step higher",
            "It bears us. Look round: the yellow towel is a step higher",
        ],
    ),
    (
        "towel",
        [
            "It bears us. The ring is a step higher",
            "It bears us. Look round: the ring is a step higher",
        ],
    ),
    (
        "ring",
        [
            "It bears us. The blue airbed is a step higher",
            "It bears us. Look round: the blue airbed is a step higher",
        ],
    ),
    (
        "airbed",
        [
            "It bears us. The chair is a step higher",
            "It bears us. Look round: the chair is a step higher",
        ],
    ),
    (
        "chair",
        [
            "It bears us. The pink towel is a step higher",
            "It bears us. Look round: the pink towel is a step higher",
        ],
    ),
    (
        "towel",
        [
            "It bears us. The parasol is a step higher",
            "It bears us. Look round: the parasol is a step higher",
        ],
    ),
    (
        "parasol",
        [
            "It bears us. It is a jump from here to the slide",
            "It bears us. Look round: it is a jump to the slide",
        ],
    ),
];
/// What is said of those that hang too high to step on from where one is, by which of them comes next there.
const HIGHER: [&str; gust::FLYERS] = [
    "Too high from here. The red airbed is the first step",
    "Too high from here. The yellow towel comes first",
    "Too high from here. The ring comes first",
    "Too high from here. The blue airbed comes first",
    "Too high from here. The chair comes first",
    "Too high from here. The pink towel comes first",
    "Too high from here. The parasol comes first",
];
/// How wide the picture is for its height, and how much of a step, from its middle, may be in it at least, in metres:
/// as much as the narrowest of them has to each side.
const WIDE: f32 = 16.0 / 9.0;
const HALF: f32 = 0.5;

/// Whether nothing of a step with its middle at `at` is in the picture of whoever looks along `look` from `eye`.
fn out_of_view(at: Vec3, eye: Vec3, look: Vec3) -> bool {
    let side = look.cross(Vec3::Y).normalize_or(Vec3::X);
    let to = at - eye;
    let tall = (FOV_Y * 0.5).tan();
    // How far it is past the edge of the picture on that side, square to that.
    let past = |off: f32, edge: f32| (off.abs() - to.dot(look) * edge) / edge.hypot(1.0);
    past(to.dot(side), tall * WIDE) > HALF || past(to.dot(side.cross(look)), tall) > HALF
}

impl Cutting {
    /// What is said of the things that hang over the deck to whoever is up there and looks at one of them.
    fn stair(&self, feet: Vec3, acts: &mut Acts) {
        if feet.y < LEDGE - 0.3 || feet.y > TOP - 0.3 || !self.stands_at(Bay::Deck, gust::GUST) {
            return;
        }
        let on = self.stood_on(feet).and_then(|on| on.checked_sub(FLYERS));
        let next = on.map_or(gust::CARPET, |on| on + 1);
        for (index, (of, _)) in STEPS.into_iter().enumerate() {
            let at = gust::flyer(index, self.t(Bay::Deck)).position;
            let says = if at.y - feet.y > STEP_HEIGHT && index > next {
                HIGHER[next]
            } else if index == gust::CARPET {
                "It hangs still, and is the first step up"
            } else {
                "It hangs still, like a step"
            };
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius: 0.4,
                reach: 6.0,
            });
        }
    }

    /// What is said right before the eyes of whoever stands on something, wherever they look: what it is, and what
    /// it does when time runs back.
    fn answer(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(feet) = self.feet else {
            return;
        };
        self.stair(feet, acts);
        let on = self.stood_on(feet);
        let step = on.and_then(|on| on.checked_sub(FLYERS));
        let hangs = self.stands_at(Bay::Deck, gust::GUST);
        let on = on.filter(|index| *index < take::RIM);
        let (of, says) = if let Some(step) = step.filter(|_| hangs) {
            let step = step.min(STEPS.len() - 1);
            let to = if step + 1 < STEPS.len() {
                gust::flyer(step + 1, self.t(Bay::Deck)).position
            } else {
                WAY_OUT + Vec3::Y * 0.9
            };
            let (of, says) = STEPS[step];
            let unseen = out_of_view(to, facts.eye, facts.look);
            (of, says[usize::from(unseen)])
        } else if self.over_bed(feet) {
            match (self.beside, self.leads.waits > FIRST) {
                (true, _) => return,
                (_, false) => ("airbed", "This came from up there"),
                _ => ("airbed", "Press V to ride it back up"),
            }
        } else if on.is_some() {
            match (self.beside, self.bed_is_down()) {
                (true, _) => ("splash", "It holds still while we stand on it"),
                (_, false) => ("splash", "This came out of the water, and goes no higher"),
                _ => return,
            }
        } else {
            return;
        };
        acts.remarks.push(Remark {
            of,
            says,
            at: facts.eye + facts.look,
            radius: 0.3,
            reach: 2.0,
        });
    }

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
        let dry = if self.unlocked {
            "The water comes back"
        } else if early {
            "Dry. It has not been turned on yet"
        } else {
            "Dry. It ran earlier"
        };
        let goes = open && wet;
        acts.way = Some(goes);
        // First there is something to be seen, for whoever does not reach out for it. Nobody stands in the mouth of the slide when it begins to run: until then one gets no further than to where
        // the chain hangs, so that it takes a step to go.
        let holds = self.unlocked && self.lets_go < HOLDS;
        acts.barrier(CHAIN, goes && !holds);
        acts.shut = Some(match (open, wet) {
            (false, true) => "There is a chain across it",
            (false, false) => "Dry, and there is a chain across it",
            _ => dry,
        });
        let kept = self.loans.key.is_kept();
        let hold = facts.holds(KEY);
        self.next = self.next(hold);
        acts.objective = Some(self.says(hold));
        let aside = self.aside();
        acts.hints = (self.feet.is_some()).then(|| aside.unwrap_or(self.next).hints());
        if let Some(says) = aside.and_then(|aside| self.tells(aside)) {
            acts.toast = Some(says);
        }
        // In the picture the goggles lead to no other place, but back; and whoever stands on what has come down from
        // there goes with it. Before it they do nothing yet.
        let rides = self.feet.is_some_and(|feet| self.over_bed(feet));
        acts.leads_to = match (self.is_in_it(), rides) {
            _ if self.looks_beside => None,
            (_, true) => Some("RIDE IT BACK"),
            (true, false) => Some("BEFORE"),
            (false, false) => Some("ONLY IN THE PICTURE"),
        };
        self.answer(facts, acts);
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
        } else if !wet && !self.unlocked {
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
        let below = self.feet.is_some_and(|feet| feet.y < 1.0);
        if self.leads.climb != Climb::Done && below && !rides {
            let says = if self.bed_is_down() {
                "Too high to jump, but that airbed came down from it"
            } else {
                "No steps on this side, and too high to jump"
            };
            for (at, radius) in [(EDGE, 0.45), (WALL, 0.9)] {
                acts.remarks.push(Remark {
                    of: "deck",
                    says,
                    at,
                    radius,
                    reach: 3.5,
                });
            }
        }
        acts.remarks.push(Remark {
            of: "cutting table",
            says: "Nothing for us here. The wheels stand before the picture",
            at: TABLE + Vec3::Y * 0.95,
            radius: 1.0,
            reach: 2.4,
        });
        acts.remarks.push(Remark {
            of: "ladder",
            says: "Half its rungs are gone, and it only goes up to a chair",
            at: LADDER,
            radius: 0.45,
            reach: 3.0,
        });
        acts.remarks.push(Remark {
            of: "steps",
            says: "The rest of them is off the picture",
            at: slide::STAIRS,
            radius: 0.7,
            reach: 9.0,
        });
    }
}
