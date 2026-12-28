//! What stands between the player and the next step, and how that is put. The things of today can be
//! used in any order and lose their colour on the way, so it follows from where they are.

use relic::prelude::*;

use super::catch::SEA;
use super::rest::WAITS;
use super::{BEACH_BALL, LIFEBUOY, Lamp, PAPER_MOON, Pier, STEP_LIGHT, STEP_SKY, STEP_WATER, Sky};
use crate::interact::film::{Facts, Year};
use crate::zones::pier::ferry::{BRIDGE_UNTIL, Bank, bank};
use crate::zones::pier::plan::{BALL, BOAT, EDGE, HOOK, LANTERN, MOON, REST, SEAM, landing};

/// The things that bring colour, the one that hangs or lies there for the next step first.
const SEA_FIRST: [usize; 2] = [LIFEBUOY, BEACH_BALL];
const TOWER_FIRST: [usize; 2] = [BEACH_BALL, LIFEBUOY];
/// How far from where it starts a thing may be to be called there still.
const THERE: f32 = 0.6;
/// Seconds until whoever has not thought of the ball is told of it, and until they are told that it has
/// to be grey.
const TRIED: (f32, f32) = (75.0, 150.0);
/// Seconds one has for what is asked, however long one has been at it, before there is a hint, and before
/// it is said outright.
const THINKS: (f32, f32) = (10.0, 22.0);

/// What is said while the beam goes round.
pub const SEEKS: &str = "The lighthouse looks for something. Follow its beam, up into the sky.";
/// What is said at high water, wherever one is with the moon.
pub const HIGH_WATER: &str = "High water. The moon can go through the sky now.";

/// What the player is told: at first, then as a hint after so many seconds, and in the end outright.
struct Line {
    calmly: &'static str,
    hint: Option<(f32, &'static str)>,
    after: f32,
    plainly: &'static str,
}

impl Line {
    fn new(calmly: &'static str, after: f32, plainly: &'static str) -> Self {
        Self {
            calmly,
            hint: None,
            after,
            plainly,
        }
    }

    /// What is only asked, for as long as it lasts.
    fn only(calmly: &'static str) -> Self {
        Self::new(calmly, f32::INFINITY, "")
    }

    fn hint(mut self, after: f32, says: &'static str) -> Self {
        self.hint = Some((after, says));
        self
    }
}

/// What has been said last, and what there is to say about a moon that has been thrown.
#[derive(Clone, Copy, Debug, Default)]
pub struct Voice {
    /// The objective.
    said: Option<&'static str>,
    /// Seconds since the moon left a hand.
    aloft: f32,
    /// Seconds since the sky held against it, until it is clear where it has come down.
    pub(super) missed: Option<f32>,
}

/// Seconds a moon that has been let go of may still be flying. What was said stays until then.
const FLIES: f32 = 0.9;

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
    /// The moon, thrown at the seam in the sky: whether it is in the hand, and whether that is far away and the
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
            Need::Moon(Double::Bright) => (SEA.with_y(self.tide.level), false),
            Need::Moon(Double::Elsewhere) => (at(BEACH_BALL), elsewhere(BEACH_BALL)),
            Need::Tide(true)
            | Need::Sky {
                held: true,
                low: true,
                ..
            } => (landing(3) + Vec3::Y * 1.2, false),
            Need::Tide(false) | Need::Sky { held: false, .. } => (at(PAPER_MOON), false),
            // The boat goes there.
            Need::Sky { far: true, .. } => (self.ferry.deck(self.tide.level), false),
            Need::Sky { .. } | Need::Nothing => (SEAM, false),
        }
    }

    /// What the player is told, who has got no further for a while. None of it may ever be untrue.
    pub(super) fn says(&mut self, dt: f32, need: Need, facts: &Facts<'_>) -> Option<&'static str> {
        self.voice.aloft = if facts.holds(PAPER_MOON) {
            0.0
        } else {
            (self.voice.aloft + dt).min(60.0)
        };
        let flies = self.swapped && self.rests.is_none() && self.voice.aloft < FLIES;
        if matches!(self.sky, Sky::Struck(..)) || (flies && !facts.holds(PAPER_MOON)) {
            return self.voice.said;
        }
        self.voice.said = self.asked(dt, need, facts);
        self.voice.said
    }

    fn asked(&mut self, dt: f32, need: Need, facts: &Facts<'_>) -> Option<&'static str> {
        let stuck = facts.stuck;
        let line = self.line(need, facts)?;
        self.asks = if self.asks.0 == line.calmly {
            (line.calmly, self.asks.1 + dt)
        } else {
            (line.calmly, 0.0)
        };
        let (_, asked) = self.asks;
        Some(match line.hint {
            _ if stuck > line.after && asked > THINKS.1 => line.plainly,
            Some((after, says)) if stuck > after && asked > THINKS.0 => says,
            _ => line.calmly,
        })
    }

    /// Where the grey ball has got to, for whoever has let go of it.
    fn lies(&self, facts: &Facts<'_>) -> &'static str {
        let at = facts
            .items
            .get(BEACH_BALL)
            .map_or(BALL, |state| state.pose.position);
        let deck = self.ferry.deck(self.tide.level);
        let off = (at - deck).abs();
        if off.x < BOAT.x && off.z < BOAT.y && off.y < 1.0 {
            "The ball is as grey as the moon. It lies in the boat."
        } else if bank(at) == Bank::Tower && at.y > landing(0).y + 0.8 {
            "The ball is as grey as the moon. It lies on the stairs of the lighthouse."
        } else if bank(at) == Bank::Tower {
            "The ball is as grey as the moon. It lies at the foot of the lighthouse."
        } else if at.z < EDGE && !super::on_jetty(at) {
            "The ball is as grey as the moon. It floats out there in the sea."
        } else {
            "The ball is as grey as the moon. It lies back at the jetty."
        }
    }

    fn line(&self, need: Need, facts: &Facts<'_>) -> Option<Line> {
        Some(match need {
            Need::Water(how) => water(how, facts),
            Need::Light(..) if !self.ferry.afloat() => {
                Line::only("The sea is filling up. Something comes across it.")
            }
            Need::Light(how, there) => light(how, there),
            Need::Moon(_) if self.lamp != Lamp::Resting => Line::only(SEEKS),
            Need::Moon(Double::Bright | Double::Elsewhere) if self.glares() => Line::new(
                "The moon is grey, and the ball is not. The sea would wash its colour off.",
                45.0,
                "The ball goes in the sea first, and up to the moon once it is grey.",
            ),
            Need::Moon(Double::Lies) => {
                moon(Double::Lies, facts.stuck).hint(12.0, self.lies(facts))
            }
            Need::Moon(double) => moon(double, facts.stuck),
            Need::Tide(false) | Need::Sky { held: false, .. } if self.waits > WAITS => Line::new(
                "The sea makes way for you. The moon is higher up.",
                45.0,
                "Fetch the moon from up there. The sea comes back with it.",
            ),
            Need::Tide(held) => Line::new(
                "The sea wants to be where the moon is.",
                45.0,
                if held {
                    "Carry the moon up the lighthouse. The sea comes along."
                } else {
                    "Take the moon, and carry it up the lighthouse. The sea comes along."
                },
            )
            .hint(
                15.0,
                if held {
                    "The sea rises as high as you carry the moon, and no higher."
                } else {
                    "The sea rises as high as the moon is carried, and no higher."
                },
            ),
            Need::Sky { held, far, low } => sky(held, far, low),
            Need::Nothing => return None,
        })
    }
}

fn water(how: Colour, facts: &Facts<'_>) -> Line {
    let line = Line::new(
        "The way on is behind the sky, across a sea of grey paint.",
        60.0,
        match how {
            Colour::Held => "What you hold has a colour. Throw it on the painted sea of 1936.",
            Colour::Lost => {
                "Its colour is gone. Take it to today and back, and throw it on the sea."
            }
            Colour::Home => {
                "Today a lifebuoy hangs at the jetty. Bring it, and throw it on the sea."
            }
            Colour::About(LIFEBUOY) => {
                "The lifebuoy has a colour. Throw it on the painted sea of 1936."
            }
            Colour::About(_) => "The beach ball has a colour. Throw it on the painted sea of 1936.",
            Colour::Spent => {
                "Lifebuoy and ball are grey. Today gives them their colour back, for the sea."
            }
        },
    );
    let bright = |index: usize| facts.tints.get(index).is_some_and(|t| t.colour);
    if bright(LIFEBUOY) && bright(BEACH_BALL) {
        line.hint(
            18.0,
            "1936 is grey. Only the lifebuoy and the ball of today have a colour, and it rubs off.",
        )
    } else {
        line
    }
}

fn light(how: Colour, there: bool) -> Line {
    let plainly = match how {
        Colour::Held if there => {
            "What you hold has a colour. Give it to the lantern by the painted door."
        }
        Colour::Held => "What you hold has a colour. Take the boat, and give it to the lighthouse.",
        Colour::Lost => "Its colour is gone. Today gives it back, and the lighthouse wants it.",
        Colour::Home => {
            "Today a beach ball lies at the end of the jetty. Give its colour to the lighthouse."
        }
        Colour::About(LIFEBUOY) => "The lifebuoy has a colour. Give that to the lighthouse.",
        Colour::About(_) => "The beach ball has a colour. Give that to the lighthouse.",
        Colour::Spent => {
            "Lifebuoy and ball are grey. Today gives them their colour back, for the lighthouse."
        }
    };
    if there {
        Line::new(
            "The lighthouse is grey, lamp and all. It wants a colour from today.",
            40.0,
            plainly,
        )
    } else {
        Line::new("The red boat goes to the lighthouse.", 50.0, plainly).hint(
            22.0,
            "The lighthouse is grey, and wants a colour from today.",
        )
    }
}

fn moon(double: Double, stuck: f32) -> Line {
    Line::new(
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
            Double::Lies => "The ball is as grey as the moon. Fetch it, and hold it up to that.",
            // That it must be grey the moon says itself, to whoever holds it up in colour.
            Double::Bright if stuck < TRIED.1 => "Look at the moon, and hold the ball up to it.",
            Double::Elsewhere if stuck < TRIED.1 => {
                "The beach ball is as round as the moon. Bring it, and hold it up to that."
            }
            Double::Bright => {
                "Throw the ball in the sea to wash its colour off. Then hold it up to the moon."
            }
            Double::Elsewhere => {
                "Bring the ball. The sea washes its colour off, and then it passes for the moon."
            }
        },
    )
}

fn sky(held: bool, far: bool, low: bool) -> Line {
    match (held, far, low) {
        // Up there, with the sea under one: first where to go, and then what with.
        (true, true, false) => Line::new(
            HIGH_WATER,
            35.0,
            "Throw the moon at the seam in the sky. The boat takes you closer.",
        )
        .hint(
            15.0,
            "The light lies on a seam in the sky, and the boat goes there.",
        ),
        (false, true, false) => Line::new(
            HIGH_WATER,
            35.0,
            "Fetch the moon, and throw it at the seam in the sky. The boat takes you closer.",
        ),
        (true, _, true) => Line::new(
            "The sea is too low for the sky. It goes where the moon goes.",
            30.0,
            "Carry the moon to the top of the lighthouse again, and take the boat from there.",
        ),
        (false, _, true) => Line::new(
            "The sea has gone down with the moon.",
            30.0,
            "Fetch the moon, and carry it to the top of the lighthouse again.",
        ),
        (true, false, false) => Line::new(
            "The light lies on a seam in the sky.",
            30.0,
            "Throw the moon at the seam in the sky.",
        ),
        (false, false, false) => Line::new(
            "The light lies on a seam in the sky. It is as big as the moon.",
            30.0,
            "Fetch the moon. It goes through the seam in the sky.",
        ),
    }
}
