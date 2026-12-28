//! What the player is told, by what they have in their hands and by what they lack: where to go with
//! the one, and where the other is.

use super::*;
use crate::zones::house::visits::spoilt;

/// Seconds after which whoever is slow on the first visit is told more plainly, and the same of the
/// later ones.
pub const SLOW: u16 = 45;
const PLAIN: f32 = 35.0;
/// Seconds one has something in the hand until it is said what it is for.
const TRIES: f32 = 25.0;
/// Seconds the door is on the screen until there is a first hint, the same for whoever has gone up to
/// it, and until it is said plainly.
const DOOR_HINTS: (f32, f32, f32) = (14.0, 5.0, 38.0);
/// What there is to be said about something in the air.
const FLIES: &str = "There it goes.";
/// How near to the hoist one has to be to be told no more than what it is for.
const AT_HOIST: f32 = 5.0;

/// What is said to whoever has yet to find out where colour comes from, and what it is for: before
/// they have looked at 1936, back from there with empty hands, with something in them, and there again.
const BEFORE: &str =
    "The missing reels are further on. Nobody is here today, but in 1936 they were.";
const EMPTY: &str = "Things still have their colour here. Take one along.";
const ALONG: &str = "What you hold comes along to 1936.";
const SHUTTER: &str = "The way out is behind the fire shutter.";
const WEIGHT: &str = "The bags on the shutter's rope weigh nothing. Give colour to them.";
/// The same once the bags have some, but only as long as the ball is near them.
const LEAVE_IT: &str = "The bags weigh something while colour is near. Give them some for good.";
/// The ball has given its colour to them: it is in the hand, or lies about, in this year or that.
const FADED: &str = "Its colour is gone. Today gives it back.";
const LEFT_GREY: &str = "The ball is still in 1936. Bring it here for its colour.";
const AGAIN: &str = "The ball has its colour here. Take it along again.";
/// What there is to be said about the way out, each time.
const OPEN: [&str; 3] = [
    "The door is open. Mind the paint.",
    "It opens here as well. Out of the film you go.",
    "They have made way for you. The door is open.",
];

/// What the player knows of where colour comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lesson {
    /// Nothing: they have not even looked at 1936.
    New,
    /// That there is none in 1936.
    Grey,
    /// That it comes along with what they hold; seconds since then.
    Learnt(f32),
}

impl Lesson {
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>) {
        *self = match *self {
            Self::Learnt(t) => Self::Learnt(t + dt),
            _ if facts.holds(BALL) => Self::Learnt(0.0),
            Self::New if facts.year == Year::Film => Self::Grey,
            same => same,
        };
    }

    /// What there is to be said until the shutter is up: in 1936 or not, with a colour in the hand
    /// or not. Nothing more than the first step of the puzzle says itself while that is news.
    fn says(self, film: bool, holds: bool) -> Option<&'static str> {
        match self {
            _ if !film && holds => Some(ALONG),
            Self::New if !film => Some(BEFORE),
            _ if !film => Some(EMPTY),
            Self::Learnt(t) if t > f32::from(SLOW) => Some(WEIGHT),
            Self::Learnt(_) => Some(SHUTTER),
            _ => None,
        }
    }
}

/// Where something of the player's is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Whereabouts {
    /// In their hand.
    Held,
    /// It lies there, in the year on show, or in the other.
    Here,
    Elsewhen,
    /// Nobody could take it now.
    Away,
}

fn whereabouts(facts: &Facts<'_>, index: usize) -> Whereabouts {
    let (Some(item), Some(tint)) = (facts.items.get(index), facts.tints.get(index)) else {
        return Whereabouts::Away;
    };
    if item.is_held() {
        Whereabouts::Held
    } else if item.gone() && tint.year == facts.year {
        Whereabouts::Away
    } else if tint.year != facts.year {
        Whereabouts::Elsewhen
    } else {
        Whereabouts::Here
    }
}

/// Whether item `index` lies on the stage.
fn on_stage(facts: &Facts<'_>, index: usize) -> bool {
    (facts.items.get(index)).is_some_and(|item| item.pose.position.z < -6.2)
}

impl House {
    /// The objective, where that of the puzzle does not do.
    pub(super) fn says(&self, facts: &Facts<'_>) -> Option<&'static str> {
        if self.found && self.pass.leaves() {
            return Some("They make way for you.");
        }
        if self.found {
            return Some(OPEN[usize::from(self.reels.min(2))]);
        }
        let film = facts.year == Year::Film;
        if film && self.is_new() {
            return Some("Nobody has seen this since 1936.");
        }
        if self.reels == 0 {
            return self.on_the_first(facts, film);
        }
        // Whoever has come for the door already is told about that.
        let passes = film && (self.pass.busy() || self.lost.handed().is_some());
        let for_them = (facts.holds(BALL) || passes) && self.pass != Pass::Nobody;
        if self.is_due() && !for_them {
            return Some(self.of_the_reel(facts, film));
        }
        match self.reels {
            1 => Some(self.of_the_door(facts, film)),
            2 if !facts.is_done(STEP_CROWD) => Some(self.of_the_ball(facts, film)),
            3.. if !film => Some("The evening goes on in 1936."),
            _ => None,
        }
    }

    fn on_the_first(&self, facts: &Facts<'_>, film: bool) -> Option<&'static str> {
        let ball = whereabouts(facts, BALL);
        let coloured = facts.coloured(BALL);
        if !facts.is_done(STEP_SHUTTER) {
            if film && facts.warm(SPOT_BAGS) {
                return Some(LEAVE_IT);
            }
            return (self.lesson).says(film, coloured && ball == Whereabouts::Held);
        }
        match (film, ball) {
            (true, Whereabouts::Held | Whereabouts::Here) if !coloured => Some(FADED),
            (false, Whereabouts::Held) => Some(ALONG),
            (false, Whereabouts::Elsewhen) => Some(LEFT_GREY),
            (false, _) => Some(AGAIN),
            _ => None,
        }
    }

    /// Whether the reel of this visit still has to get to the hoist.
    fn is_due(&self) -> bool {
        self.wants_reel() || matches!(self.feed, Feed::Due | Feed::Coming(_) | Feed::Rising(_))
    }

    fn of_the_reel(&self, facts: &Facts<'_>, film: bool) -> &'static str {
        const COMES: &str = "The reel you brought comes down the slide after you.";
        const THERE: &str = "Your reel is out of the slide. It waits for you on the stage.";
        let near = |feet: Vec3| (feet - TRAY).with_y(0.0).length() < AT_HOIST;
        match self.feed {
            Feed::Rising(_) => return "Up it goes, to the booth.",
            Feed::Due | Feed::Coming(_) | Feed::Spilled => return COMES,
            Feed::Rolls(_) if whereabouts(facts, REEL) == Whereabouts::Away => return COMES,
            Feed::Rolls(_) if whereabouts(facts, REEL) == Whereabouts::Elsewhen => {
                return if film {
                    "Your reel has just come down in today. Take the goggles off."
                } else {
                    "Your reel rolls about in 1936."
                };
            }
            Feed::Rolls(roll) if self.reels == 1 && roll.is_shy() => return THERE,
            Feed::Rolls(_) if self.reels > 1 => return COMES,
            Feed::Rolls(_) => return "It seems to know the way.",
            Feed::Handed(_) if film => return "They pass it on over their hats.",
            Feed::Kept(_) if film => {
                return "They leave the rest to you: take it, and put it on the hoist at the back.";
            }
            _ => {}
        }
        if self.is_flying(facts, REEL) {
            return FLIES;
        }
        match whereabouts(facts, REEL) {
            Whereabouts::Held if !film && facts.stuck > PLAIN => {
                "The hoist is stuck fast today. In 1936 it goes up to the booth."
            }
            Whereabouts::Held if !film && facts.feet.is_some_and(near) => {
                "The hoist is stuck fast today."
            }
            Whereabouts::Held if !film => "The booth wants the reel. The hoist is at the back.",
            Whereabouts::Held if facts.feet.is_some_and(near) => {
                "Put the reel on the hoist, under the lamp."
            }
            Whereabouts::Held if self.reels > 1 && self.grip.knows(REEL, TRIES) => {
                "Take the reel to the hoist at the back, or throw it to them: they pass things on."
            }
            Whereabouts::Held => {
                "The booth wants the reel. The hoist is at the back, under the lamp."
            }
            Whereabouts::Elsewhen if film => {
                "You have left the reel in today. Take the goggles off."
            }
            Whereabouts::Elsewhen => "The reel is in 1936.",
            _ => match facts.items.get(REEL).map(|reel| reel.pose.position) {
                Some(_) if on_stage(facts, REEL) => {
                    "The reel you brought lies on the stage. Pick it up."
                }
                Some(at) if near(at) => "The reel lies at the back, by the hoist. Pick it up.",
                _ => "The reel lies on the floor of the house. Pick it up.",
            },
        }
    }

    /// Whether item `index` has been thrown, and is still in the air or in somebody's gloves.
    fn is_flying(&self, facts: &Facts<'_>, index: usize) -> bool {
        let here = facts.tints.get(index).is_some_and(|t| t.year == facts.year);
        here && (self.lost.has(index) || self.grip.flies(index, self.lost.still(index)))
    }

    /// The second visit: the door that is only in the film.
    fn of_the_door(&self, facts: &Facts<'_>, film: bool) -> &'static str {
        if self.swapped {
            if self.hang == Hang::Bare && self.is_flying(facts, DOORLET) {
                return FLIES;
            }
            return match (whereabouts(facts, DOORLET), film) {
                (Whereabouts::Held, true) if !self.grip.knows(DOORLET, TRIES) => {
                    "You have the door. All it needs is a wall."
                }
                (Whereabouts::Held, true) => {
                    "You have the door. There is a hook for it on the wall, to the left of the stage."
                }
                (Whereabouts::Held, false) => "The wall for it is in 1936. Today it is bricked up.",
                (Whereabouts::Elsewhen, true) => "You have left the small door in today. Fetch it.",
                (Whereabouts::Elsewhen, false) => "The small door is still in 1936.",
                _ if self.hang != Hang::Bare => "It grows.",
                _ if on_stage(facts, DOORLET) => "The small door lies on the stage. Pick it up.",
                _ => "The small door lies on the floor of the house. Pick it up.",
            };
        }
        let held = PROGRAMMES.into_iter().any(|index| facts.holds(index));
        match (film, held) {
            (true, true) if spoilt(facts).is_some() => {
                "Today has coloured it in, and the film is grey. The lady has a fresh one for you."
            }
            (true, true) if self.is_paper_known() => {
                "The same door is on the screen. Hold the programme up to it."
            }
            (true, true) => "A door of paper. There is another one on the screen.",
            (false, true) => "The film with that door runs in 1936.",
            (false, false) => "Nothing is on today. In 1936 there is, with a door in it.",
            (true, false) => {
                let (first, sooner, plain) = DOOR_HINTS;
                let t = self.fed - reel::PREMIERE;
                let near = facts.feet.is_some_and(|feet| feet.z < -3.4);
                if t > plain {
                    "A lady in the front row holds up a programme with that door on it. Take it."
                } else if t > if near { sooner } else { first } {
                    "Somebody in the front row has seen this door before."
                } else {
                    "There is a door, but only in the film."
                }
            }
        }
    }

    /// Whether they have had a programme in the hand for long enough.
    fn is_paper_known(&self) -> bool {
        PROGRAMMES
            .into_iter()
            .any(|index| self.grip.knows(index, TRIES))
    }

    /// The third visit: the audience in front of the door.
    fn of_the_ball(&self, facts: &Facts<'_>, film: bool) -> &'static str {
        if film && (self.pass.busy() || self.lost.handed().is_some()) {
            return "They pass it on to those by the door.";
        }
        if film && self.is_flying(facts, BALL) {
            return FLIES;
        }
        match (whereabouts(facts, BALL), film) {
            (Whereabouts::Held, true) if !facts.coloured(BALL) => FADED,
            (Whereabouts::Held, true) if self.grip.knows(BALL, TRIES) => {
                "They stand in front of the way out. Throw them the ball, and they make way."
            }
            (Whereabouts::Held, true) => "They stand in front of the way out, beside the stage.",
            (Whereabouts::Held, false) => ALONG,
            (Whereabouts::Here, true) if self.grip.knows(BALL, TRIES) => {
                "Pick the ball up, and throw it to those by the door."
            }
            (Whereabouts::Here, true) => "The ball lies about in here. Pick it up.",
            (Whereabouts::Here, false) if facts.stuck < PLAIN => "The ball has its colour here.",
            (Whereabouts::Here, false) => {
                "The ball has its colour here. They would like to see that."
            }
            (_, false) => "The ball is still in 1936.",
            _ if facts.stuck > PLAIN => {
                "They stand in front of the way out, and would like to see some colour. Today has some."
            }
            _ => "They stand in front of the way out, beside the stage.",
        }
    }

    /// Why the way out is shut.
    pub(super) fn shut(&self, facts: &Facts<'_>) -> &'static str {
        let crowded = self.pass.crowded();
        match (facts.year, self.reels) {
            (Year::Today, _) => "Bricked up. That was not always so",
            (Year::Film, 0) if self.shutter < 0.9 => "The fire shutter is down",
            (Year::Film, 0) => "The door is only painted on",
            (Year::Film, 1) if self.hang != Hang::Bare => "The door is not quite there yet",
            (Year::Film, 1) => "There is a hook, and no door",
            (Year::Film, 2) if crowded => "They stand in front of it",
            (Year::Film, 2) => "The booth still waits for the reel",
            _ => "Nobody leaves before the end",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_comes_with_empty_hands_is_led_to_the_colour_and_back() {
        let mut lesson = Lesson::New;
        assert_eq!(lesson.says(false, false), Some(BEFORE));
        // In 1936 the puzzle's own first line speaks.
        assert_eq!(lesson.says(true, false), None);
        lesson = Lesson::Grey;
        assert_eq!(lesson.says(true, false), None);
        assert_eq!(lesson.says(false, false), Some(EMPTY));
        lesson = Lesson::Learnt(0.0);
        assert_eq!(lesson.says(false, true), Some(ALONG));
        assert_eq!(lesson.says(true, true), Some(SHUTTER));
        // Whoever has put it down again is sent back for it.
        assert_eq!(lesson.says(false, false), Some(EMPTY));
        lesson = Lesson::Learnt(60.0);
        assert_eq!(lesson.says(true, true), Some(WEIGHT));
    }
}
