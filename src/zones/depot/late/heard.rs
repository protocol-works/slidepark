//! What one hears of the last evening of August 1988: the two tunes, a shed that is let go of piece by piece, and the
//! car that drives out of it over the town.

use relic::prelude::*;

use super::super::{EAVES, HALF_L, HALF_W};
use super::queue::LISTENER;
use super::state::{Head, Night, ease, leave};
use crate::interact::film::{Acts, Facts};
use crate::links::late::night;

/// How long a bay of the shed is: that much of it goes at a time.
const BAY: f32 = 5.0;
/// When the first bricks go, the first bay of the roof and the first pair of windows, in seconds after the car has let
/// go of its rails, and how many seconds later each of the next: as in `apart/gable.rs`, `apart/roof.rs`, `tunnel.rs`.
const BRICKS: (f32, f32) = (4.8, 0.7);
const ROOF: (f32, f32) = (7.6, 1.25);
const WINDOWS: (f32, f32) = (8.6, 0.8);
/// The notes of the windows, on the scale of the old piano.
const UP: [f32; 8] = [0.75, 0.84375, 1.0, 1.125, 1.25, 1.5, 1.6875, 2.0];
/// How loud the chord gets, and in how many seconds.
const CHORD: (f32, f32) = (0.5, 20.0);
/// In how many seconds both tunes go once it has begun.
const HUSHED: f32 = 6.0;

/// How loud the chord is: it comes with the night, and is gone by the time the ride takes over.
fn chord(risen: f32, drives: f32) -> f32 {
    CHORD.0 * ease(risen / CHORD.1) * (1.0 - ease(drives / leave::THERE))
}

/// The motor of the car `drives` seconds after it set out, as loud and as fast as that of a ride.
fn motor(drives: f32) -> (f32, f32) {
    let k = (leave::speed(drives) / night::FASTEST).clamp(0.0, 1.0);
    ((0.2 + 0.6 * k) * ease(drives / 1.6), 0.7 + 0.4 * k)
}

impl Night {
    /// One tick of all that, in 1988.
    pub(super) fn heard(&self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let (risen, drives) = (self.risen(), self.drives());
        let still = 1.0 - ease(risen / HUSHED);
        if self.music.plays() {
            acts.keep(
                "depot-boombox",
                super::booth::BOX + Vec3::Y * 0.2,
                0.9 * still,
                1.0,
            );
        } else if let Head::Worn(_) = self.heads[0] {
            // The same tune out of the headphones, quiet and thin, as others hear it.
            let who = self.queue.all[LISTENER].head() + self.carried(LISTENER);
            acts.keep("depot-walkman", who, 0.5 * still, 1.0);
        } else {
            // And before that out of the end of the lead, which is in the air over a collar.
            let end = self.queue.all[LISTENER].head();
            acts.keep("depot-walkman", end, 0.4 * still, 1.0);
        }
        if risen <= 0.0 {
            return;
        }
        // The air of the shed goes with the shed.
        acts.keep(
            "late-hush",
            facts.eye,
            0.8 * ease(risen / 20.0) + 0.2 * ease(drives / 6.0),
            1.0,
        );
        acts.keep("late-glass", facts.eye, chord(risen, drives), 1.0);
        let passes = |now: f32, at: f32| now - dt < at && at <= now;
        let goes = |(from, next): (f32, f32), k: usize| passes(risen, from + next * k as f32);
        let along = |k: usize| BAY * (k as f32 + 0.5) - HALF_L;
        let side = |k: usize| if k.is_multiple_of(2) { -1.0 } else { 1.0 };
        for k in 0..4 {
            if goes(BRICKS, k) {
                let at = Vec3::new(side(k) * (1.5 + k as f32), 3.0 + k as f32, -HALF_L);
                acts.note("late-part", at, 0.15, [1.6, 1.85, 1.7, 2.0][k]);
            }
        }
        for (k, up) in UP.into_iter().enumerate() {
            if goes(ROOF, k) {
                acts.note(
                    "late-part",
                    Vec3::new(0.0, EAVES + 1.5, along(k)),
                    0.25,
                    0.6,
                );
            }
            if goes(WINDOWS, k) {
                acts.note(
                    "late-note",
                    Vec3::new(side(k) * HALF_W, 3.6, along(k)),
                    0.3,
                    up,
                );
            }
        }
        if drives > 0.0 {
            let (gain, rate) = motor(drives);
            acts.keep("late-motor", facts.eye, gain, rate);
            if passes(drives, 0.5) {
                acts.note("late-wash", facts.eye - Vec3::Y * 5.0, 0.35, 0.6);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ride takes over from a room in which there is only the motor, as loud and as fast as its own.
    #[test]
    fn nothing_jumps_where_the_ride_takes_over() {
        assert!(chord(40.0, leave::THERE) < 1e-6);
        let k = (night::pace() / night::FASTEST).clamp(0.0, 1.0);
        let (gain, rate) = motor(leave::THERE);
        assert!(
            (gain - (0.2 + 0.6 * k)).abs() < 0.08,
            "{gain} and then {}",
            0.2 + 0.6 * k
        );
        assert!(
            (rate - (0.7 + 0.4 * k)).abs() < 0.05,
            "{rate} and then {}",
            0.7 + 0.4 * k
        );
        assert!((0..400).all(|t| chord(t as f32 * 0.1, 0.0) <= CHORD.0));
    }
}
