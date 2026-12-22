//! What stands between the player and the next step, and how that is put. The things of today can be
//! used in any order and lose their colour on the way, so it follows from where they are.

use relic::prelude::*;

use super::{BEACH_BALL, LIFEBUOY, Lamp, PAPER_MOON, Pier, STEP_LIGHT, STEP_SKY, STEP_WATER};
use crate::interact::film::{Facts, Year};
use crate::zones::pier::ferry::{BRIDGE_UNTIL, Bank, bank};
use crate::zones::pier::plan::{BALL, HOOK, LANTERN, MOON, REST, SEAM, landing};

/// The things that bring colour, the one that hangs or lies there for the next step first.
const SEA_FIRST: [usize; 2] = [LIFEBUOY, BEACH_BALL];
const TOWER_FIRST: [usize; 2] = [BEACH_BALL, LIFEBUOY];
/// How far from where it starts a thing may be to be called there still.
const THERE: f32 = 0.6;
/// Seconds until whoever has not thought of the ball is told of it, and until they are told that it has
/// to be grey.
const TRIED: (f32, f32) = (75.0, 150.0);

/// How it stands with the colour the next step takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    /// The player holds something that has it.
    Held,
    /// What they hold has given it away.
    Lost,
    /// The thing the hint names is where it has always been, today.
    Home,
    /// This one has it, wherever it is.
    About(usize),
    /// Neither has any left.
    Spent,
}

/// How it stands with the ball that is to pass for the moon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Double {
    /// Grey, in the hand.
    Ready,
    /// Grey, somewhere in 1936.
    Lies,
    /// In colour, in the hand.
    Bright,
    /// In colour, somewhere.
    Elsewhere,
}

/// What is needed next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Colour on the painted sea.
    Water(Colour),
    /// Colour for the lighthouse; whether the player is there.
    Light(Colour, bool),
    /// A grey ball held up to the moon.
    Moon(Double),
    /// The moon, up the lighthouse: whether it is in the hand.
    Tide(bool),
    /// The moon, thrown at the horizon: whether it is in the hand, and whether that is far away and the
    /// sea too low to get there.
    Sky { held: bool, far: bool, low: bool },
    /// Nothing: the sky is open.
    Nothing,
}

/// Which of the things in `order` has colour left, and how the player stands with them.
fn colour(facts: &Facts<'_>, order: [usize; 2], home: Vec3) -> Colour {
    let bright = |index: usize| facts.tints.get(index).is_some_and(|t| t.colour);
    let held = order.into_iter().find(|index| facts.holds(*index));
    let [first, _] = order;
    let starts = |index: usize| {
        let near = |state: &crate::interact::runtime::ItemState| {
            state.pose.position.distance(home) < THERE && !state.is_held()
        };
        facts
            .tints
            .get(index)
            .is_some_and(|t| t.year == Year::Today)
            && facts.items.get(index).is_some_and(near)
    };
    match (held, order.into_iter().find(|index| bright(*index))) {
        (Some(index), _) if bright(index) => Colour::Held,
        (Some(_), _) => Colour::Lost,
        _ if starts(first) => Colour::Home,
        (None, Some(index)) => Colour::About(index),
        (None, None) => Colour::Spent,
    }
}

impl Pier {
    /// What is needed next.
    pub(super) fn need(&self, facts: &Facts<'_>) -> Need {
        let feet = facts.feet.unwrap_or_default();
        let holds = facts.holds(PAPER_MOON);
        if self.through() || facts.is_done(STEP_SKY) {
            Need::Nothing
        } else if !facts.is_done(STEP_WATER) {
            Need::Water(colour(facts, SEA_FIRST, HOOK))
        } else if !facts.is_done(STEP_LIGHT) {
            let there = bank(feet) == Bank::Tower;
            Need::Light(colour(facts, TOWER_FIRST, BALL), there)
        } else if !self.swapped {
            // Whoever comes back to the room finds the moon on its wire again.
            let bright = facts.tints.get(BEACH_BALL).is_none_or(|t| t.colour);
            Need::Moon(match (facts.holds(BEACH_BALL), bright) {
                (true, false) => Double::Ready,
                (false, false) => Double::Lies,
                (true, true) => Double::Bright,
                (false, true) => Double::Elsewhere,
            })
        } else if !facts.is_done(super::STEP_TIDE) {
            Need::Tide(holds)
        } else {
            Need::Sky {
                held: holds,
                far: feet.z > SEAM.z + 5.0,
                low: self.tide.level < BRIDGE_UNTIL,
            }
        }
    }

    /// Where the next thing to do is, for somebody who points it out, and whether it takes a look at
    /// today to do it.
    pub(super) fn points_at(&self, need: Need, facts: &Facts<'_>) -> (Vec3, bool) {
        let at = |index: usize| {
            facts
                .items
                .get(index)
                .map_or(HOOK, |state| state.pose.position)
        };
        let elsewhere = |index: usize| facts.tints.get(index).is_some_and(|t| t.year != facts.year);
        match need {
            Need::Water(Colour::Held) => (Vec3::new(0.6, REST, 5.0), false),
            Need::Light(Colour::Held, true) => (LANTERN, false),
            Need::Light(Colour::Held, false) => (self.ferry.deck(self.tide.level), false),
            Need::Water(Colour::Home) => (HOOK, true),
            Need::Light(Colour::Home, _) => (BALL, true),
            Need::Water(Colour::About(index)) | Need::Light(Colour::About(index), _) => {
                (at(index), elsewhere(index))
            }
            Need::Water(_) | Need::Light(..) => (at(LIFEBUOY), true),
            Need::Moon(Double::Ready) => (MOON, false),
            Need::Moon(Double::Lies) => (at(BEACH_BALL), false),
            Need::Moon(Double::Bright) => (LANTERN, false),
            Need::Moon(Double::Elsewhere) => (at(BEACH_BALL), elsewhere(BEACH_BALL)),
            Need::Tide(true)
            | Need::Sky {
                held: true,
                low: true,
                ..
            } => (landing(3) + Vec3::Y * 1.2, false),
            Need::Tide(false) | Need::Sky { held: false, .. } => (at(PAPER_MOON), false),
            Need::Sky { .. } | Need::Nothing => (SEAM, false),
        }
    }

    /// What the player is told, who has got no further for `stuck` seconds. None of it may ever be
    /// untrue.
    pub(super) fn says(&self, need: Need, stuck: f32) -> Option<&'static str> {
        let (calmly, after, plainly) = match need {
            Need::Water(how) => (
                "The way on is behind the sky, across a sea of grey paint.",
                45.0,
                match how {
                    Colour::Held => {
                        "What you hold has a colour. Throw it on the painted sea of 1936."
                    }
                    Colour::Lost => {
                        "Its colour is gone. Take it to today and back, and throw it on the sea."
                    }
                    Colour::Home => {
                        "Today a lifebuoy hangs at the jetty. Bring it, and throw it on the sea."
                    }
                    Colour::About(LIFEBUOY) => {
                        "The lifebuoy has a colour. Throw it on the painted sea of 1936."
                    }
                    Colour::About(_) => {
                        "The beach ball has a colour. Throw it on the painted sea of 1936."
                    }
                    Colour::Spent => {
                        "Lifebuoy and ball are grey. Today gives them their colour back, for the sea."
                    }
                },
            ),
            Need::Light(..) if !self.ferry.afloat() => (
                "The sea is filling up. Something comes across it.",
                f32::INFINITY,
                "",
            ),
            Need::Light(how, there) => (
                if there {
                    "The lighthouse is grey, lamp and all. It wants a colour from today."
                } else {
                    "The red boat goes to the lighthouse. That is grey, and wants a colour from today."
                },
                40.0,
                match how {
                    Colour::Held if there => {
                        "What you hold has a colour. Give it to the lantern by the painted door."
                    }
                    Colour::Held => {
                        "What you hold has a colour. Take the boat, and give it to the lighthouse."
                    }
                    Colour::Lost => {
                        "Its colour is gone. Today gives it back, and the lighthouse wants it."
                    }
                    Colour::Home => {
                        "Today a beach ball lies at the end of the jetty. Give its colour to the lighthouse."
                    }
                    Colour::About(LIFEBUOY) => {
                        "The lifebuoy has a colour. Give that to the lighthouse."
                    }
                    Colour::About(_) => "The beach ball has a colour. Give that to the lighthouse.",
                    Colour::Spent => {
                        "Lifebuoy and ball are grey. Today gives them their colour back, for the lighthouse."
                    }
                },
            ),
            Need::Moon(_) if self.lamp != Lamp::Resting => (
                "The light goes out over the sea, looking.",
                f32::INFINITY,
                "",
            ),
            Need::Moon(double) => (
                match double {
                    Double::Ready | Double::Bright => {
                        "The light has stopped on the moon. What you hold is just as round."
                    }
                    Double::Lies => "The light has stopped on the moon. The ball is just as round.",
                    Double::Elsewhere => {
                        "The light has stopped on the moon. Something of today is just as round."
                    }
                },
                if matches!(double, Double::Ready | Double::Lies) {
                    45.0
                } else {
                    TRIED.0
                },
                match double {
                    Double::Ready => "Look at the moon, and hold the grey ball up to it.",
                    Double::Lies => {
                        "The ball is as grey as the moon. Fetch it, and hold it up to that."
                    }
                    // That it must be grey the moon says itself, to whoever holds it up in colour.
                    Double::Bright if stuck < TRIED.1 => {
                        "Look at the moon, and hold the ball up to it."
                    }
                    Double::Elsewhere if stuck < TRIED.1 => {
                        "The beach ball is as round as the moon. Bring it, and hold it up to that."
                    }
                    Double::Bright => {
                        "Leave the colour of the ball at the lighthouse. Then hold it up to the moon."
                    }
                    Double::Elsewhere => {
                        "Bring the ball. Leave its colour at the lighthouse, then hold it up to the moon."
                    }
                },
            ),
            Need::Tide(held) => (
                "The sea wants to be where the moon is.",
                45.0,
                if held {
                    "Carry the moon up the lighthouse. The sea comes along."
                } else {
                    "Take the moon, and carry it up the lighthouse. The sea comes along."
                },
            ),
            Need::Sky { held, far, low } => (
                "The light lies on a seam in the sky.",
                45.0,
                match (held, far, low) {
                    (true, true, true) => {
                        "The boat only gets to the sky at high water. Carry the moon up again."
                    }
                    (true, true, false) => {
                        "Take the boat to the painted sky, and throw the moon at the horizon."
                    }
                    (true, false, _) => "Throw the moon at the seam in the sky.",
                    (false, ..) => "Fetch the moon. It goes through the seam in the sky.",
                },
            ),
            Need::Nothing => return None,
        };
        Some(if stuck > after { plainly } else { calmly })
    }
}
