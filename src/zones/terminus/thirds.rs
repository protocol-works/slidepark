//! The last visit: the great clock is shut, and it opens by thirds. It goes by what can be heard at
//! Terminus: the bell of the tram, the flap board when something strikes it, and a hand clapped into
//! another. After each of them it answers with a stroke, its hands jump on by four hours, a lamp comes on
//! at its rim, and a third of the iris draws back. In which order is all the same to it.

use relic::prelude::*;

use super::people::OFFERS;
use super::plan;
use super::state::{BALL, CORD, SHOOK, Terminus, ease};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::spec::Pose3;

/// What it goes by: the bell, the board and the hand.
pub const SOUNDS: usize = 3;
/// Seconds between a sound and the answer, and what a third takes to open after that.
const HEARS: f32 = 0.7;
const TURNS: f32 = 2.6;
/// Seconds from one answer to the next, however fast the sounds come.
const APART: f32 = 1.5;
/// Seconds before anybody shows the way to the first of them.
const SHOWS: f32 = 26.0;

/// What the clock has heard: seconds since each of the three, in the order [`SOUNDS`] says, and the third
/// that each has opened.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thirds {
    heard: [Option<(f32, usize)>; SOUNDS],
}

impl Thirds {
    /// How many it has heard.
    pub fn count(&self) -> usize {
        self.heard.iter().flatten().count()
    }

    /// Whether it has heard the bell, the board and the hand.
    pub fn knows(&self) -> [bool; SOUNDS] {
        self.heard.map(|heard| heard.is_some())
    }

    /// How many thirds of it have begun to open.
    pub fn answered(&self) -> usize {
        (self.heard.iter().flatten())
            .filter(|(since, _)| *since >= HEARS)
            .count()
    }

    /// Lets `dt` seconds go by for a clock that stands: it answers one sound after the other, in the order it
    /// heard them in. Returns whether it has just begun to answer one.
    fn moves(&mut self, dt: f32) -> bool {
        let mut since = [f32::INFINITY; SOUNDS + 1];
        for (t, third) in self.heard.iter().flatten() {
            since[third + 1] = *t;
        }
        let mut answers = false;
        for (t, third) in self.heard.iter_mut().flatten() {
            if since[*third] >= APART {
                answers |= *t < HEARS && *t + dt >= HEARS;
                *t += dt;
            }
        }
        answers
    }

    /// How long ago it heard the last of them.
    pub fn since(&self) -> f32 {
        (self.heard.iter().flatten()).fold(999.0, |least, (since, _)| least.min(*since))
    }

    /// Notes sound `k`. Returns whether that is news.
    fn hears(&mut self, k: usize) -> bool {
        let third = self.count();
        let slot = &mut self.heard[k % SOUNDS];
        let news = slot.is_none();
        if news {
            *slot = Some((0.0, third));
        }
        news
    }

    /// How far each third of the iris is open.
    pub fn open(&self) -> [f32; SOUNDS] {
        let mut open = [0.0; SOUNDS];
        for (since, third) in self.heard.iter().flatten() {
            open[third % SOUNDS] = ease((since - HEARS) / TURNS);
        }
        open
    }

    /// How brightly the lamps at four, at eight and at twelve burn.
    pub fn lamps(&self) -> [f32; SOUNDS] {
        let mut burn = [0.0; SOUNDS];
        for (since, third) in self.heard.iter().flatten() {
            burn[third % SOUNDS] = ease((since - HEARS) / 0.9);
        }
        burn
    }

    /// The hour it shows. It runs a little over with every jump, as heavy hands do.
    pub fn hour(&self) -> f32 {
        (self.heard.iter().flatten())
            .map(|(since, _)| {
                let t = since - HEARS;
                if t <= 0.0 {
                    return 0.0;
                }
                4.0 * (1.0 - (-t * 5.0).exp() * (t * 7.0).cos())
            })
            .sum()
    }

    /// Whether it is open.
    pub fn done(&self) -> bool {
        self.count() == SOUNDS && self.since() > HEARS + TURNS
    }

    /// The first of the sounds it has not heard, and where that is made.
    pub fn next(&self) -> Option<Vec3> {
        let at = [
            plan::CORD + Vec3::Y * 0.6,
            super::shelter::BOARD,
            super::people::PALMS[1],
        ];
        (self.heard.iter().zip(at)).find_map(|(heard, at)| heard.is_none().then_some(at))
    }
}

impl Terminus {
    /// Whether everybody is told where the next sound is to be made: after each of them, and to whoever
    /// has not found the first for a while.
    pub fn shows(&self) -> Option<Vec3> {
        let first = self.clock.count() == 0;
        let late = if first {
            self.here > SHOWS
        } else {
            self.clock.since() > 2.2
        };
        self.clock.next().filter(|_| late)
    }

    /// Where the ball is while the child has it: on two hands held out.
    fn on_hands() -> Vec3 {
        let way = (super::shelter::BOARD - OFFERS)
            .with_y(0.0)
            .normalize_or(Vec3::X);
        OFFERS + way * 0.36 + Vec3::Y * 1.05
    }

    /// The child has the ball for as long as nobody has taken it. On the first night it lies there.
    pub fn offers(&self, facts: &Facts<'_>, acts: &mut Acts) {
        if self.taken(BALL) || !(self.arrives(0.02) || self.since == 0.0) {
            return;
        }
        let there = (facts.items.get(BALL)).map_or(Quat::IDENTITY, |ball| ball.pose.rotation);
        let (at, fall) = if self.alone() {
            (OFFERS.with_y(0.2), Fall::down(1.0))
        } else {
            (Self::on_hands(), Fall::nowhere())
        };
        acts.fall(BALL, fall);
        acts.drives.push((BALL, Drive::To(Pose3::new(at, there))));
        acts.drives.push((BALL, Drive::Free(Vec3::ZERO)));
    }

    /// `struck` says whether something has just hit the flap board.
    pub fn last(&mut self, dt: f32, facts: &Facts<'_>, struck: bool, acts: &mut Acts) {
        let heart = plan::CLOCK + Vec3::Y * super::clock::HEART;
        match &mut self.capped {
            Some(since) => *since += dt,
            // Not while somebody stands under it.
            None => {
                let (lip, _) = super::shut::hinge();
                let off = |feet: Vec3| (feet - lip).with_y(0.0).length();
                if self.here > 2.0 && facts.feet.is_some_and(|feet| off(feet) > 2.7) {
                    self.capped = Some(0.0);
                    acts.cue("terminus-hatch", lip, 0.7);
                }
            }
        }
        // It hears before it stands, and only answers once it does.
        if self.here > super::show::up(3) && self.clock.moves(dt) {
            acts.cue("terminus-stroke", heart, 0.9);
            acts.cue("terminus-iris", heart, 0.9);
        }
        for (k, heard) in [facts.used == Some(CORD), struck, facts.is_done(SHOOK)]
            .into_iter()
            .enumerate()
        {
            if heard && self.clock.hears(k) && k == 2 {
                self.clapped = 0.0;
                acts.cue("terminus-clap", super::people::PALMS[1], 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every order opens it, and no sound counts twice.
    #[test]
    fn any_three_sounds_open_it() {
        for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
            let mut clock = Thirds::default();
            for (n, k) in order.into_iter().enumerate() {
                assert!(clock.hears(k) && !clock.hears(k));
                assert_eq!(clock.count(), n + 1);
                for heard in clock.heard.iter_mut().flatten() {
                    heard.0 += 5.0;
                }
                let open = clock.open().iter().filter(|open| **open > 0.99).count();
                assert_eq!(open, n + 1);
                assert!((clock.hour() - 4.0 * (n + 1) as f32).abs() < 0.01);
            }
            assert!(clock.done() && clock.next().is_none());
        }
    }

    /// Three sounds at once are answered one after the other.
    #[test]
    fn it_answers_one_after_the_other() {
        let mut clock = Thirds::default();
        assert!((0..SOUNDS).all(|k| clock.hears(k)));
        assert_eq!((clock.count(), clock.answered()), (3, 0));
        let strokes: Vec<usize> = (0..600).filter(|_| clock.moves(1.0 / 60.0)).collect();
        assert_eq!(strokes.len(), SOUNDS);
        for pair in strokes.windows(2) {
            assert!(pair[1] - pair[0] > 60, "{strokes:?}");
        }
        assert!(clock.done());
    }
}
