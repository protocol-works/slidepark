//! What Terminus says to whoever plays: the line with what there is to do, which names what one is after and
//! never how to get it, what the hint key adds to that from one press to the next, and an answer for everybody
//! who tries something that comes to nothing.

use relic::prelude::*;

use super::plan;
use super::state::{BALL, Leaf, POT, Pole, RING, SLABS, Terminus};
use crate::interact::film::{Acts, Remark};

/// Seconds without getting any further after which the line on the last two visits says a little more.
const PATIENCE: f32 = 60.0;

/// The line with what there is to do, and the three things the hint key says about it: a nudge, what it is
/// about, and exactly what to do.
type Says = (&'static str, [&'static str; 3]);

impl Terminus {
    /// Puts it where the game looks for it.
    pub(super) fn tells(&self, acts: &mut Acts) {
        let (line, hints) = match self.lit {
            _ if self.alone() => (
                "Nobody is here yet",
                [
                    "It is the first night again, and nothing rings.",
                    "Everybody else is on the other side of the diamond.",
                    "Press V.",
                ],
            ),
            0 => self.night(),
            1 => self.stairs(),
            2 => self.wall(),
            _ => self.listens(),
        };
        (acts.objective, acts.hints) = (Some(line), Some(hints));
    }

    /// The first visit. The first that fits.
    fn night(&self) -> Says {
        match self.pole {
            Pole::Up => {
                return (
                    "The tram has caught something",
                    [
                        "Something up on the pole keeps knocking.",
                        "A rope comes down from it to the tram's rear corner.",
                        "Empty hands. Aim at the knot on that rope and hold E for a second.",
                    ],
                );
            }
            Pole::Falls(_) | Pole::Gives(_) => {
                return (
                    "It has come down to have a look at you",
                    [
                        "It hangs at head height beside the tram.",
                        "It wants to be looked at from close by.",
                        "Walk up to the diamond on the pole and look straight at it.",
                    ],
                );
            }
            Pole::Bare => {}
        }
        let sea = self.beside;
        if self.basket.is_open() {
            return if sea {
                (
                    "The whale's slide is open",
                    [
                        "The fish are going in.",
                        "It is the arch on the right, the one with the basket lifted.",
                        "Diamond on. Look at the mouth of the whale's slide and walk: you swim into it.",
                    ],
                )
            } else {
                (
                    "The whale's slide is open, up there",
                    [
                        "It is seven metres up.",
                        "Nobody climbs there. People swim.",
                        "Press V and swim up into the whale's slide.",
                    ],
                )
            };
        }
        match (self.held[RING], self.dry, sea) {
            // This comes before the rows that ask what is in the hands: there it is not.
            (false, true, _) if self.hooked => (
                "The ring still hangs as if it were dry",
                [
                    "It was hung up dry.",
                    "Taken off in the water, it is wet.",
                    "Diamond on. Take it off the hook and hang it on again.",
                ],
            ),
            (true, true, _) => (
                "The ring hangs as if it were dry",
                [
                    "It was picked up in dry air.",
                    "It only floats when it is taken in the water.",
                    "Diamond on. Put it down with Q and pick it up again.",
                ],
            ),
            (true, false, false) => (
                "In dry air it only hangs down",
                [
                    "It pulled a moment ago.",
                    "It pulls in the water.",
                    "Press V, then take it to the hook under the whale's slide.",
                ],
            ),
            (true, false, true) => (
                "It pulls. Something up there wants pulling",
                [
                    "It wants to go up, and the basket only opens upwards.",
                    "A hook hangs on a chain under the whale's slide.",
                    "Swim to that hook, aim at it, press E.",
                ],
            ),
            (false, _, false) => (
                "That is rather high up for a slide",
                [
                    "The night stop has another side now.",
                    "The goggles took the diamond.",
                    "Press V.",
                ],
            ),
            (false, _, true) if self.saw => (
                "A basket over the slide. It only opens upwards",
                [
                    "Everything here that floats wants to go up.",
                    "The lifebuoy strains at its post. The basket hangs on a hook.",
                    "Take the lifebuoy off its post, swim to the hook under the whale's slide, press E.",
                ],
            ),
            (false, _, true) => (
                "That is rather high up for a slide",
                [
                    "Everything here that floats wants to go up.",
                    "The fish go to the whale's slide, on the right of the arches.",
                    "Look up at it and walk: you swim. See what is over it.",
                ],
            ),
        }
    }

    /// The second: a stair for the blink of an eye, and two gaps in it.
    fn stairs(&self) -> Says {
        let hangs = self.slabs.iter().filter(|slab| slab.mends()).count();
        let holds = SLABS.iter().any(|slab| self.held[*slab]);
        if self.mended {
            return (
                "It is a stair",
                [
                    "It goes up.",
                    "It ends in the middle arch.",
                    "Diamond on. Walk up the stair and into the slide.",
                ],
            );
        }
        if self.stopped() {
            return match (self.missed(), holds) {
                (Some(early), _) => (
                    if early {
                        "It was not a stair yet"
                    } else {
                        "It was a stair a moment ago"
                    },
                    [
                        "Time stands still, and the stair in the middle of its leap.",
                        "The lights of the film in the arch run up to the moment it is whole.",
                        "Press V. When all the steps are up, press V again.",
                    ],
                ),
                (None, _) if hangs == 2 => (
                    "It is a stair, for as long as time stands still",
                    [
                        "It holds.",
                        "It ends in the middle arch.",
                        "Keep the diamond on. Walk up the stair and into the slide.",
                    ],
                ),
                (None, true) => (
                    gaps(hangs),
                    [
                        "What is let go of now stays where it is.",
                        "It belongs in the gap half way up.",
                        "Stand on the step below the gap, look at the gap and let go with Q.",
                    ],
                ),
                (None, false) => (
                    gaps(hangs),
                    [
                        "Two steps of it are used as something else.",
                        "The tram's doorstep and the footstool in the shelter are the same stone.",
                        "Carry each of the two to a gap in the stair and let go with Q.",
                    ],
                ),
            };
        }
        let line = if self.leapt {
            "For a moment that was a stair"
        } else {
            "There is a way up there, and no stair"
        };
        let hints = if holds {
            [
                "This is a step, and the stair is short of two.",
                "The diamond stops time. What is whole then stays whole.",
                "Press V while the stair is whole. Then carry this to a gap and let go with Q.",
            ]
        } else {
            [
                "Two steps of it are used as something else.",
                "The tram's doorstep and the footstool in the shelter are the same stone.",
                "Press V while the stair is whole. Then carry each step to a gap and let go with Q.",
            ]
        };
        (line, hints)
    }

    /// The third: the front of the tower is a floor for somebody.
    fn wall(&self) -> Says {
        if self.hatch.is_open() {
            return (
                "The lid is open, up there",
                [
                    "For somebody on the wall it is a hole in the floor.",
                    "It is where the plant was.",
                    if self.wall {
                        "Walk to the open lid and step in."
                    } else {
                        "Stand at the foot of the tower, press V, walk up to the open lid and step in."
                    },
                ],
            );
        }
        if self.strains > 0.0 {
            return (
                "It pulls, but somebody stands on the lid",
                [
                    "A pot does not lift anybody.",
                    "The somebody is you.",
                    "Step off the lid, to the side.",
                ],
            );
        }
        let up = if self.wall {
            "Press E at the empty holder beside the lid, then step off the lid."
        } else {
            "Stand at the foot of the tower, press V, walk up. Press E at the empty holder beside the lid."
        };
        if self.held[POT] {
            return (
                "Nothing stands on the lid any more. It is heavy, though",
                [
                    "So is the plant.",
                    "The empty holder beside the lid hangs on the same rope as the lid.",
                    up,
                ],
            );
        }
        if self.wall {
            return (
                self.waters(),
                [
                    "The plant stands on a lid.",
                    "Beside the lid an empty holder hangs on a crane, and its rope goes to the lid.",
                    "Press E at the plant, press E at the empty holder, then step off the lid.",
                ],
            );
        }
        (
            self.waters(),
            [
                "Somebody waters a plant up there without a ladder.",
                "With the diamond on, the tower's front is a floor.",
                "Stand at the foot of the tower, press V, walk up. Take the plant to the empty holder beside the lid, \
                 then step off the lid.",
            ],
        )
    }

    fn waters(&self) -> &'static str {
        if self.here > PATIENCE {
            "For somebody up there the wall is a street"
        } else {
            "Somebody up there waters the plants"
        }
    }

    /// The last: the clock is shut, and goes by its ears.
    fn listens(&self) -> Says {
        if self.clock.done() {
            return (
                "The clock is open",
                [
                    "It has heard enough.",
                    "The way goes through the middle of it.",
                    "Walk up the steps before the clock and in.",
                ],
            );
        }
        let line = match self.clock.answered() {
            _ if self.here.min(self.clock.since()) > PATIENCE => {
                "It listens for a bell, a board and a hand"
            }
            0 => "Everybody is here. The clock is shut",
            1 => "A third of the clock is open",
            2 => "Two thirds of the clock are open",
            _ => "The clock opens",
        };
        // Whatever it has heard already is left out.
        let last = match self.clock.knows() {
            [false, false, false] => {
                "Pull the cord on the tram's rear platform, throw the ball at the flap board, press E at the raised hand."
            }
            [true, false, false] => {
                "Throw the ball at the flap board on the shelter, press E at the raised hand."
            }
            [false, true, false] => {
                "Pull the cord on the tram's rear platform, press E at the raised hand."
            }
            [false, false, true] => {
                "Pull the cord on the tram's rear platform, throw the ball at the flap board."
            }
            [true, true, false] => "Press E at the hand somebody in pink holds up.",
            [true, false, true] => "Throw the ball at the flap board on the shelter.",
            [false, true, true] => "Pull the cord on the tram's rear platform.",
            [true, true, true] => "Wait until the clock has struck, and walk in.",
        };
        (
            line,
            [
                "The clock is shut, and listening.",
                "A bell, a board of flaps and a hand.",
                last,
            ],
        )
    }

    /// Answers whoever looks from close by at what they cannot do anything with yet.
    pub(super) fn answers(&self, acts: &mut Acts) {
        let mut say = |of, says, at, radius, reach| {
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius,
                reach,
            });
        };
        let first = self.lit == 0 || self.alone();
        if self.lit != 1 {
            let says = if first {
                "Not this one tonight."
            } else {
                "That one has run."
            };
            // One stands under it and looks up, too.
            say("film", says, plan::exits()[1].mouth, 1.0, 4.4);
        }
        if first {
            let (lip, ahead) = super::shut::hinge();
            let lid = lip - Vec3::Y + ahead * 0.1;
            say("lid", "One only gets out here. Later.", lid, 0.95, 2.4);
        }
        if self.lit > 2 && !first && !self.clock.done() {
            let iris = plan::exits()[3].mouth;
            say("clock", "It is shut, and listening.", iris, 1.0, 3.6);
        }
        let step = SLABS.iter().any(|slab| self.held[*slab]);
        if first && step {
            let at = plan::stair(4).0.with_y(1.4);
            say("arch", "Not a stair tonight.", at, 1.7, 3.6);
        }
        if self.lit == 0 && self.basket == Leaf::Shut {
            let basket = plan::hinge() - Vec3::Y - plan::THROUGH[0] * 0.5;
            say(
                "basket",
                "A basket over the slide. It only opens upwards.",
                basket,
                1.1,
                3.4,
            );
            let says = if self.held[RING] {
                (!self.beside).then_some("In dry air it only hangs down.")
            } else if self.held[BALL] {
                Some("It would float, but a ball has nothing to hang it by.")
            } else if step {
                Some("That would only hang there.")
            } else {
                (!self.hooked)
                    .then_some("A hook on a chain. It wants something that pulls upwards.")
            };
            if let Some(says) = says {
                say("hook", says, plan::hook(), 0.55, 2.2);
            }
        }
        let empty = !self.held.contains(&true);
        if self.lit == 2 && self.hatch == Leaf::Shut && self.strains == 0.0 && empty {
            let holder = super::third::holder(0.0);
            say("holder", "Empty, and it sways.", holder, 0.42, 2.4);
        }
    }
}

/// How the stair stands while time does and `hang` of its two gaps are filled.
fn gaps(hang: usize) -> &'static str {
    if hang == 0 {
        "It is a stair now, but for two steps"
    } else {
        "It is a stair now, but for one step"
    }
}

#[cfg(test)]
mod tests {
    use super::super::stair::{Slab, Stair};
    use super::*;

    /// What the place says in the state that `set` makes of visit `lit`.
    fn said(lit: u8, set: impl FnOnce(&mut Terminus)) -> Says {
        let mut now = Terminus {
            lit,
            pole: Pole::Bare,
            ..Terminus::default()
        };
        set(&mut now);
        let mut acts = Acts::default();
        now.tells(&mut acts);
        (
            acts.objective.expect("a line"),
            acts.hints.expect("three hints"),
        )
    }

    /// The answers for whoever looks about in that state: of what, and what it says.
    fn answered(lit: u8, set: impl FnOnce(&mut Terminus)) -> Vec<(&'static str, &'static str)> {
        let mut now = Terminus {
            lit,
            ..Terminus::default()
        };
        set(&mut now);
        let mut acts = Acts::default();
        now.answers(&mut acts);
        acts.remarks.iter().map(|r| (r.of, r.says)).collect()
    }

    /// Every state of the first night has its own line, and the last hint says exactly what to do in it.
    #[test]
    fn every_state_of_the_first_night_has_its_hints() {
        type Set = fn(&mut Terminus);
        let rows: [(Set, &str, &str); 12] = [
            (|t| t.pole = Pole::Up, "The tram has caught", "hold E"),
            (
                |t| t.pole = Pole::Falls(1.0),
                "It has come down",
                "look straight at it",
            ),
            (|_| {}, "That is rather high up", "Press V."),
            (|t| t.beside = true, "That is rather high up", "you swim"),
            (
                |t| (t.beside, t.saw) = (true, true),
                "A basket over the slide",
                "Take the lifebuoy off its post",
            ),
            (
                |t| (t.held[RING], t.dry) = (true, true),
                "The ring hangs as if it were dry",
                "Put it down with Q",
            ),
            (
                |t| (t.held[RING], t.dry, t.beside) = (true, true, true),
                "The ring hangs as if it were dry",
                "Put it down with Q",
            ),
            (|t| t.held[RING] = true, "In dry air", "Press V"),
            (
                |t| (t.held[RING], t.beside) = (true, true),
                "It pulls",
                "Swim to that hook",
            ),
            (
                |t| (t.hooked, t.dry, t.beside) = (true, true, true),
                "The ring still hangs",
                "Take it off the hook",
            ),
            (
                |t| t.basket = Leaf::Opens(0.5),
                "The whale's slide is open, up there",
                "Press V",
            ),
            (
                |t| (t.basket, t.beside) = (Leaf::Open, true),
                "The whale's slide is open",
                "swim into it",
            ),
        ];
        for (set, line, last) in rows {
            let (says, hints) = said(0, set);
            assert!(says.starts_with(line), "{says} for {line}");
            assert!(hints[2].contains(last), "{} for {last}", hints[2]);
        }
    }

    #[test]
    fn the_stair_says_what_it_is_short_of() {
        let gap = |k: usize| Slab::Hangs(plan::stair(k).0 - Vec3::Y * plan::SLAB.y * 0.5);
        let whole = Stair::Leaps(super::super::stair::APEX, true);
        let stops =
            |slabs| move |t: &mut Terminus| (t.stair, t.beside, t.slabs) = (whole, true, slabs);
        assert_eq!(said(1, |_| {}).0, "There is a way up there, and no stair");
        assert_eq!(
            said(1, |t| t.leapt = true).0,
            "For a moment that was a stair"
        );
        assert!(said(1, stops([Slab::Loose; 2])).0.contains("two steps"));
        assert!(said(1, stops([gap(3), Slab::Loose])).0.contains("one step"));
        let (line, hints) = said(1, stops([gap(4), gap(3)]));
        assert!(line.starts_with("It is a stair, for as long"), "{line}");
        assert!(hints[2].contains("into the slide"));
        for (since, line) in [
            (0.0, "not a stair yet"),
            (1.0, "not a stair yet"),
            (5.0, "a moment ago"),
        ] {
            let (says, _) = said(1, |t| {
                (t.stair, t.beside) = (Stair::Leaps(since, true), true);
            });
            assert!(says.contains(line), "{since}: {says}");
        }
    }

    #[test]
    fn the_wall_and_the_clock_say_more_to_whoever_is_stuck() {
        let (soon, late) = (said(2, |_| {}).0, said(2, |t| t.here = 61.0).0);
        assert_eq!(soon, "Somebody up there waters the plants");
        assert_eq!(late, "For somebody up there the wall is a street");
        assert!(said(2, |t| t.held[POT] = true).1[2].contains("holder"));
        assert!(said(2, |t| t.strains = 1.0).1[2].starts_with("Step off the lid"));
        let (line, hints) = said(3, |_| {});
        assert_eq!(line, "Everybody is here. The clock is shut");
        for thing in ["cord", "ball", "hand"] {
            assert!(hints[2].contains(thing), "{}", hints[2]);
        }
        assert!(
            said(3, |t| t.here = 61.0)
                .0
                .starts_with("It listens for a bell")
        );
        assert!(said(3, |t| t.beside = true).1[2].starts_with("Press V"));
    }

    /// The hook has an answer for every obvious try on the first night, and none after it.
    #[test]
    fn the_hook_answers_everybody_on_the_first_night() {
        let hook = |lit: u8, set: fn(&mut Terminus)| {
            (answered(lit, set).into_iter())
                .find(|(of, _)| *of == "hook")
                .map(|(_, says)| says)
        };
        let of = |says: Option<&str>, part: &str| says.is_some_and(|s| s.contains(part));
        assert!(of(hook(0, |_| {}), "wants something that pulls upwards"));
        assert!(of(hook(0, |t| t.held[RING] = true), "In dry air"));
        assert!(of(hook(0, |t| t.held[SLABS[0]] = true), "only hang there"));
        assert!(of(
            hook(0, |t| t.held[BALL] = true),
            "nothing to hang it by"
        ));
        // There the ring itself is what is looked at.
        assert_eq!(hook(0, |t| (t.held[RING], t.beside) = (true, true)), None);
        assert_eq!(hook(0, |t| t.basket = Leaf::Open), None);
        for lit in 1..4 {
            assert_eq!(hook(lit, |_| {}), None);
        }
    }

    #[test]
    fn what_is_shut_says_so() {
        let has = |all: &[(&str, &str)], of: &str| all.iter().any(|(what, _)| *what == of);
        let first = answered(0, |t| t.held[SLABS[1]] = true);
        for of in ["film", "lid", "arch", "basket"] {
            assert!(has(&first, of), "{of}");
        }
        assert!(!has(&answered(1, |_| {}), "film"), "that is the way");
        assert!(has(&answered(2, |_| {}), "holder"));
        assert!(has(&answered(3, |_| {}), "clock"));
        assert!(!has(&answered(3, |t| t.beside = true), "clock"));
        assert!(!has(&answered(2, |t| t.held[POT] = true), "holder"));
    }
}
