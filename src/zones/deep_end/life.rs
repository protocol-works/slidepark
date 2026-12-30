//! What moves by itself: the swell's light following the level of the water, rings where
//! something touches a pool, and the pull of the drain.

use std::sync::Arc;

use crate::shared::Shared;

use relic::prelude::*;

use super::answers::{self, Answers, Progress};
use super::brim::Brim;
use super::keeper::Keeper;
use super::leak::Leak;
use super::mosaic::Flock;
use super::pools::{Basin, LONG, PLUNGE, SPLASH};
use super::surface::{self, AWAY, MOST_RINGS, Outline, TOLLS};
use super::whirl::{self, Moment, Whirl};
use super::{DRAIN, WATER_Y, pool_floor, sun_dir};
use super::{prints, skin};
use crate::zone::Animator;

/// How fast something must move to leave rings, metres per frame, and the seconds between them.
const STIRS: f32 = 0.004;
const BETWEEN: f32 = 0.3;

/// The nodes the puzzle adds after the bake, for the animation to watch.
#[derive(Default)]
pub(super) struct Watched {
    pub(super) items: Vec<Loose>,
    pub(super) leak: Option<Leak>,
    pub(super) answers: Option<Answers>,
    pub(super) brim: Option<Brim>,
    /// What floats on the long pool and goes with the water.
    pub(super) whirl: Option<Arc<Whirl>>,
    /// What lies on the water in 1988.
    pub(super) bathers: Vec<Bather>,
    /// The rings on the pool in the wall, there in 1988.
    pub(super) rings: Option<NodeId>,
    /// The plant room.
    pub(super) keeper: Option<Keeper>,
    /// The ducks out of the mosaic.
    pub(super) flock: Option<Flock>,
    /// The winding of the sluice.
    pub(super) wound: Option<Progress>,
    /// What else has a shader that wants to know the year.
    pub(super) dated: Vec<NodeId>,
}

/// Something blown up that somebody has left on the water: where it lies, how far its middle is
/// above the water, or above the floor once there is none, and which way it is turned.
pub(super) struct Bather {
    pub(super) nodes: Vec<NodeId>,
    pub(super) at: Vec2,
    pub(super) ride: f32,
    pub(super) rest: f32,
    pub(super) turn: Quat,
}

impl Bather {
    fn pose(&self, scene: &mut Scene, surface: f32, time: f32) {
        let phase = time * 0.8 + self.at.x * 3.1 + self.at.y;
        let drift = Vec2::new((phase * 0.23).sin(), (phase * 0.19).cos()) * 0.09;
        let at = self.at + drift;
        let afloat = surface + self.ride + 0.006 * (phase * 1.3).sin();
        let lies = pool_floor(at.y) + self.rest;
        let turn = Quat::from_rotation_y(0.16 * (phase * 0.21).sin())
            * Quat::from_rotation_x(0.02 * phase.sin())
            * self.turn;
        for node in &self.nodes {
            if let Some(node) = scene.transform_mut(*node) {
                node.position = Vec3::new(at.x, afloat.max(lies), at.y);
                node.rotation = turn;
            }
        }
    }
}

/// A loose thing: its first mesh, where it was a frame ago, and its outline if it floats.
pub(super) struct Loose {
    pub(super) node: NodeId,
    pub(super) before: Vec3,
    pub(super) outline: Option<Outline>,
}

impl Loose {
    /// Its radius in plan, as far as the water knows.
    fn wide(&self) -> f32 {
        self.outline.map_or(0.0, |outline| outline.reach())
    }
}

/// A pool's surface and the last rings on it, the oldest of which gives way to the next.
struct Pool {
    node: NodeId,
    basin: Basin,
    rings: [[f32; 4]; MOST_RINGS],
    next: usize,
    last: f32,
}

impl Pool {
    fn new(node: NodeId, basin: Basin) -> Self {
        Self {
            node,
            basin,
            rings: [[AWAY, AWAY, 0.0, 0.0]; MOST_RINGS],
            next: 0,
            last: f32::MIN,
        }
    }

    /// Starts a ring at `at`, unless the last one is hardly under way.
    fn ring(&mut self, at: Vec3, time: f32, force: f32) {
        if time - self.last < BETWEEN {
            return;
        }
        self.last = time;
        // The strokes of the bell are not cut short by a drop.
        if self.rings[self.next][3] == TOLLS && time - self.rings[self.next][2] < 5.5 {
            self.next = (self.next + 1) % MOST_RINGS;
        }
        self.rings[self.next] = [at.x, at.z, time, force];
        self.next = (self.next + 1) % MOST_RINGS;
    }
}

/// What the animation works on.
pub(super) struct Life {
    /// The surfaces of the pools. The puzzle lowers the first, the long one's.
    pub(super) waters: Option<[NodeId; 3]>,
    pub(super) dance: Vec<NodeId>,
    /// The skin of the basins and of the mouldings.
    pub(super) basin: Vec<NodeId>,
    /// A pane of the sea, hidden while the goggles show the sky.
    pub(super) sea: Option<NodeId>,
    /// The swan and its seats, with the skins they had in 1988.
    pub(super) swan: Vec<(NodeId, StandardMaterial)>,
    pub(super) watched: Shared<Watched>,
}

/// The fog of the baths, and that under water.
pub(super) fn air() -> Fog {
    Fog::new(0x4d6660, 14.0, 420.0)
}

fn deep() -> Fog {
    Fog::new(0x2f8480, 0.3, 9.0)
}

/// Whether `p` is over `basin`.
fn over(basin: &Basin, p: Vec3) -> bool {
    p.x > basin.x.0 && p.x < basin.x.1 && p.z > basin.z.0 && p.z < basin.z.1
}

/// Where the player's eye is, from the lamp they carry.
fn eye(scene: &Scene) -> Option<Vec3> {
    let lamp = scene.spot_lights().first()?;
    (lamp.position != Vec3::ZERO).then_some(lamp.position + Vec3::Y * 0.16)
}

/// The sun: through fourteen metres of sea, or through a summer sky.
pub(super) fn sun(today: bool) -> DirectionalLight {
    let (strength, colour) = if today {
        (6.2, 0xfdf6f2)
    } else {
        // The goggles make whatever is too bright glow, and a glowing wall drowns the figures on it.
        (4.7, 0xffe9c6)
    };
    DirectionalLight::new(sun_dir(), strength)
        .with_color_hex(colour)
        .with_cast_shadow(true)
        .with_csm(2, 30.0)
        .with_shadow_bias(0.002)
}

pub(super) fn animate(mut life: Life) -> Animator {
    let mut year: Option<bool> = None;
    let mut swan_is_old = true;
    // Seconds since the sluice was opened, also once the pool is empty.
    let mut since = 0.0_f32;
    let mut shown = f32::NAN;
    let mut walker: Option<Vec3> = None;
    let mut drip = 0_u32;
    let mut before: Option<f32> = None;
    let mut rung = f32::MAX;
    let mut shook = f32::MAX;
    let mut knocked = false;
    // When the last bubble broke over the plug.
    let mut bubbled = f32::MIN;
    let basins = [LONG, SPLASH, PLUNGE];
    let mut pools: Vec<Pool> = life
        .waters
        .iter()
        .flatten()
        .zip(basins)
        .map(|(node, basin)| Pool::new(*node, basin))
        .collect();
    Box::new(move |scene, time| {
        let surface = pools
            .first()
            .and_then(|pool| scene.graph().node(pool.node))
            .map_or(WATER_Y, |n| n.transform.position.y);
        // The puzzle moves the surface after this has run, so what is read here is as old as the
        // last picture.
        let t = match whirl::time_of(surface) {
            t if t > 1e-3 && t < whirl::SECONDS => {
                (t + time - before.unwrap_or(time)).clamp(t, whirl::SECONDS)
            }
            t => t,
        };
        let passed = (time - before.unwrap_or(time)).clamp(0.0, 0.5);
        before = Some(time);
        since = if t >= whirl::SECONDS {
            since.max(whirl::SECONDS) + passed
        } else {
            t
        };
        let surface = whirl::level(t);
        // In 1988 no sea was overhead.
        let today = life
            .sea
            .is_none_or(|pane| scene.graph().world_visible(pane));
        let mut watched = life.watched.try_borrow_mut();
        // The bell's strokes reach the pool a little after it is hit; a blow on the board shakes
        // flakes off it into the water.
        if let Some(answers) = watched.as_mut().and_then(|w| w.answers.as_mut()) {
            let since = answers.pose(scene, passed, today);
            for node in &life.dance {
                if let Some(shader) = scene.shader_mut(*node) {
                    shader.uniforms[skin::STRUCK][..2].copy_from_slice(&[since.bell, since.board]);
                }
            }
            if let Some(long) = pools.first_mut() {
                let crosses = |last: f32, now: f32, at: f32| now >= at && (last < at || last > now);
                if crosses(rung, since.bell, answers::AT_POOL) && since.bell < 1.5 {
                    let edge = answers::toll_edge();
                    long.last = f32::MIN;
                    long.ring(Vec3::new(edge.x, surface, edge.y), time, TOLLS);
                }
                for (at, x, z) in [(0.8, 2.55, -8.95), (1.3, 2.85, -8.7), (1.7, 2.6, -8.85)] {
                    if crosses(shook, since.board, at) && since.board < 2.2 {
                        long.ring(Vec3::new(x, surface, z), time, 0.26);
                    }
                }
            }
            (rung, shook) = (since.bell, since.board);
        }
        if let Some(flock) = watched.as_mut().and_then(|w| w.flock.as_mut()) {
            flock.pose(scene, passed, today);
        }
        if let Some(brim) = watched.as_mut().and_then(|w| w.brim.as_mut()) {
            brim.pose(scene, passed, today);
        }
        let wound = (watched.as_ref())
            .and_then(|w| w.wound.as_ref())
            .map_or(0.0, |wound| wound.read(scene));
        if let (Some(long), Some(whirl)) = (
            pools.first_mut(),
            watched.as_ref().and_then(|w| w.whirl.as_ref()),
        ) {
            whirl.pose(
                scene,
                long.node,
                &Moment {
                    t,
                    time,
                    today,
                    rung,
                    wound,
                },
            );
            // Rings where the bubbles break, the more the further it is wound.
            let stir = whirl::stirred(wound, t);
            if stir > 0.05 && t < 1.0 && time - bubbled > 0.9 - 0.45 * stir {
                bubbled = time;
                let a = time * 7.3;
                let off = Vec3::new(a.sin(), 0.0, (a * 1.7).cos()) * 0.20 * stir;
                long.last = f32::MIN;
                long.ring(DRAIN.with_y(surface) + off, time, 0.10 + 0.16 * stir);
            }
        }
        if year != Some(today) {
            year = Some(today);
            scene.directional_light = sun(today);
            if swan_is_old != today {
                swan_is_old = today;
                for (node, other) in &mut life.swan {
                    if let Some(skin) = scene.material_mut(*node) {
                        std::mem::swap(skin, other);
                    }
                }
            }
            let dated = watched.iter().flat_map(|w| &w.dated);
            for node in life.dance.iter().chain(&life.basin).chain(dated) {
                if let Some(shader) = scene.shader_mut(*node) {
                    shader.uniforms[9][0] = if today { 1.0 } else { 0.0 };
                }
            }
        }
        // The light thrown up comes from lower down.
        if shown != surface {
            shown = surface;
            for node in &life.dance {
                if let Some(shader) = scene.shader_mut(*node) {
                    shader.uniforms[5][3] = surface;
                }
            }
        }
        for node in &life.basin {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[skin::LEVEL] = [surface, since, whirl::strength(t), 0.0];
            }
        }

        let eye = eye(scene);
        let from = eye.unwrap_or(Vec3::ZERO);
        // The knock of the plug coming out.
        if t > 0.05 && !knocked {
            knocked = true;
            if let Some(long) = pools.first_mut() {
                long.last = f32::MIN;
                long.ring(DRAIN.with_y(surface), time, 0.5);
            }
        }
        if let Some(keeper) = watched.as_mut().and_then(|w| w.keeper.as_mut()) {
            // With nobody about, as in the named shots, the room is lit all the same,
            // while keeping the upstairs bath hall visible for upstairs shots.
            keeper.pose(scene, eye, passed, today, surface);
        }
        if let Some(watched) = &watched {
            if let Some(leak) = &watched.leak {
                leak.pose(scene, surface, t);
            }
            if !today {
                for bather in &watched.bathers {
                    bather.pose(scene, surface, time);
                }
                if let Some(node) = watched.rings.and_then(|node| scene.transform_mut(node)) {
                    node.scale = Vec3::splat(prints::ring(time));
                }
            }
        }
        for (k, pool) in pools.iter_mut().enumerate() {
            let level = if k == 0 { surface } else { WATER_Y };
            // Rings round whatever moves at the surface, and an edge round the two nearest
            // things that float on it.
            let mut guests = [(f32::MAX, [AWAY, AWAY, 0.1, 0.0]); 2];
            for thing in watched.iter_mut().flat_map(|w| &mut w.items) {
                let Some(at) = scene.graph().node(thing.node).map(|n| n.transform) else {
                    continue;
                };
                let now = at.position;
                if !over(&pool.basin, now) {
                    continue;
                }
                let way = now - thing.before;
                let went = way.length();
                // The long pool is not level while it runs out: things lie on the slope of the whirl.
                let level = if k == 0 {
                    let from_drain = (now - DRAIN).with_y(0.0).length();
                    whirl::height(from_drain.hypot(thing.wide()), t)
                } else {
                    level
                };
                let off = (now.y - level).abs();
                if went > STIRS && went < 1.0 && off < 0.16 {
                    pool.ring(
                        now,
                        time,
                        (went * 1.6).min(0.12) + (way.y.abs() * 3.0).min(0.28),
                    );
                }
                let Some(outline) = thing.outline.filter(|_| off < 0.14) else {
                    continue;
                };
                let guest = (now.distance_squared(from), outline.slot(&at));
                if guest.0 < guests[0].0 {
                    guests = [guest, guests[0]];
                } else if guest.0 < guests[1].0 {
                    guests[1] = guest;
                }
            }
            if let (Some(now), Some(before)) = (eye, walker) {
                let way = (now - before).with_y(0.0);
                let went = way.length();
                // Wading: the body goes through the surface somewhere below the eye.
                if went > STIRS && went < 0.5 && over(&pool.basin, now) && now.y - level < 1.55 {
                    let ahead = now + way.normalize_or_zero() * 0.2;
                    pool.ring(ahead, time, 0.10 + (went * 1.5).min(0.10));
                }
            }
            if let Some(shader) = scene.shader_mut(pool.node) {
                shader.uniforms[surface::STATE][1] = time;
                shader.uniforms[surface::STATE][2] = if today { 1.0 } else { 0.0 };
                for (slot, guest) in guests.into_iter().enumerate() {
                    shader.uniforms[surface::GUESTS + slot] = guest.1;
                }
                for (slot, ring) in pool.rings.into_iter().enumerate() {
                    shader.uniforms[surface::RINGS + slot] = ring;
                }
            }
        }
        for thing in watched.iter_mut().flat_map(|w| &mut w.items) {
            if let Some(node) = scene.graph().node(thing.node) {
                thing.before = node.transform.position;
            }
        }
        walker = eye;
        let under = eye.is_some_and(|eye| over(&LONG, eye) && eye.y < surface);
        scene.fog = Some(if under { deep() } else { air() });

        // Now and then a drop from a glazing bar, always in the same places.
        let beat = (time / 3.7) as u32;
        if beat != drip {
            drip = beat;
            let part = |s: f32| {
                ((beat as f32 * 12.9898 + s).sin() * 43_758.547)
                    .fract()
                    .abs()
            };
            let at = Vec3::new(
                LONG.x.0 + 0.6 + (LONG.x.1 - LONG.x.0 - 1.2) * part(0.0),
                surface,
                LONG.z.0 + 0.6 + (LONG.z.1 - LONG.z.0 - 1.2) * part(1.7),
            );
            if let Some(long) = pools.first_mut() {
                long.ring(at, time, 0.22);
            }
        }
    })
}
