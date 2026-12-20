//! What is heard in the plant room under the Deep End: today it drips from the pipes, and something
//! large goes by in the water outside the window.

use relic::prelude::Vec3;

use super::super::cue::{Cue, Sound};
use super::super::observe::Snapshot;
use super::{Director, passes};
use crate::goggles::Viewer;

/// How far down the feet have to be: from the second flight of its stairs on.
const BELOW: f32 = -0.7;
/// How far from the middle of the hall its wall to the pool is.
const WALL: f32 = 3.2;
/// The window, and when the turtle is before it: seconds that somebody has been in here without the
/// goggles, and from one round to the next (`FIRST` and `ROUND` in the Deep End's `turtle`).
const WINDOW: Vec3 = Vec3::new(3.2, -0.93, -1.4);
const COMES: (f32, f32) = (12.4, 34.0);
/// Where it drips: seconds by the same clock, seconds from one drop to the next, and where.
const DRIPS: [(f32, f32, Vec3); 3] = [
    (1.7, 5.9, Vec3::new(6.6, -2.5, 3.0)),
    (3.8, 8.3, Vec3::new(5.1, -2.5, -3.4)),
    (6.1, 13.1, Vec3::new(4.0, -2.5, 1.2)),
];

/// The pump, which runs in 1988 (`PUMP` in the Deep End's `works`), and the wireless on the bench,
/// which somebody has left on.
const PUMP: Vec3 = Vec3::new(6.76, -2.1, 1.75);
const WIRELESS: Vec3 = Vec3::new(3.95, -1.5, 4.05);

/// Whether the player of `snap` stands in it.
fn below(snap: &Snapshot) -> bool {
    snap.zone_name == "deep-end" && snap.feet.y < BELOW && snap.feet.x > WALL
}

impl Director {
    /// What runs in the plant room: the pump then, the wireless now.
    pub(super) fn plant_runs(&mut self, snap: &Snapshot) {
        if !below(snap) {
            return;
        }
        let (gain, rate, at) = match snap.viewer {
            Viewer::Then => (0.55, 0.78, PUMP),
            _ => (0.16, 1.45, WIRELESS),
        };
        if let Some(level) = self.mix.loop_mut(Sound::LoopHum) {
            level.gain = gain;
            level.rate = rate;
            level.at = Some(at);
        }
    }

    /// What goes on in the plant room while the player is in there.
    pub(super) fn plant(&mut self, prev: &Snapshot, snap: &Snapshot) {
        if !below(snap) {
            self.below_for = 0.0;
            return;
        }
        if snap.viewer == Viewer::Then {
            return;
        }
        let was = self.below_for;
        self.below_for += (snap.time - prev.time).max(0.0);
        let now = self.below_for;
        let due = |from: f32, every: f32| passes(was, now, from, every);
        // It swims as long as there is water.
        if !snap.solved && due(COMES.0, COMES.1) {
            let cue = Cue::at(Sound::WashPast, WINDOW).with_gain(0.55);
            self.mix.push(cue.with_rate(1.25));
        }
        for (from, every, at) in DRIPS {
            if due(from, every) {
                let cue = Cue::at(Sound::Drip, at).with_gain(0.45);
                let variant = self.vary.variant(2);
                self.mix
                    .push(cue.with_rate(self.vary.rate(0.12)).with_variant(variant));
            }
        }
    }
}
