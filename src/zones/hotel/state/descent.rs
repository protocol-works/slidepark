//! The piano: how it hangs, how it falls, what it does where it lands, and how it is pulled back up.

use relic::prelude::*;

use super::super::fall::{End, Hit, smooth, turned};
use super::super::plan::{ADRIFT, GALLERY, HOIST, PERCH, SAFE_TOP, TROLLEY};
use super::waltz::{TIRES, beats};
use super::{Hotel, PIANO, Piano, SLIPS, SMALL, WALTZ, lone_key};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How far colour nearby pulls it down, and how often the rope says so, in metres and seconds.
const SAGS: f32 = 0.36;
const CREAK: f32 = 1.7;
/// How long the rope holds a piano that has its weight, for how long of that it gives, and how often it
/// does, in seconds.
const HOLDS: f32 = 20.0;
const GIVES_WAY: f32 = 4.0;
const BIT: f32 = 0.9;
pub(super) const GIVING: f32 = HOLDS - GIVES_WAY;

impl Hotel {
    /// The piano.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let own = self.weighs(facts);
        // It drifts over to whoever comes up to the gallery, as things do that have no weight.
        let up = facts.feet.is_some_and(|feet| feet.y > GALLERY - 1.4);
        let to = f32::from(u8::from(up || self.piano != Piano::Hangs));
        self.comes += (to - self.comes).clamp(-dt / 4.2, dt / 4.2);
        let near = smooth(self.comes);
        let place = ADRIFT.lerp(PERCH, near);
        // Colour near it gives it a little of its weight: it sags until the rope that hung about it is
        // tight, and that creaks.
        let warm = (0..SMALL).fold(0.0_f32, |most, index| {
            let at = facts.items.get(index).map(|item| item.pose.position);
            let warm = at.filter(|_| facts.coloured(index)).map_or(0.0, |at| {
                1.0 - ((at.distance(place) - 2.3) / 1.0).clamp(0.0, 1.0)
            });
            most.max(warm)
        });
        let was = self.sinks;
        self.sinks += (warm - self.sinks) * (1.0 - (-3.5 * dt).exp());
        let hangs = film && self.piano == Piano::Hangs;
        if hangs && was < 0.5 && self.sinks >= 0.5 {
            acts.cue("hotel-piano-groan", place, 0.7);
        }
        if hangs && self.sinks > 0.5 && (self.time / CREAK).fract() < dt / CREAK {
            acts.cue("hotel-rope-creak", place + Vec3::Y, 0.6);
        }
        // Down there they have something else to do than to listen to a piano.
        let key = if up { lone_key(self.time) } else { 0.0 };
        if film && self.piano == Piano::Hangs && key > 0.5 && lone_key(self.time - dt) <= 0.5 {
            acts.cue("hotel-piano-note", place, 0.6);
        }
        self.brushed(facts, acts);
        let bob = (self.time * 0.8).sin() * 0.035 * (1.0 - self.sinks);
        let sway = Vec3::new(
            (self.time * 0.31).sin() * 3.0,
            (self.time * 0.23 + 1.0).sin() * 4.0,
            (self.time * 0.41).sin() * 2.0,
        );
        // From below one would see nothing but its underside: out there it shows its keys.
        let shows = Vec3::new(-7.0, 20.0, 27.0) * (1.0 - near);
        let hover = Pose3::new(
            place + Vec3::Y * (bob - 0.09 * key - SAGS * self.sinks),
            // Under the rope it comes to hang straight.
            turned(sway * (1.0 - self.sinks * 0.8) + shows),
        );
        self.pulled = self.pulled.map(|t| t + dt);
        self.reel(dt, near);
        match self.piano {
            Piano::Hangs => {
                let k = 1.0 - (-7.0 * dt).exp();
                self.piano_at = Pose3::new(
                    self.piano_at.position.lerp(hover.position, k),
                    self.piano_at.rotation.slerp(hover.rotation, k),
                );
                if film && own {
                    // That very instant.
                    self.drop(acts);
                }
            }
            Piano::Falls { t, end, from } => self.tumble(dt, t, (end, from), acts),
            Piano::Rests { t, end } => {
                let there = self.path(end).at(f32::MAX);
                let mut pose = Pose3::new(there.at, there.turn);
                if let Some((beat, life)) = self.beat() {
                    // One, two, three, on its feet.
                    let bounce = (beat.fract() * std::f32::consts::PI).sin();
                    let first = (beat as u32).is_multiple_of(3);
                    pose.position.y += life * bounce * if first { 0.10 } else { 0.04 };
                    let lilt = 4.0 * life * (beat / 3.0 * std::f32::consts::PI).sin();
                    pose.rotation *= turned(Vec3::new(lilt, 0.0, 0.0));
                    let (now, tires) = (self.waltz().unwrap_or_default(), WALTZ - TIRES);
                    if now >= tires && now - dt < tires {
                        acts.cue("hotel-waltz-slows", pose.position, 0.8);
                    } else if now < tires - 2.0 && beat.floor() > beats(now - dt).floor() {
                        acts.cue("hotel-waltz", pose.position, 0.8);
                    }
                }
                self.waltzed |= end == End::Band;
                self.piano_at = pose;
                self.piano = if end == End::Band && self.wish[super::STAGE] && film {
                    // The stage opens under it.
                    acts.cue("hotel-stage-opens", pose.position, 1.0);
                    self.pulled = None;
                    let (t, end) = (0.0, End::Safe);
                    Piano::Falls { t, end, from: pose }
                } else if t > Self::rests(end) {
                    acts.cue("hotel-piano-sigh", pose.position, 0.6);
                    acts.cue("hotel-hoist", pose.position, 0.9);
                    Piano::Returns { t: 0.0, from: pose }
                } else {
                    Piano::Rests { t: t + dt, end }
                };
            }
            Piano::Returns { t, from } => {
                let long = 3.8;
                let k = smooth(t / long);
                // Out through the open front first, then up over the well.
                let front = from.position.with_z(-2.6);
                let out = from.position.lerp(front, smooth(k * 2.6));
                let at = out.lerp(PERCH, smooth((k - 0.22) / 0.78));
                let turn = from.rotation.slerp(Self::hung(0.0).rotation, k);
                // Off the bed it goes up from the bed first, over whoever sits in it.
                let lies = from.rotation * Vec3::Y;
                let lift = 0.55 * (smooth(k * 2.6) * std::f32::consts::PI).sin();
                let at = at + lies.with_y(0.0) * lift;
                self.piano_at = Pose3::new(at, turn);
                self.piano = if t >= long {
                    Piano::Roped { t: 0.0 }
                } else {
                    Piano::Returns { t: t + dt, from }
                };
            }
            Piano::Roped { t } => {
                self.piano_at = Self::hung(t);
                // The rope gives, bit by bit, for everybody to see and to hear.
                let late = (t - GIVING).max(0.0);
                let bits = (late / BIT).floor().min(4.0);
                self.piano_at.position.y -= 0.045 * (bits + smooth(late.rem_euclid(BIT) / 0.12));
                let creaks = film && up && t > GIVING && late.rem_euclid(BIT) < dt;
                if creaks {
                    acts.cue("hotel-rope-creak", PERCH + Vec3::Y, 1.0);
                }
                let gives = up && t > HOLDS;
                self.piano = if !own {
                    // Somebody took its colour, and with it goes its weight.
                    self.lent = false;
                    Piano::Hangs
                } else if film && (gives || self.pulled.is_some_and(|since| since > SLIPS)) {
                    acts.cue("hotel-rope-snaps", PERCH + Vec3::Y, 1.0);
                    self.drop(acts);
                    self.piano
                } else {
                    // It waits for whoever is to see it.
                    let runs = film && up && (t < GIVING || !self.busy());
                    Piano::Roped {
                        t: if runs { t + dt } else { t },
                    }
                };
            }
            Piano::Landed => {
                let there = self.path(End::Safe).at(f32::MAX);
                self.piano_at = Pose3::new(there.at + Vec3::Y * self.proud(), there.turn);
                acts.drives.push((PIANO, Drive::To(self.piano_at)));
            }
        }
    }

    /// Something with a colour only came near it and lies somewhere else now: that was not enough, and
    /// whoever threw it should know.
    fn brushed(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        if self.piano != Piano::Hangs || !film {
            self.blushed = false;
            return;
        }
        self.blushed |= self.sinks > 0.6;
        if self.blushed && self.sinks < 0.45 {
            self.blushed = false;
            let coloured = |index: usize| facts.holds(index) && facts.coloured(index);
            // Whoever meant something else needs no advice about pianos.
            let to = self.piano_at.position - facts.eye;
            let meant = to.angle_between(facts.look) < 0.6;
            if meant && !(0..SMALL).any(coloured) && !self.weighs(facts) {
                acts.toast = Some("Only near it. The colour has to touch the piano");
            }
        }
    }

    /// Seconds it stays where it should not be.
    const fn rests(end: End) -> f32 {
        match end {
            End::Bed => 3.0,
            End::Cloud => 3.6,
            // The band keeps it until the stage opens.
            _ => f32::INFINITY,
        }
    }

    /// Lets it go from where it is.
    fn drop(&mut self, acts: &mut Acts) {
        acts.cue("hotel-piano-falls", self.piano_at.position, 1.0);
        self.pulled = None;
        let end = match self.way() {
            // Nobody has ever fallen on an open stage: it only opens under a piano.
            End::Safe => End::Band,
            end => end,
        };
        let from = self.piano_at;
        self.piano = Piano::Falls { t: 0.0, end, from };
    }

    /// The rope and the hoist it comes from: whether it is down at the piano, and how tight.
    fn reel(&mut self, dt: f32, near: f32) {
        let last = self.path(End::Safe);
        let caught = last.when(Hit::Caught).unwrap_or_default();
        let torn = last.when(Hit::Torn).unwrap_or_default();
        let (down, tight, over) = match self.piano {
            Piano::Hangs => (true, self.sinks, near),
            Piano::Rests { t, end } => {
                (t > Self::rests(end) - 1.1, 0.7, f32::from(end != End::Band))
            }
            Piano::Returns { .. } | Piano::Roped { .. } => (true, 1.0, 1.0),
            Piano::Falls { t, end, .. } => {
                let has = end == End::Safe && t > caught - 0.7 && t < torn;
                (has, 1.0, f32::from(end != End::Safe))
            }
            Piano::Landed => (false, 0.0, 0.0),
        };
        let runs = if down { dt / 0.7 } else { -dt / 0.45 };
        self.rope = (self.rope + runs).clamp(0.0, 1.0);
        self.slack += (1.0 - tight - self.slack) * (1.0 - (-6.0 * dt).exp());
        let to = TROLLEY.lerp(HOIST, over);
        self.hoist += (to - self.hoist).clamp_length_max(dt * 2.2);
    }

    /// How it hangs on its rope, `t` seconds after it got there: it swings and turns a little.
    fn hung(t: f32) -> Pose3 {
        let dies = 0.25 + 0.75 * (-t * 0.35).exp();
        let swing = Vec3::new((t * 0.9).sin(), 0.0, (t * 0.7).sin() * 0.5) * (0.05 * dies);
        let turn = Vec3::new(
            2.5 * (t * 0.9).sin(),
            7.0 * (t * 0.37).sin(),
            1.5 * (t * 0.7).sin(),
        );
        Pose3::new(PERCH + swing, turned(turn * dies))
    }

    fn tumble(&mut self, dt: f32, t: f32, (end, from): (End, Pose3), acts: &mut Acts) {
        let now = t + dt;
        let there = self.path(end).at(now);
        // It leaves from wherever it was, and soon that does not matter any more.
        let start = self.path(end).at(0.0);
        let own = smooth(now / 0.7);
        let mut at = there.at + (from.position - start.at) * (1.0 - own);
        let turn = (there.turn * start.turn.inverse() * from.rotation).slerp(there.turn, own);
        if end == End::Safe {
            // Whatever is on the safe goes up and down with it.
            let on = 1.0 - smooth((there.at.y - SAFE_TOP - 0.7) / 0.5);
            at.y += self.proud() * on;
        }
        self.piano_at = Pose3::new(at, turn);
        self.draught(dt, there.at, there.speed);
        let struck: Vec<_> = self.path(end).hits(t, now).collect();
        for (hit, at) in struck {
            let (name, strength) = match hit {
                Hit::Smash => ("hotel-piano-crash", 2.0),
                Hit::Crash => ("hotel-piano-crash", 1.0),
                Hit::Knock => ("hotel-piano-knock", 0.6),
                Hit::Soft => ("hotel-piano-springs", 0.35),
                Hit::Caught => ("hotel-rope-catches", 0.0),
                Hit::Torn => ("hotel-rope-snaps", 0.0),
                Hit::No => continue,
            };
            acts.cue(name, at.at, 1.0);
            if strength > 0.0 {
                self.strike(at.at + at.lean * 0.5, at.lean, strength, true);
            } else {
                // Whatever was loose in it comes out.
                self.strike(at.at, Vec3::Y, 0.7, true);
            }
            if end == End::Safe && at.at.y < 4.0 {
                // Down with it into the mattresses, which have springs.
                self.sunk.y += match hit {
                    Hit::Smash => 3.2,
                    Hit::Crash if self.sprung.is_none() => 1.9,
                    _ => 0.35,
                };
                acts.cue("hotel-piano-springs", at.at - Vec3::Y * 2.0, 0.8);
            }
            match hit {
                Hit::Smash => self.thrown = (0.0, 0.62),
                Hit::Crash if self.sprung.is_none() => self.thrown = (0.0, 0.1),
                _ => {}
            }
            if hit == Hit::Smash {
                acts.toast = Some("That did it");
                self.sprung = Some(0.0);
                self.burst.flood(at.at);
            }
        }
        self.piano = if now < self.path(end).seconds() {
            Piano::Falls { t: now, end, from }
        } else if end == End::Safe {
            Piano::Landed
        } else {
            self.dropped = true;
            acts.toast = Some(match end {
                End::Bed => "Into the bed on door 1, and it was taken",
                End::Cloud => "Out through door 2, onto the harp",
                _ => "A waltz!",
            });
            Piano::Rests { t: 0.0, end }
        };
    }
}
