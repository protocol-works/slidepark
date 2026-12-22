//! What becomes of anything loose that is dropped into the model: it falls gently, bounces, rolls
//! down the slopes, knocks against the buildings and comes to rest. Everything happens in the
//! table's own frame, so rocking the table only turns the way things fall.

use relic::prelude::*;

use super::ground;
use super::scale::{Rocked, TABLE_MAX, TABLE_MIN};

/// How hard things fall in the model: a twentieth of the world has time to spare.
pub const FALL: f32 = 2.6;
/// The share of the pull of a slope that a rolling ball turns into speed, and what the grass takes
/// from it, per second.
const ROLLS: f32 = 0.95;
const DRAG: f32 = 0.36;
/// The slope on which a ball stays where it is, as a share of its weight.
const STICKS: f32 = 0.006;
/// What is left of the speed after a bounce off the ground, off a wall and off another ball.
const BOUNCE: (f32, f32, f32) = (0.42, 0.5, 0.75);
/// A bounce slower than this is none.
const DULL: f32 = 0.12;
/// Physics steps per second.
const RATE: f32 = 240.0;

/// Something solid that stands on the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Block {
    /// A box about its middle.
    Box {
        /// Its middle.
        at: Vec3,
        /// Half its size.
        half: Vec3,
    },
    /// A round bar with round ends, or an upright drum.
    Bar {
        /// One end.
        a: Vec3,
        /// The other.
        b: Vec3,
        /// How thick, from the middle.
        radius: f32,
    },
}

impl Block {
    /// The nearest point of it to `p`, and how much further out its skin is.
    fn nearest(&self, p: Vec3) -> (Vec3, f32) {
        match *self {
            Self::Box { at, half } => (at + (p - at).clamp(-half, half), 0.0),
            Self::Bar { a, b, radius } => {
                let way = b - a;
                let k = (p - a).dot(way) / way.length_squared().max(1e-9);
                (a + way * k.clamp(0.0, 1.0), radius)
            }
        }
    }
}

/// Something round in the model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Where its middle is, in the frame of the level table.
    pub at: Vec3,
    /// How fast it moves there, metres per second.
    pub velocity: Vec3,
    /// Its radius.
    pub radius: f32,
    /// Which way up it is.
    pub turn: Quat,
    /// Whether it is on the ground or on something.
    pub rests: bool,
    /// Whether it falls at all: what is grey hangs in the air.
    pub heavy: bool,
    /// Whether it rolls; a box slides to a stop.
    pub round: bool,
    /// How hard it came down since this was last asked, metres per second.
    pub thud: f32,
}

impl Body {
    /// Something `radius` wide at `at`, moving at `velocity`.
    pub fn new(at: Vec3, velocity: Vec3, radius: f32) -> Self {
        Self {
            at,
            velocity,
            radius,
            turn: Quat::IDENTITY,
            rests: false,
            heavy: true,
            round: true,
            thud: 0.0,
        }
    }

    /// Whether it is over the table, or as good as.
    pub fn over(&self) -> bool {
        self.at.x > TABLE_MIN.x
            && self.at.x < TABLE_MAX.x
            && self.at.z > TABLE_MIN.y
            && self.at.z < TABLE_MAX.y
    }

    /// Pushes it `depth` out of something whose skin faces `normal` and moves at `skin`, and turns
    /// its speed round, keeping `keeps` of it.
    fn shove(&mut self, normal: Vec3, depth: f32, skin: Vec3, keeps: f32) {
        self.at += normal * depth;
        let into = (self.velocity - skin).dot(normal);
        if into < 0.0 {
            let keeps = if into > -DULL { 0.0 } else { keeps };
            self.velocity -= normal * (into * (1.0 + keeps));
            if normal.y > 0.5 {
                self.thud = self.thud.max(-into);
            }
        }
    }

    /// One short step of `dt` seconds with the pull `down`.
    fn tick(&mut self, dt: f32, down: Vec3, blocks: &[Block]) {
        if !self.heavy {
            // It drifts to a halt and stays there.
            self.velocity *= 1.0 - (1.6 * dt).min(1.0);
            self.at += self.velocity * dt;
            self.rests = false;
            self.keep_clear(blocks);
            return;
        }
        let r = self.radius;
        let mut deepest = (0.0_f32, Vec3::Y);
        // The ground, felt under the middle of the ball and a little round it.
        for (dx, dz) in [
            (0.0, 0.0),
            (0.55, 0.0),
            (-0.55, 0.0),
            (0.0, 0.55),
            (0.0, -0.55),
        ] {
            let (x, z) = (self.at.x + dx * r, self.at.z + dz * r);
            let low = self.at.y - (1.0 - dx * dx - dz * dz).sqrt() * r;
            let normal = ground::normal(x, z);
            let depth = (ground::height(x, z) - low) * normal.y;
            if depth > deepest.0 {
                deepest = (depth, normal);
            }
        }
        let on = deepest.0 > 0.0;
        if on {
            self.shove(deepest.1, deepest.0, Vec3::ZERO, BOUNCE.0);
        }
        let held = self.keep_clear(blocks);
        let normal = if on {
            deepest.1
        } else {
            held.unwrap_or(Vec3::Y)
        };
        self.rests = on || held.is_some_and(|n| n.y > 0.6);
        if self.rests {
            let along = down - normal * down.dot(normal);
            let share = if self.round { ROLLS } else { 0.35 };
            let slow = if self.round { 1.0 } else { 14.0 };
            let speed = self.velocity.length();
            let grip = down.length() * STICKS * slow;
            if speed < 0.012 && along.length() * share < grip {
                self.velocity = Vec3::ZERO;
            } else {
                self.velocity += along * (share * dt);
                let brake = (DRAG * slow * speed + grip) * dt;
                self.velocity = self.velocity.clamp_length_max((speed + dt).max(0.0));
                let now = self.velocity.length();
                self.velocity *= ((now - brake) / now.max(1e-6)).max(0.0);
            }
            // Keep to the ground instead of skipping over every fold in it.
            if self.velocity.y > 0.0 && self.velocity.dot(normal) > 0.0 && on {
                self.velocity -= normal * self.velocity.dot(normal).min(0.02);
            }
            self.velocity += down * (dt * 0.4);
        } else {
            self.velocity += down * dt;
        }
        self.at += self.velocity * dt;
        if self.round {
            let axis = Vec3::Y.cross(self.velocity);
            self.turn = (Quat::from_scaled_axis(axis * (dt / r)) * self.turn).normalize();
        }
    }

    /// Keeps it out of `blocks`. Returns the way the last of them faced.
    fn keep_clear(&mut self, blocks: &[Block]) -> Option<Vec3> {
        let mut held = None;
        for block in blocks {
            let (near, skin) = block.nearest(self.at);
            let off = self.at - near;
            let gap = off.length();
            let depth = self.radius + skin - gap;
            if depth > 0.0 && gap > 1e-5 {
                self.shove(off / gap, depth, Vec3::ZERO, BOUNCE.1);
                held = Some(off / gap);
            } else if depth > 0.0 {
                // Right inside: up and out.
                self.at.y += depth;
            }
        }
        held
    }
}

/// Moves everything in `bodies` on by `dt` seconds on the table as it is `rocked`.
pub fn step(bodies: &mut [Option<Body>], blocks: &[Block], rocked: Rocked, dt: f32) {
    let ticks = (dt * RATE).ceil().clamp(1.0, 16.0);
    let dt = dt / ticks;
    let down = rocked.turn().inverse() * Vec3::new(0.0, -FALL, 0.0);
    for _ in 0..ticks as u32 {
        for body in bodies.iter_mut().flatten().filter(|body| body.over()) {
            body.tick(dt, down, blocks);
        }
        for i in 1..bodies.len() {
            let (before, rest) = bodies.split_at_mut(i);
            let Some(one) = rest.first_mut().and_then(Option::as_mut) else {
                continue;
            };
            for other in before.iter_mut().flatten() {
                let off = one.at - other.at;
                let gap = off.length().max(1e-5);
                let depth = one.radius + other.radius - gap;
                if depth <= 0.0 {
                    continue;
                }
                let normal = off / gap;
                one.at += normal * (depth * 0.5);
                other.at -= normal * (depth * 0.5);
                let into = (one.velocity - other.velocity).dot(normal);
                if into < 0.0 {
                    let push = normal * (into * (1.0 + BOUNCE.2) * 0.5);
                    one.velocity -= push;
                    other.velocity += push;
                }
            }
        }
    }
}
