//! What there is to hear of a zone's loose things and waters, kept for the sound side, which
//! only reads.

use relic::prelude::Vec3;

use super::bearer::Bearing;
use super::film::{Climb, Cue};
use super::spec::{Gameplay, Mark, Toy};

/// How many of the last sounds of a film set are kept: more than it makes between two pictures.
const KEPT: usize = 16;
/// How many sounds a film set can keep going at once.
pub const LEVELS: usize = 12;

/// What the machine of a film set lets be heard, counted, so that nothing is heard twice or missed
/// however many ticks lie between two pictures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    /// How many there have been.
    pub count: u32,
    last: [Option<Cue>; KEPT],
}

impl Score {
    /// Writes `cue` down.
    pub fn note(&mut self, cue: Cue) {
        if let Some(slot) = self.last.get_mut(self.count as usize % KEPT) {
            *slot = Some(cue);
        }
        self.count = self.count.wrapping_add(1);
    }

    /// What has come since there were `before`, in order. None if there are fewer now: then it is
    /// another score.
    pub fn since(&self, before: u32) -> impl Iterator<Item = Cue> + '_ {
        let new = self.count.saturating_sub(before).min(KEPT as u32);
        (self.count - new..self.count).filter_map(|n| *self.last.get(n as usize % KEPT)?)
    }
}

/// Everything the loose things of a zone have been heard to do, counted from the start of the
/// game, each with where it last happened.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heard {
    /// Hits on marks.
    pub strikes: u32,
    /// The name of the last one hit and where it is.
    pub struck: (&'static str, Vec3),
    /// Things fallen into water.
    pub splashes: u32,
    /// Where the last one went in.
    pub splash_at: Vec3,
    /// Uses of toys.
    pub uses: u32,
    /// The name of the last one used and where it is.
    pub used: (&'static str, Vec3),
    /// The state it settled into.
    pub state: u8,
    /// Teeth that pawls have dropped into, and where the last one did.
    pub teeth: u32,
    /// Where that was.
    pub tooth_at: Vec3,
    /// A tap that is running.
    pub pouring: Option<Vec3>,
    /// Times a body of water has started to rise or fall.
    pub flows: u32,
    /// The middle of the surface of one that is on its way, while it is.
    pub flowing: Option<Vec3>,
    /// What the thing that carries something about by itself is doing, and where what it carries
    /// lies on it.
    pub bearing: (Bearing, Vec3),
    /// Times that has changed: it was called, it came to rest, it went off, it was away again.
    pub bearings: u32,
    /// What the film set lets be heard.
    pub score: Score,
    /// What it keeps going, as of its last tick.
    pub kept: [Option<Cue>; LEVELS],
    /// The tone that rises for ever, as of then.
    pub climb: Climb,
}

impl Heard {
    /// Writes down what a film set keeps going in this tick, in place of what it kept going in the last.
    pub(super) fn keep(&mut self, keeps: &[Cue], climb: Climb) {
        self.kept = std::array::from_fn(|k| keeps.get(k).copied());
        self.climb = climb;
    }

    /// `mark` was hit.
    pub(super) fn strike(&mut self, mark: &Mark) {
        self.strikes += 1;
        self.struck = (mark.name, mark.centre);
    }

    /// Something fell into water at `at`.
    pub(super) fn splash(&mut self, at: Vec3) {
        self.splashes += 1;
        self.splash_at = at;
    }

    /// `toy` was used and is in `state` now.
    pub(super) fn play(&mut self, toy: &Toy, state: u8) {
        self.uses += 1;
        self.used = (toy.name, toy.focus);
        self.state = state;
    }

    /// A pawl dropped into the next tooth of the wheel at `at`.
    pub(super) fn tooth(&mut self, at: Vec3) {
        self.teeth += 1;
        self.tooth_at = at;
    }

    /// What carries something at `at` is about `bearing` now.
    pub(super) fn bear(&mut self, bearing: Bearing, at: Vec3) {
        self.bearings += u32::from(self.bearing.0 != bearing);
        self.bearing = (bearing, at);
    }

    /// Listens to the taps among the toys of `gameplay`, each in the state `state` says.
    pub(super) fn pour(&mut self, gameplay: &Gameplay, state: impl Fn(usize) -> u8) {
        self.pouring = (gameplay.toys.iter().enumerate())
            .find(|(index, toy)| toy.name == "tap" && state(*index) == 1)
            .map(|(_, toy)| toy.focus);
    }

    /// Listens to the waters of `gameplay`. `tide` says how far along its way the water at an
    /// index is, `0.0..=1.0`, and how far from its authored level.
    pub(super) fn flow(&mut self, gameplay: &Gameplay, tide: impl Fn(usize) -> (f32, f32)) {
        let now = gameplay
            .waters
            .iter()
            .enumerate()
            .find_map(|(index, water)| {
                let (along, level) = tide(index);
                let surface = if water.flipped {
                    water.min.y
                } else {
                    water.max.y
                };
                let middle = (water.min + water.max) * 0.5;
                (along > 0.0 && along < 1.0).then(|| middle.with_y(surface + level))
            });
        if now.is_some() && self.flowing.is_none() {
            self.flows += 1;
        }
        self.flowing = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interact::spec::Water;

    #[test]
    fn every_cue_is_read_once_however_long_nobody_listens() {
        let cue = |name| Cue::new(name, Vec3::ZERO, 1.0);
        let names = |score: &Score, since| score.since(since).map(|c| c.name).collect::<Vec<_>>();
        let mut score = Score::default();
        assert!(names(&score, 0).is_empty());
        score.note(cue("one"));
        score.note(cue("two"));
        assert_eq!(names(&score, 0), ["one", "two"]);
        assert_eq!(names(&score, 1), ["two"]);
        assert!(names(&score, 2).is_empty());
        for _ in 0..40 {
            score.note(cue("more"));
        }
        assert_eq!(names(&score, 2).len(), KEPT);
        assert!(names(&Score::default(), 7).is_empty(), "a new game");
    }

    #[test]
    fn what_is_kept_going_is_what_the_last_tick_said() {
        let mut heard = Heard::default();
        let keep = |n: usize| vec![Cue::new("one", Vec3::ZERO, 0.5); n];
        heard.keep(&keep(LEVELS + 3), Climb::default());
        assert_eq!(heard.kept.iter().flatten().count(), LEVELS);
        heard.keep(&keep(1), Climb::default());
        assert_eq!(heard.kept.iter().flatten().count(), 1);
        assert_eq!(heard.score.count, 0, "nothing of that is a moment");
    }

    #[test]
    fn a_water_is_heard_once_when_it_sets_off_and_for_as_long_as_it_moves() {
        let pool = |x: f32, flipped| Water {
            min: Vec3::new(x, 1.0, 0.0),
            max: Vec3::new(x + 2.0, 3.0, 2.0),
            flipped,
            follows: Some(0),
        };
        let gameplay = Gameplay {
            waters: vec![pool(0.0, false), pool(10.0, true)],
            ..Gameplay::default()
        };
        let mut heard = Heard::default();
        heard.flow(&gameplay, |_| (0.0, 0.0));
        assert_eq!((heard.flows, heard.flowing), (0, None));
        for level in [-0.5, -1.0] {
            heard.flow(
                &gameplay,
                |w| if w == 0 { (0.5, level) } else { (0.0, 0.0) },
            );
            assert_eq!(heard.flowing, Some(Vec3::new(1.0, 3.0 + level, 1.0)));
        }
        heard.flow(&gameplay, |_| (1.0, -2.0));
        assert_eq!((heard.flows, heard.flowing), (1, None));
        // Water that lies on a ceiling has its surface underneath.
        heard.flow(&gameplay, |w| if w == 1 { (0.5, -0.4) } else { (1.0, 0.0) });
        assert_eq!(
            (heard.flows, heard.flowing),
            (2, Some(Vec3::new(11.0, 0.6, 1.0)))
        );
    }
}
