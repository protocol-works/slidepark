//! What the can of colour gives away before it is poured: a drop falls off its rim now and then,
//! and where it falls a flower opens, on the model and as high as a house outside.

use std::f32::consts::PI;

use relic::prelude::*;

use super::ground;
use super::loose::CAN;
use super::scale::{TABLE_MAX, TABLE_MIN, outside};
use super::state::Stage;
use crate::interact::film::{Acts, Facts, Leak, Year};

/// Drops there are at most; the first flower goes when one more is wanted.
pub const DRIPS: usize = 5;
/// Seconds between two of them, and what they fall with.
const EVERY: f32 = 1.5;
const G: f32 = 3.4;

/// One drop and the flower it becomes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Drip {
    /// Where it falls to on the table, and from how high.
    at: Vec3,
    high: f32,
    /// Seconds since it let go; there is none while it is `0.0`.
    age: f32,
}

impl Drip {
    fn falls(self) -> f32 {
        (2.0 * self.high / G).sqrt()
    }
}

/// All of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drips {
    drips: [Drip; DRIPS],
    next: usize,
    wait: f32,
}

impl Drips {
    /// One tick.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts, stage: &Stage) {
        for drip in self.drips.iter_mut().filter(|d| d.age > 0.0) {
            let (was, lands) = (drip.age, drip.falls());
            drip.age += dt;
            if was < lands && drip.age >= lands {
                acts.cue("drop-falls", stage.rocked.place(drip.at), 0.4);
                acts.cue("giant-flower", outside(drip.at), 0.6);
            }
        }
        // It keeps its colour, and so does the giant one.
        if facts.year == Year::Film && stage.bloom < 1.0 {
            for drip in self.drips.iter().filter(|d| d.age > d.falls()) {
                let at = stage.rocked.place(drip.at) + Vec3::Y * 0.05;
                acts.leaks.push(Leak::new(at, 0.13));
                acts.leaks.push(Leak::new(outside(at), 2.6));
            }
        }
        self.wait = (self.wait - dt).max(0.0);
        let full = stage.pours == 0.0 && facts.year == Year::Film;
        if full && facts.holds(CAN) && self.wait == 0.0 {
            // Off its rim, on another side every time.
            let side = Quat::from_rotation_y(self.next as f32 * 2.4 + 0.6) * Vec3::X * 0.14;
            let from = (stage.rocked).back(stage.items[CAN].0.position + side + Vec3::Y * 0.06);
            self.fall(from);
        }
    }

    /// Lets a drop fall from `from`, a point over the table; none falls beside it.
    pub fn fall(&mut self, from: Vec3) {
        let at = Vec2::new(from.x, from.z);
        let rim = Vec2::splat(0.05);
        if at.cmplt(TABLE_MIN + rim).any() || at.cmpgt(TABLE_MAX - rim).any() {
            return;
        }
        let at = ground::on(at);
        if from.y < at.y - 0.2 {
            return;
        }
        self.wait = EVERY;
        self.drips[self.next] = Drip {
            at,
            high: (from.y - at.y).max(0.02),
            age: 1e-3,
        };
        self.next = (self.next + 1) % DRIPS;
    }

    /// Whether a drop is in the air, and whether any flower has come of one.
    pub fn falling(&self) -> bool {
        self.drips.iter().any(|d| d.age > 0.0 && d.age < d.falls())
    }

    /// See [`Self::falling`].
    pub fn opened(&self) -> bool {
        self.drips.iter().any(|d| d.age > 0.0)
    }

    /// Where drop `k` is in the frame of the table, if it is still falling.
    pub fn drop(&self, k: usize) -> Mat4 {
        let Some(drip) = (self.drips.get(k)).filter(|d| d.age > 0.0 && d.age < d.falls()) else {
            return Mat4::from_scale(Vec3::ZERO);
        };
        let y = drip.high - 0.5 * G * drip.age * drip.age;
        Mat4::from_scale_rotation_translation(
            Vec3::new(0.007, 0.011, 0.007),
            Quat::IDENTITY,
            drip.at + Vec3::Y * y,
        )
    }

    /// The flower of drop `k`.
    pub fn flower(&self, k: usize) -> Mat4 {
        let Some(drip) = (self.drips.get(k)).filter(|d| d.age > 0.0) else {
            return Mat4::from_scale(Vec3::ZERO);
        };
        let grown = ((drip.age - drip.falls()) / 1.1).clamp(0.0, 1.0);
        let up = grown * (1.0 + 0.5 * (grown * PI).sin());
        Mat4::from_scale_rotation_translation(
            Vec3::splat(0.085 * up),
            Quat::from_rotation_y(k as f32 * 2.4) * Quat::from_rotation_x(0.3),
            drip.at,
        )
    }
}
