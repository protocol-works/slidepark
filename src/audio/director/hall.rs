//! What is heard in the Landing Hall by itself: a tube that will not stay lit, somebody on their
//! way to the basin, and what the surface in the air does at each of the four visits.

use relic::prelude::Vec3;

use super::super::answers::{self, FLICKER};
use super::super::cue::{Cue, Sound};
use super::super::observe::Snapshot;
use super::super::zones;
use super::{Director, passes, snap_count};
use crate::goggles::Viewer;
use crate::zones::{Footfall, Tread};

/// The visits at which the hall is full to over the player's head, and at which it has run dry.
const FULL: usize = 2;
const DRY: usize = 3;
/// Where it drips then: seconds into its turn, seconds from one drop to the next, and where.
const DRIPS: [(f32, f32, Vec3); 4] = [
    (1.3, 5.3, Vec3::new(-7.4, 0.0, 1.3)),
    (2.9, 7.1, Vec3::new(2.3, 0.0, -0.6)),
    (4.4, 8.9, Vec3::new(-1.6, 0.0, 5.6)),
    (0.6, 11.3, Vec3::new(9.0, 0.0, 2.85)),
];

impl Director {
    /// What goes on in the hall whatever the player does.
    pub(super) fn hall(&mut self, prev: &Snapshot, snap: &Snapshot) {
        let due = |from: f32, every: f32| passes(prev.time, snap.time, from, every);
        let (from, every, at) = FLICKER;
        if due(from, every) {
            let cue = Cue::at(Sound::TubeCatch, at).with_gain(0.4);
            self.mix.push(cue.with_variant(self.vary.variant(2)));
        }
        if snap.pick == Some(DRY) && snap.viewer != Viewer::Then {
            for (from, every, at) in DRIPS {
                if due(from, every) {
                    let cue = Cue::at(Sound::Drip, at).with_gain(0.5);
                    self.mix.push(cue.with_rate(self.vary.rate(0.12)));
                }
            }
        }
    }

    /// Loose thing `index` goes up in the full hall, and meets the surface from below.
    pub(super) fn bumps(&mut self, snap: &Snapshot, index: usize, was: Vec3, now: Vec3) {
        let under = snap.items[index].filter(|item| item.at.y > 1.6);
        let Some(item) = under.filter(|_| snap.pick == Some(FULL) && was.y > 0.3 && now.y < 0.12)
        else {
            return;
        };
        self.item_quiet[index] = 2.5;
        // What goes up together is heard as one.
        if self.mix.cues.iter().any(|c| c.sound == Sound::SplashSmall) {
            return;
        }
        let cue = Cue::at(zones::impact(item.name), item.at);
        self.mix.push(cue.with_gain(0.22).with_rate(0.8));
        self.mix.push(
            Cue::at(Sound::SplashSmall, item.at)
                .with_gain(0.3)
                .with_rate(self.vary.rate(0.08) * 0.8)
                .with_variant(self.vary.variant(2)),
        );
    }

    /// The bucket on castors at `at` is pushed: it was slow a moment ago and now runs.
    pub(super) fn rolls_off(&mut self, time: f32, at: Vec3, was: Vec3, now: Vec3) {
        const RUNS: f32 = 0.5;
        let (was, now) = (was.with_y(0.0).length(), now.with_y(0.0).length());
        if was < RUNS && now >= RUNS && time >= self.rolling {
            self.rolling = time + 2.0;
            let cue = Cue::at(Sound::Castors, at).with_gain((now / 2.5).clamp(0.3, 0.8));
            self.mix.push(cue.with_rate(self.vary.rate(0.06)));
        }
    }

    /// Somebody has come in by the staff door of the hall, and walks to the basin.
    pub(super) fn visit(&mut self, now: f32) {
        for k in 0..self.footfalls.len() {
            let Footfall { after, at, on } = self.footfalls[k];
            self.visitor = now + after;
            let (sound, gain) = match on {
                Tread::Floor => (Sound::StepBare, 0.8),
                Tread::Water => (Sound::StepWater, 0.9),
                Tread::Slide => {
                    for t in answers::CLIMBED {
                        let cue = Cue::at(t.sound, at).with_gain(t.gain).with_rate(t.rate);
                        self.schedule(now + after + t.delay, cue);
                    }
                    continue;
                }
            };
            let cue = Cue::at(sound, at)
                .with_gain(gain)
                .with_rate(self.vary.rate(0.05))
                .with_variant(self.vary.variant(snap_count(sound)));
            self.schedule(now + after, cue);
        }
    }
}
