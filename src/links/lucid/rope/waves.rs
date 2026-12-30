//! Who waves when. A wave is somebody's who begins it, at a moment; everybody else is so and so much later,
//! by where they are. What nobody has begun begins by itself, so that whoever does nothing misses nothing.

use super::strands::INNER;
use crate::links::meshkit::smooth;

/// Where the rider is when something happens by itself, in metres along the ride: the first robe is shy; the
/// other three pass a wave round; one runs through the whole rope; it comes back; and the first robe waves
/// for the last time.
const SHY: f32 = 48.0;
const ROUND: f32 = 93.0;
const RUNS: f32 = 117.0;
const BACK: f32 = 126.0;
const LAST: f32 = 170.0;
/// All of them.
pub const BY_THEMSELVES: [f32; 5] = [SHY, ROUND, RUNS, BACK, LAST];
/// From where on there are more than one, and from where on there is the rope.
pub const FOUR: f32 = 74.0;
pub const ROPE: f32 = 106.0;
/// From where on they lie still, and the mist takes them.
const FRAYS: f32 = 150.0;
/// How long a wave is, in seconds, and how often a sleeve swings in one.
const LONG: f32 = 1.3;
const SWINGS: f32 = 2.2;

/// What it is that somebody began.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// The rider did, where they were.
    Own(f32),
    Shy,
    Round,
    Runs,
    Back,
    Last,
}

/// What one of them does at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Does {
    /// How far its sleeve is up, `0.0..=1.0`, and to which side it swings, `-1.0..=1.0`.
    pub lifts: f32,
    pub swings: f32,
    /// How far it has turned its collar to the rider, and dipped it.
    pub turns: f32,
    pub dips: f32,
}

impl Does {
    /// `tau` seconds into a wave that holds the sleeve up for `holds` seconds more.
    fn wave(tau: f32, holds: f32) -> Self {
        let up = smooth(0.10, 0.34, tau) * smooth(LONG + holds, LONG - 0.35 + holds, tau);
        Self {
            lifts: up,
            swings: (tau * SWINGS * std::f32::consts::TAU).sin()
                * up
                * smooth(LONG + 0.2, LONG - 0.2, tau),
            turns: smooth(-0.05, 0.2, tau) * smooth(LONG + 0.3 + holds, LONG - 0.1 + holds, tau),
            dips: 0.0,
        }
    }

    fn or(self, other: Self) -> Self {
        let (most, less) = if other.lifts > self.lifts {
            (other, self)
        } else {
            (self, other)
        };
        Self {
            turns: most.turns.max(less.turns),
            dips: most.dips.max(less.dips),
            ..most
        }
    }
}

/// The last few waves.
#[derive(Clone, Debug, Default)]
pub struct Waves {
    sent: [Option<(Kind, f32)>; 8],
    many: usize,
    pulls: u32,
    now: f32,
    then: f32,
}

impl Waves {
    /// Goes on to `time` for a rider at `s` who has waved `pulls` times.
    pub fn step(&mut self, time: f32, s: f32, pulls: u32) {
        if pulls < self.pulls || s < self.then - 20.0 {
            *self = Self::default();
        }
        self.now = time;
        if pulls > self.pulls {
            self.pulls = pulls;
            self.send(Kind::Own(s));
        }
        let crossed = |at: f32| self.then < at && s >= at;
        let since = |from: f32| {
            (self.sent.iter().flatten())
                .any(|(kind, _)| matches!(kind, Kind::Own(at) if *at >= from))
        };
        let own = [
            (SHY, Kind::Shy, !since(0.0)),
            (ROUND, Kind::Round, !since(FOUR)),
            (RUNS, Kind::Runs, !since(ROPE)),
            (BACK, Kind::Back, true),
            (LAST, Kind::Last, true),
        ];
        let next = own.into_iter().find(|(at, _, so)| crossed(*at) && *so);
        self.then = s;
        if let Some((_, kind, _)) = next {
            self.send(kind);
        }
    }

    fn send(&mut self, kind: Kind) {
        let slot = self.many % self.sent.len();
        self.sent[slot] = Some((kind, self.now));
        self.many += 1;
    }

    /// What robe `i` in `row` does now.
    pub fn does(&self, i: usize, row: i32) -> Does {
        let place = if i < INNER {
            i as f32 * 0.18
        } else {
            0.65 + (i - INNER) as f32 * 0.09
        };
        let ahead = row.max(0) as f32 * 0.35;
        let first = i == 0 && row == 0;
        let mut does = Does::default();
        for (kind, began) in self.sent.iter().flatten() {
            let tau = self.now - began;
            let own = match *kind {
                Kind::Own(at) if at < FOUR => first.then(|| Does::wave(tau - 0.45, 0.0)),
                Kind::Own(at) if at < ROPE => {
                    (i < INNER && row < 2).then(|| Does::wave(tau - 0.30 - place, 0.0))
                }
                Kind::Own(at) if at < FRAYS => Some(Does::wave(tau - 0.15 - place - ahead, 0.0)),
                // In the end it has waved first, and answers with its collar.
                Kind::Own(at) => first.then(|| {
                    if at < LAST {
                        Does::wave(tau - 0.30, 0.0)
                    } else {
                        Does {
                            turns: smooth(0.0, 0.2, tau) * smooth(2.4, 1.8, tau),
                            dips: smooth(0.15, 0.45, tau) * smooth(1.5, 0.9, tau),
                            ..Does::default()
                        }
                    }
                }),
                Kind::Shy => first.then(|| {
                    let up = smooth(0.1, 0.6, tau) * smooth(2.0, 1.4, tau);
                    Does {
                        lifts: 0.28 * up,
                        turns: up,
                        ..Does::default()
                    }
                }),
                Kind::Round => ((1..INNER).contains(&i) && row == 0)
                    .then(|| Does::wave(tau - 0.35 * (i as f32 - 1.0), 0.0)),
                Kind::Runs => Some(Does::wave(tau - place - ahead, 0.0)),
                // Out of the mist, the furthest first, and the first robe brings it.
                Kind::Back => {
                    let row = row.clamp(0, 4) as f32;
                    let ring = if i < INNER {
                        1.2 + (INNER - i) as f32 * 0.22
                    } else {
                        (15 - i) as f32 * 0.09
                    };
                    let holds = if first { 1.0 } else { 0.0 };
                    Some(Does::wave(tau - (4.0 - row) * 0.35 - ring, holds))
                }
                Kind::Last => first.then(|| Does::wave(tau - 0.5, 1.6)),
            };
            does = own.map_or(does, |own| does.or(own));
        }
        does
    }

    /// How far the rider's own sleeve is up, and how it swings.
    pub fn own(&self) -> Does {
        (self.sent.iter().flatten())
            .filter(|(kind, _)| matches!(kind, Kind::Own(_)))
            .map(|(_, began)| Does::wave(self.now - began, 0.0))
            .fold(Does::default(), Does::or)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rides along at 4.4 metres a second and waves at `at`. Returns for every tenth of a second where one is
    /// and what robe `(i, row)` does.
    fn ride(at: &[f32], i: usize, row: i32) -> Vec<(f32, Does)> {
        let mut waves = Waves::default();
        (0..460)
            .map(|k| {
                let time = k as f32 * 0.1;
                let s = time * 4.4;
                let pulls = at.iter().filter(|at| s >= **at).count() as u32;
                waves.step(time, s, pulls);
                (s, waves.does(i, row))
            })
            .collect()
    }

    fn first_after(all: &[(f32, Does)], from: f32) -> Option<f32> {
        (all.iter())
            .find(|(s, does)| *s >= from && does.lifts > 0.6)
            .map(|(s, _)| *s)
    }

    #[test]
    fn the_first_robe_waves_back_and_at_last_first() {
        let asked = ride(&[36.0, 113.0], 0, 0);
        let back = first_after(&asked, 36.0).expect("it waves back");
        assert!((37.0..42.0).contains(&back), "{back}");
        // Whoever never waved is waved at all the same.
        for all in [asked, ride(&[], 0, 0)] {
            let last = first_after(&all, 160.0).expect("it waves first");
            assert!((LAST..LAST + 7.0).contains(&last), "{last}");
        }
    }

    #[test]
    fn a_wave_runs_away_and_comes_back() {
        for at in [&[113.0][..], &[]] {
            let when =
                |i, row, from| first_after(&ride(at, i, row), from).expect("everybody waves");
            assert!(when(0, 0, 105.0) < when(3, 0, 105.0));
            assert!(when(4, 0, 105.0) < when(15, 2, 105.0));
            assert!(when(15, 3, BACK) < when(6, 0, BACK));
            assert!(when(6, 0, BACK) < when(0, 0, BACK + 5.0));
            assert!(when(0, 0, BACK + 5.0) < FRAYS, "{}", when(0, 0, BACK + 5.0));
        }
    }

    #[test]
    fn the_next_ride_begins_anew() {
        let mut waves = Waves::default();
        waves.step(1.0, 40.0, 1);
        waves.step(1.6, 42.0, 1);
        assert!(waves.does(0, 0).lifts > 0.0 && waves.own().lifts > 0.0);
        waves.step(60.0, 1.0, 0);
        assert_eq!(waves.does(0, 0), Does::default());
    }
}
