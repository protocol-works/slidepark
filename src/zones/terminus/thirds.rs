//! The last visit: the great clock is shut, and it opens by thirds. It goes by what can be heard at
//! Terminus: the bell of the tram, the flap board when something strikes it, and a hand clapped into
//! another. After each of them it answers with a stroke, its hands jump on by four hours, a lamp comes on
//! at its rim, and a third of the iris draws back. In which order is all the same to it.

use relic::prelude::*;

use super::plan;
use super::state::{SHOOK, Terminus, ease};
use super::third::heading;
use crate::interact::film::{Acts, Facts};

/// What it goes by: the bell, the board and the hand.
pub const SOUNDS: usize = 3;
/// Seconds between a sound and the answer, and what a third takes to open after that.
const HEARS: f32 = 0.7;
const TURNS: f32 = 2.6;
/// Seconds from one answer to the next, however fast the sounds come.
const APART: f32 = 1.5;
/// Seconds before anybody shows the way to the first of them.
const SHOWS: f32 = 20.0;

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

    /// As if it had heard sound `k` long ago.
    #[cfg(test)]
    pub fn has_heard(&mut self, k: usize) {
        self.hears(k);
        for heard in self.heard.iter_mut().flatten() {
            heard.0 += 5.0;
        }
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

    /// Where the next of the sounds is made that it has not heard. The hand comes first: at the rope the conductor
    /// stands, the child holds its ball out to the board, and nothing but the bathers says which hand is meant.
    pub fn next(&self) -> Option<Vec3> {
        let at = [
            (2, super::people::PALMS[1]),
            (1, super::shelter::BOARD),
            (0, plan::KNOT),
        ];
        at.into_iter()
            .find_map(|(k, at)| self.heard[k].is_none().then_some(at))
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

    /// On the first night there is no clock and one walks about where it will be. Whoever comes back from there would be
    /// in the stone of its steps, with their eyes at its dial: they stand on top of those, clear of it.
    fn lifts_on(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(feet) = facts.feet else {
            return;
        };
        let off = feet - plan::CLOCK;
        let within = off.x.abs() < 3.5 && (-1.2..3.5).contains(&off.z) && off.y < plan::DAIS - 0.1;
        if self.since > 0.0 || self.here < super::show::up(3) || self.stands[1] || !within {
            return;
        }
        let on = Vec3::new(
            off.x.clamp(-2.2, 2.2),
            plan::DAIS + 0.04,
            off.z.clamp(1.2, 1.7),
        );
        let (yaw, pitch) = heading(facts.look, Vec3::Y, Vec3::Z);
        acts.put = Some((plan::CLOCK + on, yaw, pitch));
        self.stands[1] = true;
    }

    /// `sounds` says whether the bell has just been rung, and whether something has just turned the flap board.
    pub fn last(&mut self, dt: f32, facts: &Facts<'_>, sounds: [bool; 2], acts: &mut Acts) {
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
        self.lifts_on(facts, acts);
        // It hears before it stands, and only answers once it does.
        if self.here > super::show::up(3) && self.clock.moves(dt) {
            acts.cue("terminus-stroke", heart, 0.9);
            acts.cue("terminus-iris", heart, 0.9);
        }
        let [rung, struck] = sounds;
        for (k, heard) in [rung, struck, facts.is_done(SHOOK)].into_iter().enumerate() {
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
