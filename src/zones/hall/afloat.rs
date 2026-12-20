//! What floats on the air of the hall, and what stirs it: the loose things, the rings whose cords
//! have gone, tiles off the ceiling, and whoever wades about down there.

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use relic::prelude::*;

use super::air::{Air, Lift};
use super::ceiling::height;
use super::fittings::SPOUT;
use super::geo::smooth;
use super::motion::{Cues, moved, shown};
use super::mouth;
use super::tenth::{self, Tenth};
use crate::interact::spec::Item;
use crate::route::MOUTHS;

/// Rings that have hung in this hall since 1988.
pub(super) const RINGS: usize = 7;
/// How high over the surface the middle of one that floats is.
const RING_Y: f32 = 0.085;

/// Where the rings have drifted to, and how high and which way round each hung when it had a
/// cord: place, height, heading and lean.
const SCATTER: [(Vec2, f32, f32, f32); RINGS] = [
    (Vec2::new(-3.0, 0.1), 2.28, 0.5, 0.25),
    (Vec2::new(2.5, -0.75), 2.46, -0.9, -0.2),
    (Vec2::new(-12.1, 2.6), 2.45, 0.9, -0.3),
    (Vec2::new(-8.1, -2.2), 2.3, 1.4, 0.5),
    (Vec2::new(7.4, -2.1), 2.36, 0.2, -0.45),
    (Vec2::new(-1.5, -2.3), 2.52, 2.2, 0.15),
    (Vec2::new(12.1, -1.9), 2.4, -0.4, 0.35),
];

/// Where three of them lie once the surface has sunk: the last of it took them along.
const STRANDED: [(usize, Vec2); 3] = [
    (0, Vec2::new(-8.2, 5.35)),
    (1, Vec2::new(2.5, 3.0)),
    (5, Vec2::new(-1.9, -1.75)),
];

/// Where ring `k` lies on the surface at `time`, from its height up: where it has drifted to, or in
/// a line from before the player to mouth `to`.
pub(super) fn ring_pose(k: usize, to: Option<usize>, time: f32) -> (Vec3, Quat) {
    let phase = k as f32 * 2.399;
    let spin = Quat::from_rotation_y(phase + 0.1 * (time * 0.13 + phase).sin());
    let Some(to) = to else {
        let (at, ..) = SCATTER[k % RINGS];
        return (Vec3::new(at.x, RING_Y, at.y), spin);
    };
    let t = k as f32 / (RINGS - 1) as f32;
    let end = mouth(to);
    // One slow wave runs along them towards the mouth.
    let wave = (time * 1.15 - k as f32 * 0.75).sin();
    let at = Vec3::new(
        end.x * t.powf(1.25),
        RING_Y + 0.018 * wave,
        1.35 + (-6.95 - 1.35) * t,
    );
    (at, spin)
}

/// Where the same ring hung in 1988, when there were cords: as a hoop, under the ceiling.
fn hung_pose(k: usize, to: Option<usize>, time: f32) -> (Vec3, Quat) {
    let phase = k as f32 * 2.399;
    let turning = Quat::from_rotation_y(phase + 0.05 * (time * 0.4 + phase).sin());
    if to.is_some() {
        let next = |k: usize| ring_pose(k, to, 0.0).0.with_y(0.0);
        let way = next((k + 1).min(RINGS - 1)) - next(k.max(1) - 1);
        let upright = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Z));
        let t = k as f32 / (RINGS - 1) as f32;
        let high = 2.36 + 0.14 * (t * PI).sin();
        return (next(k).with_y(high), upright * turning);
    }
    let (at, high, yaw, lean) = SCATTER[k % RINGS];
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(FRAC_PI_2 + 0.4 * lean) * turning;
    (Vec3::new(at.x, high, at.y), turn)
}

/// The ceiling over `p`.
fn over(p: Vec3) -> Vec3 {
    p.with_y(height(Vec2::new(p.x, p.z)))
}

/// Where a cord is tied to a ring: where that is highest.
fn knot(at: Vec3, turn: Quat) -> Vec3 {
    let axis = turn * Vec3::Y;
    let up = (Vec3::Y - axis * axis.y).normalize_or(Vec3::Y);
    at + up * 0.34 + Vec3::Y * 0.1
}

fn place(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat) {
    if let Some(t) = scene.transform_mut(node) {
        t.position = at;
        t.rotation = turn;
    }
}

/// The turn of something that lies on a surface which leans by `lean`.
fn tilted(lean: Vec2) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, Vec3::new(-lean.x, 1.0, -lean.y).normalize())
}

/// A loose thing, as the surface sees it.
pub(super) struct Thing {
    /// The group its parts are in, which is all that the air moves, and the first of them, whose
    /// place is the game's.
    holder: NodeId,
    part: NodeId,
    /// How high over the surface its middle is when it floats.
    rest: f32,
    last: Option<Vec3>,
    /// Seconds until it may stir the air again by being pushed along.
    wait: f32,
    /// How far whoever else is here has pushed it aside.
    pushed: Vec2,
}

/// Pushes what floats at `home`, already `pushed` aside, out of the way of somebody at `who`.
fn make_way(pushed: &mut Vec2, home: Vec2, who: Vec2, wide: f32, dt: f32) {
    let away = home + *pushed - who;
    let far = away.length();
    if far < wide {
        // Between the sides of a slide there is only one way to go.
        let way = if home.y < -4.2 {
            Vec2::NEG_Y
        } else {
            away.normalize_or(Vec2::X)
        };
        *pushed += way * ((wide - far) * (9.0 * dt).min(1.0));
    }
}

/// Where the zone leaves its loose things for the animation, once there are any.
#[derive(Clone)]
pub(super) struct Moorings {
    holders: Vec<NodeId>,
    things: Rc<RefCell<Vec<Thing>>>,
}

impl Moorings {
    /// Adds room for `count` things. They must be made after this.
    pub fn new(scene: &mut Scene, count: usize) -> Self {
        let holders = (0..count)
            .map(|_| scene.add_group("afloat", Transform::IDENTITY))
            .collect();
        Self {
            holders,
            things: Rc::new(RefCell::new(Vec::with_capacity(count))),
        }
    }

    /// Hands over `items`.
    pub fn moor(&self, scene: &mut Scene, items: &[Item]) {
        let mut things = self.things.borrow_mut();
        for (item, holder) in items.iter().zip(&self.holders) {
            let Some(part) = item.parts.first() else {
                continue;
            };
            for node in &item.parts {
                scene.graph_mut().set_parent(*node, Some(*holder));
            }
            let half = if item.nature.ball {
                item.half.x
            } else {
                item.half.y
            };
            things.push(Thing {
                holder: *holder,
                part: *part,
                rest: half * (1.0 - 2.0 * item.nature.density),
                last: None,
                wait: 0.0,
                pushed: Vec2::ZERO,
            });
        }
    }
}

/// How a tile of the ceiling is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Down {
    /// In its place, with one after it or none.
    Not,
    /// On its way for so many seconds; it thinks about it first.
    Falling(f32),
    /// On the air for so many seconds.
    Afloat(f32),
}

/// A tile, or the crumbs of one, that lies on the air or will.
pub(super) struct Slab {
    pub node: NodeId,
    /// Its place in the ceiling, or on the air, and its heading there.
    pub home: Vec3,
    pub yaw: f32,
    pub down: Down,
}

/// Seconds before a tile that was shaken loose lets go.
const THINKS: f32 = 0.45;

impl Slab {
    /// Moves it on by `dt`; returns the force with which it has just met the air.
    fn step(&mut self, scene: &mut Scene, air: &Air, dt: f32) -> Option<f32> {
        let fall = self.home.y - air.level - 0.004;
        let flat = Vec2::new(self.home.x, self.home.z);
        let mut hit = None;
        self.down = match self.down {
            Down::Not => return None,
            Down::Falling(since) => {
                let since = since + dt;
                if since - THINKS >= (2.0 * fall / 9.81).sqrt() {
                    hit = Some(1.35);
                    Down::Afloat(0.0)
                } else {
                    Down::Falling(since)
                }
            }
            Down::Afloat(since) => Down::Afloat((since + dt).min(1e3)),
        };
        match self.down {
            Down::Falling(since) => {
                let s = (since - THINKS).max(0.0);
                // One edge lets go before the other.
                let shake = 0.02 * (since * 60.0).sin() * smooth(0.0, 0.1, THINKS - since);
                let tip = 0.55 * smooth(0.0, 0.4, s) + shake;
                let at = self.home - Vec3::Y * (4.905 * s * s);
                place(
                    scene,
                    self.node,
                    at,
                    Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(tip),
                );
            }
            Down::Afloat(since) => {
                let Lift { up, lean } = air.lift(flat);
                // It goes under by a hand, comes back, and rocks itself still while it drifts off.
                let calm = (-1.7 * since).exp();
                let rock = 0.4 * calm * (since * 7.0).cos();
                let dip = -0.11 * calm * (since * 7.0).sin();
                let gone = if fall > 1.0 {
                    smooth(0.0, 9.0, since)
                } else {
                    0.0
                };
                let at = Vec3::new(flat.x + 0.3 * gone, air.level + 0.004 + up + dip, flat.y);
                let turn = tilted(lean)
                    * Quat::from_rotation_y(self.yaw + 0.7 * gone)
                    * Quat::from_rotation_x(rock);
                place(scene, self.node, at, turn);
            }
            Down::Not => {}
        }
        hit
    }
}

/// Notices each time an effect that runs from 0 to 1 sets out.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Edge(f32);

impl Edge {
    pub fn set_out(&mut self, now: f32) -> bool {
        let was = std::mem::replace(&mut self.0, now);
        now > 0.0 && (was == 0.0 || now < was)
    }
}

/// The player, as the surface feels them.
#[derive(Clone, Copy, Debug, Default)]
struct Wader {
    at: Option<Vec3>,
    /// Metres since the last wave they made, and seconds.
    went: f32,
    stood: f32,
}

/// Where the arriving tube lets go of whoever slides in.
const DROPS_IN: Vec2 = Vec2::new(0.0, 6.5);

/// Everything that floats.
pub(super) struct Afloat {
    pub air: Air,
    moorings: Moorings,
    /// The rings, how far each has been pushed aside, and the cords of 1988, a metre long and
    /// modelled downwards from their tops.
    rings: [(NodeId, Vec2); RINGS],
    cords: [NodeId; RINGS],
    slabs: Vec<Slab>,
    wader: Wader,
    whistle: Edge,
    sign: Edge,
    /// Seconds until the tap's water makes the next wave.
    drip: f32,
    /// How far the tenth slide was swung a frame ago.
    swung: f32,
}

impl Afloat {
    /// Keeps all of it.
    pub fn new(
        air: Air,
        moorings: Moorings,
        rings: [NodeId; RINGS],
        cords: [NodeId; RINGS],
        slabs: Vec<Slab>,
    ) -> Self {
        Self {
            air,
            moorings,
            rings: rings.map(|node| (node, Vec2::ZERO)),
            cords,
            slabs,
            wader: Wader::default(),
            sign: Edge::default(),
            whistle: Edge::default(),
            drip: 0.0,
            swung: 0.0,
        }
    }

    /// One frame, `dt` seconds long.
    pub fn step(&mut self, scene: &mut Scene, cues: &Cues, tenth: &Tenth, time: f32, dt: f32) {
        self.air.step(dt);
        let player = self.wade(scene, dt);
        self.loose(scene, dt);
        self.tiles(scene, cues, dt);
        self.worked(scene, cues, tenth, dt);
        self.rings(scene, cues, player, time, dt);
    }

    /// The player makes a wave where they come out of the tube, one at every other step, and a
    /// small one now and then where they stand. Returns where they are.
    fn wade(&mut self, scene: &Scene, dt: f32) -> Option<Vec2> {
        // The game keeps the player's torch, the last of the spot lights, at their eyes. The
        // first is the hall's own.
        let torch = scene.spot_lights().get(1..)?.last()?;
        let right = torch.direction.cross(Vec3::Y).normalize_or(Vec3::X);
        let eye = torch.position - right * 0.18 - torch.direction * 0.1;
        let at = Vec2::new(eye.x, eye.z);
        let was = self.wader.at.replace(eye);
        // Still in the tube, or in another room.
        self.air.eye = Some(eye);
        let inside = |p: Vec3| p.z > DROPS_IN.y + 0.35 && p.x.abs() < 0.98;
        if inside(eye) {
            return None;
        }
        let went = was.map_or(f32::MAX, |was| eye.distance(was));
        if went > 1.5 || was.is_some_and(inside) {
            self.air.stir(at, 1.9);
            (self.wader.went, self.wader.stood) = (0.0, 0.0);
            return Some(at);
        }
        if self.air.level > eye.y {
            return Some(at);
        }
        self.wader.went += went;
        self.wader.stood += dt;
        if self.wader.went > 0.95 {
            self.air.stir(at, 0.26);
            (self.wader.went, self.wader.stood) = (0.0, 0.0);
        } else if self.wader.stood > 3.2 {
            self.air.stir(at, 0.1);
            self.wader.stood = 0.0;
        }
        Some(at)
    }

    /// Loose things rise and lean with the surface they lie on, and make a ring where they meet
    /// it or are pushed along it.
    fn loose(&mut self, scene: &mut Scene, dt: f32) {
        let walker = self.air.wake.map(|wake| wake.at);
        for thing in self.moorings.things.borrow_mut().iter_mut() {
            let Some(at) = scene.graph().node(thing.part).map(|n| n.transform.position) else {
                continue;
            };
            let flat = Vec2::new(at.x, at.z);
            let rest = self.air.level + thing.rest;
            let off = at.y - rest;
            if let Some(last) = thing.last.replace(at)
                && dt > 0.0
            {
                let speed = (at - last) / dt;
                thing.wait = (thing.wait - dt).max(0.0);
                let met = last.y - rest > 0.05 && off <= 0.05;
                // Let go of under water, it goes through the surface from below.
                let rose = last.y - rest < -0.12 && off >= -0.12;
                if speed.length() > 25.0 {
                    // Put back, not thrown.
                } else if met && speed.y < -0.6 {
                    let force = (0.25 + 0.19 * speed.length()).min(1.5);
                    self.air.stir(flat, force);
                    thing.wait = 0.5;
                } else if rose && speed.y > 0.3 {
                    self.air.stir(flat, (0.5 + 0.5 * speed.y).min(1.2));
                    thing.wait = 0.5;
                } else if thing.wait == 0.0
                    && off.abs() < 0.1
                    && Vec2::new(speed.x, speed.z).length() > 0.45
                {
                    self.air.stir(flat, 0.22);
                    thing.wait = 0.4;
                }
            }
            let held = smooth(0.34, 0.18, off.abs());
            thing.pushed *= (-0.12 * dt).exp();
            if let Some(walker) = walker {
                make_way(&mut thing.pushed, flat, walker, 0.62, dt);
            }
            let aside = thing.pushed * held;
            let lift = self.air.lift(flat + aside);
            let turn = tilted(lift.lean * held)
                * Quat::from_rotation_y(thing.pushed.length() * 1.6 * held);
            let from = at + Vec3::new(aside.x, lift.up * held, aside.y) - turn * at;
            place(scene, thing.holder, from, turn);
        }
    }

    /// A hit on the sign shakes the next tile out of the ceiling beside it.
    fn tiles(&mut self, scene: &mut Scene, cues: &Cues, dt: f32) {
        if self.whistle.set_out(moved(scene, cues.whistle))
            && let Some(at) = self.wader.at
        {
            // All the air in the hall gets it.
            self.air.stir(Vec2::new(at.x, at.z), 0.9);
        }
        if self.sign.set_out(moved(scene, cues.sign))
            && let Some(next) = self.slabs.iter_mut().find(|s| s.down == Down::Not)
        {
            next.down = Down::Falling(0.0);
        }
        for slab in &mut self.slabs {
            if let Some(force) = slab.step(scene, &self.air, dt) {
                self.air.stir(Vec2::new(slab.home.x, slab.home.z), force);
            }
        }
    }

    /// The water of the open tap goes in under its spout, and the tenth slide, whose lip hangs in
    /// the air up to its middle, ploughs through it when it swings.
    fn worked(&mut self, scene: &Scene, cues: &Cues, tenth: &Tenth, dt: f32) {
        self.drip -= dt;
        let falls = self.air.level < SPOUT.y;
        if moved(scene, cues.tap) > 0.9 && self.drip <= 0.0 && falls {
            self.air.stir(Vec2::new(SPOUT.x, SPOUT.z), 0.42);
            self.drip = 0.8;
        }
        let lean = |node: NodeId| {
            let node = scene.graph().node(node);
            node.map_or(0.0, |node| 2.0 * node.transform.rotation.x)
        };
        let angle = lean(tenth.swing) + lean(tenth.weight);
        let was = std::mem::replace(&mut self.swung, angle);
        if dt > 0.0 && angle != was && was * angle <= 0.0 {
            let (lip, _) = tenth::lip();
            let pace = (angle - was).abs() / dt;
            self.air
                .stir(Vec2::new(lip.x, lip.z), (pace * 4.0).clamp(0.15, 1.5));
        }
    }

    /// The rings lie where they have drifted to, or in their line, and make way for the player.
    fn rings(&mut self, scene: &mut Scene, cues: &Cues, player: Option<Vec2>, time: f32, dt: f32) {
        let to = (0..MOUTHS).find(|k| shown(scene, cues.strung[*k]));
        let walker = self.air.wake.map(|wake| wake.at);
        let then = shown(scene, cues.then);
        for (k, ((ring, pushed), cord)) in self.rings.iter_mut().zip(self.cords).enumerate() {
            if then {
                let (at, turn) = hung_pose(k, to, time);
                place(scene, *ring, at, turn);
                let end = knot(at, turn);
                let top = over(end);
                if let Some(t) = scene.transform_mut(cord) {
                    t.position = top;
                    t.scale = Vec3::new(1.0, (top.y - end.y).max(0.02), 1.0);
                }
                continue;
            }
            let (mut at, turn) = ring_pose(k, to, time);
            if self.air.drained
                && let Some((_, low)) = STRANDED.iter().find(|(which, _)| *which == k)
            {
                at = Vec3::new(low.x, at.y, low.y);
            }
            // It comes back when nobody is in the way any more.
            *pushed *= (-0.3 * dt).exp();
            let home = Vec2::new(at.x, at.z);
            for who in [player, walker].into_iter().flatten() {
                make_way(pushed, home, who, 0.74, dt);
            }
            let at = at + Vec3::new(pushed.x, self.air.level, pushed.y);
            let lift = self.air.lift(home + *pushed);
            let turn = tilted(lift.lean) * Quat::from_rotation_y(pushed.length() * 1.2) * turn;
            place(scene, *ring, at + Vec3::Y * lift.up, turn);
        }
    }
}
