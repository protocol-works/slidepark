//! The piano: how it hangs, how it falls, what it does where it lands, and how it floats back.

use relic::prelude::*;

use super::super::fall::{End, Hit, smooth, turned};
use super::super::plan::PERCH;
use super::{BEAT, Hotel, PIANO, Piano, SMALL, STEP_PIANO, lone_key};
use crate::interact::film::{Acts, Drive, Facts, Leak, Year};
use crate::interact::spec::Pose3;

impl Hotel {
    /// The piano.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let own = facts.tints.get(PIANO).is_some_and(|tint| tint.colour);
        // Colour near it gives it a little of its weight: it sags, and it groans.
        let near = (0..SMALL).fold(0.0_f32, |most, index| {
            let at = facts.items.get(index).map(|item| item.pose.position);
            let near = at.filter(|_| facts.coloured(index)).map_or(0.0, |at| {
                1.0 - ((at.distance(PERCH) - 1.0) / 1.6).clamp(0.0, 1.0)
            });
            most.max(near)
        });
        let was = self.sinks;
        self.sinks += (near - self.sinks) * (1.0 - (-3.0 * dt).exp());
        if film && was < 0.5 && self.sinks >= 0.5 && self.piano == Piano::Hangs {
            acts.cue("hotel-piano-groan", PERCH, 0.7);
        }
        let key = lone_key(self.time);
        if film && self.piano == Piano::Hangs && key > 0.5 && lone_key(self.time - dt) <= 0.5 {
            acts.cue("hotel-piano-note", PERCH, 0.6);
        }
        let bob = (self.time * 0.8).sin() * 0.035;
        let sway = Vec3::new(
            (self.time * 0.31).sin() * 3.0,
            (self.time * 0.23 + 1.0).sin() * 4.0,
            (self.time * 0.41).sin() * 2.0,
        );
        let hover = Pose3::new(
            PERCH + Vec3::Y * (bob - 0.09 * key - 0.22 * self.sinks),
            turned(sway * (1.0 - self.sinks * 0.6)),
        );
        self.drains = (self.drains - dt / 1.1).max(0.0);
        if self.drains > 0.0 {
            let leak = Leak::new(self.piano_at.position, 2.4).with_strength(self.drains);
            acts.leaks.push(leak);
        }
        match self.piano {
            Piano::Hangs => {
                self.piano_at = hover;
                if film && own {
                    self.piano = Piano::Beat(0.0);
                    acts.cue("hotel-piano-colour", PERCH, 1.0);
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
                let most = match end {
                    End::Bed => 3.0,
                    End::Cloud => 3.6,
                    _ => 6.4,
                };
                self.piano = if t > most {
                    // It turns grey, which is to say light.
                    self.drains = 1.0;
                    acts.drives.push((PIANO, Drive::Away));
                    let away = Pose3::new(Vec3::Y * -1000.0, Quat::IDENTITY);
                    acts.drives.push((PIANO, Drive::To(away)));
                    acts.drives.push((PIANO, Drive::Free(Vec3::ZERO)));
                    acts.cue("hotel-piano-sigh", pose.position, 0.8);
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
                let at = out.lerp(hover.position, smooth((k - 0.22) / 0.78));
                let turn = from.rotation.slerp(hover.rotation, k);
                self.piano_at = Pose3::new(at, turn);
                self.piano = if t >= long {
                    Piano::Hangs
                } else {
                    Piano::Returns { t: t + dt, from }
                };
            }
            Piano::Landed => {
                let there = self.path(End::Safe).at(f32::MAX);
                self.piano_at = Pose3::new(there.at, there.turn);
                acts.drives.push((PIANO, Drive::To(self.piano_at)));
            }
        }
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
            acts.toast = Some(match end {
                End::Bed => "Door 1 is a bed, and it was taken",
                End::Cloud => "Door 2 leads out. The harp was in tune until now",
                _ => "Door 3 is a stage. It plays a waltz",
            });
            Piano::Rests { t: 0.0, end }
        };
    }
}
