//! What the last evening says in words: the objective, which follows the state the evening is in, what the hint
//! key has to say about that, plainer with every press, and what whoever looks at something gets to hear that
//! plays no part yet.

use relic::prelude::*;

use super::super::super::{TRACKS, tram};
use super::super::queue::DOOR_Z;
use super::super::{home, home_year, lost};
use super::*;
use crate::interact::film::Remark;

/// Three lines about one state, the plainest last.
type Hints = [&'static str; 3];

/// Seconds the tram has no board until somebody remembers when it had one.
const REMEMBERS: f32 = 40.0;
/// How far from its place a lost thing is not there any more.
const PLACE: f32 = 0.9;

/// Where the first of the lost things is that nobody has on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    /// Where it has been lying for thirty years.
    AtHome,
    /// In the hand of somebody whose it is not, who holds it out.
    Offered,
    /// Wherever it was let go of.
    About,
}

impl Night {
    /// Which of the [`HEADS`] the player holds the thing of.
    pub(super) fn in_hand(facts: &Facts<'_>) -> Option<usize> {
        HEADS.iter().position(|(item, _)| facts.holds(*item))
    }

    /// How many of them are still without.
    fn incomplete(&self) -> usize {
        self.heads.iter().filter(|head| !matches!(head, Head::Worn(_))).count()
    }

    /// Where the thing of head `index` is.
    fn found(&self, index: usize, facts: &Facts<'_>) -> Found {
        let item = HEADS[index].0;
        if !matches!(self.heads[index], Head::Missing) {
            return Found::Offered;
        }
        let lies = facts.items.get(item).zip(facts.tints.get(item)).is_none_or(|(state, tint)| {
            tint.year == home_year(item) && state.pose.position.distance(home(item)) < PLACE
        });
        if lies { Found::AtHome } else { Found::About }
    }

    /// The objective and the hints for what is going on now: the first that fits.
    pub fn words(&self, facts: &Facts<'_>) -> (&'static str, Hints) {
        let summer = facts.year == Year::Then;
        let ready = matches!(self.call, Call::Invites(_)) || self.up();
        if ready || (self.queue.called() && self.named) {
            return self.leaving(summer, ready, facts);
        }
        if facts.holds(SKY) {
            return if summer {
                (
                    "A board, and an empty bracket at either end of the tram.",
                    [
                        "The red tram has an empty bracket for it at either end.",
                        "The brackets are at chest height, over the headlamps: two hooks, and the pale mark of a board.",
                        "Stand before either end of the red tram, look at the front over the headlamp and press E.",
                    ],
                )
            } else {
                (
                    "A board for the late tram. This is not the year it runs in.",
                    [
                        "In August 1988 the red tram has an empty bracket for it at either end.",
                        "The brackets are at chest height, over the headlamps: two hooks, and the pale mark of a board.",
                        "Press V until it is August 1988. Stand before either end of the red tram, look at the front over the headlamp and press E.",
                    ],
                )
            };
        }
        if self.queue.called() {
            return self.boardless(facts);
        }
        if let Some(index) = Self::in_hand(facts) {
            return whose(index, summer);
        }
        if !self.seen {
            return (
                "The late tram is in. Its gate is shut.",
                [
                    "It is the wrong year for a late tram.",
                    "It ran in August 1988, and the goggles show that as well.",
                    "Press V until it is August 1988, and look at who is waiting there.",
                ],
            );
        }
        let objective = match self.incomplete() {
            1 => "One is still missing something.",
            2 => "Two are still missing something.",
            3 => "Nobody rides until all are complete. Three are missing something.",
            _ => "All of them are complete.",
        };
        let hints = match self.missing() {
            Some(index) => lacks(index, self.found(index, facts), facts.year),
            None => ["Listen.", "The conductor opens the gate.", "Wait a moment by the red tram."],
        };
        (objective, hints)
    }

    /// The board hangs, and everybody is getting in, or it is ready for the player.
    fn leaving(&self, summer: bool, ready: bool, facts: &Facts<'_>) -> (&'static str, Hints) {
        if !summer {
            return (
                "The late tram is ready, in August 1988.",
                [
                    "Nobody boards a tram in this year.",
                    "The goggles lead back to them.",
                    "Press V until it is August 1988, then get in.",
                ],
            );
        }
        if self.up() && self.aboard(facts.feet) {
            return (
                "The late tram is leaving.",
                [
                    "There is nothing more to do.",
                    "It waits until the gate can shut.",
                    "Stand well inside, away from the doorway, and wait.",
                ],
            );
        }
        if !ready {
            return (
                "They are getting in. Leave them room at the door.",
                [
                    "Everybody else first.",
                    "They stop for whoever stands in their way.",
                    "Stand aside from the door until the last one is in.",
                ],
            );
        }
        if self.up() && !self.ready() {
            return (
                "It is letting its step down. Stand back a little.",
                [
                    "It has left the ground without us, but not for good.",
                    "A step comes down before the open door, if nobody stands there.",
                    "Stand a pace back from the door until the step is down, then walk up it.",
                ],
            );
        }
        (
            "The late tram is ready. Get in.",
            [
                "The conductor is holding out his arm.",
                "The door of the red tram is open.",
                if self.up() {
                    "Walk up the step into the red tram, and stay in."
                } else {
                    "Walk in through the open gate of the red tram, and stay in."
                },
            ],
        )
    }

    /// Everybody may get in, but the tram does not know where to go.
    fn boardless(&self, facts: &Facts<'_>) -> (&'static str, Hints) {
        let dropped = (facts.items.get(SKY).zip(facts.tints.get(SKY)))
            .is_some_and(|(state, tint)| state.lies() && tint.year != Year::Film);
        if dropped {
            return (
                "The late tram has no board. We let go of it somewhere.",
                [
                    "It lies where we let go of it, and in that year.",
                    "The red tram has an empty bracket for it at either end, over the headlamp.",
                    "Pick the board up with E, and hang it on either end of the red tram in August 1988. If it is nowhere to be seen, it is back on its string in 1936 in a minute or two.",
                ],
            );
        }
        let objective = if self.sought > REMEMBERS {
            "The late tram has no board. It had one in 1936."
        } else {
            "The late tram has no board. It does not know where to go."
        };
        let hints = if facts.year == Year::Film {
            [
                "They made a film about the tram here. Look at what is left hanging.",
                "A board hangs on a string before the doorway on the left.",
                "Take the board SKY from its string before the left doorway with E. Then press V until it is August 1988, and hang it on either end of the red tram.",
            ]
        } else {
            [
                "The bracket at either end of the red tram is empty. A poster beside it shows what hung there.",
                "The film on the poster was made in this shed in 1936. The board is still on its set.",
                "Press V until it is 1936 and take the board SKY from its string before the left doorway. Then press V until it is August 1988, and hang it on either end of the red tram.",
            ]
        };
        (objective, hints)
    }

    /// Whether `who` has something on or in the hand that is not theirs.
    fn tries(&self, who: usize) -> bool {
        (self.heads.iter()).any(|head| matches!(head, Head::Tried { who: by, .. } | Head::Offered { who: by } if *by == who))
    }

    /// Answers for whoever looks at something that is empty, or shut, or in the wrong year.
    pub(super) fn remarks(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        let film = facts.year == Year::Film;
        let mut say = |of, says, at, radius, reach| {
            acts.remarks.push(Remark { of, says, at, radius, reach });
        };
        let missing = |index: usize| matches!(self.heads[index], Head::Missing);
        if summer && self.call == Call::Waits {
            // Whoever is pointed there looks for it there, thirty years too soon.
            if missing(0) || missing(1) {
                say("lost property", "Nothing here yet. It is only 1988", SHELF, 0.6, 2.5);
            }
            if missing(2) {
                let lamp = lost::homes()[2].position;
                say("lamp of No. 9", "Nothing on it yet. It is only 1988", lamp, 0.35, 2.5);
            }
        }
        if summer && !facts.items.iter().any(|item| item.is_held()) {
            // Of all who wait there, three have something to be asked about, and whoever was given the wrong thing.
            for (index, head) in self.heads.iter().enumerate() {
                let (item, owner) = HEADS[index];
                match *head {
                    Head::Tried { who, .. } | Head::Offered { who } => {
                        let why = if item == CAP {
                            "Wrong collar. It wants to go to somebody else"
                        } else {
                            "Wrong collar. They want to go to somebody else"
                        };
                        say(called(who), why, self.queue.all[who].head() - Vec3::Y * 0.2, 0.65, 3.2);
                    }
                    Head::Missing if !self.tries(owner) => {
                        let (why, reach) = match owner {
                            LISTENER => ("Her lead ends in the air", 3.6),
                            LIFEGUARD => ("The sun is in his eyes, wherever those are", 6.0),
                            _ => ("He is feeling for a cap that is not there", 3.6),
                        };
                        say(called(owner), why, self.queue.all[owner].head() - Vec3::Y * 0.15, 0.45, reach);
                    }
                    _ => {}
                }
            }
        }
        if !self.named && !self.up() {
            for end in ENDS {
                if !facts.holds(SKY) {
                    say("bracket", "Empty. It held a board once", end, 0.40, 3.0);
                } else if !summer {
                    // Where it can be hung the bracket itself answers.
                    say("bracket", "Nobody is here to ride it. They wait in August 1988", end, 1.2, 2.2);
                }
            }
        }
        if !summer || self.call == Call::Waits {
            let gate = Vec3::new(TRACKS[1] - tram::HALF_WID - 0.075, tram::FLOOR + 0.9, DOOR_Z);
            let why = if summer {
                "Shut until everybody is complete"
            } else {
                "Shut. The late tram ran in August 1988"
            };
            say("gate", why, gate, 0.6, 2.5);
        }
        if film
            && self.kept
            && let Some(state) = facts.items.get(SKY)
        {
            say("tram board", "Our hands are full. That goes down first", state.pose.position, 0.35, 2.2);
        }
    }

    /// Holds the board of the film where it is while the hands are full: whatever is in them would only leave its colour
    /// there, and nobody has a use for grey headphones.
    pub(super) fn keep_board(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(state) = facts.items.get(SKY) else { return };
        let full = facts.items.iter().any(|item| item.is_held()) && !state.is_held();
        let film = facts.year == Year::Film;
        let there = facts.tints.get(SKY).is_some_and(|tint| tint.year == Year::Film);
        if film && full && there && (self.kept || state.lies()) {
            acts.drives.push((SKY, Drive::To(state.pose)));
            self.kept = true;
        } else if std::mem::take(&mut self.kept) {
            // Out of sight it goes back on its string.
            let on = if film { Drive::Free(Vec3::ZERO) } else { Drive::Home };
            acts.drives.push((SKY, on));
        }
    }

    /// Today, when nobody gets any further, a lamp wants to be looked at: the one over the shelf, or else that of the
    /// wreck with the cap on it.
    pub(super) fn beckon(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let stuck = facts.year == Year::Today && self.call == Call::Waits && self.idle > HELPS;
        let there = |index: usize| self.found(index, facts) == Found::AtHome;
        self.beckons = if !stuck || Self::in_hand(facts).is_some() {
            None
        } else if there(0) || there(1) {
            Some(0)
        } else {
            there(2).then_some(1)
        };
        if let Some(lamp) = self.beckons {
            let t = (self.idle - HELPS).rem_euclid(DIPS.0);
            if t < dt {
                acts.cue("depot-press", [lost::BULB, lost::homes()[2].position][lamp], 0.35);
            }
        }
    }

    /// How bright those two are now: `1.0` is as ever.
    pub fn lamps(&self) -> [f32; 2] {
        let mut lamps = [1.0; 2];
        if let Some(lamp) = self.beckons {
            let t = (self.idle - HELPS).rem_euclid(DIPS.0) / DIPS.1;
            lamps[lamp] = 1.0 - DIPS.2 * ease(1.0 - (t - 1.0).abs());
        }
        lamps
    }
}

/// Seconds from one dip of a lamp to the next, until it is lowest, and how much of its light is gone then.
const DIPS: (f32, f32, f32) = (8.0, 1.1, 0.72);

/// What `who` is called in a prompt.
pub fn called(who: usize) -> &'static str {
    match who {
        CONDUCTOR => "conductor",
        LIFEGUARD => "lifeguard",
        LISTENER => "the one with the Walkman",
        _ => "guest",
    }
}

/// Somebody has thing `index` in the hand.
fn whose(index: usize, summer: bool) -> (&'static str, Hints) {
    match index {
        0 => (
            "Somebody is missing these headphones.",
            [
                "Somebody's music ends in the air.",
                "They belong to a Walkman in the queue of August 1988, on somebody in a pink and green tracksuit.",
                if summer {
                    "Stand before the one in the pink and green tracksuit, aim just over the collar and press E."
                } else {
                    "Press V until it is August 1988. Stand before the one in the pink and green tracksuit, aim just over the collar and press E."
                },
            ],
        ),
        1 => (
            "Somebody is missing these sunglasses.",
            [
                "Somebody sits up high and has the sun in his face.",
                "They are the lifeguard's, on the high chair in August 1988. He does not come down for them.",
                if summer {
                    "Stand before the high chair, aim just over his collar and press E. That throws them."
                } else {
                    "Press V until it is August 1988. Stand before the high chair, aim just over his collar and press E. That throws them."
                },
            ],
        ),
        _ => (
            "Somebody is missing this cap.",
            [
                "Somebody by the gate keeps patting the place where it should be.",
                "It is the conductor's, beside the gate of the red tram in August 1988.",
                if summer {
                    "Stand before the conductor, aim just over his collar and press E."
                } else {
                    "Press V until it is August 1988. Stand before the conductor by the red tram, aim just over his collar and press E."
                },
            ],
        ),
    }
}

/// Nobody has thing `index` on, nor does the player have it.
fn lacks(index: usize, found: Found, year: Year) -> Hints {
    // What there is to see of it in 1988, and what there is to know anywhere else.
    let sign = match (year == Year::Then, index) {
        (true, 0) => "Somebody in the queue has a Walkman whose lead ends in the air.",
        (true, 1) => "The lifeguard on the high chair has to hold a hand up against the sun.",
        (true, _) => "The conductor keeps patting the place where his cap should be.",
        (false, _) => "Lost things turn up later. Some take thirty years.",
    };
    match found {
        Found::AtHome => {
            let where_to = match index {
                0 | 1 => "What was lost here in 1988 still lies in this shed today, on a shelf under a small lamp.",
                _ => "What was lost here in 1988 is still in this shed today. A tag on the lost-property shelf says where the cap is.",
            };
            let how = match (year == Year::Today, index) {
                (true, 0) => "The headphones lie on the lost-property shelf at the back of the shed, by the office. Take them with E.",
                (true, 1) => "The sunglasses lie on the lost-property shelf at the back of the shed, by the office. Take them with E.",
                (true, _) => "The cap hangs on the headlamp of the old green tram, No. 9. Take it with E.",
                (false, 0) => "Press V until it is today. The headphones lie on the lost-property shelf at the back of the shed, by the office.",
                (false, 1) => "Press V until it is today. The sunglasses lie on the lost-property shelf at the back of the shed, by the office.",
                (false, _) => "Press V until it is today. The cap hangs on the headlamp of the old green tram, No. 9.",
            };
            [sign, where_to, how]
        }
        Found::Offered => [
            "It did not fit. Things like that belong to one person only.",
            "Whoever has it now holds it out towards whose it is.",
            match index {
                0 => "In August 1988, take the headphones back with E and hand them to the one in the pink and green tracksuit.",
                1 => "In August 1988, take the sunglasses back with E and throw them up to the lifeguard.",
                _ => "In August 1988, take the cap back with E and hand it to the conductor by the red tram.",
            },
        ],
        Found::About => [
            sign,
            match index {
                0 => "We had the headphones in our hands already.",
                1 => "We had the sunglasses in our hands already.",
                _ => "We had the cap in our hands already.",
            },
            match index {
                0 | 1 => "They lie where we let go of them. If they are nowhere to be seen, they are back on the lost-property shelf in a minute or two, today.",
                _ => "It lies where we let go of it. If it is nowhere to be seen, it is back on the lamp of the green tram in a minute or two, today.",
            },
        ],
    }
}
