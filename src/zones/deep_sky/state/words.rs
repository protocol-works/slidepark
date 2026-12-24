//! What the Deep Sky tells whoever plays it: the line for the state it is in, the three that the hint key
//! gives one after the other, and what there is to say about her empty places to somebody with a star in
//! the hand.

use super::super::plan::{self, BACK, BELLY, EYE, LEAVES};
use super::show::Show;
use super::thing::{At, Thing};
use super::{FALLING, STARS, Sky};
use crate::interact::film::{Acts, Facts, Remark};

type Hints = [&'static str; 3];

/// For how many seconds something that has just happened is explained.
const EXPLAINS: f32 = 20.0;
/// How near to a shut place a star is held out to it. The arm is long, and she is large.
const HOLDS_OUT: f32 = 3.6;

/// What has just happened and wants a word.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Told {
    #[default]
    Nothing,
    /// A star was let go of and lost: which way they fall, for so many seconds more.
    Falls(f32),
    /// The falling star was in the sea, and the night has it back.
    Slipped(f32),
}

impl Told {
    /// Moves on by `dt`, with what has happened to `stars` in this tick: whether one was lost.
    pub fn step(&mut self, dt: f32, lost: bool, stars: &[Thing]) {
        *self = match *self {
            _ if lost => Self::Falls(EXPLAINS),
            _ if stars.iter().any(|star| star.slipped) => Self::Slipped(EXPLAINS * 0.5),
            Self::Falls(left) if left > dt => Self::Falls(left - dt),
            Self::Slipped(left) if left > dt => Self::Slipped(left - dt),
            _ => Self::Nothing,
        };
    }
}

/// How many are missing, and where to begin.
const MISSING: [&str; STARS + 1] = [
    "Three of her stars are missing. They fell somewhere near.",
    "Two of her stars are missing. They fell somewhere near.",
    "One of her stars is missing. It fell somewhere near.",
    "She is awake.",
];

const LEAVING: Hints = [
    "Look at her for a moment.",
    "She is losing three of her stars. Each leaves an empty place.",
    "Watch where they come down. They have to go back to her.",
];

/// By star: how to find it where it fell.
const FELL: [Hints; STARS] = [
    [
        "One of her stars went down through the cloud.",
        "It still shines through the cloud beside the lawn. In the sea, bubbles rise there.",
        "Press V for the sea, swim down to the pedal boat where the bubbles start, and press E.",
    ],
    [
        "One of her stars came down on the lawn.",
        "It sits on top of the lamp post, too high for a hand.",
        "Press V for the sea, swim up to the top of the lamp post, and press E.",
    ],
    [
        "One of her stars goes on falling.",
        "It comes past whoever has the net, every few seconds, too fast for anybody.",
        "Stand by the one with the net at night. Press V while the star is in the sky, then swim to it.",
    ],
];

const SINKING: Hints = [
    "It is slow in the sea.",
    "It sinks past the rock of whoever has the net, and rings.",
    "Swim to the glow, press E, and stay in the sea until you have it.",
];

const WAITING: Hints = [
    "One of her stars is where it was let go.",
    "It waits over the island nearest to that, as bright as before.",
    "Go to its glow and press E. Picked up in the sea it rises, picked up at night it falls.",
];

/// By hole, for somebody who holds a star that gets there.
const GOES: [Hints; STARS] = [
    [
        "It was picked up in the sea. It rises.",
        "One place is under her, over the stand with the balloons. They only open at night.",
        "Stand between the balloons, press V until it is night, and let go with Q.",
    ],
    [
        "It was picked up at night. It falls.",
        "One place is on her back. A hole in the beach above her leads to it.",
        "Press V, swim up to the beach over her back, press V again, and let go over the hole with Q.",
    ],
    [
        "The last place is at her eye.",
        "The diving board ends in front of it. The places only open at night.",
        "Press V, swim up to the diving board, press V again, and throw it at her eye from the end.",
    ],
];

/// The same for a star that rises, where only the place on her back is left.
const WELL: Hints = [
    "The last place is on her back.",
    "The sand of the beach above her runs into it, and takes a star along.",
    "Press V, swim up to the beach over her back, press V again, and let go over the hole with Q.",
];

/// For a star that falls, where only the place under her is left.
const TURNS: Hints = [
    "It was picked up at night. It falls, and the last place is under her.",
    "What is picked up in the sea rises.",
    "Press V, let go with Q, take it again with E. Then stand between the balloons, press V, and let go.",
];

const CALLS: Hints = [
    "She is waiting for company.",
    "Every cloud throws whoever lands on it up to her back.",
    "At night, step off the edge of the lawn. The cloud does the rest.",
];

const COMES: Hints = [
    "Nothing more to do but look.",
    "She comes round to the jetty beside the lawn.",
    "Stay on her back, or wait on the lawn until her mouth is open at the jetty.",
];

const OPEN: Hints = [
    "She has come for somebody.",
    "The jetty beside the lawn leads into her mouth.",
    "Walk along the jetty and into her mouth.",
];

const NOTHING_YET: &str = "There is nothing at the end of the jetty yet";
const COMING: &str = "She is coming round to the jetty";

impl Sky {
    /// The hole that suits star `star` best as it falls now: a star that rises goes in from below, one
    /// that falls from above, and her eye takes either.
    pub fn suits(&self, star: usize) -> usize {
        let filled = self.filled();
        let ways = if self.things[star].wet {
            [BELLY, EYE, BACK]
        } else {
            [BACK, EYE, BELLY]
        };
        (ways.into_iter().find(|hole| !filled[*hole])).unwrap_or(ways[0])
    }

    /// The star in the player's hand, and the hole it should go to.
    pub fn brings(&self) -> Option<(usize, usize)> {
        let held = (self.things[..STARS].iter()).position(|star| star.at == At::Held)?;
        (self.show == Show::Hangs).then(|| (held, self.suits(held)))
    }

    /// Whether the star in the hand is held out to a hole that is shut.
    fn shut(&self) -> bool {
        let Some((held, _)) = self.brings().filter(|_| self.wet) else {
            return false;
        };
        let (at, filled) = (self.things[held].pose.position, self.filled());
        let berth = self.berth();
        (0..STARS)
            .any(|hole| !filled[hole] && berth.place(plan::hole(hole).0).distance(at) < HOLDS_OUT)
    }

    /// The line for the state it is all in.
    pub fn line(&self) -> &'static str {
        match self.show {
            Show::Wakes(_) | Show::Stays(_) => {
                return "She is awake, and waits. Every cloud leads up to her now.";
            }
            Show::Comes(_) => return "She is coming round to the jetty.",
            Show::Waits => return "She lies at the jetty, with her mouth open.",
            Show::Hangs => {}
        }
        if self.shut() {
            return "Shut. Her places only open at night.";
        }
        match self.told {
            Told::Falls(_) => {
                return "Picked up in the sea, it rises. Picked up at night, it falls.";
            }
            Told::Slipped(_) => return "Out of the sea it is as fast as ever.",
            Told::Nothing => {}
        }
        if self.things[..STARS].iter().any(Thing::leaves) {
            return "A whale, drawn in stars. She is losing some.";
        }
        match (self.brings(), self.wet) {
            (Some(_), false) => "That is one of hers. There is a place for it on her.",
            (Some(_), true) => "That is one of hers. She sleeps with her places shut.",
            _ => MISSING[self.lit().min(STARS)],
        }
    }

    /// What the hint key says.
    pub fn hints(&self) -> Hints {
        match self.show {
            Show::Wakes(_) | Show::Stays(_) => return CALLS,
            Show::Comes(_) => return COMES,
            Show::Waits => return OPEN,
            Show::Hangs => {}
        }
        let stars = &self.things[..STARS];
        if stars.iter().any(Thing::leaves) {
            return LEAVING;
        }
        if let Some((held, hole)) = self.brings() {
            return match (self.things[held].wet, hole) {
                (true, BACK) => WELL,
                (false, BELLY) => TURNS,
                _ => GOES[hole],
            };
        }
        if matches!(stars[FALLING].at, At::Sinks(_)) {
            return SINKING;
        }
        if stars
            .iter()
            .any(|star| star.waits.is_some() && star.at == At::Home)
        {
            return WAITING;
        }
        // The one on the lawn is the easiest, and the one that falls the last.
        let next = [1, 0, FALLING]
            .into_iter()
            .find(|star| !stars[*star].shines());
        FELL[next.unwrap_or(0)]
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
        let (Some((held, _)), Some(_)) = (self.brings(), facts.feet) else {
            return;
        };
        let (filled, berth) = (self.filled(), self.berth());
        for leaves in LEAVES {
            if filled[leaves.hole] {
                continue;
            }
            let says = match (self.wet, leaves.hole, self.things[held].wet) {
                (true, ..) => "She is shut in the sea",
                (_, EYE, _) => "Throw it in from the diving board",
                (_, BACK, _) => "Let go of it here",
                (.., true) => "Let go of it, and it rises in",
                _ => "Picked up at night it falls, and never gets in here",
            };
            acts.remarks.push(Remark {
                of: "empty place",
                says,
                at: berth.place(plan::hole(leaves.hole).0),
                radius: 1.7,
                reach: 9.0,
            });
        }
    }
}
