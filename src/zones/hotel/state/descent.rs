//! The piano: how it hangs, how it falls, what it does where it lands, and how it is pulled back up.

use relic::prelude::*;

use super::super::fall::{End, Hit, smooth, turned};
use super::super::plan::{ADRIFT, GALLERY, PERCH};
use super::{BEAT, Hotel, PIANO, Piano, SLIPS, SMALL, STEP_PIANO, lone_key};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

impl Hotel {
    /// The piano.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let own = facts.tints.get(PIANO).is_some_and(|tint| tint.colour);
        // It drifts over to whoever comes up to the gallery, as things do that have no weight.
        let up = facts.feet.is_some_and(|feet| feet.y > GALLERY - 1.4);
        let to = f32::from(u8::from(up || self.piano != Piano::Hangs));
        self.comes += (to - self.comes).clamp(-dt / 4.2, dt / 4.2);
        let near = smooth(self.comes);
        let place = ADRIFT.lerp(PERCH, near);
        // Colour near it gives it a little of its weight: it sags, and it groans.
        let warm = (0..SMALL).fold(0.0_f32, |most, index| {
            let at = facts.items.get(index).map(|item| item.pose.position);
            let warm = at.filter(|_| facts.coloured(index)).map_or(0.0, |at| {
                1.0 - ((at.distance(place) - 1.0) / 1.6).clamp(0.0, 1.0)
            });
            most.max(warm)
        });
        let was = self.sinks;
        self.sinks += (warm - self.sinks) * (1.0 - (-3.0 * dt).exp());
        if film && was < 0.5 && self.sinks >= 0.5 && self.piano == Piano::Hangs {
            acts.cue("hotel-piano-groan", place, 0.7);
        }
        let key = lone_key(self.time);
        if film && self.piano == Piano::Hangs && key > 0.5 && lone_key(self.time - dt) <= 0.5 {
            acts.cue("hotel-piano-note", place, 0.6);
        }
        let bob = (self.time * 0.8).sin() * 0.035;
        let sway = Vec3::new(
            (self.time * 0.31).sin() * 3.0,
            (self.time * 0.23 + 1.0).sin() * 4.0,
            (self.time * 0.41).sin() * 2.0,
        );
        // From below one would see nothing but its underside: out there it shows its keys.
        let shows = Vec3::new(-7.0, 20.0, 27.0) * (1.0 - near);
        let hover = Pose3::new(
            place + Vec3::Y * (bob - 0.09 * key - 0.22 * self.sinks),
            turned(sway * (1.0 - self.sinks * 0.6) + shows),
        );
        if facts.used.is_some_and(|toy| toy < 3) {
            self.pulled = Some(0.0);
        }
        self.pulled = self.pulled.map(|t| t + dt);
        let roped = match self.piano {
            Piano::Rests { t, end } => t > Self::rests(end) - 1.1,
            Piano::Returns { .. } | Piano::Roped { .. } => true,
            _ => false,
        };
        let runs = if roped { dt / 1.0 } else { -dt / 0.5 };
        self.rope = (self.rope + runs).clamp(0.0, 1.0);
        match self.piano {
            Piano::Hangs => {
                let k = 1.0 - (-7.0 * dt).exp();
                self.piano_at = Pose3::new(
                    self.piano_at.position.lerp(hover.position, k),
                    self.piano_at.rotation.slerp(hover.rotation, k),
                );
                if film && own {
                    self.piano = Piano::Beat(0.0);
                    acts.cue("hotel-piano-colour", place, 1.0);
                }
            }
            Piano::Beat(t) => {
                // One corner goes first.
                let k = (t / BEAT).clamp(0.0, 1.0);
                let lurch = 0.16 * smooth(k * 2.4) + 0.05 * (k * 30.0).sin() * k;
                let to = Pose3::new(PERCH - Vec3::Y * lurch, turned(Vec3::ZERO));
                self.piano_at = Pose3::new(
                    self.piano_at
                        .position
                        .lerp(to.position, (dt * 9.0).min(1.0)),
                    self.piano_at
                        .rotation
                        .slerp(to.rotation, (dt * 9.0).min(1.0)),
                );
                self.piano = if t >= BEAT {
                    acts.cue("hotel-piano-falls", PERCH, 1.0);
                    let end = self.way();
                    self.pulled = None;
                    Piano::Falls { t: 0.0, end }
                } else {
                    Piano::Beat(t + dt)
                };
            }
            Piano::Falls { t, end } => self.tumble(dt, t, end, acts),
            Piano::Rests { t, end } => {
                let there = self.path(end).at(f32::MAX);
                let mut pose = Pose3::new(there.at, there.turn);
                if end == End::Band && t > 0.9 && t < 5.2 {
                    // Two bars of a waltz, on its feet: one, two, three.
                    let beat = (t - 0.9) / 0.62;
                    let bounce = (beat.fract() * std::f32::consts::PI).sin();
                    let first = (beat as u32).is_multiple_of(3);
                    pose.position.y += bounce * if first { 0.055 } else { 0.022 };
                    let was = ((t - dt - 0.9) / 0.62).floor();
                    if beat.floor() > was {
                        acts.cue("hotel-waltz", pose.position, 0.8);
                    }
                }
                self.piano_at = pose;
                self.piano = if t > Self::rests(end) {
                    acts.cue("hotel-piano-sigh", pose.position, 0.6);
                    acts.cue("hotel-hoist", pose.position, 0.9);
                    Piano::Returns { t: 0.0, from: pose }
                } else {
                    Piano::Rests { t: t + dt, end }
                };
            }
            Piano::Returns { t, from } => {
                let long = 5.0;
                let k = smooth(t / long);
                // Out through the open front first, then up over the well.
                let front = from.position.with_z(-2.6);
                let out = from.position.lerp(front, smooth(k * 2.6));
                let at = out.lerp(PERCH, smooth((k - 0.22) / 0.78));
                let turn = from.rotation.slerp(Self::hung(0.0).rotation, k);
                self.piano_at = Pose3::new(at, turn);
                self.piano = if t >= long {
                    Piano::Roped { t: 0.0 }
                } else {
                    Piano::Returns { t: t + dt, from }
                };
            }
            Piano::Roped { t } => {
                self.piano_at = Self::hung(t);
                self.piano = if !own {
                    // Somebody took its colour, and with it goes its weight.
                    Piano::Hangs
                } else if film && self.pulled.is_some_and(|since| since > SLIPS) {
                    acts.cue("hotel-piano-groan", PERCH, 1.0);
                    Piano::Beat(0.0)
                } else {
                    Piano::Roped { t: t + dt }
                };
            }
            Piano::Landed => {
                let there = self.path(End::Safe).at(f32::MAX);
                self.piano_at = Pose3::new(there.at, there.turn);
                acts.drives.push((PIANO, Drive::To(self.piano_at)));
            }
        }
    }

    /// Seconds it stays where it should not be.
    const fn rests(end: End) -> f32 {
        match end {
            End::Bed => 3.0,
            End::Cloud => 3.6,
            _ => 6.4,
        }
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

    pub(super) fn tumble(&mut self, dt: f32, t: f32, end: End, acts: &mut Acts) {
        let now = t + dt;
        let there = self.path(end).at(now);
        self.piano_at = Pose3::new(there.at, there.turn);
        self.draught(dt, there.at, there.speed);
        let struck: Vec<_> = self.path(end).hits(t, now).collect();
        for (hit, at) in struck {
            let (name, strength) = match hit {
                Hit::Crash => ("hotel-piano-crash", 1.0),
                Hit::Knock => ("hotel-piano-knock", 0.6),
                Hit::Soft => ("hotel-piano-springs", 0.35),
                Hit::No => continue,
            };
            self.strike(at.at + at.lean * 0.5, at.lean, strength, true);
            acts.cue(name, at.at, 1.0);
            if end == End::Safe && at.at.y < 4.0 {
                acts.step(STEP_PIANO);
                self.sprung = true;
            }
        }
        self.piano = if now < self.path(end).seconds() {
            Piano::Falls { t: now, end }
        } else if end == End::Safe {
            Piano::Landed
        } else {
            self.dropped = true;
            acts.toast = Some(match end {
                End::Bed => "Door 1 is a bed, and it was taken",
                End::Cloud => "Door 2 leads out. The harp was in tune until now",
                _ => "Door 3 is a stage. It plays a waltz",
            });
            Piano::Rests { t: 0.0, end }
        };
    }
}
