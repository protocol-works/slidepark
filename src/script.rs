//! Scripted input for the headless playthrough.
//!
//! A script is a list of [`Step`]s. The [`ScriptRunner`] turns them into [`Input`] one tick at
//! a time by looking at where the player is, so the script drives the real player controller
//! and collides with the real colliders. The same script always gives the same camera path.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

use relic::prelude::*;

use crate::input::Input;
use crate::zone::yaw_towards;

/// One instruction of a scripted walk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Stand still for this many seconds.
    Wait(f32),
    /// Turn the camera until it looks at this point.
    LookAt(Vec3),
    /// Turn the camera until it looks at this item of the room, wherever that is by now.
    LookAtItem(usize),
    /// Walk up to this item of the room until it is within reach.
    WalkToItem(usize),
    /// Walk to this point (height ignored), facing the way of travel.
    WalkTo(Vec3),
    /// Like [`Step::WalkTo`], sprinting.
    SprintTo(Vec3),
    /// Walk straight ahead for this many seconds: for where there is no getting anywhere.
    Stride(f32),
    /// Swim until the eyes are at this point, up and down as well, looking the way they go. It takes
    /// water ([`crate::player::Footing::water`]).
    SwimTo(Vec3),
    /// Write a screenshot named `<zone>-<name>`.
    Shot(&'static str),
    /// Write one that somebody else would see: from `eye` towards `target`.
    ShotFrom {
        /// Its name, as in [`Step::Shot`].
        name: &'static str,
        /// Where they look from.
        eye: Vec3,
        /// Where to.
        target: Vec3,
    },
    /// Press E.
    Interact,
    /// Hold E for this many seconds (a valve that must be turned).
    Hold(f32),
    /// Hold E and go round with the mouse: turns a wheel by hand, this many times in so many
    /// seconds, anticlockwise if positive.
    Wind {
        /// Times the hand goes round.
        turns: f32,
        /// Seconds it takes.
        seconds: f32,
    },
    /// Press Q: put down what is carried.
    Drop,
    /// Press the right mouse button: throw what is carried.
    Throw,
    /// Toggle the flashlight.
    Flashlight,
    /// Switch the then-and-now goggles on or off.
    Goggles,
    /// Holds the switch of the goggles down for this many seconds.
    HoldGoggles(f32),
    /// Film what happens next: `frames` pictures named `<zone>-<name>-01` and so on, the first at
    /// once and then one every `every` seconds, while the script carries on. Only `--film` writes
    /// them.
    Film {
        /// Name of the strip.
        name: &'static str,
        /// Number of pictures.
        frames: u8,
        /// Seconds between them.
        every: f32,
    },
    /// Jump.
    Jump,
}

/// What the runner needs to know about the player each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerView {
    /// Feet position.
    pub feet: Vec3,
    /// Eye position.
    pub eye: Vec3,
    /// Heading in radians.
    pub yaw: f32,
    /// Pitch in radians.
    pub pitch: f32,
    /// From the player's own upright frame, which heading and pitch are in, to the room's.
    pub stance: Quat,
    /// Where the item is that [`ScriptRunner::seeks`] asks for.
    pub item: Option<Vec3>,
}

/// What one runner tick asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScriptTick {
    /// Input for this tick.
    pub input: Input,
    /// A screenshot to take after this tick, if a [`Step::Shot`] was reached.
    pub shot: Option<&'static str>,
    /// Where that is taken from and what it looks at, if not what the player sees.
    pub from: Option<(Vec3, Vec3)>,
    /// A strip of pictures to start, if a [`Step::Film`] was reached: its name, the number of
    /// pictures and the seconds between them.
    pub film: Option<(&'static str, u8, f32)>,
}

/// Fastest scripted turn, radians per second.
const TURN_RATE: f32 = 2.6;
/// How close, in metres, counts as having reached a walk target.
const ARRIVE_RADIUS: f32 = 0.3;
/// The same for a swimmer, who drifts, and how far off the course they may look and still go on.
const SWIM_RADIUS: f32 = 0.45;
const COURSE: f32 = 0.45;
/// How close is close enough to an item.
const REACH_RADIUS: f32 = 1.05;

/// Radius of the circle the mouse goes round in to turn a wheel, in radians of looking.
const CIRCLE: f32 = 0.12;

/// Plays a list of [`Step`]s.
#[derive(Clone, Debug)]
pub struct ScriptRunner {
    steps: Vec<Step>,
    index: usize,
    /// Seconds spent in the current step.
    timer: f32,
    /// Steps that ran out of time, as `(index, step)`: a blocked path or an unreachable target.
    stuck: Vec<(usize, Step)>,
}

impl ScriptRunner {
    /// A runner at the first step of `steps`.
    pub fn new(steps: Vec<Step>) -> Self {
        Self {
            steps,
            index: 0,
            timer: 0.0,
            stuck: Vec::new(),
        }
    }

    /// Whether every step has been played.
    pub fn finished(&self) -> bool {
        self.index >= self.steps.len()
    }

    /// Steps that timed out instead of completing.
    pub fn stuck(&self) -> &[(usize, Step)] {
        &self.stuck
    }

    /// The item the current step is about.
    pub fn seeks(&self) -> Option<usize> {
        match self.steps.get(self.index)? {
            Step::LookAtItem(item) | Step::WalkToItem(item) => Some(*item),
            _ => None,
        }
    }

    fn advance(&mut self) {
        self.index += 1;
        self.timer = 0.0;
    }

    /// Produces the input for the next tick of `dt` seconds.
    pub fn tick(&mut self, dt: f32, player: &PlayerView) -> ScriptTick {
        let mut out = ScriptTick::default();
        let Some(step) = self.steps.get(self.index).copied() else {
            return out;
        };
        self.timer += dt;
        // What is about an item is about the place where that is now.
        let near = if matches!(step, Step::WalkToItem(_)) {
            REACH_RADIUS
        } else {
            ARRIVE_RADIUS
        };
        let step = match (step, player.item) {
            (Step::LookAtItem(_), Some(at)) => Step::LookAt(at),
            (Step::WalkToItem(_), Some(at)) => Step::WalkTo(at),
            _ => step,
        };
        match step {
            Step::LookAtItem(_) | Step::WalkToItem(_) => {
                self.stuck.push((self.index, step));
                self.advance();
            }
            Step::Wait(seconds) => {
                if self.timer >= seconds {
                    self.advance();
                }
            }
            Step::Stride(seconds) => {
                out.input.forward = 1.0;
                if self.timer >= seconds {
                    self.advance();
                }
            }
            Step::Shot(name) => {
                out.shot = Some(name);
                self.advance();
            }
            Step::ShotFrom { name, eye, target } => {
                (out.shot, out.from) = (Some(name), Some((eye, target)));
                self.advance();
            }
            Step::Interact => {
                out.input.interact = true;
                out.input.interact_held = true;
                self.advance();
            }
            Step::Hold(seconds) => {
                out.input.interact = self.timer <= dt;
                out.input.interact_held = true;
                if self.timer >= seconds {
                    self.advance();
                }
            }
            Step::Wind { turns, seconds } => {
                out.input.interact = self.timer <= dt;
                out.input.interact_held = true;
                if self.timer > dt {
                    let round = std::f32::consts::TAU * turns / seconds.max(dt);
                    // Off from the top of the rim.
                    let first = Vec2::new(-round * CIRCLE * dt, 0.0);
                    let way = Vec2::from_angle(round * self.timer).rotate(first);
                    (out.input.look_yaw, out.input.look_pitch) = (-way.x, way.y);
                }
                if self.timer >= seconds {
                    self.advance();
                }
            }
            Step::Drop => {
                out.input.drop = true;
                self.advance();
            }
            Step::Throw => {
                out.input.throw = true;
                self.advance();
            }
            Step::Flashlight => {
                out.input.flashlight = true;
                self.advance();
            }
            Step::Goggles => {
                out.input.goggles = true;
                self.advance();
            }
            Step::HoldGoggles(seconds) => {
                out.input.goggles = self.timer <= dt;
                out.input.goggles_held = self.timer < seconds;
                if self.timer >= seconds {
                    self.advance();
                }
            }
            Step::Film {
                name,
                frames,
                every,
            } => {
                out.film = Some((name, frames, every));
                self.advance();
            }
            Step::Jump => {
                out.input.jump = true;
                self.advance();
            }
            Step::LookAt(target) => {
                let (yaw_err, pitch_err) = aim_error(player, target);
                out.input.look_yaw = turn(yaw_err, dt);
                out.input.look_pitch = turn(pitch_err, dt);
                if yaw_err.abs() < 0.01 && pitch_err.abs() < 0.01 {
                    self.advance();
                } else if self.timer > 6.0 {
                    self.stuck.push((self.index, step));
                    self.advance();
                }
            }
            Step::SwimTo(target) => {
                let (yaw_err, pitch_err) = aim_error(player, target);
                let to = player.stance.inverse() * (target - player.eye);
                // Straight above or below it does not matter which way they are turned.
                let yaw_err = if to.x.hypot(to.z) < 0.25 {
                    0.0
                } else {
                    yaw_err
                };
                out.input.look_yaw = turn(yaw_err, dt);
                out.input.look_pitch = turn(pitch_err, dt);
                if yaw_err.abs().max(pitch_err.abs()) < COURSE {
                    out.input.forward = 1.0;
                }
                if to.length() < SWIM_RADIUS {
                    self.advance();
                } else if self.timer > 30.0 {
                    self.stuck.push((self.index, step));
                    self.advance();
                }
            }
            Step::WalkTo(target) | Step::SprintTo(target) => {
                let way = player.stance.inverse() * (target - player.feet);
                let distance = Vec3::new(way.x, 0.0, way.z).length();
                let yaw_err = wrap_angle(yaw_towards(Vec3::ZERO, way) - player.yaw);
                out.input.look_yaw = turn(yaw_err, dt);
                // Level the view while walking.
                out.input.look_pitch = turn(-0.04 - player.pitch, dt);
                if yaw_err.abs() < 0.5 {
                    out.input.forward = 1.0;
                }
                out.input.sprint = matches!(step, Step::SprintTo(_));
                if distance < near {
                    self.advance();
                } else if self.timer > 30.0 {
                    self.stuck.push((self.index, step));
                    self.advance();
                }
            }
        }
        out
    }
}

/// Wraps an angle to `-PI..=PI`.
pub fn wrap_angle(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let wrapped = (angle + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    if wrapped.is_finite() { wrapped } else { 0.0 }
}

/// Heading and pitch error between where the player looks and `target`.
fn aim_error(player: &PlayerView, target: Vec3) -> (f32, f32) {
    let to = player.stance.inverse() * (target - player.eye);
    let yaw_err = wrap_angle(yaw_towards(Vec3::ZERO, to) - player.yaw);
    let flat = Vec3::new(to.x, 0.0, to.z).length();
    let pitch = to.y.atan2(flat.max(1e-4));
    (yaw_err, pitch - player.pitch)
}

/// A smooth, rate-limited turn towards zero error.
fn turn(error: f32, dt: f32) -> f32 {
    let step = error * (8.0 * dt).min(1.0);
    step.clamp(-TURN_RATE * dt, TURN_RATE * dt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_angle_stays_in_half_turn() {
        assert!((wrap_angle(3.5) - (3.5 - std::f32::consts::TAU)).abs() < 1e-5);
        assert!((wrap_angle(-0.2) + 0.2).abs() < 1e-6);
    }

    #[test]
    fn shot_step_reports_once_and_moves_on() {
        let mut runner = ScriptRunner::new(vec![Step::Shot("a"), Step::Wait(0.1)]);
        let view = PlayerView {
            feet: Vec3::ZERO,
            eye: Vec3::Y,
            yaw: 0.0,
            pitch: 0.0,
            stance: Quat::IDENTITY,
            item: None,
        };
        assert_eq!(runner.tick(0.016, &view).shot, Some("a"));
        assert_eq!(runner.tick(0.016, &view).shot, None);
        assert!(!runner.finished());
        for _ in 0..10 {
            runner.tick(0.016, &view);
        }
        assert!(runner.finished());
    }
}
