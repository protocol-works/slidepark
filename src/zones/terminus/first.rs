//! The first visit: what the tram has caught comes down on its pole, and with it on the air is water. In the
//! water a ring rises, and hung on the chain of the basket over the first slide it lifts that.

use relic::prelude::*;

use super::state::{
    BALL, FALLS, GIVES, LIFTED, LIFTS, Leaf, PULL, Pole, RING, ROPE, Terminus, ease, sway,
};
use super::{jelly, plan};
use crate::interact::film::{Acts, Drive, Facts};

/// The first seconds of it are two tugs at the chain that come to nothing: whoever has hung the ring there sees it pull
/// before it goes up.
const TUGS: f32 = 1.5;

/// Seconds from one time the swell lifts the basket to the next, how long it takes, and how far it gets.
const STIRS: (f32, f32, f32) = (4.7, 1.7, 0.034);

/// Seconds the pole takes to drop: long enough to be seen on its way.
const DROPS: f32 = 1.15;

/// Seconds from one knock of the knot against the tram to the next.
const KNOCKS: f32 = 7.39;

impl Terminus {
    /// Which way the tip of the pole is from its foot, and how far.
    pub fn tip(&self) -> Vec3 {
        let (up, down) = (plan::CAUGHT - plan::POLE, plan::DOWN - plan::POLE);
        let (t, blows) = match self.pole {
            Pole::Up => (0.0, 1.0),
            Pole::Falls(t) => (t, 1.0 - ease(t * 2.0)),
            Pole::Gives(_) | Pole::Bare => (FALLS + 9.0, 0.0),
        };
        // It drops, catches on its spring and dies down.
        let k = if t < DROPS {
            (t / DROPS) * (t / DROPS)
        } else {
            1.0 - 0.13 * (-(t - DROPS) * 2.6).exp() * ((t - DROPS) * 7.0).sin()
        };
        // It gives to whoever pulls at its rope.
        let k = k.max(self.tug.gives());
        let turn = Quat::from_rotation_arc(up.normalize(), down.normalize());
        let way = Quat::IDENTITY.slerp(turn, k.min(1.0)) * up.normalize();
        let over = if k > 1.0 { (k - 1.0) * 2.0 } else { 0.0 };
        let long = up.length() + (down.length() - up.length()) * k.min(1.0);
        plan::POLE + way * long - Vec3::Y * over + sway(self.time) * (0.05 * blows)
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

    /// How far the ring has lifted the basket: it tugs, gives, and then it goes up. In the sea the basket itself
    /// lifts by a hand's breadth now and then, and falls back: one sees that it could.
    fn risen(&self) -> f32 {
        let t = match self.basket {
            Leaf::Opens(t) => t,
            Leaf::Shut => return self.stirs(),
            Leaf::Open => return 1.0,
        };
        if t < TUGS {
            let tug = 0.05 * (t / TUGS * std::f32::consts::TAU).sin().abs();
            // From wherever it was when the ring caught it.
            tug.max(self.stirs() * (1.0 - t / TUGS))
        } else {
            ease((t - TUGS) / (LIFTS - TUGS))
        }
    }

    /// Whether the ring in somebody's hands wants to go up.
    pub fn pulls(&self) -> bool {
        self.carried.is_some() && self.beside
    }

    /// How far the swell lifts the shut basket now.
    fn stirs(&self) -> f32 {
        let t = (self.time / STIRS.0).fract() * STIRS.0 / STIRS.1;
        if self.lit > 0 || !self.beside || t > 1.0 {
            return 0.0;
        }
        // Slowly up, and down by its own weight.
        STIRS.2 * ease(t / 0.7) * (1.0 - ease((t - 0.7) / 0.3)) * ease(self.since)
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
        let hand = facts.working == Some(PULL) && self.pole == Pole::Up;
        if self.tug.step(dt, hand) {
            // The star jerks, and something up there rattles.
            acts.cue("terminus-knock", plan::KNOT, 1.0);
            acts.cue("terminus-strain", plan::POLE, 0.5);
        }
        match &mut self.pole {
            Pole::Up => {
                if self.tug.done() {
                    acts.step(ROPE);
                }
                if facts.is_done(ROPE) || self.tug.done() {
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
        self.lends(dt, facts, acts);
        self.floats(dt, facts, acts);
        self.lofts(dt, acts);
        self.pulled |= self.held[RING] && self.pulls();
        if let (Leaf::Shut, Some(lifts)) = (self.basket, self.catches(facts)) {
            self.basket = Leaf::Opens(0.0);
            self.by_ball = lifts == BALL;
            acts.drives.push((lifts, Drive::Away));
            acts.cue("terminus-strain", plan::hook(), 0.9);
        }
        if let Leaf::Opens(t) = self.basket
            && (TUGS..TUGS + dt).contains(&t)
        {
            // From where it opens: that makes somebody look up.
            acts.cue("terminus-basket", plan::hinge(), 1.0);
        }
        self.basket.step(dt, LIFTS);
        if self.basket == Leaf::Open {
            acts.step(LIFTED);
        }
    }

    /// Whoever has floated up off the setts for the first time is told how to get down again.
    fn lofts(&mut self, dt: f32, acts: &mut Acts) {
        const HIGH: f32 = 1.3;
        const TELLS: f32 = 1.6;
        let up = self.beside && self.feet.is_some_and(|feet| feet.y > HIGH);
        self.aloft = match self.aloft {
            Some(t) if up && t > TELLS => {
                acts.toast = Some("You are afloat. Do nothing, and you sink");
                None
            }
            Some(t) if up => Some(t + dt),
            Some(_) => Some(0.0),
            None => None,
        };
    }
}
