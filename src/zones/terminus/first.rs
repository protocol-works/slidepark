//! The first visit: what the tram has caught comes down on its pole, and with it on the air is water. In the
//! water a ring rises, and hung on the chain of the basket over the first slide it lifts that.

use relic::prelude::*;

use super::state::{
    FALLS, GIVES, HOOK, LIFTED, LIFTS, Leaf, Pole, RING, ROPE, Terminus, ease, sway,
};
use super::{jelly, plan};
use crate::interact::film::{Acts, Drive, Facts};

/// The first part of it is a tug at the chain that comes to nothing.
const TUGS: f32 = 0.16;

/// Seconds from one knock of the knot against the tram to the next.
const KNOCKS: f32 = 7.39;

impl Terminus {
    /// Which way the tip of the pole is from its foot, and how far.
    pub fn tip(&self) -> Vec3 {
        let (up, down) = (plan::CAUGHT - plan::POLE, plan::DOWN - plan::POLE);
        let t = match self.pole {
            Pole::Up => return plan::CAUGHT + sway(self.time) * 0.05,
            Pole::Falls(t) => t,
            Pole::Gives(_) | Pole::Bare => FALLS + 9.0,
        };
        // It drops, catches on its spring and dies down.
        let k = if t < 0.9 {
            (t / 0.9) * (t / 0.9)
        } else {
            1.0 - 0.13 * (-(t - 0.9) * 2.6).exp() * ((t - 0.9) * 7.0).sin()
        };
        let turn = Quat::from_rotation_arc(up.normalize(), down.normalize());
        let way = Quat::IDENTITY.slerp(turn, k.min(1.0)) * up.normalize();
        let over = if k > 1.0 { (k - 1.0) * 2.0 } else { 0.0 };
        let long = up.length() + (down.length() - up.length()) * k.min(1.0);
        plan::POLE + way * long - Vec3::Y * over
    }

    /// Where the diamond is, if it is not in the goggles yet.
    pub fn diamond(&self) -> Option<Vec3> {
        let hangs = self.tip() - Vec3::Y * 0.12;
        match self.pole {
            Pole::Up | Pole::Falls(_) => Some(hangs),
            Pole::Gives(t) => Some(hangs.lerp(self.eye, ease(t / GIVES))),
            Pole::Bare => None,
        }
    }

    /// How far the ring has lifted the basket: it tugs, gives, and then it goes up.
    fn risen(&self) -> f32 {
        let t = match self.basket {
            Leaf::Opens(t) => t / LIFTS,
            Leaf::Shut => return 0.0,
            Leaf::Open => return 1.0,
        };
        let tug = 0.05 * (t / TUGS * std::f32::consts::PI).sin();
        if t < TUGS {
            tug
        } else {
            ease((t - TUGS) / (1.0 - TUGS))
        }
    }

    /// The turn of the basket about its hinge.
    pub fn lifted(&self) -> f32 {
        self.risen() * 2.05
    }

    /// The edge of the basket the chain is made fast to, and which way the chain goes from there.
    pub fn chain(&self) -> (Vec3, Vec3) {
        let through = plan::THROUGH[0];
        let across = through.cross(Vec3::Y);
        let hinge = plan::hinge();
        let turn = Quat::from_axis_angle(across, -self.lifted());
        let edge = hinge + turn * (plan::rim() - hinge);
        let k = self.risen();
        let swing = 0.05 * (self.time * 0.9).sin() * (1.0 - k);
        let angle = std::f32::consts::PI * ease(k * 1.25) + swing;
        // Down, out over the round, and up.
        let way = Vec3::NEG_Y * angle.cos() - through * angle.sin();
        (edge, way)
    }

    /// The first visit: up there something glints, and the way on is as high.
    pub fn first(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        match &mut self.pole {
            Pole::Up => {
                if facts.is_done(ROPE) {
                    self.pole = Pole::Falls(0.0);
                    acts.cue("terminus-pole", plan::POLE, 0.9);
                } else if self.time % KNOCKS < dt {
                    acts.cue("terminus-knock", plan::KNOT, 0.8);
                }
            }
            Pole::Falls(t) => {
                *t += dt;
                let t = *t;
                if let (true, Some(_)) = (t > FALLS, facts.feet) {
                    let to = self.tip() - facts.eye;
                    let looks = to.normalize_or(facts.look).dot(facts.look);
                    if to.length() < 0.8 || (to.length() < 2.4 && looks > 0.94) {
                        self.pole = Pole::Gives(0.0);
                    }
                }
            }
            Pole::Gives(t) => {
                *t += dt;
                if *t >= GIVES {
                    self.pole = Pole::Bare;
                    acts.cue("terminus-diamond", facts.eye, 0.8);
                    acts.diamond = true;
                }
            }
            Pole::Bare => {}
        }
        for (k, since) in self.touched.iter_mut().enumerate() {
            *since += dt;
            if self.beside && *since > jelly::AGAIN && jelly::meets(k, facts.eye, self.time) {
                *since = 0.0;
                // Each has a note of its own.
                let note = [
                    "terminus-jelly-low",
                    "terminus-jelly-mid",
                    "terminus-jelly-high",
                    "terminus-jelly-low",
                    "terminus-jelly-high",
                    "terminus-jelly-mid",
                ][k];
                acts.cue(note, jelly::at(k, self.time).0, 0.7);
            }
        }
        if self.basket == Leaf::Shut && facts.cradled.get(HOOK).is_some_and(Option::is_some) {
            if self.dry {
                acts.objective = Some("The ring still hangs as if it were dry");
            } else {
                self.basket = Leaf::Opens(0.0);
                acts.drives.push((RING, Drive::Away));
                acts.cue("terminus-basket", plan::hook(), 0.8);
            }
        }
        self.basket.step(dt, LIFTS);
        if self.basket == Leaf::Open {
            acts.step(LIFTED);
        }
    }
}
