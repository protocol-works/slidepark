//! What the whale is about. Mostly she swims her round. When she is called she leaves it, comes
//! down the length of the deck and lies still beside it with her pallet at the rail, until what is
//! on it has been lifted off or enough time has gone; then she goes back to her round.

use relic::prelude::*;

use super::kit::smooth;
use super::swim::{self, Moment, PALLET, PALLET_S, SPEED};
use super::way::{PARTS, Siding, TURNS_IN, Way};
use crate::interact::bearer::{Bearer, Bearing};
use crate::interact::spec::Pose3;

/// The fastest she swims when she is called, metres per second, and how gently she gathers speed
/// and slows down, per second.
const HURRY: f32 = 3.0;
const GATHERS: f32 = 0.45;
const BRAKES: f32 = 0.45;
/// Seconds she lies there with something to fetch on her, with nothing, and after it was fetched.
pub const WAITS: f32 = 75.0;
const LINGERS: f32 = 20.0;
const AFTER: f32 = 7.0;
/// How far from the berth she begins to settle, metres.
const SETTLES: f32 = 2.2;
/// How quickly she takes to the siding, leaves it, settles and stirs: the rate of a critically
/// damped spring.
const TURNS: f32 = 1.6;
const DRIFTS: f32 = 0.9;
const CALMS: f32 = 1.15;
const STIRS: f32 = 0.9;
/// Longest step, and the most she makes up for at once.
const STEP: f32 = 1.0 / 30.0;
const CATCH_UP: f32 = 60.0;
/// Where the length of pipe lies on the pallet: on two bearers, along the whale.
pub const SEAT: Vec3 = Vec3::new(0.0, 0.100 + 0.186, 0.02);

/// What she is about.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    /// Round and round.
    Round,
    /// On her way to the deck; `past` the turning at first, so that she goes round once more.
    Coming { past: bool },
    /// Beside the deck for so many more seconds.
    Lying { stays: f32 },
    /// On her way back to her round.
    Leaving,
}

/// A value on its way to another, without a jerk.
#[derive(Clone, Copy, Debug, Default)]
struct Ease {
    at: f32,
    speed: f32,
}

impl Ease {
    fn step(&mut self, to: f32, rate: f32, dt: f32) {
        self.speed += ((to - self.at) * rate * rate - 2.0 * rate * self.speed) * dt;
        self.at += self.speed * dt;
    }
}

/// The whale as she swims.
pub struct Swimmer {
    errand: Errand,
    now: Moment,
    speed: f32,
    aside: Ease,
    calm: Ease,
    /// The speed of what hangs under her, and where and how fast it hung from at the last step.
    swings: Vec3,
    hung: Option<(Vec3, Vec3)>,
    laden: bool,
    /// How far she is through an answering roll.
    greet: f32,
    seat: Pose3,
    siding: Siding,
    /// The time of the last picture, and what she has moved on since.
    drawn: f32,
    ticked: f32,
}

impl Default for Swimmer {
    fn default() -> Self {
        let now = Moment::default();
        Self {
            errand: Errand::Round,
            now,
            speed: SPEED,
            aside: Ease::default(),
            calm: Ease::default(),
            swings: Vec3::ZERO,
            hung: None,
            laden: true,
            greet: 0.0,
            seat: seat(&swim::pose(&now, 0.0)),
            siding: Siding::default(),
            drawn: 0.0,
            ticked: 0.0,
        }
    }
}

/// Where the pallet of `pose` carries the length of pipe.
fn seat(pose: &swim::Pose) -> Pose3 {
    let pallet = pose.bones[PALLET];
    let along = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + 0.03);
    Pose3::new(
        pallet.position + pallet.rotation * SEAT,
        pallet.rotation * along,
    )
}

impl Swimmer {
    /// Where she is at `time`, for a picture: moves her on by whatever time has gone that she has
    /// not been moved by, when nobody is in the hall but she can be seen. `greet` is how far she is
    /// through an answering roll, `0.0..=1.0`.
    pub fn drawn(&mut self, time: f32, greet: f32) -> (Moment, swim::Pose) {
        let missing = (time - self.drawn).max(0.0) - self.ticked;
        self.greet = greet;
        if missing > 1e-3 {
            self.go(missing.min(CATCH_UP), false);
        }
        (self.drawn, self.ticked) = (time, 0.0);
        let pose = swim::pose(&self.now, greet);
        self.seat = seat(&pose);
        (self.now, pose)
    }

    /// Where she is now.
    #[cfg(test)]
    pub fn now(&self) -> Moment {
        self.now
    }

    fn go(&mut self, dt: f32, called: bool) {
        if called {
            self.call();
        }
        let steps = (dt / STEP).ceil().max(1.0);
        for _ in 0..steps as usize {
            self.advance(dt / steps);
        }
        self.seat = seat(&swim::pose(&self.now, self.greet));
    }

    /// She has heard it.
    fn call(&mut self) {
        self.errand = match self.errand {
            Errand::Lying { stays } => Errand::Lying {
                stays: stays.max(self.patience()),
            },
            Errand::Coming { past } => Errand::Coming { past },
            Errand::Round | Errand::Leaving => {
                let left = self.siding.left(self.now.lap);
                let turn = self.siding.left(TURNS_IN);
                // Too late to turn in, unless she is on that way already.
                let past = left < turn && self.aside.at < 0.8;
                Errand::Coming { past }
            }
        };
    }

    fn patience(&self) -> f32 {
        if self.laden { WAITS } else { LINGERS }
    }

    /// One step: how she goes on from what she is about, and what she is about next.
    fn advance(&mut self, dt: f32) {
        let left = self.siding.left(self.now.lap);
        let (speed, (aside, turns), (calm, settles));
        match &mut self.errand {
            Errand::Round => {
                (speed, aside, calm) = (SPEED, 0.0, 0.0);
                (turns, settles) = (DRIFTS, STIRS);
            }
            Errand::Coming { past: true } => {
                (speed, aside, calm) = (HURRY, 0.0, 0.0);
                (turns, settles) = (DRIFTS, STIRS);
                if left > self.siding.left(TURNS_IN) {
                    self.errand = Errand::Coming { past: false };
                }
            }
            Errand::Coming { past: false } => {
                let brake = (2.0 * BRAKES * left.max(0.0)).sqrt();
                speed = HURRY.min(brake).min(left.max(0.0) / 1.2 + 0.03);
                // She takes to the siding where it is still one with her round.
                let open = self.now.lap > PARTS.1 || self.now.lap < TURNS_IN + 0.02;
                aside = f32::from(u8::from(open || self.aside.at > 0.5));
                turns = TURNS;
                calm = f32::from(u8::from(left < SETTLES));
                settles = CALMS;
                if left < 0.03 && self.calm.at > 0.95 {
                    let stays = self.patience();
                    self.errand = Errand::Lying { stays };
                }
            }
            Errand::Lying { stays } => {
                *stays -= dt;
                (speed, aside, calm) = (0.0, 1.0, 1.0);
                (turns, settles) = (TURNS, CALMS);
                if *stays <= 0.0 {
                    self.errand = Errand::Leaving;
                }
            }
            Errand::Leaving => {
                // She stirs first, and goes on along the deck until her ways are one again.
                speed = SPEED * smooth(0.7, 0.2, self.calm.at);
                let apart = (TURNS_IN..PARTS.1).contains(&self.now.lap);
                (aside, turns) = (f32::from(u8::from(apart)), DRIFTS);
                (calm, settles) = (0.0, STIRS);
                if !apart && self.aside.at < 0.02 {
                    self.errand = Errand::Round;
                }
            }
        }
        self.aside.step(aside, turns, dt);
        self.calm.step(calm, settles, dt);
        self.speed = if speed > self.speed {
            (self.speed + GATHERS * dt).min(speed)
        } else {
            (self.speed - 2.5 * BRAKES * dt).max(speed)
        };

        let now = &mut self.now;
        now.aside = self.aside.at.clamp(0.0, 1.0);
        now.calm = self.calm.at.clamp(0.0, 1.0);
        now.haste = self.speed / SPEED;
        now.lap = Way(now.aside).on(now.lap, self.speed * dt).rem_euclid(1.0);
        now.time += dt;
        now.beat = (now.beat + dt * swim::BEAT * (0.35 + 0.65 * now.haste)).rem_euclid(1.0);
        now.slow = (now.slow + dt * swim::BEAT * 0.5).rem_euclid(1.0);
        self.swing(dt);
    }

    /// What hangs under her lags behind when she starts and stops, and swings itself out; and it
    /// comes up a little when something is lifted off it.
    fn swing(&mut self, dt: f32) {
        let at = Way(self.now.aside).at(self.now.lap);
        let speed = self.hung.map(|(was, _)| (at - was) / dt);
        let pull = match (self.hung, speed) {
            (Some((_, before)), Some(speed)) if before != Vec3::ZERO => (speed - before) / dt,
            _ => Vec3::ZERO,
        };
        self.hung = Some((at, speed.unwrap_or(Vec3::ZERO)));
        let swing = &mut self.now.swing;
        let low = if self.laden { -0.04 } else { 0.0 };
        let back = Vec3::new(-4.4 * swing.x, 90.0 * (low - swing.y), -4.4 * swing.z);
        let drag = Vec3::new(0.5, 3.2, 0.5) * self.swings;
        let pull = pull.with_y(0.0).clamp_length_max(1.5);
        self.swings += (back - drag - pull) * dt;
        *swing = (*swing + self.swings * dt).clamp_length_max(0.35);
    }
}

impl Bearer for Swimmer {
    fn reset(&mut self) {
        *self = Self {
            drawn: self.drawn,
            ..Self::default()
        };
    }

    fn step(&mut self, dt: f32, called: bool, laden: bool) {
        if self.laden
            && !laden
            && let Errand::Lying { stays } = &mut self.errand
        {
            *stays = stays.min(AFTER);
        }
        self.laden = laden;
        self.ticked += dt;
        self.go(dt, called);
    }

    fn seat(&self) -> Pose3 {
        self.seat
    }

    fn bearing(&self) -> Bearing {
        match self.errand {
            Errand::Round => Bearing::Away,
            Errand::Coming { .. } => Bearing::Coming,
            Errand::Lying { .. } => Bearing::Here,
            Errand::Leaving => Bearing::Leaving,
        }
    }
}

const _: () = assert!(PALLET_S > 0.4);
