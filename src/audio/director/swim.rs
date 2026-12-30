//! Somebody who swims: a stroke now and then, for as long as they get anywhere.

use super::super::cue::{Cue, Sound};
use super::super::observe::{Snapshot, Where};
use super::Director;

/// Seconds from one stroke to the next, and how fast somebody has to be for it to be one.
const EVERY: f32 = 1.3;
const MOVES: f32 = 0.7;

impl Director {
    /// The strokes of whoever swims.
    pub(super) fn swim(&mut self, prev: &Snapshot, snap: &Snapshot, dt: f32) {
        let swims = snap.swims && prev.swims && matches!(snap.place, Where::Walk { .. });
        if !swims || snap.velocity.length() < MOVES {
            // The next comes soon after setting off.
            self.stroke = EVERY * 0.3;
            return;
        }
        self.stroke -= dt;
        if self.stroke <= 0.0 {
            self.stroke += EVERY;
            let gain = 0.19 * self.vary.rate(0.15);
            let rate = 1.6 * self.vary.rate(0.06);
            self.mix
                .push(Cue::head(Sound::Slosh).with_gain(gain).with_rate(rate));
        }
    }
}
