//! What the air, the clouds and the water of the Deep Sky do to the player: they weigh a third, a
//! cloud gives and throws them up again, higher the harder they came, and whoever misses all of them
//! is rolled along by the great cloud below and thrown back to an island.

use relic::prelude::*;

use super::super::plan::{self, Berth, CLOUD, EDGE, ISLANDS, MIDDLE, PUFFS, SURFACE};
use crate::interact::film::Acts;
use crate::zones::whale::body;

/// What the player weighs in the air, in multiples of what they are used to.
pub const PULL: f32 = 1.0 / 3.0;
/// The same in metres per second squared.
pub const WEIGHT: f32 = 18.0 * PULL;
/// How fast a cloud throws one up at least and at most, and by how much more than one came down.
const LEAST: f32 = 6.6;
const MOST: f32 = 13.0;
const MORE: (f32, f32) = (1.12, 1.4);
/// By how much more a cloud throws whoever came through a hoop, and it is a good throw at least.
pub const LIFTS: f32 = 1.25;
/// How far over the island whoever is thrown back to it flies.
const OVER: f32 = 4.6;
/// How far from its middle they come up past it, in its own radii and metres.
const CLEAR: (f32, f32) = (1.12, 1.4);
/// How fast the great cloud rolls one along at least and at most.
const ROLLS: (f32, f32) = (4.5, 8.5);
/// How fast the parasol lets one down, and carries one along.
const DRIFTS: (f32, f32) = (1.0, 5.4);

/// Something soft that throws up whoever comes down on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Soft {
    Puff(usize),
    /// Her back.
    Whale,
}

/// How the player moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flight {
    /// By themselves.
    Own,
    /// Down into something soft and out of it at so many metres per second; it gives by `give`
    /// metres.
    Sunk { on: Soft, out: f32, give: f32 },
    /// The great cloud rolls them out from under the island they are to be thrown to.
    Rolled { to: usize },
    /// They fly there.
    Thrown { to: usize },
}

/// What there is to know of the player.
#[derive(Clone, Copy, Debug)]
pub struct Walks {
    pub feet: Vec3,
    pub velocity: Vec3,
    pub look: Vec3,
    pub wet: bool,
    /// Where she is, while she hangs still.
    pub whale: Option<Berth>,
    /// How much more than usual the next bounce throws them, once: `1.0`, or [`LIFTS`].
    pub lift: f32,
    /// The beat of the parasol, if they have it.
    pub parasol: Option<f32>,
}

/// The height of cloud `index` at `at`, if it is over or under it.
pub fn puff_top(index: usize, at: Vec3) -> Option<f32> {
    let puff = PUFFS.get(index)?;
    let k = (at - puff.at).with_y(0.0).length() / puff.radius;
    (k < 1.0).then_some(puff.at.y - 0.55 * k * k)
}

/// Her back, belly and half width at `s` of her length, on her own scale.
fn girth(s: f32) -> Option<(f32, f32, f32)> {
    use std::f32::consts::{FRAC_PI_2, PI};
    (0.0..body::STUMP).contains(&s).then(|| {
        (
            body::skin(s, 0.0).y,
            body::skin(s, PI).y,
            body::skin(s, FRAC_PI_2).x,
        )
    })
}

/// How far `at` is within `spare` metres of her skin and the way out, where she is at `berth`.
pub fn against(berth: &Berth, at: Vec3, spare: f32) -> Option<(f32, Vec3)> {
    let own = berth.own(at);
    let (top, bottom, wide) = girth(own.z / body::LENGTH + 0.5)?;
    let spare = spare / plan::SIZE;
    let tall = if own.y > 0.0 { top } else { -bottom }.max(0.05) + spare;
    let wide = wide.max(0.05) + spare;
    let k = Vec2::new(own.x / wide, own.y / tall);
    let out = Vec2::new(k.x / wide, k.y / tall).normalize_or(Vec2::Y);
    let inside = 1.0 - k.length();
    (inside > 0.0).then(|| {
        let deep = inside * wide.min(tall) * plan::SIZE;
        (deep, berth.turn * Vec3::new(out.x, out.y, 0.0))
    })
}

/// The island a player at `feet` is thrown back to: the nearest that can be reached on foot.
fn nearest(feet: Vec3) -> usize {
    let far = |index: usize| {
        let island = ISLANDS[index];
        (feet - island.at).with_y(0.0).length() - island.radius
    };
    (0..plan::BEACH)
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .unwrap_or(plan::LAWN)
}

/// `from` moved towards `to` at a `rate` per second.
fn towards(from: f32, to: f32, rate: f32, dt: f32) -> f32 {
    to + (from - to) * (-rate * dt).exp()
}

impl Flight {
    /// Moves on by `dt` seconds. Returns how fast the player goes from here, where that is not up to
    /// them.
    pub fn step(&mut self, dt: f32, walks: &Walks, sag: &mut [f32]) -> Option<Vec3> {
        if walks.wet {
            *self = Self::Own;
            return swims(dt, walks);
        }
        let Walks { feet, velocity, .. } = *walks;
        // Down into the great cloud, wherever that happens.
        if feet.y < CLOUD && velocity.y <= 0.5 && !matches!(self, Self::Rolled { .. }) {
            *self = Self::Rolled { to: nearest(feet) };
        }
        match *self {
            Self::Own => {
                if velocity.y < 0.0
                    && let Some(on) = soft_under(walks)
                {
                    let fell = -velocity.y;
                    let out = (fell * MORE.0 + MORE.1).clamp(LEAST, MOST);
                    let out = if walks.lift > 1.0 {
                        (out * walks.lift).max(MOST)
                    } else {
                        out
                    };
                    let give = (fell * 0.11).clamp(0.22, 1.1);
                    *self = Self::Sunk { on, out, give };
                    return Some(velocity);
                }
                glides(dt, walks)
            }
            Self::Sunk { on, out, give } => {
                // Over its edge while it gave: it throws one all the same.
                let Some(deep) = depth(on, walks).map(|deep| deep.max(0.0)) else {
                    *self = Self::Own;
                    return Some(velocity.with_y(out));
                };
                if let Soft::Puff(index) = on
                    && let Some(sag) = sag.get_mut(index)
                {
                    *sag = sag.max(deep);
                }
                let mut up = velocity.y;
                // At the bottom of it only the weight of the last tick is left.
                if up < -WEIGHT * dt - 0.05 {
                    // As a spring would, but the same distance however fast.
                    let slows = (up * up).max(1.0) / (2.0 * (give - deep).max(0.06));
                    up = (up + (WEIGHT + slows) * dt).min(0.0);
                } else if deep > 0.02 {
                    up += (WEIGHT + out * out / (2.0 * give)) * dt;
                    up = up.min(out);
                } else {
                    up = up.max(out);
                    *self = Self::Own;
                }
                if deep <= 0.0 && up >= 0.0 {
                    up = up.max(out);
                    *self = Self::Own;
                }
                Some(velocity.with_y(up))
            }
            Self::Rolled { to } => {
                let island = ISLANDS[to];
                let off = (feet - island.at).with_y(0.0);
                let out = off.normalize_or(Vec3::Z);
                let clear = island.radius * CLEAR.0 + CLEAR.1;
                let short = clear - off.length();
                let mut speed = velocity;
                // Never so slowly that somebody who walks against it could stay where they are.
                let pace = if short > 0.0 {
                    (short * 3.0).clamp(ROLLS.0, ROLLS.1)
                } else {
                    0.0
                };
                speed.x = towards(speed.x, out.x * pace, 14.0, dt);
                speed.z = towards(speed.z, out.z * pace, 14.0, dt);
                // It gives like a feather bed, and brings one up again.
                let lies = (CLOUD - 1.2 - feet.y) * 2.6;
                speed.y = towards(speed.y, lies.clamp(-6.0, 9.0), 4.5, dt) + WEIGHT * dt;
                if short < 0.25 && speed.y > -1.0 {
                    let high = (island.at.y + OVER - feet.y).max(3.0);
                    speed.y = (2.0 * WEIGHT * high).sqrt();
                    *self = Self::Thrown { to };
                }
                Some(speed)
            }
            Self::Thrown { to } => {
                let island = ISLANDS[to];
                let over = feet.y - island.at.y;
                if velocity.y <= 0.0 && over < 0.25 || velocity.y == 0.0 {
                    *self = Self::Own;
                    return None;
                }
                let off = (feet - island.at).with_y(0.0);
                let want = if over < 0.5 {
                    // Up past its edge.
                    let clear = island.radius * CLEAR.0 + CLEAR.1;
                    off.normalize_or(Vec3::Z) * (clear - off.length()).clamp(-6.0, 6.0) * 2.0
                } else {
                    let up = velocity.y;
                    let left = (up + (up * up + 2.0 * WEIGHT * over).sqrt()) / WEIGHT;
                    let lands = island.at + Vec3::new(island.lands.x, 0.0, island.lands.y);
                    ((lands - feet).with_y(0.0) / (left - 0.15).max(0.3)).clamp_length_max(9.0)
                };
                Some(Vec3::new(
                    towards(velocity.x, want.x, 6.0, dt),
                    velocity.y,
                    towards(velocity.z, want.z, 6.0, dt),
                ))
            }
        }
    }

    /// What is to be heard of it, coming from `was`.
    pub fn sound(self, was: Self, walks: &Walks, acts: &mut Acts) {
        match (was, self) {
            (Self::Own | Self::Thrown { .. }, Self::Sunk { on, give, .. }) => {
                // Every cloud has its own note.
                let name = match on {
                    Soft::Puff(index) => match index % 5 {
                        0 => "sky-puff-1",
                        1 => "sky-puff-2",
                        2 => "sky-puff-3",
                        3 => "sky-puff-4",
                        _ => "sky-puff-5",
                    },
                    Soft::Whale => "sky-flank",
                };
                acts.cue(name, walks.feet, 0.4 + 0.6 * give);
            }
            (was, Self::Rolled { .. }) if !matches!(was, Self::Rolled { .. }) => {
                acts.cue("sky-roll", walks.feet, 1.0);
            }
            (Self::Rolled { .. }, Self::Thrown { .. }) => acts.cue("sky-throw", walks.feet, 1.0),
            _ => {}
        }
    }
}

/// How deep the player is in something soft.
fn depth(on: Soft, walks: &Walks) -> Option<f32> {
    match on {
        Soft::Puff(index) => Some(puff_top(index, walks.feet)? - walks.feet.y),
        Soft::Whale => against(walks.whale.as_ref()?, walks.feet, 0.0).map(|(deep, _)| deep),
    }
}

/// What is soft right under the player.
fn soft_under(walks: &Walks) -> Option<Soft> {
    let puff = (0..PUFFS.len()).find(|index| {
        puff_top(*index, walks.feet).is_some_and(|top| (0.0..1.6).contains(&(top - walks.feet.y)))
    });
    puff.map(Soft::Puff).or_else(|| {
        let (_, out) = against(walks.whale.as_ref()?, walks.feet, 0.0)?;
        (out.y > 0.45).then_some(Soft::Whale)
    })
}

/// In the air, by oneself: her flanks turn one away, the edge of the world does, and the parasol
/// carries one.
fn glides(dt: f32, walks: &Walks) -> Option<Vec3> {
    let mut speed = walks.velocity;
    if walks.parasol.is_some() && speed.y < -DRIFTS.0 {
        speed.y = towards(speed.y, -DRIFTS.0, 5.0, dt) + WEIGHT * dt;
        let flat = speed.with_y(0.0);
        if flat.length() > 0.9 {
            let faster = (flat.length() + 14.0 * dt).min(DRIFTS.1);
            let flat = flat.normalize_or_zero() * faster;
            (speed.x, speed.z) = (flat.x, flat.z);
        }
    }
    speed = turned_away(speed, walks);
    speed = held_in(speed, walks.feet, dt);
    (speed != walks.velocity).then_some(speed)
}

/// In the water.
fn swims(dt: f32, walks: &Walks) -> Option<Vec3> {
    let mut speed = walks.velocity;
    if let Some(beat) = walks.parasol {
        // Like a jellyfish: it shuts, and pulls whoever holds it along.
        if (0.55..0.8).contains(&beat) {
            speed += walks.look * (15.0 * dt);
        }
    }
    let over = walks.feet.y + 2.0 - SURFACE;
    if over > 0.0 {
        speed.y = speed.y.min(-over * 2.0);
    }
    speed = turned_away(speed, walks);
    speed = held_in(speed, walks.feet, dt);
    (speed != walks.velocity).then_some(speed)
}

/// Nobody gets into her.
fn turned_away(speed: Vec3, walks: &Walks) -> Vec3 {
    let Some(berth) = &walks.whale else {
        return speed;
    };
    let mut speed = speed;
    for up in [0.3, 1.5] {
        if let Some((deep, out)) = against(berth, walks.feet + Vec3::Y * up, 0.35) {
            if !walks.wet && out.y > 0.45 {
                continue;
            }
            let into = speed.dot(out);
            speed += out * ((deep * 5.0).min(3.0) - into).max(0.0);
        }
    }
    speed
}

/// The further one gets from the middle of it all, the harder the way back pulls.
fn held_in(speed: Vec3, feet: Vec3, dt: f32) -> Vec3 {
    let off = (feet - MIDDLE).with_y(0.0);
    let past = off.length() - EDGE;
    if past <= 0.0 {
        return speed;
    }
    speed - off.normalize_or_zero() * (past * 6.0 + 4.0).min(40.0) * dt
}
