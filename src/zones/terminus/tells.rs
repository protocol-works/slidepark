//! What Terminus says to whoever plays: the line with what there is to do, which names what one is after and
//! never how to get it, what the hint key adds to that from one press to the next, and an answer for everybody
//! who tries something that comes to nothing.

use relic::prelude::*;

use super::state::{BALL, Leaf, POT, Pole, RING, SLABS, Terminus};
use super::{lent, plan};
use crate::interact::film::{Acts, Remark};

/// Seconds without getting any further after which the line on the third visit says a little more.
const PATIENCE: f32 = 60.0;

/// The line with what there is to do, and the three things the hint key says about it: a nudge, what it is
/// about, and exactly what to do.
type Says = (&'static str, [&'static str; 3]);

impl Terminus {
    /// Puts it where the game looks for it.
    pub(super) fn tells(&self, acts: &mut Acts) {
        let (line, hints) = match self.lit {
            _ if self.alone() => (
                "Nobody is here yet. There is nothing to do on this side",
                [
                    "It is the first night again, and nothing rings.",
                    "Everybody and everything is on the other side of the diamond.",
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
                        "Empty hands. Aim at the knot on that rope and press E.",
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
        if let Leaf::Opens(_) = self.basket {
            return (
                "Up it goes, and the basket with it",
                [
                    "It pulls at the chain.",
                    "The chain lifts the basket off the whale's slide.",
                    "Look up at the whale's slide, and wait until the basket is out of the way.",
                ],
            );
        }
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
        match (self.held[RING], sea) {
            (true, false) => (
                "A lifebuoy. In dry air it only hangs down",
                [
                    "In water it wants to go up.",
                    "The water is on the other side of the diamond.",
                    "Keep it in your hand and press V. Then take it to the hook under the whale's slide.",
                ],
            ),
            (true, true) => (
                "It pulls. Something up there wants pulling",
                [
                    "It wants to go up, and the basket only opens upwards.",
                    "A hook hangs on a chain under the whale's slide.",
                    "Swim to that hook, aim at it, press E.",
                ],
            ),
            (false, _) if self.holds(BALL) => (
                "A ball. In the water it wants to go up",
                [
                    "Everything here that floats wants to go up.",
                    "A hook hangs on a chain under the whale's slide.",
                    if sea {
                        "Swim to that hook, aim at it, press E."
                    } else {
                        "Press V, swim to that hook, aim at it, press E."
                    },
                ],
            ),
            (false, false) if self.saw || self.pulled => (
                self.basket_line(),
                [
                    "In dry air nothing here goes up.",
                    "The water is on the other side of the diamond.",
                    "Press V. Then take the lifebuoy to the hook under the whale's slide.",
                ],
            ),
            (false, false) => (
                "That is rather high up for a slide",
                [
                    "The night stop has another side now.",
                    "The goggles took the diamond.",
                    "Press V.",
                ],
            ),
            (false, true) if self.saw || self.pulled => (
                self.basket_line(),
                [
                    "Everything here that floats wants to go up.",
                    "The lifebuoy strains at its post. The basket hangs on a hook.",
                    "Take the lifebuoy off its post, swim to the hook under the whale's slide, press E.",
                ],
            ),
            (false, true) => (
                "That is rather high up for a slide",
                [
                    "Everything here that floats wants to go up.",
                    "The fish go to the whale's slide, on the right of the arches.",
                    "Look up at it and walk: you swim. See what is over it.",
                ],
            ),
        }
    }

    /// What is known of the first slide once the basket was seen, or the ring was felt to pull. It is said in the sea
    /// and out of it.
    fn basket_line(&self) -> &'static str {
        if self.saw {
            "A basket over the slide. It only opens upwards"
        } else {
            "Something up there wants pulling"
        }
    }

    /// The second: a stair for the blink of an eye, and two gaps in it.
    fn stairs(&self) -> Says {
        let hangs = self
            .slabs
            .iter()
            .filter(|slab| slab.fills().is_some())
            .count();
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
                    // Nobody is told what became of a stair they have never seen.
                    match (self.leapt, early) {
                        (false, _) => {
                            "Time stands still, for the stones before the middle arch too"
                        }
                        (true, true) => "It was not a stair yet",
                        (true, false) => "It was a stair a moment ago",
                    },
                    [
                        "Time stands still, and the stair in the middle of its leap.",
                        "The lights of the film in the arch run up to the moment it is whole.",
                        "Press V and look at the middle arch. When all the steps are up, press V again.",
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
                (None, true) => (gaps(hangs), into_a_gap(hangs)),
                (None, false) if self.ready() => (READY, self.steps_left()),
                (None, false) => (gaps(hangs), self.steps_left()),
            };
        }
        if hangs == 2 {
            return (
                "The stair has all its steps",
                [
                    "They hang where time stands still.",
                    "The diamond stops time. What is whole then stays whole.",
                    "Press V while the stair is whole, and walk up.",
                ],
            );
        }
        // Whoever has stopped it once knows what it is short of, and does not hear the first line again.
        let line = match (hangs, self.stood, self.leapt) {
            _ if self.ready() && !holds => READY,
            (1, ..) => "The stair is short of one step",
            (_, true, _) => "The stair is short of two steps",
            (_, _, true) => "For a moment that was a stair",
            _ => "The stones before the middle arch leap, again and again",
        };
        let hints = if holds {
            [
                "This is a step. Light in the air shows where it goes.",
                "The diamond stops time. What is whole then stays whole.",
                "Press V while the stair is whole. Then go up to one of the two outlines and press E.",
            ]
        } else {
            let [first, second, last] = self.steps_left();
            if self.ready() {
                [
                    first,
                    "Light in the air shows where it goes. Nothing stays up there while time goes on.",
                    "Press V while the stair is whole. Then pick it up, go up to an outline and press E.",
                ]
            } else if self.stood {
                [first, second, last]
            } else {
                [
                    "It is a stair whenever the lights of the film have run up.",
                    second,
                    "Press V while the stair is whole. Then carry the missing steps to the gaps in it.",
                ]
            }
        };
        (line, hints)
    }

    /// The hints for whoever has empty hands while the stair is still short of steps: about those that are left, and
    /// where they were let go of if somebody has had them.
    fn steps_left(&self) -> [&'static str; 3] {
        let left = |n: usize| self.slabs[n].fills().is_none();
        let had = |n: usize| left(n) && self.taken(SLABS[n]);
        if had(0) || had(1) {
            return [
                "One of the two steps lies where you let go of it.",
                "It belongs in a gap half way up the stair.",
                "Pick it up again, go up to a gap and press E.",
            ];
        }
        match (left(0), left(1)) {
            (true, true) => [
                "Two steps of it are used as something else.",
                "The tram's doorstep and the footstool in the shelter are the same stone.",
                "Carry each of the two to a gap in the stair and press E there.",
            ],
            (true, false) => [
                "The other step is used as something else, too.",
                "One gets off the tram by the same stone.",
                "Carry the tram's doorstep to the gap in the stair and press E there.",
            ],
            _ => [
                "The other step is used as something else, too.",
                "Somebody in the shelter has their feet on the same stone.",
                "Carry the footstool in the shelter to the gap in the stair and press E there.",
            ],
        }
    }

    /// The third: the front of the tower is a floor for somebody.
    fn wall(&self) -> Says {
        if self.hatch.is_open() {
            return (
                if self.wall {
                    "The lid is open"
                } else {
                    "The lid is open, up there"
                },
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
                    "So is the plant. Behind the lid there is a slide.",
                    "The empty holder beside the lid hangs on the same rope as the lid.",
                    up,
                ],
            );
        }
        if self.wall {
            return (
                self.waters(),
                [
                    "The plant stands on a lid, and behind the lid there is a slide.",
                    "The plant belongs in the empty holder beside the lid: its rope pulls the lid open.",
                    "Press E at the plant. Stand beside the lid, under the crane, press E at the holder and stay off \
                     the lid.",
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
        let knows = self.clock.knows();
        // It counts, and names what is left: whatever it has heard already is out.
        let line = match (self.clock.answered(), knows) {
            (0, _) => "The clock is shut. It listens for a bell, a board and a hand to clap",
            (1, [_, false, false]) => {
                "One third is open. It still listens for a board and a hand to clap"
            }
            (1, [false, _, false]) => {
                "One third is open. It still listens for a bell and a hand to clap"
            }
            (1, [false, false, _]) => "One third is open. It still listens for a bell and a board",
            (_, [false, true, true]) => "It is nearly open. It still listens for a bell",
            (_, [true, false, true]) => "It is nearly open. It still listens for a board",
            (_, [true, true, false]) => "It is nearly open. It still listens for a hand to clap",
            _ => "The clock opens",
        };
        let last = match knows {
            [false, false, false] => {
                "Pull the thick rope at the tram's end next to the shelter. Press E at the flap board on the shelter. \
                 Press E at the girl's raised yellow glove."
            }
            [true, false, false] => {
                "Press E at the flap board on the shelter, or throw the child's ball at it. Press E at the girl's \
                 raised yellow glove."
            }
            [false, true, false] => {
                "Pull the thick rope at the tram's end next to the shelter. Press E at the girl's raised yellow \
                 glove."
            }
            [false, false, true] => {
                "Pull the thick rope at the tram's end next to the shelter. Press E at the flap board on the shelter."
            }
            [true, true, false] => {
                "Walk up to the girl with the swimming ring and press E at her raised yellow glove."
            }
            [true, false, true] => {
                "Press E at the flap board on the shelter, or throw the child's ball at it."
            }
            [false, true, true] => "Pull the thick rope at the tram's end next to the shelter.",
            [true, true, true] => "Wait until the clock has struck, and walk in.",
        };
        (
            line,
            [
                match knows {
                    [_, _, true] => "The bathers point at what it still waits for.",
                    [true, true, false] => "One of them stands apart, with her hand up.",
                    _ => {
                        "The bathers point at what it still waits for. One of them stands apart, with her hand up."
                    }
                },
                if knows[2] {
                    "The tram has a bell, and the shelter a board of flaps."
                } else {
                    "The tram has a bell, the shelter a board of flaps, and a girl holds a hand up."
                },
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
        let (lip, ahead) = super::shut::hinge();
        let lid = lip - Vec3::Y + ahead * 0.1;
        if first {
            say("lid", "One only gets out here. Later.", lid, 0.95, 2.4);
        }
        if self.lit > 2 && !first && !self.clock.done() {
            let [_, _, bowl, iris] = plan::exits().map(|exit| exit.mouth);
            let says = match self.clock.answered() {
                0 => "It is shut, and listens to what goes on behind you.",
                1 => "One third of it is open. It is still listening.",
                _ => "Two thirds of it are open. It is still listening.",
            };
            // The whole of its face from the foot of its steps, but only the hole for whoever stands beside that.
            let wide = if self.eye.distance(iris) > 3.5 {
                1.7
            } else {
                1.0
            };
            say("clock", says, iris, wide, 5.5);
            // It shines like a bell, and one looks up at it from anywhere on the setts.
            say(
                "tower",
                "Last night's slide. The tram has the bell.",
                bowl,
                1.1,
                14.0,
            );
        }
        if self.lit > 2 && !first && self.capped.is_some() {
            say(
                "lid",
                "You came in by this one. The way on is the clock.",
                lid,
                0.95,
                5.0,
            );
        }
        if self.lit == 1 && !SLABS.iter().any(|slab| self.held[*slab]) {
            for (gap, glow) in lent::gaps().into_iter().zip(super::ghosts::glows(self)) {
                if glow > 0.0 {
                    let says = "A step is missing here. There are others about the place.";
                    say("gap", says, gap, 0.7, 6.0);
                }
            }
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
                (!self.beside).then_some("In water a ball would do. This is dry air.")
            } else if step {
                Some("That would only hang there.")
            } else {
                Some("A hook on a chain. It wants something that pulls upwards.")
            };
            if let Some(says) = says {
                say("hook", says, plan::hook(), 0.75, 3.8);
            }
        }
        let empty = !self.held.contains(&true);
        if self.lit == 2 && self.hatch == Leaf::Shut && self.strains == 0.0 && empty {
            let holder = super::third::holder(0.0);
            say(
                "holder",
                "Empty. Something heavy belongs in it.",
                holder,
                0.6,
                3.1,
            );
        }
    }
}

/// The line for whoever has laid down a step near the stair: that is done, and the rest is not.
const READY: &str = "A step lies ready. Light shows where it goes";

/// The hints for whoever has a step in their hands while time stands still and `hang` of the two gaps are filled.
fn into_a_gap(hang: usize) -> [&'static str; 3] {
    [
        if hang == 0 {
            "It belongs in the stair. Light stands round the two gaps."
        } else {
            "It belongs in the stair. Light stands round the last gap."
        },
        "From two metres off the gap takes it by itself, from the side, from below or from the stair.",
        "Go up to a gap half way up the stair, with a jump if you like, and let go with Q.",
    ]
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
#[path = "tells_tests.rs"]
mod tests;
