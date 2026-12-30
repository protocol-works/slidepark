//! What the air, the clouds and the water of the Deep Sky do to the player: they weigh a third, a
//! cloud gives and throws them up again, higher the harder they came, and whoever misses all of them
//! is rolled along by the great cloud below and thrown back to an island. Whoever holds a star that wants
//! up to her is borne by it. While the whale waits for whoever woke her, every one of these throws leads up
//! onto her back.

use relic::prelude::*;

use super::super::plan::{self, CLOUD, EDGE, ISLANDS, LAMP, LAMP_TOP, MIDDLE, PUFFS, SURFACE};
use super::hull::Hull;
use crate::interact::film::Acts;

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
/// How fast they fly there at most, along the ground.
const THROWN: f32 = 9.0;
/// How far over the island whoever is thrown back to it flies.
const OVER: f32 = 4.6;
/// How far from its middle they come up past it, in its own radii and metres.
const CLEAR: (f32, f32) = (1.12, 1.4);
/// How fast the great cloud rolls one along at least and at most.
const ROLLS: (f32, f32) = (4.5, 8.5);
/// How far beside a roof they are thrown up past it.
const SPARE: f32 = 0.65;
/// How far from the middle of her they are thrown up past her.
const FLANK: f32 = 8.5;
/// How fast the parasol lets one down, and carries one along; and how much faster down who looks there.
const DRIFTS: (f32, f32) = (1.0, 5.4);
const DIVES: f32 = 2.4;

/// How low, and how high, a star bears whoever holds it: over the great cloud, and before her flank.
pub const BORNE: (f32, f32) = (CLOUD + 4.0, 12.0);
/// Up to here it takes them quickly, whichever way they look: lower down there is nothing but cloud to see.
const SEES: f32 = 0.5;
/// How fast it takes them up from deep down, up towards her, and down again if they look there; and how fast
/// out from under what is over them.
const BEARS: (f32, f32, f32, f32) = (2.6, 0.75, 1.3, 2.2);
/// How fast a swimmer still is right before something they could take, and from how near and how far off the
/// eyes they slow down for it.
const SLOWS: (f32, f32, f32) = (1.0, 1.6, 5.5);
const FASTEST: f32 = 6.0;
/// How near to the lamp post the water leads a swimmer round it.
const ROUND_POST: (f32, f32) = (0.55, 1.1);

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
    /// They fly from there up onto her back, since so many seconds.
    Raised { from: Vec3, since: f32 },
}

/// What there is to know of the player.
#[derive(Clone, Copy, Debug)]
pub struct Walks {
    pub feet: Vec3,
    pub velocity: Vec3,
    pub look: Vec3,
    pub wet: bool,
    /// Her, where nobody gets into her, and whether she throws up again who comes down on her.
    pub whale: Option<Hull>,
    pub bounces: bool,
    /// How much more than usual the next bounce throws them, once: `1.0`, or [`LIFTS`].
    pub lift: f32,
    /// The beat of the parasol, if they have it.
    pub parasol: Option<f32>,
    /// Where on her back every throw leads now.
    pub calls: Option<Vec3>,
    /// Whether they hold a star that wants up to her, in the air.
    pub borne: bool,
    /// The nearest thing they could take, if their hands are empty.
    pub near: Option<Vec3>,
}

/// The height of cloud `index` at `at`, if it is over or under it.
pub fn puff_top(index: usize, at: Vec3) -> Option<f32> {
    let puff = PUFFS.get(index)?;
    let k = (at - puff.at).with_y(0.0).length() / puff.radius;
    (k < 1.0).then_some(puff.at.y - 0.55 * k * k)
}

/// The island a player at `feet` is thrown back to: the nearest that can be reached on foot.
pub fn nearest(feet: Vec3) -> usize {
    let far = |index: usize| {
        let island = ISLANDS[index];
        (feet - island.at).with_y(0.0).length() - island.radius
    };
    (0..plan::BEACH)
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .unwrap_or(plan::LAWN)
}

/// How somebody comes down who hangs in the air at `feet` and goes at `velocity`, only because the sea or a star had
/// them there: onto the free place of the nearest island they can get to before they are lower than it. Not from
/// over `hull`, the beach or the board: there they get where they want.
pub fn let_down(feet: Vec3, velocity: Vec3, hull: &Hull) -> Option<Flight> {
    let beach = ISLANDS[plan::BEACH];
    let over_beach =
        (feet - beach.at).with_y(0.0).length() < beach.radius && feet.y > beach.at.y - 1.0;
    let over_her = (hull.back(feet)).is_some_and(|(high, _)| feet.y > high - 1.0);
    let on = Vec2::new(feet.x, feet.z);
    let over_board = (plan::ROOFS.iter()).any(|roof| roof.over(on, on, 0.4) && feet.y > roof.under);
    if over_beach || over_her || over_board {
        return None;
    }
    let far = |to: usize| {
        let island = ISLANDS[to];
        let lands = island.at + Vec3::new(island.lands.x, 0.0, island.lands.y);
        (lands - feet).with_y(0.0).length()
    };
    (0..plan::BEACH)
        .filter(|to| {
            let over = feet.y - ISLANDS[*to].at.y - 0.5;
            let lasts =
                (velocity.y + (velocity.y.powi(2) + 2.0 * WEIGHT * over).max(0.0).sqrt()) / WEIGHT;
            // They have to gather speed first.
            over > 0.0 && far(*to) < THROWN * (lasts - 0.3)
        })
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .map(|to| Flight::Thrown { to })
}

/// Where they come up past island `to` from below, on the side they are on: clear of its rock, and of
/// what is built out over its edge, also on the way in from there. `Err` is the way round to such a place.
fn clears(to: usize, feet: Vec3) -> Result<Vec3, Vec3> {
    let island = ISLANDS[to];
    let out = (feet - island.at).with_y(0.0).normalize_or(Vec3::Z);
    let up = island.at + out * (island.radius * CLEAR.0 + CLEAR.1);
    let lands = Vec2::new(island.at.x, island.at.z) + island.lands;
    let from = Vec2::new(up.x, up.z);
    let blocked = plan::ROOFS.iter().any(|roof| {
        // Over a low one they only have to come up beside it.
        let past = roof.under < island.at.y + 0.5;
        roof.over(from, if past { from } else { lands }, SPARE)
    });
    if !blocked {
        return Ok(out);
    }
    // Round the island, towards the side they come down on.
    let round = Vec3::new(-out.z, 0.0, out.x);
    let side = round.x * island.lands.x + round.z * island.lands.y;
    Err(round * if side < 0.0 { -1.0 } else { 1.0 })
}

/// How long it takes from `from` up to `to` on her back.
fn rises(from: Vec3, to: Vec3) -> f32 {
    (from.distance(to) / 8.0).clamp(2.6, 4.6)
}

/// Where somebody is on the way there, `k` of it, and how fast they go, for all of it. They leave
/// straight up, until they are past the island they come from, go round her flank, and come down on her
/// from above.
pub fn raised(from: Vec3, to: Vec3, k: f32) -> (Vec3, Vec3) {
    /// How much of the way goes straight up.
    const UP: f32 = 0.16;
    let side = if from.z < to.z { -1.0 } else { 1.0 };
    let past = to + Vec3::Z * (side * 15.0);
    // Along the floor of it: slow at both ends.
    let t = ((k - UP) / (1.0 - UP)).clamp(0.0, 1.0);
    let (q, faster) = (t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / (1.0 - UP));
    let flat = from.lerp(past, q).lerp(past.lerp(to, q), q);
    let pace = ((past - from).lerp(to - past, q)) * (2.0 * faster);
    // And up.
    let (a, d) = (from.y, to.y);
    let (b, c) = (a + (d - a).max(8.0) * 0.75, d + 10.0);
    let j = 1.0 - k;
    let high = a * j * j * j + 3.0 * b * j * j * k + 3.0 * c * j * k * k + d * k * k * k;
    let climb = 3.0 * ((b - a) * j * j + 2.0 * (c - b) * j * k + (d - c) * k * k);
    (flat.with_y(high), pace.with_y(climb))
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
        if feet.y < CLOUD
            && !walks.borne
            && velocity.y <= 0.5
            && !matches!(self, Self::Rolled { .. })
        {
            *self = Self::Rolled { to: nearest(feet) };
        }
        let sinks = *self;
        let speed = self.goes(dt, walks, sag, velocity);
        // Out of a cloud while she calls: up onto her back.
        if let (
            Self::Sunk {
                on: Soft::Puff(_), ..
            },
            Self::Own,
            Some(back),
        ) = (sinks, *self, walks.calls)
        {
            *self = Self::Raised {
                from: feet,
                since: 0.0,
            };
            return Some(raised(feet, back, 0.0).1 / rises(feet, back));
        }
        speed
    }

    /// [`Self::step`], in the air.
    fn goes(&mut self, dt: f32, walks: &Walks, sag: &mut [f32], velocity: Vec3) -> Option<Vec3> {
        let feet = walks.feet;
        match *self {
            Self::Own | Self::Rolled { .. } | Self::Thrown { .. } if walks.borne => {
                *self = Self::Own;
                borne(dt, walks)
            }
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
                let free = clears(to, feet);
                let mut round = free.err().unwrap_or(Vec3::ZERO) * ROLLS.0;
                // Out from under her as well, if it is her they go to.
                let aside = walks.calls.map_or(f32::MAX, |back| feet.z - back.z);
                let hers = aside.abs() < FLANK;
                if hers {
                    round.z += ROLLS.1.copysign(aside);
                }
                let mut speed = velocity;
                // Never so slowly that somebody who walks against it could stay where they are.
                let pace = if short > 0.0 {
                    (short * 3.0).clamp(ROLLS.0, ROLLS.1)
                } else {
                    0.0
                };
                speed.x = towards(speed.x, out.x * pace + round.x, 14.0, dt);
                speed.z = towards(speed.z, out.z * pace + round.z, 14.0, dt);
                // It gives like a feather bed, and brings one up again.
                let lies = (CLOUD - 1.2 - feet.y) * 2.6;
                speed.y = towards(speed.y, lies.clamp(-6.0, 9.0), 4.5, dt) + WEIGHT * dt;
                if let Some(back) = walks.calls
                    && short < 0.25
                    && free.is_ok()
                    && !hers
                    && speed.y > -1.0
                {
                    *self = Self::Raised {
                        from: feet,
                        since: 0.0,
                    };
                    return Some(raised(feet, back, 0.0).1 / rises(feet, back));
                }
                if walks.calls.is_none() && short < 0.25 && free.is_ok() && speed.y > -1.0 {
                    let high = (island.at.y + OVER - feet.y).max(3.0);
                    speed.y = (2.0 * WEIGHT * high).sqrt();
                    *self = Self::Thrown { to };
                }
                Some(speed)
            }
            Self::Raised { from, since } => {
                let since = since + dt;
                let Some(back) = walks.calls else {
                    *self = Self::Own;
                    return None;
                };
                let lasts = rises(from, back);
                // Down on her, or against something on the way.
                if since > lasts + 0.8 || since > 0.2 && velocity.y == 0.0 {
                    *self = Self::Own;
                    return None;
                }
                *self = Self::Raised { from, since };
                let (at, way) = raised(from, back, (since / lasts).min(1.0));
                let speed = way / lasts + (at - feet) * 3.0;
                Some(speed + Vec3::Y * (WEIGHT * dt))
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
                    ((lands - feet).with_y(0.0) / (left - 0.15).max(0.3)).clamp_length_max(THROWN)
                };
                let speed = Vec3::new(
                    towards(velocity.x, want.x, 6.0, dt),
                    velocity.y,
                    towards(velocity.z, want.z, 6.0, dt),
                );
                Some(turned_away(speed, walks))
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
            (Self::Rolled { .. }, Self::Thrown { .. })
            | (Self::Rolled { .. } | Self::Sunk { .. }, Self::Raised { .. }) => {
                acts.cue("sky-throw", walks.feet, 1.0);
            }
            _ => {}
        }
    }
}

/// How deep the player is in something soft.
fn depth(on: Soft, walks: &Walks) -> Option<f32> {
    match on {
        Soft::Puff(index) => Some(puff_top(index, walks.feet)? - walks.feet.y),
        Soft::Whale if !walks.bounces => None,
        Soft::Whale => (walks.whale.as_ref()?.against(walks.feet, 0.0)).map(|(deep, _)| deep),
    }
}

/// What is soft right under the player.
fn soft_under(walks: &Walks) -> Option<Soft> {
    let puff = (0..PUFFS.len()).find(|index| {
        puff_top(*index, walks.feet).is_some_and(|top| (0.0..1.6).contains(&(top - walks.feet.y)))
    });
    puff.map(Soft::Puff).or_else(|| {
        let (_, out) = walks.whale.as_ref()?.against(walks.feet, 0.0)?;
        (walks.bounces && out.y > 0.45).then_some(Soft::Whale)
    })
}

/// The way out from under what hangs over somebody at `feet`, if anything does: an island, something built out
/// over the edge of one, or a cloud.
fn from_under(feet: Vec3) -> Option<Vec3> {
    let round = ISLANDS
        .iter()
        .map(|island| (island.at, island.radius + 0.9, island.deep))
        .chain(PUFFS.iter().map(|puff| (puff.at, puff.radius + 0.3, 1.6)));
    for (at, wide, deep) in round {
        let off = (feet - at).with_y(0.0);
        if off.length() < wide && (at.y - deep - 5.0..at.y - 0.6).contains(&feet.y) {
            return Some(off.normalize_or(Vec3::Z));
        }
    }
    let on = Vec2::new(feet.x, feet.z);
    let roof = plan::ROOFS
        .iter()
        .find(|roof| roof.over(on, on, 0.7) && (roof.under - 5.0..roof.under).contains(&feet.y))?;
    // Out by the nearest of its long sides.
    let (size, off) = (roof.to - roof.from, on - (roof.from + roof.to) * 0.5);
    Some(if size.x > size.y {
        Vec3::Z * if off.y < 0.0 { -1.0 } else { 1.0 }
    } else {
        Vec3::X * if off.x < 0.0 { -1.0 } else { 1.0 }
    })
}

/// Where somebody at `feet` in the depths comes out over the great cloud: beside every island.
pub fn above(feet: Vec3) -> Vec3 {
    let mut at = feet.with_y(BORNE.0);
    // Out from under one it may be under the next.
    for _ in 0..8 {
        let Some(out) = from_under(at) else { break };
        at += out * 1.5;
    }
    at
}

/// In the air with a star in the hand that wants up to her: on an island one walks as ever, beside it one is
/// borne, gently up, and down only as far as one looks there.
fn borne(dt: f32, walks: &Walks) -> Option<Vec3> {
    let Walks { feet, velocity, .. } = *walks;
    let over = from_under(feet);
    if velocity.y == 0.0 && over.is_none() {
        return None;
    }
    let high = BORNE.1;
    let wish = if feet.y < SEES {
        BEARS.0 * ((SEES + 0.6 - feet.y) / 1.5).min(1.0)
    } else {
        let up = BEARS.1 * ((high - feet.y) / 3.0).clamp(-1.0, 1.0);
        let down = ((-walks.look.y - 0.42) / 0.3).clamp(0.0, 1.0);
        let down = down * ((feet.y - SEES) / 2.0).clamp(0.0, 1.0);
        up + (-BEARS.2 - up) * down
    };
    let mut speed = velocity;
    speed.y = towards(speed.y, wish, 4.0, dt) + WEIGHT * dt;
    if let Some(out) = over {
        let has = speed.dot(out);
        speed += out * (towards(has, BEARS.3.max(has), 5.0, dt) - has);
    }
    speed = turned_away(speed, walks);
    Some(held_in(speed, feet, dt))
}

/// In the air, by oneself: her flanks turn one away, the edge of the world does, and the parasol
/// carries one.
fn glides(dt: f32, walks: &Walks) -> Option<Vec3> {
    let mut speed = walks.velocity;
    let sinks = DRIFTS.0 + DIVES * ((-walks.look.y - 0.25) / 0.6).clamp(0.0, 1.0);
    if walks.parasol.is_some() && speed.y < -DRIFTS.0 {
        speed.y = towards(speed.y, -sinks, 5.0, dt) + WEIGHT * dt;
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
    if let Some(near) = walks.near {
        // Nobody shoots past what they came for.
        let off = near - walks.feet - Vec3::Y * 1.6;
        let far = ((off.length() - SLOWS.1) / (SLOWS.2 - SLOWS.1)).clamp(0.0, 1.0);
        if speed.dot(off) > 0.0 && far < 1.0 {
            speed = speed.clamp_length_max(SLOWS.0 + (FASTEST - SLOWS.0) * far);
        }
    }
    speed = past_the_post(speed, walks.feet);
    let over = walks.feet.y + 2.0 - SURFACE;
    if over > 0.0 {
        speed.y = speed.y.min(-over * 2.0);
    }
    speed = turned_away(speed, walks);
    speed = held_in(speed, walks.feet, dt);
    (speed != walks.velocity).then_some(speed)
}

/// Round the lamp post: whoever swims right at it slides past.
fn past_the_post(speed: Vec3, feet: Vec3) -> Vec3 {
    let off = (feet - LAMP).with_y(0.0);
    let near = (ROUND_POST.1 - off.length()) / (ROUND_POST.1 - ROUND_POST.0);
    if near <= 0.0 || !(-1.8..LAMP_TOP).contains(&(feet.y - LAMP.y)) {
        return speed;
    }
    let out = off.normalize_or(Vec3::X);
    let into = -speed.dot(out);
    if into <= 0.0 {
        return speed;
    }
    let side = Vec3::new(-out.z, 0.0, out.x);
    let side = side * if speed.dot(side) < 0.0 { -1.0 } else { 1.0 };
    speed + (out + side) * (into * near.min(1.0))
}

/// Nobody gets into her.
fn turned_away(speed: Vec3, walks: &Walks) -> Vec3 {
    let Some(hull) = &walks.whale else {
        return speed;
    };
    let mut speed = speed;
    // Twice for a swimmer: what leads away from her below must not lead into her above.
    let points: &[f32] = if walks.wet {
        &[0.3, 1.0, 1.7, 1.0, 0.3, 1.7]
    } else {
        &[0.3, 1.5]
    };
    for up in points {
        let at = walks.feet + Vec3::Y * up;
        let skin = if walks.wet {
            hull.shuts(at, 0.6)
        } else {
            hull.against(at, 0.35)
        };
        if let Some((deep, out)) = skin {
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
