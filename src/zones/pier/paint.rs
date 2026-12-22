//! The pail of red paint that never went grey. One can splash it about: it is as red as anything for as
//! long as it is wet, and then it is paint of 1936, and dries grey.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{FLOOR, ease};
use super::state::Pier;
use super::waves::Waves;
use crate::interact::film::{Leak, Year};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::unshadowed;

/// Seconds a splash is in the air, and seconds it stays wet.
const FLIES: f32 = 0.55;
const WET: (f32, f32) = (2.4, 4.4);
/// Where it goes, one after the other: onto a wave, onto the hat of whoever stands by, and onto the
/// next wave.
pub const BLOTS: usize = 3;
/// The blot on the hat, and whose that is.
pub const ON_HAT: usize = 1;
pub const HATTED: usize = 2;
/// The pieces of the painted sea that get some: where on them, across and up, in metres.
const HITS: [(f32, f32, Vec2); 2] = [
    (3.0, 8.0, Vec2::new(-0.2, 0.86)),
    (4.4, 8.0, Vec2::new(0.1, 0.94)),
];

/// The paint that is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    /// Which blot is next.
    next: usize,
    /// By blot: seconds since it left the pail.
    pub since: [Option<f32>; BLOTS],
    /// Where round the hat it hits it, in radians, from the front.
    pub side: f32,
    /// Whether it was said what becomes of it.
    said: bool,
}

impl Default for Paint {
    fn default() -> Self {
        Self {
            next: 0,
            since: [None; BLOTS],
            side: 0.0,
            said: false,
        }
    }
}

/// What happens to the paint in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Splash {
    /// This blot leaves the pail.
    Leaves,
    /// This one lands.
    Lands(usize),
    /// The first of them has gone grey.
    Dries,
}

impl Paint {
    /// Moves on by `dt`; `thrown` is whether somebody splashes with it now.
    pub fn step(&mut self, dt: f32, thrown: bool) -> Option<Splash> {
        let mut news = None;
        for (index, since) in self.since.iter_mut().enumerate() {
            let Some(t) = since else { continue };
            let was = *t;
            *t = (was + dt).min(60.0);
            if was < FLIES && *t >= FLIES {
                news = Some(Splash::Lands(index));
            }
            if !self.said && *t > FLIES + WET.1 {
                self.said = true;
                news = Some(Splash::Dries);
            }
        }
        if thrown {
            self.since[self.next] = Some(0.0);
            self.next = (self.next + 1) % BLOTS;
            news = Some(Splash::Leaves);
        }
        news
    }

    /// How wet blot `index` is, `0.0..=1.0`, once it is where it goes.
    fn wet(&self, index: usize) -> Option<f32> {
        let t = self.since.get(index).copied().flatten()?;
        (t >= FLIES).then(|| 1.0 - ease(FLIES + WET.0, FLIES + WET.1, t))
    }

    /// The blot thrown last, for the one patch of colour there is for them all, and how strong that is.
    fn last(&self) -> Option<(usize, f32)> {
        (self.since.iter().enumerate())
            .filter_map(|(index, since)| Some((index, (*since)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| (index, self.wet(index).unwrap_or(1.0)))
            .filter(|(_, strength)| *strength > 0.01)
    }
}

impl Pier {
    /// Where blot `index` sits, unless the wave it is on has gone under.
    pub fn blot(&self, index: usize) -> Option<Mat4> {
        if index == ON_HAT {
            let hat = self.guests[HATTED].posture().hat;
            // On the crown.
            let turn = hat.1 * Quat::from_rotation_y(self.paint.side);
            let at = hat.0 + turn * Vec3::new(0.0, 0.075, 0.112);
            let size = Vec3::new(0.30, 0.30, 0.30);
            return Some(Mat4::from_scale_rotation_translation(size, turn, at));
        }
        let (x, z, at) = HITS[index / 2];
        let row = super::plan::ROWS
            .iter()
            .position(|(rz, from, _)| *rz == z && *from > 0.0)?;
        let home = Vec3::new(x, FLOOR, z);
        if self.sunk(x, z).0 > 0.05 {
            return None;
        }
        let face = Waves::lies(self, home, row as f32);
        // The face leans back where it is hit.
        let spot = Vec3::new(at.x, at.y, Waves::face_at(at.y) + 0.03);
        let turn = Quat::from_rotation_x(-0.62);
        let size = Vec3::splat(1.5);
        Some(face * Mat4::from_scale_rotation_translation(size, turn, spot))
    }

    /// Where round the hat something from the pail hits it, as it is turned now.
    pub fn side(&self) -> f32 {
        let hat = self.guests[HATTED].posture().hat;
        let to = hat.1.inverse() * (self.pot() - hat.0);
        to.x.atan2(to.z)
    }

    /// The colour of the wet paint.
    pub fn red(&self) -> Option<Leak> {
        if self.year != Year::Film {
            return None;
        }
        let (index, strength) = self.paint.last()?;
        let t = self.paint.since[index]?;
        let at = if t < FLIES {
            self.drop(index, t)?
        } else {
            self.blot(index)?.w_axis.truncate()
        };
        Some(Leak::new(at, 0.62).with_strength(strength))
    }

    /// Where blot `index` is `t` seconds after it left the pail.
    fn drop(&self, index: usize, t: f32) -> Option<Vec3> {
        let k = (t / FLIES).clamp(0.0, 1.0);
        let from = self.pot() + Vec3::Y * 0.25;
        let to = self.blot(index)?.w_axis.truncate();
        let high = 0.5 + 0.10 * from.distance(to);
        Some(from.lerp(to, k) + Vec3::Y * (4.0 * high * k * (1.0 - k)))
    }
}

/// What there is of it to be seen.
#[derive(Clone, Debug)]
pub struct Red {
    drops: NodeId,
    blots: [NodeId; BLOTS],
}

impl Red {
    /// Builds it, out of sight.
    pub fn build(scene: &mut Scene) -> Self {
        let red = plain(0xb01710, 0.3, 0.0).with_clearcoat(0.3, 0.25);
        let away = Pose3::new(Vec3::NEG_Y * 60.0, Quat::IDENTITY);
        let mut drops = Parts::new();
        for k in 0..9_u8 {
            let n = f32::from(k);
            let at = Vec3::new(
                0.07 * (n * 2.4).sin(),
                0.06 * (n * 1.7).cos(),
                0.045 * (n - 4.0),
            );
            let half = 0.013 + 0.017 * (n * 3.1).sin().abs();
            drops.egg(Vec3::new(half, half, half * 1.7), at, Quat::IDENTITY);
        }
        let drops = drops.spawn(scene, red, "film-red-drops", away);
        let blots = [0.0_f32, 1.0, 2.0].map(|n| {
            let mut parts = Parts::new();
            // A round of it with arms, some long, and a rim that stands up a little; and what ran down.
            let rim = |turn: f32| {
                let arms = (turn * 5.0 + n).sin().max(0.0).powi(3) * 0.07
                    + (turn * 8.0 + 2.0 * n).sin().max(0.0).powi(5) * 0.10;
                0.13 + 0.02 * (turn * 3.0 + n).sin() + arms
            };
            parts.sheet(56, 4, |u, k| {
                let turn = -u * TAU;
                let r = rim(turn) * k;
                let up = 0.010 * (1.0 - k * k);
                (
                    Vec3::new(turn.cos() * r, turn.sin() * r, up),
                    [r * turn.cos(), r * turn.sin()],
                )
            });
            for k in 0..3_u8 {
                let m = f32::from(k);
                let from = Vec3::new(-0.07 + 0.065 * m, -0.07, 0.004);
                let long = 0.14 + 0.12 * (m * 2.3 + n).sin().abs();
                let to = from - Vec3::Y * long;
                parts.rod(from, to, 0.008, 6).egg(
                    Vec3::new(0.012, 0.016, 0.009),
                    to,
                    Quat::IDENTITY,
                );
            }
            parts.spawn(scene, red, "film-red-blot", away)
        });
        for node in blots.into_iter().chain([drops]) {
            unshadowed(scene, node);
        }
        Self { drops, blots }
    }

    /// Puts it where `pier` has it.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier, film: bool) {
        let mut flies = None;
        for (index, node) in self.blots.into_iter().enumerate() {
            let t = pier.paint.since[index];
            if let Some(t) = t.filter(|t| *t < FLIES) {
                flies = Some((index, t));
            }
            let lies = t.filter(|t| film && *t >= FLIES);
            let at = lies.and_then(|t| Some((t, pier.blot(index)?)));
            let Some(mut node) = scene.node_mut_by_id(node) else {
                continue;
            };
            node.set_visible(at.is_some());
            if let Some((t, at)) = at {
                let (size, turn, place) = at.to_scale_rotation_translation();
                // It spreads as it lands.
                node.set_scale(size * (0.55 + 0.45 * ease(0.0, 0.12, t - FLIES)));
                node.set_rotation(turn);
                node.set_position(place);
            }
        }
        let flies = flies.filter(|_| film).and_then(|(index, t)| {
            let at = pier.drop(index, t)?;
            let on = pier.drop(index, t + 0.03)?;
            Some((at, on - at))
        });
        if let Some(mut node) = scene.node_mut_by_id(self.drops) {
            node.set_visible(flies.is_some());
            if let Some((at, way)) = flies {
                node.set_position(at);
                node.set_rotation(Quat::from_rotation_arc(Vec3::Z, way.normalize_or(Vec3::Z)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_lands_dries_and_can_be_splashed_again() {
        let mut paint = Paint::default();
        let mut news = Vec::new();
        for round in 0..4 {
            news.extend(paint.step(0.01, true));
            for _ in 0..600 {
                news.extend(paint.step(0.01, false));
            }
            assert!(paint.last().is_none(), "round {round}: it is still wet");
        }
        let count = |what: Splash| news.iter().filter(|n| **n == what).count();
        assert_eq!(count(Splash::Leaves), 4);
        assert_eq!(count(Splash::Lands(0)), 2);
        assert_eq!(count(Splash::Lands(ON_HAT)), 1);
        assert_eq!(count(Splash::Dries), 1, "it is said once");
    }
}
