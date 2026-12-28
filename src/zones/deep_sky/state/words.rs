//! What the Deep Sky tells whoever plays it: the line for the state it is in, the three that the hint key
//! gives one after the other about the star that matters now.

use relic::prelude::*;

use super::super::plan;
use super::show::Show;
use super::thing::{At, Thing, Wrong};
use super::{FALLING, STARS, Sky, home};
use crate::interact::film::{Acts, Facts};

pub type Hints = [&'static str; 3];

/// For how many seconds something that has just happened is explained.
const EXPLAINS: f32 = 14.0;
/// How near to a shut place a star is held out to it. The arm is long, and she is large.
const HOLDS_OUT: f32 = 3.6;
/// By how much another star has to be nearer before the hints are about that one.
const NEARER: f32 = 4.0;

/// What has just happened and wants a word.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Told {
    #[default]
    Nothing,
    /// A star was let go of that sails back: which, why, and for how many seconds more that is said.
    Strays { star: usize, why: Wrong, left: f32 },
}

impl Told {
    /// Moves on by `dt`, with `stars` as they are in this tick. Returns what is to be read right away.
    pub fn step(&mut self, dt: f32, stars: &[Thing]) -> Option<&'static str> {
        let strays = (stars.iter().enumerate()).find_map(|(star, it)| Some((star, it.wrong?)));
        if let Some((star, why)) = strays {
            *self = Self::Strays {
                star,
                why,
                left: EXPLAINS,
            };
            return Some(BACK[star.min(STARS - 1)]);
        }
        *self = match *self {
            // Whoever has one in the hand again is further than that.
            Self::Strays { .. } if stars.iter().any(|star| star.at == At::Held || star.goes()) => {
                Self::Nothing
            }
            Self::Strays { star, why, left } if left > dt => Self::Strays {
                star,
                why,
                left: left - dt,
            },
            _ => Self::Nothing,
        };
        None
    }
}

/// The star that the hints are about: the one in the hand, or else the one that was just let go of in vain,
/// or else the one that is nearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus(pub usize);

impl Default for Focus {
    fn default() -> Self {
        Self(1)
    }
}

impl Focus {
    pub fn step(&mut self, feet: Option<Vec3>, told: &Told, stars: &[Thing]) {
        if let Some(held) = stars.iter().position(|star| star.at == At::Held) {
            self.0 = held;
            return;
        }
        if let Told::Strays { star, .. } = *told {
            self.0 = star;
            return;
        }
        let Some(feet) = feet else { return };
        // The one that falls is where it will be found, wherever it is now.
        let far = |star: usize| match stars[star].at {
            At::Sinks(_) => stars[star].pose.position.distance(feet),
            _ => home(star).distance(feet),
        };
        let open = |star: usize| stars[star].hole().is_none();
        let nearest = (0..stars.len())
            .filter(|star| open(*star))
            .min_by(|a, b| far(*a).total_cmp(&far(*b)));
        if let Some(nearest) = nearest
            && (!open(self.0) || far(nearest) + NEARER < far(self.0))
        {
            self.0 = nearest;
        }
    }
}

/// By star: what is read when it sails back.
const BACK: [&str; STARS] = [
    "It sails back to the pedal boat",
    "It sails back to the lamp post",
    "It sails back to the butterfly net",
];

/// How many are missing, and where to begin: by how many are hers, while one of them lies under the cloud, and once
/// that one is found.
const MISSING: [[&str; 2]; STARS] = [
    [
        "Three of her stars are missing. One fell down through the cloud.",
        "Three of her stars are missing. A gold thread hangs over each.",
    ],
    [
        "Two of her stars are missing. One fell down through the cloud.",
        "Two of her stars are missing. A gold thread hangs over each.",
    ],
    [
        "One of her stars is missing. It fell down through the cloud.",
        "One of her stars is missing. A gold thread hangs over it.",
    ],
];

/// The same when only the one that falls is left, by night and in the sea: there are webs out there, too, and so it
/// is said whose net it is.
const FALLS_THERE: [&str; 2] = [
    "One star is missing. It falls by the guest with the butterfly net.",
    "One star is missing. It sinks below the guest with the butterfly net.",
];

const LEAVING: Hints = [
    "Look at her for a moment.",
    "She is losing three of her stars. Each leaves an empty place.",
    "Watch where they come down. They have to go back to her.",
];

/// By star: how to get at it where it is found.
pub const FELL: [Hints; STARS] = [
    [
        "The star in the pedal boat went down through the cloud.",
        "The star in the pedal boat lies on the bottom of the sea, beside the lawn, under its gold thread.",
        "Pedal boat: in the sea (V) look down beside the lawn, go forward along the bubbles to the glow, press E.",
    ],
    [
        "The star on the lamp post came down on the lawn.",
        "The star on the lamp post is too high for a hand. In the sea one can swim up to it.",
        "Lamp post on the lawn: in the sea (V) look up and go forward to swim up, or jump, and press E at the star.",
    ],
    [
        "The guest with the butterfly net, on the small rock beside the lawn, catches a falling star.",
        "The star slips out of the butterfly net of the guest on the small rock beside the lawn. In the sea it is slow.",
        "Beside the lawn, at the guest with the butterfly net on the small rock: press V, go to the glow, press E.",
    ],
];

pub const SINKING: Hints = [
    "The star sinks slowly below the guest with the butterfly net, on the small rock beside the lawn.",
    "From the guest with the butterfly net, on the small rock beside the lawn, a gold thread leads down to the star.",
    "Stay in the sea. Beside the lawn, at the small rock with the butterfly net, dive down the gold thread, press E.",
];

/// For the star in the hand: with the sea in it by night, and in the sea, and without.
const HOME: Hints = [
    "The star in your hand wants up to her.",
    "The star in your hand finds the way to her by itself, from wherever you are.",
    "Let go of the star with Q. It flies home to her.",
];
const ASLEEP: Hints = [
    "The star in your hand is one of hers. In the sea she sleeps.",
    "The star in your hand goes home to her at night, from wherever you are.",
    "Press V until it is night, and let go of the star with Q. It flies home to her.",
];
const HEAVY: Hints = [
    "The star in your hand was taken at night, and is heavy.",
    "The star in your hand has to have been in the sea. That makes it light.",
    "Press V for the sea, press V again until it is night, and let go of the star with Q.",
];

/// The line while one is in the hand, and until it has left it: in the sea, and with the sea in it by night.
const ASLEEP_LINE: &str = "That is one of hers. She sleeps in the sea, and wakes at night.";
const HOME_LINE: &str = "It wants up to her. Let go of it, and it flies home.";

const COMES: Hints = [
    "Nothing more to do but look, and be there.",
    "She comes to the jetty by the lawn with the lamp post. Gold ribbons rise from its end.",
    "Go to the lawn, at the foot of the gold ribbons, and wait until her mouth is open at the jetty.",
];

const OPEN: Hints = [
    "She has come for somebody.",
    "The jetty beside the lawn leads into her mouth.",
    "Walk along the jetty and into her mouth.",
];

const NOTHING_YET: &str = "There is nothing at the end of the jetty yet";
const COMING: &str = "She is coming round to the jetty";

impl Sky {
    /// The star in the player's hand, and the hole it would go to from here.
    pub fn brings(&self) -> Option<(usize, usize)> {
        let held = (self.things[..STARS].iter()).position(|star| star.at == At::Held)?;
        if self.show != Show::Hangs {
            return None;
        }
        let (at, filled, berth) = (self.things[held].pose.position, self.filled(), self.berth());
        let far = |hole: &usize| berth.place(plan::hole(*hole).0).distance(at);
        let hole = (0..STARS)
            .filter(|hole| !filled[*hole])
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        Some((held, hole))
    }

    /// Whether the star in the hand is held out to a hole that is shut.
    fn shut(&self) -> bool {
        let Some((held, hole)) = self.brings().filter(|_| self.wet) else {
            return false;
        };
        let at = self.things[held].pose.position;
        self.berth().place(plan::hole(hole).0).distance(at) < HOLDS_OUT
    }

    /// The line for the state it is all in.
    pub fn line(&self) -> &'static str {
        match self.show {
            Show::Wakes(_) | Show::Stays(_) | Show::Comes(_) => {
                return "She is coming to the jetty by the lawn, where the gold ribbons rise.";
            }
            Show::Waits => return "She lies at the jetty, with her mouth open.",
            Show::Hangs => {}
        }
        if self.shut() {
            return "Shut. Her places only open at night.";
        }
        if let Some((held, _)) = self.brings() {
            return match (self.wet, self.things[held].wet) {
                (true, _) => ASLEEP_LINE,
                (_, true) => HOME_LINE,
                _ => "One of hers. Taken at night it is heavy: the sea makes it light.",
            };
        }
        if let Told::Strays { why, .. } = self.told {
            return match why {
                Wrong::Asleep => "She sleeps in the sea, and takes no star. Let go of it at night.",
                Wrong::Heavy => {
                    "It has never been in the sea, and only falls. The sea makes it light."
                }
            };
        }
        let stars = &self.things[..STARS];
        if stars.iter().any(Thing::leaves) {
            return "A whale, drawn in stars. She is losing some.";
        }
        if stars.iter().any(|star| star.parts(self.eye)) {
            return if self.wet { ASLEEP_LINE } else { HOME_LINE };
        }
        if stars.iter().any(Thing::goes) {
            return "There it goes, home to her.";
        }
        let open = |star: usize| stars[star].hole().is_none();
        if self.lit() + 1 == STARS && open(FALLING) {
            return FALLS_THERE[usize::from(self.wet)];
        }
        let sunk = open(0);
        MISSING
            .get(self.lit())
            .map_or("She is awake.", |says| says[usize::from(!sunk)])
    }

    /// What the hint key says.
    pub fn hints(&self) -> Hints {
        match self.show {
            Show::Wakes(_) | Show::Stays(_) | Show::Comes(_) => return COMES,
            Show::Waits => return OPEN,
            Show::Hangs => {}
        }
        let stars = &self.things[..STARS];
        if stars.iter().any(Thing::leaves) {
            return LEAVING;
        }
        if let Some((held, _)) = self.brings() {
            return match (self.wet, self.things[held].wet) {
                (true, _) => ASLEEP,
                (_, true) => HOME,
                _ => HEAVY,
            };
        }
        let about = self.about.0.min(STARS - 1);
        if about == FALLING && matches!(stars[FALLING].at, At::Sinks(_)) {
            return SINKING;
        }
        FELL[about]
    }

    /// Says all of it.
    pub(super) fn tell(&self, facts: &Facts<'_>, acts: &mut Acts) {
        acts.objective = Some(self.line());
        acts.hints = Some(self.hints());
        acts.shut = Some(if self.show == Show::Hangs {
            NOTHING_YET
        } else {
            COMING
        });
        if facts.feet.is_some() {
            self.remarks(facts.eye, acts);
        }
    }
}
