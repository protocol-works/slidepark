//! Letting the water out of the long pool: how the level falls, the funnel over the drain, and
//! what floats there going round it and coming to rest on the tiles.

use relic::prelude::*;

use super::DRAIN;
use super::drift::{self, Afloat, Place, RATE};
use super::surface::{self, AWAY};
use super::{POOL_Y, WATER_Y, answers, flotsam};
use crate::interact::current::Flow;

/// Seconds from the opening of the sluice to the last of the water.
pub(super) const SECONDS: f32 = 28.0;
/// Where the surface ends up: in the sump under the grate.
pub(super) const EMPTY_Y: f32 = POOL_Y.1 - 0.2;
/// Radius of the funnel's throat, and depth of the wide dish round it.
pub(super) const THROAT: f32 = 0.21;
const DISH: f32 = 0.80;
/// Radius of the heap of water a gulp throws up.
pub(super) const HEAP: f32 = 0.25;
/// The square of the radius at which the dish is half as deep.
pub(super) const WIDE: f32 = 1.15;
/// The radii between which the pull on the surface dies away.
pub(super) const REACH: (f32, f32) = (1.7, 2.95);
/// The course of it in seconds: the dimple over the drain forms, the funnel opens down to the
/// grate, and the water gathers speed.
const DIMPLES: (f32, f32) = (0.8, 2.6);
pub(super) const OPENS: (f32, f32) = (2.8, 5.6);
const GATHERS: (f32, f32) = (0.9, 6.5);
/// How fast what floats goes round at one metre from the drain, metres per second.
const SWIRL: f32 = 1.62;
/// How fast the pattern of the whirl turns, radians per second.
const TURNS: f32 = 1.25;

/// From 0 to 1 while `t` goes from the first of `between` to the second.
fn rise(between: (f32, f32), t: f32) -> f32 {
    let k = ((t - between.0) / (between.1 - between.0)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Height of the surface `t` seconds after the sluice opens.
pub(super) fn level(t: f32) -> f32 {
    WATER_Y + (EMPTY_Y - WATER_Y) * rise((0.0, SECONDS), t)
}

/// The time at which the surface is at `y`: the other way round.
pub(super) fn time_of(y: f32) -> f32 {
    let s = ((y - WATER_Y) / (EMPTY_Y - WATER_Y)).clamp(0.0, 1.0);
    let k = 0.5 - ((1.0 - 2.0 * s).clamp(-1.0, 1.0).asin() / 3.0).sin();
    k.clamp(0.0, 1.0) * SECONDS
}

/// How much of the turning the depth of the water still carries.
fn carries(t: f32) -> f32 {
    ((level(t) - POOL_Y.1) / 0.16).clamp(0.0, 1.0)
}

/// How far the pattern of the whirl has turned, in radians: the sum of its speed up to `t`.
pub(super) fn turned(t: f32) -> f32 {
    let long = GATHERS.1 - GATHERS.0;
    let k = ((t - GATHERS.0) / long).clamp(0.0, 1.0);
    TURNS * (long * (k * k * k - 0.5 * k.powi(4)) + (t - GATHERS.1).max(0.0))
}

/// How strongly the water turns: it gathers speed for some seconds and dies with the depth.
pub(super) fn strength(t: f32) -> f32 {
    rise(GATHERS, t) * carries(t)
}

/// How far the pattern over the plug is wound round with the wheel, in radians.
const STIRS: f32 = 2.2;

/// How much the water stirs over the plug when the sluice is `wound` so far: until the whirl, which
/// starts from there, has taken over.
pub(super) fn stirred(wound: f32, t: f32) -> f32 {
    rise((0.04, 0.95), wound) * (1.0 - rise((1.5, 4.0), t))
}

/// The knock of the plug, which runs through the whole pool and dies away.
pub(super) fn shiver(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    (t / 0.1).min(1.0) * (-t / 1.5).exp()
}

/// The three gulps with which the last of it goes: when each starts, how long it lasts and how
/// high it throws the water up out of the grate.
pub(super) const GULPS: [(f32, f32, f32); 3] =
    [(23.6, 0.60, 0.55), (24.6, 0.90, 1.00), (26.0, 0.55, 0.42)];

/// How high the water stands over the grate in a gulp, and how far that gulp has got, 0 to 1.
fn gulp(t: f32) -> (f32, f32) {
    let under_way = GULPS
        .iter()
        .find(|(from, long, _)| t > *from && t < from + long);
    under_way.map_or((0.0, 0.0), |(from, long, high)| {
        let k = (t - from) / long;
        // The rest of the height is thrown up as spray.
        (0.20 * high * (std::f32::consts::PI * k.powf(0.7)).sin(), k)
    })
}

/// The shape of what a gulp lifts: a bubble's dome, which bursts and falls back as a ring.
fn mound(r: f32, k: f32) -> f32 {
    let dome = (-(r / HEAP).powi(4)).exp();
    let ring = 0.55 * (-((r - 0.10 - 0.22 * k) / 0.085).powi(2)).exp();
    dome + (ring - dome) * rise((0.45, 0.95), k)
}

/// How far a gulp lifts the surface `r` metres from the drain: first out of the sump, then up.
fn heap(r: f32, t: f32) -> f32 {
    let (high, far) = gulp(t);
    if high <= 0.0 {
        return 0.0;
    }
    let out = (POOL_Y.1 - level(t)).max(0.0) + 0.015;
    let k = ((r - 0.34) / 0.22).clamp(0.0, 1.0);
    let up = (high / 0.05).min(1.0);
    out * up * (1.0 - k * k * (3.0 - 2.0 * k)) + high * mound(r, far)
}

/// How deep the air reaches down the throat: a dimple first, then all the way to the grate.
fn core(t: f32) -> f32 {
    let deep = (level(t) - POOL_Y.1 + 0.25).max(0.0);
    (0.15 * rise(DIMPLES, t)).max(deep * rise(OPENS, t)) * carries(t)
}

/// How deep the dish is in its middle: never so deep that the tiles round the drain fall dry
/// while there is water about.
fn dish(t: f32) -> f32 {
    (DISH * rise((1.6, 7.5), t) * carries(t)).min(0.62 * (level(t) - POOL_Y.1).max(0.0))
}

/// How far the surface is pulled down `r` metres from the drain.
fn sunk(r: f32, t: f32) -> f32 {
    let dish = dish(t) / (1.0 + r * r / WIDE);
    let core = core(t) / (1.0 + r * r / (THROAT * THROAT)).powf(1.35);
    let k = ((r - REACH.0) / (REACH.1 - REACH.0)).clamp(0.0, 1.0);
    (dish + core) * (1.0 - k * k * (3.0 - 2.0 * k)) - heap(r, t)
}

/// Height of the surface `r` metres from the drain.
pub(super) fn height(r: f32, t: f32) -> f32 {
    level(t) - sunk(r, t)
}

/// How fast the water carries something round at `r` metres from the drain, metres per second. In
/// the rest of the pool there is little of it.
pub(super) fn swirl(r: f32) -> f32 {
    let far = 1.0 - 0.82 * rise((2.2, 3.6), r);
    SWIRL * r / (r.powf(1.6) + 0.06) * far
}

/// Radii and the angle per second something goes round at there.
#[cfg(test)]
pub(super) fn angular_speeds() -> Vec<(f32, f32)> {
    [0.3_f32, 0.6, 1.0, 1.5, 2.2, 3.0]
        .map(|r| (r, swirl(r) / r))
        .to_vec()
}

/// Something that floats on the long pool and is carried off.
struct Drifter {
    node: NodeId,
    path: Vec<Place>,
    /// The circles it takes up, as far along its long side and as wide.
    rounds: Vec<(f32, f32)>,
}

/// What is carried off when the pool is let out.
pub(super) struct Whirl {
    drifters: Vec<Drifter>,
}

impl Whirl {
    /// Works out where each of `things` goes.
    pub(super) fn new(things: &[Afloat]) -> Self {
        let drifters = things
            .iter()
            .zip(drift::paths(things))
            .map(|(thing, path)| Drifter {
                node: thing.node,
                path,
                rounds: thing.circles(),
            })
            .collect();
        Self { drifters }
    }

    /// How the water runs at `at` for something `wide` in radius, with its surface `tide` from
    /// where it stood. What is thrown in goes round with the rest, and the rest pushes it aside.
    pub(super) fn runs(&self, at: Vec3, wide: f32, tide: f32) -> Flow {
        // The circle the current itself leads to; the dish draws it in from there.
        const KEEPS: f32 = 1.0;
        // Steeper than this only the throat is, which is narrower than what floats here.
        const STEEPEST: f32 = 0.5;
        const REACHES: f32 = 0.05;
        // What is wider than the beach ball, which is 0.2, is flat: the boards and the rings.
        const FLAT: f32 = 0.21;
        if tide >= 0.0 {
            return Flow::default();
        }
        let t = time_of(WATER_Y + tide);
        let place = Vec2::new(at.x, at.z);
        let off = place - Vec2::new(DRAIN.x, DRAIN.z);
        let r = off.length().max(0.02);
        let (out, force) = (off / r, strength(t));
        let around = swirl(r) * force;
        let inwards = drift::inwards(r, KEEPS) * force;
        let mut along = Vec2::new(out.y, -out.x) * around - out * inwards;
        let now = (t * RATE) as usize;
        for drifter in &self.drifters {
            let Some(it) = drifter.path.get(now).filter(|place| place.wet) else {
                continue;
            };
            let after = drifter.path.get(now + 1).unwrap_or(it);
            let pace = (after.at - it.at) * RATE;
            let yaw = surface::yaw(it.turn);
            let side = Vec2::new(yaw.sin(), yaw.cos());
            for (far, round) in &drifter.rounds {
                let gap = place - (Vec2::new(it.at.x, it.at.z) + side * *far);
                let close = round + wide + 0.02 - gap.length();
                if close > 0.0 {
                    let away = gap.normalize_or(out);
                    along += if wide > FLAT {
                        // Two rings do not lie in each other: it goes on ahead of what runs into it.
                        let short = (Vec2::new(pace.x, pace.z) - along).dot(away).max(0.0);
                        away * (short + (close * 35.0).min(5.0))
                    } else {
                        away * (close * 7.0).min(1.2)
                    };
                }
            }
        }
        // What is wide lies on the water round its middle: it does not fall into a funnel it
        // covers. What is small and gets knocked across the throat is over it too quickly to go
        // down.
        let under = |r: f32| height(r.hypot(wide).max(2.2 * THROAT), t);
        let rises = under(r + REACHES) - under((r - REACHES).max(0.0));
        let steep = (rises / (2.0 * REACHES)).clamp(-STEEPEST, STEEPEST);
        let ball = if wide > FLAT { 0.0 } else { 0.15 * wide };
        Flow {
            along: Vec3::new(along.x, 0.0, along.y),
            turning: around / r.max(wide),
            // However far under water a thing gets, it comes up as it would from lying half in it,
            // and does not fly. A ball needs a little more to lie still in the end.
            lift: under(r).min(at.y + ball) - level(t),
            slope: out * steep,
        }
    }

    /// Where each of them ends up, and when it last had water under it.
    #[cfg(test)]
    pub(super) fn ends(&self) -> Vec<(Vec3, f32)> {
        self.drifters
            .iter()
            .filter_map(|drifter| {
                let wet = drifter.path.iter().rposition(|p| p.wet).unwrap_or(0);
                Some((drifter.path.last()?.at, (wet + 1) as f32 / RATE))
            })
            .collect()
    }

    /// Which way the long side of one of them lies in the end.
    #[cfg(test)]
    pub(super) fn last_yaw(&self, k: usize) -> f32 {
        let last = self.drifters.get(k).and_then(|d| d.path.last());
        last.map_or(0.0, |p| surface::yaw(p.turn))
    }

    /// How often each of them goes round the drain, in turns.
    #[cfg(test)]
    pub(super) fn rounds(&self) -> Vec<f32> {
        let angle = |p: &Place| (p.at.z - DRAIN.z).atan2(p.at.x - DRAIN.x);
        let turned = |pair: &[Place]| {
            let d = angle(&pair[1]) - angle(&pair[0]);
            d.sin().atan2(d.cos())
        };
        self.drifters
            .iter()
            .map(|d| d.path.windows(2).map(turned).sum::<f32>().abs() / std::f32::consts::TAU)
            .collect()
    }
}

/// What the things on the water go by: the seconds since the sluice opened, the time on the clock,
/// whether it is today, and the seconds since the bell was struck.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    pub(super) t: f32,
    pub(super) time: f32,
    pub(super) today: bool,
    pub(super) rung: f32,
    /// How far the sluice has been wound, 0 to 1.
    pub(super) wound: f32,
}

impl Whirl {
    /// Puts everything where it is at `now`, and tells the pool's surface, `water`, of it.
    pub(super) fn pose(&self, scene: &mut Scene, water: NodeId, now: &Moment) {
        let Moment {
            t,
            time,
            today,
            rung,
            wound,
        } = *now;
        // Their outlines on the water: the bed, the ring, the board, then the floats two by two in
        // a number, and the duck.
        let gone = [AWAY, AWAY, 0.1, 0.0];
        let (mut bed, mut tube, mut ring, mut board) = (gone, gone, gone, gone);
        let mut floats = [surface::packed(Vec2::splat(AWAY)); 12];
        let mut duck = Vec2::splat(AWAY);
        for (k, drifter) in self.drifters.iter().enumerate() {
            let s = (t * RATE).max(0.0);
            let i = (s as usize).min(drifter.path.len().saturating_sub(1));
            let (Some(a), Some(b)) = (
                drifter.path.get(i),
                drifter.path.get(i + 1).or(drifter.path.last()),
            ) else {
                continue;
            };
            let f = s.fract();
            // Until then it lies on the water and rocks with it.
            let calm = (1.0 - t / 1.5).clamp(0.0, 1.0);
            let phase = time * 0.9 + k as f32 * 2.4;
            let rock = Quat::from_rotation_x(0.006 * calm * phase.sin())
                * Quat::from_rotation_z(0.007 * calm * (phase * 0.83).cos());
            // The strokes of the bell pass under it.
            let (lift, slope) = answers::swell(Vec2::new(a.at.x, a.at.z), rung);
            let tip = Quat::from_rotation_arc(
                Vec3::Y,
                Vec3::new(-slope.x, 1.0, -slope.y).normalize_or(Vec3::Y),
            );
            let lift = calm * (lift + 0.0035 * (phase * 1.1).sin());
            let at = a.at.lerp(b.at, f) + Vec3::Y * lift;
            let turn = Quat::IDENTITY.slerp(tip, calm) * rock * a.turn.slerp(b.turn, f);
            if let Some(node) = scene.transform_mut(drifter.node) {
                node.position = at;
                node.rotation = turn;
            }
            if !a.wet {
                continue;
            }
            // In 1988 none of them has come loose.
            if !today {
                continue;
            }
            let flat = Vec2::new(at.x, at.z);
            match k {
                0 => bed = [at.x, at.z, surface::yaw(turn), 0.0],
                1 => tube = [at.x, at.z, 0.457, 0.263],
                2..flotsam::OWN => floats[k - 2] = surface::packed(flat),
                flotsam::OWN => ring = [at.x, at.z, 0.435, 0.245],
                _ if k == flotsam::OWN + 1 => {
                    board = [at.x, at.z, 0.214, -8.0 - surface::yaw(turn)];
                }
                _ => duck = flat,
            }
        }
        if let Some(shader) = scene.shader_mut(water) {
            let slots = &mut shader.uniforms;
            // The plug stirs as it is wound up, and sinks back if it is wound down again.
            let stir = stirred(wound, t);
            slots[surface::FUNNEL] = [
                level(t),
                strength(t).max(0.26 * stir),
                turned(t) + STIRS * wound,
                dish(t).max(0.05 * stir),
            ];
            slots[surface::STATE][0] = core(t).max(0.15 * stir);
            slots[surface::STATE][3] = gulp(t).0;
            bed[3] = stir;
            slots[surface::BED] = bed;
            slots[surface::TUBE] = tube;
            slots[surface::RING] = ring;
            slots[surface::BOARD] = board;
            slots[surface::PLUG] = [shiver(t), t, duck.x, duck.y];
            for (k, four) in floats.as_chunks::<4>().0.iter().enumerate() {
                slots[surface::FLOATS + k] = *four;
            }
        }
    }
}
