//! What the slides and the tram sound like from inside.

use super::super::cue::{Cue, Mix, Sound};
use super::super::observe::{Ride, Snapshot, Where};
use super::super::passing::{Unit, passing, trolley};
use super::super::reels::{self, Reel, reel};
use super::{Director, snap_count};
use crate::goggles::Viewer;
use crate::links::late;
use crate::links::{LINKS, SIGN_DARK, STRIKE_PAUSE, STRIKES_IN_A_ROW, ear};

/// The name of the link `ride` is on, and how far along it is, as a fraction.
pub(super) fn on_the_way(ride: &Ride) -> (&'static str, f32) {
    let name = LINKS.get(ride.link).map_or("", |link| link.name);
    (name, ride.s / (ride.s + ride.remaining).max(1.0))
}

/// What `ride` sounds like where it is, if it is one of the third lap's or of the last.
pub(super) fn reel_of(ride: &Ride) -> Option<Reel> {
    let (link, at) = on_the_way(ride);
    reel(link, at).or_else(|| reels::late::reel(link, at, ride.s))
}

/// Whether `ride` is one of film.
pub(super) fn film(ride: &Ride) -> bool {
    let (link, at) = on_the_way(ride);
    reel(link, at).is_some()
}

/// Whether `ride` is a slide of the last lap, at whose end there is no pool.
fn dry(ride: &Ride) -> bool {
    !ride.tram && reel_of(ride).is_some_and(|reel| !reel.film)
}

/// How loud the heart of the whale gets from within.
const HEART: f32 = 0.2;
/// Five notes that go together in any order, as rates of the old piano's low key.
pub(super) const NOTES: [f32; 5] = [1.0, 1.125, 1.25, 1.5, 1.6875];

impl Director {
    /// The one thing there is to use on a ride: the bell of the tram, or what rings beside a slide of
    /// the last lap, each with a note of its own by where it is.
    pub(super) fn pulled(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let ride = match snap.place {
            Where::Ride(ride) => ride,
            _ => return,
        };
        let glass = match on_the_way(&ride).0 {
            "slide-terminus-deep-sky" => true,
            "slide-deep-sky-terminus" => false,
            link => {
                self.reaches_out(link, &ride, snap);
                return;
            }
        };
        let note = |k: usize| NOTES[k % NOTES.len()];
        let own = (ride.s / 2.15) as usize * 3 + snap.pulls as usize;
        let (low, ring) = if glass { (1.0, 1.15) } else { (0.5, 0.55) };
        self.mix.push(
            Cue::head(Sound::PianoNote)
                .with_gain(0.42)
                .with_rate(low * note(own)),
        );
        self.mix.push(
            Cue::head(Sound::GlassClink)
                .with_gain(if glass { 0.34 } else { 0.20 })
                .with_rate(ring * note(own)),
        );
        let (row, last) = if snap.pulls > prev.pulls.max(1) {
            self.struck
        } else {
            (0, f32::NEG_INFINITY)
        };
        let row = if snap.time - last < STRIKE_PAUSE {
            row + 1
        } else {
            1
        };
        self.struck = (row, snap.time);
        if row != STRIKES_IN_A_ROW {
            return;
        }
        // It is answered: the glass runs up ahead, or she does, low and long.
        for k in 0..NOTES.len() {
            let after = 0.55 + 0.26 * k as f32;
            let up = Cue::head(Sound::PianoNote)
                .with_gain(0.30)
                .with_rate(low * note(k));
            self.schedule(snap.time + after, up);
        }
        if !glass {
            self.schedule(
                snap.time + 1.0,
                Cue::head(Sound::WhaleLook).with_gain(0.6).with_rate(0.9),
            );
        }
    }

    /// The rides of the third lap and of the last: less of the slide and more of what is put there instead, once
    /// everything else has its level.
    pub(super) fn reel(&mut self, snap: &Snapshot) {
        let ride = match snap.place {
            Where::Ride(ride) => reel_of(&ride).map(|reel| (ride, reel)),
            _ => None,
        };
        let Some((ride, reel)) = ride else {
            self.set_loop(Sound::LoopGate, 0.0, 1.0);
            return;
        };
        let k = (ride.speed / ride.max_speed).clamp(0.0, 1.0);
        for (sound, part) in [
            (Sound::RideFlume, reel.water),
            (Sound::RideTube, reel.tube),
            (Sound::TramMotor, reel.motor),
        ] {
            if let Some(level) = self.mix.loop_mut(sound) {
                level.gain *= part;
            }
        }
        let (wheels, rate) = reel.wheels;
        if reel.film {
            self.set_loop(
                Sound::TramClatter,
                wheels * k.sqrt(),
                rate * (0.7 + 0.4 * k),
            );
        } else {
            if let Some(level) = self.mix.loop_mut(Sound::TramClatter) {
                level.gain *= wheels;
                level.rate *= rate;
            }
            self.set_loop(Sound::LoopGlass, reel.glass, 1.0);
            self.set_loop(Sound::LoopRobes, reel.robes, 1.0);
            // A large animal asleep: her heart sounds as it glows.
            let heart = HEART * reel.heart * ear::beat(snap.time);
            self.set_loop(Sound::ToneGlass, heart, 0.25);
        }
        self.set_loop(Sound::LoopGate, reel.gate * k.sqrt(), 0.75 + 0.4 * k);
        let (projector, rate) = reel.projector;
        self.set_loop(Sound::LoopProjector, projector, rate);
        self.set_loop(Sound::LoopWaltz, reel.waltz, 1.0);
    }

    /// The ride loops, following speed, and the splash at the end of a slide.
    pub(super) fn rides(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let ride = match snap.place {
            Where::Ride(ride) => Some(ride),
            _ => None,
        };
        let restarted = match (prev.place, ride) {
            (Where::Ride(p), Some(r)) => r.s + 1.0 < p.s,
            _ => false,
        };
        if ride.is_none() || restarted {
            self.splashed = false;
        }
        let k = ride.map_or(0.0, |r| (r.speed / r.max_speed).clamp(0.0, 1.0));
        let slide = ride.filter(|r| !r.tram);
        let tram = ride.filter(|r| r.tram);
        // In the splash pool the rush of the flume dies away.
        let pool = slide.map_or(1.0, |r| {
            if r.splash > 0.0 {
                (r.remaining / r.splash).clamp(0.0, 1.0)
            } else {
                1.0
            }
        });
        let set = |mix: &mut Mix, sound, gain: f32, rate: f32| {
            if let Some(level) = mix.loop_mut(sound) {
                level.gain = gain;
                level.rate = rate;
                level.at = None;
            }
        };
        let on = |r: Option<Ride>| f32::from(u8::from(r.is_some()));
        set(
            &mut self.mix,
            Sound::RideFlume,
            on(slide) * (0.35 + 0.65 * k) * pool,
            0.85 + 0.3 * k,
        );
        set(
            &mut self.mix,
            Sound::RideTube,
            on(slide) * (0.3 + 0.3 * k),
            0.9 + 0.2 * k,
        );
        set(
            &mut self.mix,
            Sound::TramMotor,
            on(tram) * (0.2 + 0.6 * k),
            0.7 + 0.4 * k,
        );
        // So do the small wheels of a lamp that runs ahead on its rail.
        let wheels = slide.map_or(0.0, |r| {
            let (link, at) = on_the_way(&r);
            trolley(link, at)
        });
        set(
            &mut self.mix,
            Sound::TramClatter,
            on(tram) * 0.9 * k.powf(0.7) + wheels,
            0.6 + 0.5 * k + if wheels > 0.0 { 0.6 } else { 0.0 },
        );
        if let Some(r) = slide
            && !self.splashed
            && r.splash > 0.0
            && r.remaining <= r.splash
        {
            self.splashed = true;
            if !dry(&r) {
                let gain = (0.6 + 0.4 * k).min(1.0);
                self.mix.push(Cue::head(Sound::RideSplash).with_gain(gain));
            } else if on_the_way(&r).0 == "slide-terminus-last-door" {
                // Into a hand's breadth of water. The others have no pool at all.
                self.softly(Sound::Slosh, 0.25, 0.6);
            }
        }
    }

    /// What goes by on a slide under the hill, each sound where the thing is that makes it.
    pub(super) fn pass(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let (Where::Ride(was), Where::Ride(now)) = (prev.place, snap.place) else {
            return;
        };
        if was.link != now.link {
            return;
        }
        let (link, at) = on_the_way(&now);
        let shares = (on_the_way(&was).1, at);
        let film = snap.viewer == Viewer::Film;
        for row in passing(link).iter().filter(|row| film || !row.film) {
            let (from, to) = match row.unit {
                Unit::Share => shares,
                Unit::Metres => (was.s, now.s),
                Unit::Seconds => (late::seconds(shares.0), late::seconds(shares.1)),
            };
            for (at, rate) in (0..row.times).map(|k| row.nth(k)) {
                if from < at && at <= to {
                    let from = snap.listener.eye + snap.listener.forward * row.ahead;
                    let cue = Cue::at(row.sound, from)
                        .with_gain(row.gain * self.vary.rate(0.15))
                        .with_rate(rate * if row.note { 1.0 } else { self.vary.rate(0.04) })
                        .with_variant(self.vary.variant(snap_count(row.sound)));
                    self.mix.push(cue);
                }
            }
        }
    }

    /// The sign in the last office goes out with a click, and then there are two notes of a chime,
    /// as in any waiting room.
    pub(super) fn sign(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let called = |of: &Snapshot| matches!(of.place, Where::Ride(ride) if ride.called);
        if !called(snap) || called(prev) {
            return;
        }
        self.mix.push(Cue::head(Sound::ToyClick).with_gain(0.3));
        for (after, rate) in [(0.05, 1.12), (0.5, 0.89)] {
            let note = Cue::head(Sound::BellRing).with_gain(0.28).with_rate(rate);
            self.schedule(snap.time + SIGN_DARK + after, note);
        }
    }

    /// The lights of an office are heard through the glass on the way past.
    pub(super) fn office(&mut self, snap: &Snapshot) {
        if let Where::Ride(ride) = snap.place
            && let Some(level) = self.mix.loop_mut(Sound::LoopHum)
        {
            level.gain = 0.45 * ride.office;
            level.rate = 1.15;
            level.at = None;
        }
    }
}
