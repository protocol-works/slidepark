//! What the last evening says in words: the objective, which follows the state the evening is in, what the hint
//! key has to say about that, plainer with every press.

use relic::prelude::*;

use super::super::{home, home_year, lost};
use super::*;

/// Three lines about one state, the plainest last.
type Hints = [&'static str; 3];

/// Seconds the tram has no board until somebody remembers when it had one.
const REMEMBERS: f32 = 40.0;
/// How far from its place a lost thing is not there any more.
const PLACE: f32 = 0.9;

/// Where the first of the lost things is that nobody has on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Found {
    /// Where it has been lying for thirty years.
    AtHome,
    /// In the hand of somebody whose it is not, who holds it out.
    Offered,
    /// Wherever it was let go of.
    About(There),
}

/// About where that is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum There {
    /// In 1988: under the high chair, among those who wait, or anywhere else.
    Chair,
    Queue,
    Then,
    /// In another year.
    Else,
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
    pub(super) fn found(&self, index: usize, facts: &Facts<'_>) -> Found {
        let item = HEADS[index].0;
        if !matches!(self.heads[index], Head::Missing) {
            return Found::Offered;
        }
        let lies = facts.items.get(item).zip(facts.tints.get(item)).is_none_or(|(state, tint)| {
            tint.year == home_year(item) && state.pose.position.distance(home(item)) < PLACE
        });
        let state = facts.items.get(item).zip(facts.tints.get(item)).filter(|_| !lies);
        let Some((state, tint)) = state else { return Found::AtHome };
        let far = |who: usize| {
            (self.queue.all[who].manner.feet() - state.pose.position).with_y(0.0).length()
        };
        Found::About(if tint.year != Year::Then {
            There::Else
        } else if far(LIFEGUARD) < 3.0 {
            There::Chair
        } else if (FIRST..CAST).any(|who| far(who) < 2.5) {
            There::Queue
        } else {
            There::Then
        })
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
                "Somebody is waiting for the late tram, in August 1988.",
                [
                    "Nobody is here today. The goggles show who was.",
                    "In August 1988 there is a queue here, all along the red tram.",
                    "Press V. That is August 1988. Then look straight ahead, at the queue beside the red tram.",
                ],
            );
        }
        let objective = match self.incomplete() {
            1 => "One is still missing something.",
            2 => "Two are still missing something.",
            3 => "Nobody rides until all are complete. Three are missing something.",
            _ => "All of them are complete.",
        };
        // First of all what they have had in the hand already.
        let lost = |index: &usize| {
            !matches!(self.heads[*index], Head::Worn(_)) && self.found(*index, facts) != Found::AtHome
        };
        let hints = match (0..HEADS.len()).find(lost).or_else(|| self.missing()) {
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
                "It is letting its steps down. Stand back a little.",
                [
                    "It has left the ground without us, but not for good.",
                    "Steps come down before both doors, if nobody stands there.",
                    "Stand a pace or two back from the doors until the steps are down, then walk up them.",
                ],
            );
        }
        if self.up() {
            return (
                "The late tram is ready. Up the steps, at either end.",
                [
                    "The conductor waves, and points to the nearer door.",
                    "Both doors of the red tram are open. Steps hang before them, with lights in their edges.",
                    "Walk up the steps before either door of the red tram, and stay in.",
                ],
            );
        }
        (
            "The late tram is ready. Get in.",
            [
                "The conductor is holding out his arm.",
                "The door of the red tram is open.",
                "Walk in through the open gate of the red tram, and stay in.",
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
                acts.cue("depot-press", [lost::bulb(), lost::homes()[2].position][lamp], 0.35);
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

/// Somebody has thing `index` in the hand.
fn whose(index: usize, summer: bool) -> (&'static str, Hints) {
    match index {
        0 => (
            "Somebody is missing these headphones.",
            [
                "Somebody in August 1988 has a Walkman, and nothing on the ears.",
                "They belong to somebody in a pink and green tracksuit, the last in the queue of August 1988.",
                if summer {
                    "Stand before the one in the pink and green tracksuit, the last in the queue, and press E."
                } else {
                    "Press V until it is August 1988. Stand before the one in the pink and green tracksuit, the last in the queue, and press E."
                },
            ],
        ),
        1 => (
            "Somebody is missing these sunglasses.",
            [
                "Somebody sits up high and has the sun in his face.",
                "They are the lifeguard's, on the high chair in August 1988. He does not come down, but he catches well.",
                if summer {
                    "Stand anywhere near the high chair, look up at the lifeguard and press E. That throws them."
                } else {
                    "Press V until it is August 1988. Stand anywhere near the high chair, look up at the lifeguard and press E. That throws them."
                },
            ],
        ),
        _ => (
            "Somebody is missing this cap.",
            [
                "Somebody in uniform keeps patting the place where it should be.",
                "It is the conductor's, who stands beside the queue in August 1988.",
                if summer {
                    "Stand before the conductor, beside the queue, look at him and press E."
                } else {
                    "Press V until it is August 1988. Stand before the conductor, beside the queue, look at him and press E."
                },
            ],
        ),
    }
}

/// Nobody has thing `index` on, nor does the player have it.
fn lacks(index: usize, found: Found, year: Year) -> Hints {
    // What there is to see of it in 1988, and what there is to know anywhere else.
    let sign = match (year == Year::Then, index) {
        (true, 0) => "The last in the queue has a Walkman, and no headphones: the plug hangs at the collar.",
        (true, 1) => "The lifeguard on the high chair holds both hands up against the sun.",
        (true, _) => "The conductor beside the queue keeps patting the place where his cap should be.",
        (false, 0) => "The headphones that somebody misses in August 1988 have been found since.",
        (false, 1) => "The sunglasses that the lifeguard misses in August 1988 have been found since.",
        (false, _) => "The cap that the conductor misses in August 1988 is no longer on the lost-property shelf.",
    };
    match found {
        Found::AtHome => {
            let where_to = match index {
                0 | 1 => "What was lost in August 1988 lies on the lost-property shelf today, at the end of the queue.",
                _ => "The cap hangs on a headlamp today: that of the old green tram, across the shed from the lost-property shelf.",
            };
            let how = match (year == Year::Today, index) {
                (true, 0) => "Go to the shelf under the sign LOST PROPERTY and take the headphones with E.",
                (true, 1) => "Go to the shelf under the sign LOST PROPERTY and take the sunglasses with E.",
                (true, _) => "Go to the old green tram, No. 9, on the left. Take the cap from its headlamp with E.",
                (false, 0) => "Press V until it is today. Take the headphones from the shelf under the sign LOST PROPERTY with E.",
                (false, 1) => "Press V until it is today. Take the sunglasses from the shelf under the sign LOST PROPERTY with E.",
                (false, _) => "Press V until it is today. Take the cap from the headlamp of the old green tram, No. 9, with E.",
            };
            [sign, where_to, how]
        }
        Found::Offered => [
            "It did not fit. Things like that belong to one person only.",
            match index {
                0 => "The headphones go to the one in the pink and green tracksuit, the last in the queue.",
                1 => "The sunglasses go up to the lifeguard on the high chair.",
                _ => "The cap goes to the conductor beside the queue.",
            },
            match index {
                0 => "In August 1988, take the headphones back with E and hand them to the one in the pink and green tracksuit.",
                1 => "In August 1988, take the sunglasses back with E and throw them up to the lifeguard.",
                _ => "In August 1988, take the cap back with E and hand it to the conductor beside the queue.",
            },
        ],
        Found::About(there) => [
            match (index, there) {
                (0, There::Chair) => "The headphones lie on the floor by the high chair, in August 1988.",
                (1, There::Chair) => "The sunglasses lie on the floor by the high chair, in August 1988.",
                (_, There::Chair) => "The cap lies on the floor by the high chair, in August 1988.",
                (0, There::Queue) => "The headphones lie on the floor beside the queue, in August 1988.",
                (1, There::Queue) => "The sunglasses lie on the floor beside the queue, in August 1988.",
                (_, There::Queue) => "The cap lies on the floor beside the queue, in August 1988.",
                (0, There::Then) => "The headphones lie where we let go of them, in August 1988.",
                (1, There::Then) => "The sunglasses lie where we let go of them, in August 1988.",
                (_, There::Then) => "The cap lies where we let go of it, in August 1988.",
                (0, There::Else) => "The headphones lie where we let go of them, today.",
                (1, There::Else) => "The sunglasses lie where we let go of them, today.",
                (_, There::Else) => "The cap lies where we let go of it, today.",
            },
            match index {
                0 | 1 => "Take them from there with E, or leave them: in a minute or two they are back on the lost-property shelf, today.",
                _ => "Take it from there with E, or leave it: in a minute or two it is back on the lamp of the green tram, today.",
            },
            match index {
                0 => "They go to the one in the pink and green tracksuit, the last in the queue of August 1988.",
                1 => "They go up to the lifeguard of August 1988: look at him from near the high chair and press E.",
                _ => "It goes to the conductor beside the queue of August 1988.",
            },
        ],
    }
}
