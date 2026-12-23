//! What is in the air on the second visit, and stays there while time stands still: a ball two people throw
//! to each other, somebody's oranges, a child who has jumped, and the better half of an ice cream. The
//! diamond's lids shut over every stop, so that the picture under them is always the best moment of it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::state::Terminus;
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Where the two stand who throw the ball.
pub const PAIR: [Vec3; 2] = [Vec3::new(-14.7, 0.0, 9.9), Vec3::new(-17.7, 0.0, 10.7)];
/// Seconds it is on its way, and in somebody's hands.
const FLIGHT: f32 = 1.1;
const HOLDS: f32 = 0.95;
/// How high it is caught.
const CAUGHT: f32 = 1.18;
/// What a second does to how fast things fall.
const PULL: f32 = 9.8;

/// Where the one with the oranges stands, and how many there are.
pub const JUGGLES: Vec3 = Vec3::new(-15.8, 0.0, 5.2);
const ORANGES: usize = 5;
/// Seconds an orange is in the air, and in a hand.
const UP: f32 = 0.90;
const HAND: f32 = 0.30;

/// Where the child stands, seconds from one jump to the next, how long and how high it is.
pub const JUMPS: Vec3 = Vec3::new(-18.5, 0.0, 6.0);
const AGAIN: f32 = 1.7;
const AIR: f32 = 0.66;
const HIGH: f32 = 0.52;

/// Where the one with the ice cream stands.
pub const LICKS: Vec3 = Vec3::new(-12.7, 0.0, 5.9);
/// How high over the setts the scoop is when time stops, how fast it is by then, and from how high it came.
const HANGS: f32 = 0.60;
const FAST: f32 = 2.6;
/// The scoop, and what drips after it.
const DROPS: usize = 5;

/// What becomes of an ice cream.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Scoop {
    /// It sits on the other one.
    #[default]
    Sits,
    /// Time stood still when it had just tipped over.
    Hangs,
    /// And went on, so many seconds ago.
    Falls(f32),
}

impl Scoop {
    /// How high it is, if it is on its way.
    fn high(self) -> f32 {
        let t = match self {
            Self::Sits | Self::Hangs => 0.0,
            Self::Falls(t) => t,
        };
        (HANGS - FAST * t - 0.5 * PULL * t * t).max(0.0)
    }

    /// Whether it lies there.
    pub fn lies(self) -> bool {
        matches!(self, Self::Falls(_)) && self.high() <= 0.0
    }
}

/// Where the ball is at `time`, who has it or is about to, and how far it is on its way, if it is.
pub fn tossed(time: f32) -> (Vec3, usize, Option<f32>) {
    let round = FLIGHT + HOLDS;
    let turns = time / round;
    let to = (turns as usize) % 2;
    let t = turns.fract() * round;
    let hands = |k: usize| {
        let way = (PAIR[1 - k] - PAIR[k]).normalize_or(Vec3::X);
        PAIR[k] + way * 0.46 + Vec3::Y * CAUGHT
    };
    let (a, b) = (hands(1 - to), hands(to));
    if t < FLIGHT {
        let up = 0.5 * PULL * t * (FLIGHT - t);
        (a.lerp(b, t / FLIGHT) + Vec3::Y * up, to, Some(t / FLIGHT))
    } else {
        // It gives in the hands that catch it, and is swung up out of them.
        let k = (t - FLIGHT) / HOLDS;
        let dip = 0.20 * (k * PI).sin() * (1.0 - 0.6 * k);
        (b - Vec3::Y * dip, to, None)
    }
}

/// Where the ball is while time stands still: as high as it gets.
fn apex() -> Vec3 {
    tossed(thrown()).0
}

/// How high the child is over the setts, `0.0..=1.0`.
pub fn jump(time: f32) -> f32 {
    let u = (time.rem_euclid(AGAIN) / AIR).min(1.0);
    4.0 * u * (1.0 - u)
}

/// A moment in which the ball is as high as it gets, and one in which the child is.
pub fn thrown() -> f32 {
    2.0 * (FLIGHT + HOLDS) + FLIGHT * 0.5
}
pub fn jumped() -> f32 {
    2.0 * AGAIN + AIR * 0.5
}

/// Where orange `k` is at `time` for somebody who looks along `-Z` at the origin.
fn orange(k: usize, time: f32) -> Vec3 {
    let beat = UP + HAND;
    let turns = time / (2.0 * beat) + k as f32 / ORANGES as f32;
    let half = turns.fract() * 2.0;
    let side = if half < 1.0 { 1.0 } else { -1.0 };
    let t = half.fract() * beat;
    let (out, within, y) = (0.30, 0.15, 1.10);
    if t < HAND {
        // Scooped from without to within.
        let u = t / HAND;
        let x = side * (out + (within - out) * u);
        Vec3::new(x, y - 0.09 * (u * PI).sin(), -0.40)
    } else {
        let (t, u) = (t - HAND, (t - HAND) / UP);
        let x = side * (within + (-out - within) * u);
        Vec3::new(x, y + 0.5 * PULL * t * (UP - t), -0.40)
    }
}

impl Terminus {
    /// The better moment, while time stands still, and `time` otherwise.
    fn moment(&self, best: f32) -> f32 {
        if self.stopped() { best } else { self.time }
    }

    /// Where the thrown ball is, who has it, and how far it is on its way.
    pub fn throws(&self) -> (Vec3, usize, Option<f32>) {
        tossed(self.moment(thrown()))
    }

    /// How high the child has jumped, in metres.
    pub fn jumps(&self) -> f32 {
        HIGH * jump(self.moment(jumped()))
    }

    /// The ball goes to and fro for as long as nobody has taken it, and the scoop comes down.
    pub fn airs(&mut self, dt: f32, acts: &mut Acts) {
        if !self.taken(super::state::BALL) {
            let turn = Quat::from_rotation_z(self.time * 1.3) * Quat::from_rotation_x(self.time);
            if !self.stopped() {
                acts.fall(super::state::BALL, Fall::down(1.0));
                let pose = Pose3::new(self.throws().0, turn);
                acts.drives.push((super::state::BALL, Drive::To(pose)));
            } else if self.since == 0.0 {
                // There it hangs, and can be taken.
                acts.fall(super::state::BALL, Fall::nowhere());
                let hangs = [Drive::To(Pose3::new(apex(), turn)), Drive::Free(Vec3::ZERO)];
                (acts.drives).extend(hangs.map(|drive| (super::state::BALL, drive)));
            }
        }
        let lay = self.scoop.lies();
        self.scoop = match (self.scoop, self.stopped()) {
            (Scoop::Sits, true) => Scoop::Hangs,
            (Scoop::Hangs, false) => Scoop::Falls(0.0),
            (Scoop::Falls(t), false) => Scoop::Falls(t + dt),
            (scoop, _) => scoop,
        };
        if self.scoop.lies() && !lay {
            acts.cue("terminus-scoop", LICKS, 0.7);
        }
    }
}

/// The oranges and the ice.
pub struct Stills {
    oranges: NodeId,
    drops: NodeId,
}

impl Stills {
    pub fn new(scene: &mut Scene) -> Self {
        let many = |scene: &mut Scene, parts: Parts, skin: StandardMaterial, count, name: &str| {
            scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(parts.mesh()), skin, count)
                    .with_name(name)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        };
        let mut orange = Parts::new();
        orange.sheet(20, 12, |u, v| {
            let (a, b) = (-u * TAU, (v - 0.5) * PI);
            let way = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            // A dent at the stalk, and never quite round.
            let r = 0.043 * (1.0 - 0.10 * (v * 1.02).powi(24)) * (1.0 + 0.012 * (a * 5.0).sin());
            (way * r, [u, v])
        });
        orange.cone(Vec3::Y * 0.036, Vec3::Y * 0.041, 0.005, 0.003, 6);
        let peel = StandardMaterial::from_hex(0xf08a24)
            .with_roughness(0.42)
            .with_rim(0.0);
        let mut drop = Parts::new();
        drop.sheet(18, 12, |u, v| {
            let (a, b) = (-u * TAU, (v - 0.5) * PI);
            let way = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            let lumps = 1.0 + 0.05 * (a * 5.0 + v * 9.0).sin() * b.cos();
            (way * lumps, [u, v])
        });
        let ice = StandardMaterial::from_hex(0xf3b9c2)
            .with_roughness(0.35)
            .with_clearcoat(0.4, 0.3)
            .with_rim(0.0);
        Self {
            oranges: many(scene, orange, peel, ORANGES, "still-oranges"),
            drops: many(scene, drop, ice, DROPS, "still-ice"),
        }
    }

    /// `juggler` is which way the one with the oranges stands, and `cone` where the ice cream is.
    pub fn show(&self, scene: &mut Scene, now: &Terminus, juggler: (Vec3, f32), cone: Vec3) {
        let there = now.lit == 1;
        for node in [self.oranges, self.drops] {
            scene.set_visible(node, there);
        }
        if !there {
            return;
        }
        if let Some(oranges) = scene.instanced_mesh_mut(self.oranges) {
            let (feet, yaw) = juggler;
            let turn = Quat::from_rotation_y(yaw);
            oranges.refit_matrices(|k, matrix| {
                let spins = Quat::from_rotation_x(now.time * 5.0 + k as f32 * 1.7);
                let at = feet + turn * orange(k, now.time);
                *matrix = Mat4::from_rotation_translation(turn * spins, at);
            });
        }
        if let Some(drops) = scene.instanced_mesh_mut(self.drops) {
            let scoop = now.scoop;
            let high = scoop.high();
            let foot = (cone + Vec3::new(-0.09, 0.0, 0.03)).with_y(0.0);
            drops.refit_matrices(|k, matrix| {
                let (at, size) = match (scoop, k) {
                    (Scoop::Sits, 0) => {
                        (cone + Vec3::new(-0.006, 0.150, 0.004), Vec3::splat(0.034))
                    }
                    (Scoop::Sits, _) => (cone, Vec3::splat(1e-4)),
                    // Flat on the setts, and what followed it round about.
                    _ if scoop.lies() => {
                        let a = k as f32 * 2.4;
                        let out = if k == 0 { 0.0 } else { 0.07 + 0.02 * k as f32 };
                        let wide = if k == 0 { 0.058 } else { 0.016 };
                        let at = foot + Vec3::new(a.cos() * out, 0.012, a.sin() * out);
                        (at, Vec3::new(wide, wide * 0.32, wide))
                    }
                    (_, 0) => (
                        foot + Vec3::Y * (high + 0.034),
                        Vec3::new(0.033, 0.039, 0.033),
                    ),
                    // Drawn out behind it, the last still at the cone.
                    _ => {
                        let t = k as f32 / (DROPS - 1) as f32;
                        let from = foot + Vec3::Y * (high + 0.10);
                        let to = cone + Vec3::new(-0.035, 0.085, 0.01);
                        let size = 0.011 - 0.0015 * k as f32;
                        let at = from
                            .lerp(to, t.powf(1.4))
                            .with_y(from.y + (to.y - from.y) * t);
                        (at, Vec3::new(size, size * 1.7, size))
                    }
                };
                *matrix = Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ball leaves the hands it is in and comes to the others, without a jump.
    #[test]
    fn the_ball_goes_to_and_fro() {
        let mut was = tossed(0.0).0;
        let mut high = 0.0_f32;
        for k in 1..60 * 9 {
            let (at, to, flies) = tossed(k as f32 / 60.0);
            assert!(at.distance(was) < 0.12, "{at} after {was}");
            assert!(flies.is_some() || at.distance(PAIR[to]) < 1.4);
            high = high.max(at.y);
            was = at;
        }
        assert!((apex().y - high).abs() < 0.01 && high > 2.4, "{high}");
    }

    /// No orange is ever where another one is, and each goes from hand to hand.
    #[test]
    fn the_oranges_do_not_meet() {
        for step in 0..240 {
            let time = step as f32 / 60.0;
            let at: [Vec3; ORANGES] = std::array::from_fn(|k| orange(k, time));
            for a in 0..ORANGES {
                assert!(orange(a, time + 1.0 / 60.0).distance(at[a]) < 0.1);
                for b in 0..a {
                    assert!(at[a].distance(at[b]) > 0.06, "{a} meets {b} at {time}");
                }
            }
        }
    }

    #[test]
    fn a_scoop_that_was_stopped_comes_down_in_the_end() {
        assert!(!Scoop::Hangs.lies() && !Scoop::Falls(0.05).lies());
        assert!(Scoop::Falls(1.0).lies());
    }
}
