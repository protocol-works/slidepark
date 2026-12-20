//! The ways of what floats on the long pool when it is let out: round the drain while there is
//! water, then aground, one after another, the end over the higher tiles first.

use relic::prelude::*;

use super::whirl::{self, SECONDS};
use super::{DRAIN, POOL_X, POOL_Z, SLOPE_Z, pool_floor};

/// Pictures of a path per second.
pub(super) const RATE: f32 = 30.0;

/// Something afloat before its path is known.
#[derive(Clone)]
pub(super) struct Afloat {
    pub(super) node: NodeId,
    pub(super) at: Vec2,
    pub(super) yaw: f32,
    /// Its radius in plan, and half of what it lies on: across and along.
    pub(super) wide: f32,
    pub(super) lies: Vec2,
    /// The radius of its circle round the drain, and where that has shrunk to by the time the
    /// water gives out; and how much of the pull takes hold of it.
    pub(super) near: (f32, f32),
    pub(super) pull: f32,
    /// How far its middle is above the waterline, and above the floor.
    pub(super) ride: f32,
    pub(super) rest: f32,
    pub(super) kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// So long that the turning water lays it across the pull: how far its ends, each as round as
    /// it is wide, are from its middle.
    Long(f32),
    Round,
    /// A disc that the last of the water sets on its edge: it rolls down the slope.
    Rolls,
}

/// Where a thing is at one moment, and whether there is water under it.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) at: Vec3,
    pub(super) turn: Quat,
    pub(super) wet: bool,
}

/// How a thing moves from one picture to the next.
struct Going {
    at: Vec2,
    yaw: f32,
    /// The slope it lies at, how far it rocks beside that, and how fast.
    slope: Vec2,
    rock: Vec2,
    rate: Vec2,
    roll: Roll,
    fly: Fly,
}

/// Whether a gulp has thrown it clear of the water: how high it is and how fast it rises.
#[derive(Clone, Copy)]
enum Fly {
    /// On the water or the tiles, this high.
    On(f32),
    Up {
        high: f32,
        speed: f32,
    },
}

/// The fastest a gulp throws anything up, and how hard everything falls.
const THROWN: f32 = 1.5;
const FALLS: f32 = 9.81;

/// A disc on its edge.
#[derive(Clone, Copy)]
enum Roll {
    Not,
    /// For how long, which way, how far and how fast.
    On {
        since: f32,
        way: Vec2,
        far: f32,
        speed: f32,
    },
    /// Fallen over: since when, which way it had come and how far.
    Over {
        since: f32,
        way: Vec2,
        far: f32,
    },
}

/// The paths of all of them, worked out together so that they push each other aside.
pub(super) fn paths(things: &[Afloat]) -> Vec<Vec<Place>> {
    let mut going: Vec<Going> = things
        .iter()
        .map(|t| Going {
            at: t.at,
            yaw: t.yaw,
            slope: Vec2::ZERO,
            rock: Vec2::ZERO,
            rate: Vec2::ZERO,
            roll: Roll::Not,
            fly: Fly::On(f32::MAX),
        })
        .collect();
    let mut paths: Vec<Vec<Place>> = things.iter().map(|_| Vec::new()).collect();
    for step in 0..=(SECONDS * RATE) as usize {
        let t = step as f32 / RATE;
        for (k, thing) in things.iter().enumerate() {
            let before = paths[k].last().is_none_or(|p| p.wet);
            let place = going[k].lie(thing, t, before, k);
            paths[k].push(place);
        }
        carry(things, &mut going, t);
    }
    paths
}

impl Going {
    /// How it lies at `t`, `1 / RATE` after the last time. `afloat` is whether it was then.
    fn lie(&mut self, thing: &Afloat, t: f32, afloat: bool, k: usize) -> Place {
        let dt = 1.0 / RATE;
        let centre = Vec2::new(DRAIN.x, DRAIN.z);
        let water = |p: Vec2| whirl::height(p.distance(centre), t) + thing.ride;
        let floor = |p: Vec2| pool_floor(p.y) + thing.rest;
        let (across, along) = (
            Vec2::new(self.yaw.cos(), -self.yaw.sin()),
            Vec2::new(self.yaw.sin(), self.yaw.cos()),
        );
        // It lies on four points, each on the water or, where that is too low, on the tiles.
        let on = |p: Vec2| water(p).max(floor(p));
        let pair = |way: Vec2| (on(self.at + way), on(self.at - way));
        let (a, b) = (pair(across * thing.lies.x), pair(along * thing.lies.y));
        let slope = across * ((a.0 - a.1) / (2.0 * thing.lies.x))
            + along * ((b.0 - b.1) / (2.0 * thing.lies.y));
        self.slope = slope.clamp_length_max(0.6);
        let wet = water(self.at) > floor(self.at);

        // Put down, it rocks on its edges until that has died away.
        if afloat && !wet {
            let way = Vec2::from_angle(k as f32 * 2.4);
            self.rate += way * (0.9 + 0.5 * (k as f32 * 1.7).sin());
        }
        let (stiff, dull) = if wet { (60.0, 9.0) } else { (130.0, 3.4) };
        self.rate += (self.rock * -stiff - self.rate * dull) * dt;
        self.rock += self.rate * dt;

        let up = self.slope + self.rock;
        let lift = (self.rock.dot(across) * thing.lies.x).abs()
            + (self.rock.dot(along) * thing.lies.y).abs();
        let middle = (a.0 + a.1 + b.0 + b.1) * 0.25;
        let high = self.fly(middle.max(on(self.at)) + lift, t, k);
        let up = Vec3::new(-up.x, 1.0, -up.y).normalize_or(Vec3::Y);
        let flat = Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(self.yaw);
        let place = Place {
            at: Vec3::new(self.at.x, high, self.at.y),
            turn: flat,
            wet,
        };
        if wet {
            // Back in the water it floats as before.
            self.roll = Roll::Not;
        }
        let sloping = self.at.y > SLOPE_Z.1 + 0.4 || !matches!(self.roll, Roll::Not);
        if thing.kind == Kind::Rolls && !wet && sloping {
            self.roll(thing, place, dt)
        } else {
            place
        }
    }

    /// How high it is where the water or the tiles would carry it at `lies`: a gulp goes down again
    /// faster than what it has thrown up.
    fn fly(&mut self, lies: f32, t: f32, k: usize) -> f32 {
        let dt = 1.0 / RATE;
        let (speed, was) = match self.fly {
            Fly::On(was) => (((lies - was) / dt).clamp(0.0, THROWN), was),
            Fly::Up { high, speed } => (speed, high),
        };
        let speed = speed - FALLS * dt;
        let high = was + speed * dt;
        // A hair above the water is on it.
        if t < whirl::GULPS[0].0 || high < lies + 0.002 {
            if let Fly::Up { .. } = self.fly {
                // It comes down on one side of its bottom.
                let way = Vec2::from_angle(k as f32 * 2.4 + t * 7.0);
                self.rate += way * (2.0 * (-speed).clamp(0.0, 2.0));
            }
            self.fly = Fly::On(lies);
            lies
        } else {
            // In the air it tips.
            self.rate += Vec2::from_angle(k as f32 * 2.4) * (7.0 * dt);
            self.fly = Fly::Up { high, speed };
            high
        }
    }

    /// Rolls a disc on by `dt` from where it lies flat in `place`.
    fn roll(&mut self, thing: &Afloat, place: Place, dt: f32) -> Place {
        let down = (Vec2::new(DRAIN.x, DRAIN.z) - self.at).normalize_or(Vec2::NEG_Y);
        self.roll = match self.roll {
            Roll::Not => Roll::On {
                since: 0.0,
                way: down,
                far: 0.0,
                speed: 0.0,
            },
            Roll::On {
                since,
                way,
                far,
                speed,
            } => {
                let pushed = if self.at.y > SLOPE_Z.1 {
                    -1.30 * way.y - 0.15
                } else {
                    -0.75
                };
                let speed = speed + pushed * dt;
                // A wall stops it, too.
                let wall = (POOL_X - self.at.x.abs()).min(self.at.y - POOL_Z.0) < thing.wide + 0.03;
                if wall || (speed < 0.12 && since > 0.5) {
                    Roll::Over {
                        since: 0.0,
                        way,
                        far,
                    }
                } else {
                    // It leans into a bend, the more the slower it is.
                    let bend = 0.5 * dt / speed.max(0.35);
                    Roll::On {
                        since: since + dt,
                        way: Vec2::from_angle(bend).rotate(way),
                        far: far + speed * dt,
                        speed,
                    }
                }
            }
            Roll::Over { since, way, far } => Roll::Over {
                since: since + dt,
                way,
                far,
            },
        };
        // How far it stands up, by its way and the turn about its axle.
        let (stands, way, far) = match self.roll {
            Roll::Not => return place,
            Roll::On {
                since,
                way,
                far,
                speed,
            } => {
                let w = thing.wide + 0.02;
                self.at = (self.at + way * speed * dt).clamp(
                    Vec2::new(-POOL_X + w, POOL_Z.0 + w),
                    Vec2::new(POOL_X - w, POOL_Z.1 - w),
                );
                let k = (since / 0.3).min(1.0);
                (k * k * (3.0 - 2.0 * k), way, far)
            }
            Roll::Over { since, way, far } => {
                // Down, and a few times round on its rim.
                let k = (since / 0.45).min(1.0);
                let rattle = 0.10 * (1.0 - (since / 1.2).min(1.0)) * (since * 26.0).sin().abs();
                (1.0 - k * k + if k < 1.0 { 0.0 } else { rattle }, way, far)
            }
        };
        let lean = stands * 1.50;
        let turn = Quat::from_rotation_y(way.x.atan2(way.y))
            * Quat::from_rotation_z(lean)
            * Quat::from_rotation_y(-far / thing.wide);
        let floor = pool_floor(self.at.y);
        let high = floor + thing.rest * lean.cos() + (thing.wide - 0.005) * lean.sin();
        Place {
            at: Vec3::new(self.at.x, high, self.at.y),
            turn,
            wet: false,
        }
    }
}

impl Afloat {
    /// The circles it takes up.
    pub(super) fn circles(&self) -> Vec<(f32, f32)> {
        let (rounds, count) = self.rounds();
        rounds[..count].to_vec()
    }

    /// The circles it takes up: how far each is along its long side, and its radius.
    fn rounds(&self) -> ([(f32, f32); 3], usize) {
        match self.kind {
            Kind::Long(end) => ([(-end, self.wide), (0.0, self.wide), (end, self.wide)], 3),
            Kind::Round | Kind::Rolls => ([(0.0, self.wide); 3], 1),
        }
    }
}

/// Pushes two things apart where any of their circles overlap: the middle one aside and the end
/// ones round as well.
fn part(things: &[Afloat], going: &mut [Going], a: usize, b: usize) {
    // Only so much at a time, so that they nudge each other and do not twitch.
    const YIELDS: f32 = 0.3;
    let heavy = |k: usize| things[k].lies.x * things[k].lies.y;
    let share = heavy(b) / (heavy(a) + heavy(b));
    let way = |going: &[Going], k: usize| Vec2::new(going[k].yaw.sin(), going[k].yaw.cos());
    let (of_a, count_a) = things[a].rounds();
    let (of_b, count_b) = things[b].rounds();
    for (at_a, wide_a) in &of_a[..count_a] {
        for (at_b, wide_b) in &of_b[..count_b] {
            let (along_a, along_b) = (way(going, a), way(going, b));
            let gap = (going[b].at + along_b * *at_b) - (going[a].at + along_a * *at_a);
            let (want, have) = (wide_a + wide_b, gap.length().max(1e-3));
            if have >= want {
                continue;
            }
            let push = gap / have * ((want - have) * YIELDS);
            going[a].at -= push * share;
            going[b].at += push * (1.0 - share);
            let turns = |along: Vec2, at: f32, push: Vec2| at * along.perp_dot(push) * 1.6;
            going[a].yaw += turns(along_a, *at_a, push * share);
            going[b].yaw -= turns(along_b, *at_b, push * (1.0 - share));
        }
    }
}

/// How fast the water at `r` metres from the drain takes a thing in to a circle of radius `near`
/// where it runs freely, or out to it.
pub(super) fn inwards(r: f32, near: f32) -> f32 {
    ((r - near) / 0.45).clamp(-0.9, 1.0) * (0.40 + 0.10 / r.max(0.5))
}

/// Carries everything on by one picture from `t`.
fn carry(things: &[Afloat], going: &mut [Going], t: f32) {
    const FINE: usize = 4;
    let centre = Vec2::new(DRAIN.x, DRAIN.z);
    let force = whirl::strength(t);
    // How far the water has come down towards its last half metre.
    let low = ((1.3 + pool_floor(POOL_Z.0) - whirl::level(t)) / 0.9).clamp(0.0, 1.0);
    let dt = 1.0 / (RATE * FINE as f32);
    for _ in 0..FINE {
        for (it, thing) in going.iter_mut().zip(things) {
            let off = it.at - centre;
            let r = off.length().max(0.02);
            let afloat = whirl::height(r, t) + thing.ride - pool_floor(it.at.y) - thing.rest;
            let free = (afloat / 0.05).clamp(0.0, 1.0) * force * thing.pull;
            let around = whirl::swirl(r) * free;
            // The whole pool runs to the deep end; once there each keeps to its own circle.
            let near = thing.near.0 + (thing.near.1 - thing.near.0) * low;
            let inwards = inwards(r, near) * free;
            let (out, along) = (off / r, Vec2::new(off.y, -off.x) / r);
            it.at += (along * around - out * inwards) * dt;
            it.yaw += around / r * dt;
            if matches!(thing.kind, Kind::Long(_)) {
                // The water lays its long side along the way round.
                let askew = it.yaw + off.y.atan2(off.x);
                it.yaw -= 0.9 * (2.0 * askew).sin() * free * dt;
            }
        }
        for a in 0..things.len() {
            for b in a + 1..things.len() {
                part(things, going, a, b);
            }
        }
        for (it, thing) in going.iter_mut().zip(things) {
            let (rounds, count) = thing.rounds();
            for (along, wide) in &rounds[..count] {
                let w = wide + 0.03;
                let end = it.at + Vec2::new(it.yaw.sin(), it.yaw.cos()) * *along;
                let kept = Vec2::new(
                    end.x.clamp(-POOL_X + w, POOL_X - w),
                    end.y.clamp(POOL_Z.0 + w, 1.0 - w),
                );
                it.at += kept - end;
            }
        }
    }
}
