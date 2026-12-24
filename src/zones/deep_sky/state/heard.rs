//! What the Deep Sky sounds like where nobody touches anything: the sea that comes and goes, and the whale, as long as
//! she lives.

use std::f32::consts::TAU;

use super::Sky;
use crate::interact::film::Acts;
use crate::zones::whale::body;

/// How loud and how high she hums once in every stroke of her tail, and the water at the other end of the stroke.
const HUMS: (f32, f32) = (0.35, 0.9);
const WASHES: (f32, f32) = (0.2, 0.6);

impl Sky {
    /// Says what is heard; `crossed` is whether the night has just become the sea or the sea the night, and `phase` where
    /// her stroke was a tick ago.
    pub(super) fn heard(&self, crossed: bool, phase: f32, acts: &mut Acts) {
        if crossed {
            let (name, gain) = if self.wet {
                ("late-under", 0.25)
            } else {
                ("late-out", 0.15)
            };
            acts.note(name, self.eye, gain, 1.0);
        }
        // Drawn in stars she makes no sound.
        if !self.alive() && self.show.galaxy() < 1.0 {
            return;
        }
        let passes =
            |at: f32| ((phase - at) / TAU).floor() < ((self.stroke.phase - at) / TAU).floor();
        let hull = self.hull();
        if passes(0.0) {
            acts.note("late-hum", hull.place(body::skin(0.2, 0.0)), HUMS.0, HUMS.1);
        }
        if passes(TAU * 0.5) {
            acts.note(
                "late-wash",
                hull.place(body::skin(0.9, 0.0)),
                WASHES.0,
                WASHES.1,
            );
        }
    }
}
