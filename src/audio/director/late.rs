//! What hands do on the rides of the last lap, and what comes of it.

use super::super::cue::{Cue, Sound};
use super::super::observe::{Ride, Snapshot, Where};
use super::Director;
use super::rides::{NOTES, on_the_way};
use crate::links::{STRIKE_PAUSE, STRIKES_IN_A_ROW, ear};

/// Seconds within which a second pull on the bell cord is one of the same.
const HASTY: f32 = 0.6;

/// What the rider has done with their hands on the ride in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hands {
    /// The game time of the last time, and how many came right after each other.
    last: f32,
    row: u32,
    /// Where they last waved, in metres, `-inf` if they have not.
    waved: f32,
    /// Whether the wave has run away through the vortex.
    ran: bool,
}

impl Default for Hands {
    fn default() -> Self {
        Self {
            last: f32::NEG_INFINITY,
            row: 0,
            waved: f32::NEG_INFINITY,
            ran: false,
        }
    }
}

/// Step `k` of the scale of five notes, `0` being the low key of the piano as it is recorded.
fn step(k: i32) -> f32 {
    let five = NOTES.len() as i32;
    let note = NOTES[k.rem_euclid(five) as usize];
    note * (k.div_euclid(five) as f32).exp2()
}

impl Director {
    /// The rider has used what there is on the ride called `link`.
    pub(super) fn reaches_out(&mut self, link: &str, ride: &Ride, snap: &Snapshot) {
        let since = snap.time - self.film.hands.last;
        self.film.hands.last = snap.time;
        self.film.hands.row = if since < STRIKE_PAUSE {
            self.film.hands.row + 1
        } else {
            1
        };
        let nth = snap.pulls as i32;
        match link {
            // The bell of the car, and once more on top of itself for whoever cannot wait.
            "tram-depot-terminus" => {
                let gain = if since < HASTY { 0.25 } else { 0.5 };
                self.mix.push(Cue::head(Sound::TramBell).with_gain(gain));
            }
            // A picture turns over; three of them, and all the rest does.
            "slide-terminus-cutting" => {
                self.softly(Sound::ImpactSoft, 0.35, 1.6);
                self.softly(Sound::GlassClink, 0.25, step(nth * 3));
                let x = ride.s - ear::VORTEX.0 * (ride.s + ride.remaining);
                if self.film.hands.row >= STRIKES_IN_A_ROW {
                    self.runs_ahead(snap.time, x);
                }
            }
            // Film as wide as a street gives a little.
            "slide-cutting-terminus" => self.softly(Sound::ImpactSoft, 0.30, 1.3),
            // A sleeve, and then theirs.
            "slide-terminus-yous" => {
                self.softly(Sound::Throw, 0.20, 0.8);
                self.film.hands.waved = ride.s;
                self.wave_back(snap.time + 0.45, ride.s);
            }
            _ => {}
        }
    }

    /// What the robes and the pictures do by themselves, for whoever keeps their hands to themselves.
    pub(super) fn waves(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let (Where::Ride(was), Where::Ride(now)) = (prev.place, snap.place) else {
            self.film.hands = Hands::default();
            return;
        };
        let link = on_the_way(&now).0;
        let crossed = |at: f32| was.s < at && at <= now.s;
        match link {
            "slide-terminus-cutting" => {
                let begins = ear::VORTEX.0 * (now.s + now.remaining);
                if crossed(begins + ear::VORTEX_WAVE.0) {
                    self.runs_ahead(snap.time, ear::VORTEX_WAVE.0);
                }
            }
            "slide-terminus-yous" => {
                let waved = self.film.hands.waved;
                let [shy, round, runs, back, last] = ear::WAVES;
                let (four, rope) = ear::ROPE;
                for (at, least) in [(shy, 0.0), (round, four), (runs, rope)] {
                    if crossed(at) && waved < least {
                        self.wave_back(snap.time, at);
                    }
                }
                if crossed(back) {
                    // It comes back, and down.
                    for k in 0..12 {
                        self.rings(snap.time + 0.12 * k as f32, 6 - k, 0.16);
                    }
                }
                if crossed(last) {
                    for after in [0.0, 0.45] {
                        let tap = Cue::head(Sound::ImpactWood).with_gain(0.12);
                        self.schedule(snap.time + after, tap.with_rate(1.5));
                    }
                }
            }
            _ => {}
        }
    }

    /// Whoever lies beside a rider at `s` waves: one of them, four, or the whole rope, one after the other.
    fn wave_back(&mut self, when: f32, s: f32) {
        let (four, rope) = ear::ROPE;
        let many = match s {
            s if s < four => 1,
            s if s < rope => 4,
            _ => 12,
        };
        for k in 0..many {
            self.rings(when + 0.12 * k as f32, k - many / 2, 0.20);
        }
        let sleeve = Cue::head(Sound::Throw).with_gain(0.14).with_rate(0.75);
        self.schedule(when, sleeve);
    }

    /// A glass rings at step `k` of the scale.
    fn rings(&mut self, when: f32, k: i32, gain: f32) {
        let note = Cue::head(Sound::GlassClink).with_gain(gain);
        self.schedule(when, note.with_rate(step(k)));
    }

    /// All the pictures of the vortex ahead of `x` turn over, one after the other, away to its end.
    fn runs_ahead(&mut self, now: f32, x: f32) {
        const TURNS: u8 = 14;
        if self.film.hands.ran {
            return;
        }
        self.film.hands.ran = true;
        let lasts = ((ear::VORTEX_LONG - x) / ear::VORTEX_WAVE.1).clamp(3.0, 6.0);
        for k in 0..TURNS {
            let on = f32::from(k) / f32::from(TURNS);
            let turns = Cue::head(Sound::Throw).with_gain(0.12 * (1.0 - 0.7 * on));
            self.schedule(now + 0.1 + lasts * on, turns.with_rate(1.4));
        }
        for k in 0..10 {
            let fades = 0.22 * (1.0 - 0.07 * k as f32);
            self.rings(now + 0.2 + 0.35 * k as f32, k - 3, fades);
        }
    }
}
