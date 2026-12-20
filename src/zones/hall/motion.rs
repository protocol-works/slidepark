//! Everything in the hall that moves by itself: the lamps, the tenth slide's sway and the drops
//! off its lip. What floats on the air is moved by [`afloat`](super::afloat).
//!
//! The clues and the things one can work tell the animation what holds through [`Cues`]: empty
//! nodes that the puzzle's effects show, hide and move.

use relic::prelude::*;

use super::afloat::Afloat;
use super::air::{Shine, TUBES};
use super::ceiling::{Batten, Health};
use super::gear;
use super::geo::{hash, smooth};
use super::level;
use super::pools::Brim;
use super::sun::{self, Sun};
use super::tenth::{self, Tenth};
use super::visitor::Visitor;
use crate::route::MOUTHS;
use crate::zone::Animator;

/// Glow of a tube that is on, and of one that is out.
const GLOW: f32 = 5.0;
const OUT: f32 = 0.012;
/// Strength of the live light under a batten over a mouth, of the same under the one that only
/// comes on now and then, whose light is not baked, and of one by the near wall.
pub(super) const MOUTH_LIGHT: f32 = 2.6;
const RESTLESS: f32 = 9.0;
const NEAR_LIGHT: f32 = 8.5;

/// Empty nodes through which the puzzle's effects tell the animation what holds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cues {
    /// Shown while the rings lie in a line to this mouth.
    pub strung: [NodeId; MOUTHS],
    /// Shown while this mouth is the right one.
    pub right: [NodeId; MOUTHS],
    /// Shown while the hall is being kind.
    pub mercy: NodeId,
    /// Shown while the goggles are on.
    pub then: NodeId,
    /// Shown at the second, third and fourth visit.
    pub visit: [NodeId; 3],
    /// Moved by what the surface of the air has risen while the hall is full, and by what it has
    /// sunk at the last visit, for the game's waters.
    pub tides: [NodeId; 2],
    /// Moved along `+X` from 0 to 1 as the near wall's lamps come on.
    pub near: NodeId,
    /// Moved the same way while the tap is open, each time the sign is hit, and each time the
    /// visitor counter counts one.
    pub tap: NodeId,
    pub sign: NodeId,
    pub counted: NodeId,
    /// Moved the same way each time somebody blows the whistle.
    pub whistle: NodeId,
}

impl Cues {
    /// Adds the nodes, all hidden.
    pub fn add(scene: &mut Scene) -> Self {
        let mut cue = |name: &str| {
            let node = scene.add_group(name, Transform::IDENTITY);
            scene.set_visible(node, false);
            node
        };
        Self {
            strung: std::array::from_fn(|_| cue("rings-strung")),
            right: std::array::from_fn(|_| cue("cue-right")),
            mercy: cue("cue-mercy"),
            then: cue("cue-then"),
            visit: std::array::from_fn(|_| cue("cue-visit")),
            tides: std::array::from_fn(|_| cue("cue-tide")),
            near: cue("cue-near"),
            tap: cue("cue-tap"),
            sign: cue("cue-sign"),
            counted: cue("cue-counted"),
            whistle: cue("cue-whistle"),
        }
    }
}

impl Cues {
    /// Which visit this is, from `0`.
    pub fn visit(&self, scene: &Scene) -> usize {
        let later = self.visit.iter().position(|node| shown(scene, *node));
        later.map_or(0, |k| k + 1)
    }
}

/// Whether the cue `node` is shown.
pub(super) fn shown(scene: &Scene, node: NodeId) -> bool {
    scene.graph().world_visible(node)
}

/// How far the cue `node` has been moved, `0..1`.
pub(super) fn moved(scene: &Scene, node: NodeId) -> f32 {
    let node = scene.graph().node(node);
    node.map_or(0.0, |node| node.transform.position.x)
}

/// How bright a batten is now, `0..1`.
fn now(k: usize, health: Health, time: f32) -> f32 {
    match health {
        Health::Good => 1.0 - 0.03 * hash((time * 24.0) as i32, k as i32, 5),
        Health::Dead => 0.0,
        Health::Flickers => {
            // It thinks about it, catches, burns for a while and goes out again.
            let cycle = (time + 2.0) % 13.0;
            let beat = hash((time * 15.0) as i32, k as i32, 6);
            if cycle < 7.4 {
                0.0
            } else if cycle < 8.8 {
                if beat < 0.62 { 0.02 } else { 0.5 }
            } else {
                0.96 * smooth(13.0, 12.6, cycle)
            }
        }
    }
}

/// How bright a batten is that has been coming on for the share `k` of its time.
fn striking(k: f32, which: usize) -> f32 {
    let late = k * 1.3 - which as f32 * 0.14;
    if late <= 0.05 {
        0.0
    } else if late < 0.7 {
        let beat = hash((late * 22.0) as i32, which as i32, 7);
        if beat < 0.6 { 0.08 } else { 0.75 }
    } else {
        1.0
    }
}

/// How bright a lamp over the slides is when the whistle has run for the share `k` of its time:
/// one after the other they come on, stay a while and go out again in the same order.
fn called(k: f32, which: usize) -> f32 {
    let since = k * gear::AWAKE - which as f32 * 0.22;
    if k <= 0.0 || k >= 1.0 || since <= 0.0 {
        0.0
    } else if since < 0.5 {
        let beat = hash((since * 24.0) as i32, which as i32, 8);
        if beat < 0.5 { 0.05 } else { 0.7 }
    } else {
        smooth(4.9, 4.3, since)
    }
}

/// The baked light as it was baked: of every mesh, and of the probes.
#[derive(Default)]
struct Baked {
    meshes: Vec<(NodeId, f32)>,
    probes: f32,
    /// What it has been set to.
    now: f32,
}

impl Baked {
    /// Sets all of it to `level` times what was baked.
    fn set(&mut self, scene: &mut Scene, level: f32) {
        if self.now == level {
            return;
        }
        if self.now == 0.0 {
            // The first time, once the bake is in.
            let lit = scene
                .meshes()
                .iter()
                .filter_map(|mesh| mesh.lightmap.map(|map| (mesh.node, map.intensity)));
            self.meshes = lit.collect();
            let probes = scene.irradiance_volume.as_ref();
            self.probes = probes.map_or(0.0, |volume| volume.intensity);
        }
        self.now = level;
        for (node, baked) in &self.meshes {
            if let Some(mesh) = scene.mesh_mut(*node)
                && let Some(map) = &mut mesh.lightmap
            {
                map.intensity = baked * level;
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.probes * level;
        }
    }
}

/// What the animation moves.
pub(super) struct Moving {
    pub cues: Cues,
    pub battens: Vec<Batten>,
    /// Index of the first live light: nine over the mouths, then two by the near wall.
    pub lights: usize,
    pub tenth: Tenth,
    /// Where the tenth slide's drops leave its lip, and where they meet the air.
    pub fall: (Vec3, Vec3),
    pub afloat: Afloat,
    pub visitor: Visitor,
    pub sun: Sun,
    pub brim: Brim,
}

impl Moving {
    /// Sets every lamp, and returns how bright those are that show in the air.
    fn lamps(&self, scene: &mut Scene, time: f32) -> [f32; TUBES] {
        let then = shown(scene, self.cues.then);
        let mercy = shown(scene, self.cues.mercy);
        let right = self.cues.right.iter().position(|node| shown(scene, *node));
        let near = if then {
            1.0
        } else {
            moved(scene, self.cues.near)
        };
        let whistle = moved(scene, self.cues.whistle);
        let mut burning = [0.0; TUBES];
        let mut next = 0;
        for (k, batten) in self.battens.iter().enumerate() {
            let restless = batten.health == Health::Flickers;
            let level = if k >= self.battens.len() - 3 {
                striking(near, k + 3 - self.battens.len())
            } else if then {
                1.0
            } else if mercy && k < MOUTHS {
                if right == Some(k) {
                    1.25
                } else {
                    0.2 + 0.05 * (time * 1.3 + k as f32).sin()
                }
            } else if k < MOUTHS {
                now(k, batten.health, time).max(called(whistle, k))
            } else {
                now(k, batten.health, time)
            };
            if batten.health != Health::Dead {
                if let Some(slot) = burning.get_mut(next) {
                    *slot = if then { level * 0.6 } else { level };
                }
                next += 1;
            }
            if let Some(material) = scene.material_mut(batten.tubes) {
                material.emissive = OUT + (GLOW - OUT) * level;
            }
            if k < MOUTHS
                && let Some(light) = scene.point_lights_mut().get_mut(self.lights + k)
            {
                // What is not baked has to do it all by itself.
                let unbaked = restless || batten.health == Health::Dead;
                let strong = if unbaked && !mercy && !then {
                    RESTLESS
                } else {
                    MOUTH_LIGHT
                };
                light.intensity = strong * level;
            }
        }
        for which in 0..2 {
            let level = striking(near, which);
            if let Some(light) = scene
                .point_lights_mut()
                .get_mut(self.lights + MOUTHS + which)
            {
                light.intensity = NEAR_LIGHT * level;
            }
        }
        burning
    }

    fn tenth(&self, scene: &mut Scene, time: f32) {
        if let Some(t) = scene.transform_mut(self.tenth.sway) {
            t.rotation = Quat::from_rotation_x(0.0035 * (time * 0.83).sin())
                * Quat::from_rotation_z(0.0045 * (time * 0.71 + 1.0).sin());
        }
        let hangs = (self.visitor.climbed()).map_or(Quat::IDENTITY, tenth::under_weight);
        if let Some(t) = scene.transform_mut(self.tenth.weight) {
            t.rotation = hangs;
        }
        let (from, to) = self.fall;
        // With its lip under the surface nothing drips off it, and in 1988 it has not yet been wet.
        let to = to.with_y(self.afloat.air.level);
        let drips = to.y < from.y - 0.1 && !shown(scene, self.cues.then);
        scene.set_visible(self.tenth.pool, drips);
        // Their rings lie on the surface, wherever that is today.
        if let Some(t) = scene.transform_mut(self.tenth.pool) {
            t.position.y = self.afloat.air.level - level::AIR;
        }
        for (k, drop) in self.tenth.drops.iter().enumerate() {
            let (at, size) = drop_at(k, time, from, to);
            if let Some(t) = scene.transform_mut(*drop) {
                t.position = at;
                t.scale = size;
            }
            // Two in three wait for the first to let go.
            scene.set_visible(*drop, drips && size.max_element() > 0.01);
        }
        if let Some(shader) = scene.shader_mut(self.tenth.pool) {
            for (place, slot) in shader.uniforms.iter_mut().take(tenth::PLACES).enumerate() {
                let (at, since) = last_hit(place, time, from, to);
                *slot = [at.x, at.z, since, 0.0];
            }
        }
    }
}

/// Seconds a drop swells on the lip before it lets go, and for which it lies flat on the air.
const SWELL: f32 = 1.5;
const FLAT: f32 = 0.35;

/// The seconds a drop takes from the lip to the surface.
fn flight(from: Vec3, to: Vec3) -> f32 {
    (2.0 * (from.y - to.y).max(0.1) / 9.81).sqrt()
}

/// How many drops `place` has let go before the one it is at now, at `time`, the seconds since it
/// began that one, and where along the rim that leaves.
fn turn_of(place: usize, time: f32, from: Vec3, to: Vec3) -> (f32, f32, Vec3) {
    // No two places keep the same time.
    let period = SWELL + flight(from, to) + FLAT + 0.17 * place as f32;
    let clock = time + place as f32 * period * 0.618;
    let turn = (clock / period).floor();
    (turn, clock - turn * period, leaves(place, turn, from))
}

/// Where along the rim drop `turn` of `place` leaves.
fn leaves(place: usize, turn: f32, from: Vec3) -> Vec3 {
    let a = (place as f32 - 2.0) * 0.17 + 0.07 * (hash(place as i32, turn as i32, 8) - 0.5);
    from + Vec3::new(0.02 * a, -0.5 * a * a, a)
}

/// Where the last large drop of `place` met the surface, and the seconds since.
pub(super) fn last_hit(place: usize, time: f32, from: Vec3, to: Vec3) -> (Vec3, f32) {
    let (turn, since, at) = turn_of(place, time, from, to);
    let lands = SWELL + flight(from, to);
    if since >= lands {
        (at, since - lands)
    } else {
        let period = lands + FLAT + 0.17 * place as f32;
        (leaves(place, turn - 1.0, from), since + period - lands)
    }
}

/// Where drop `k` is at `time`, and its size: it swells under the rim, lets go, and falls as far
/// as the air lets it, with two small ones after it.
pub(super) fn drop_at(k: usize, time: f32, from: Vec3, to: Vec3) -> (Vec3, Vec3) {
    let (place, part) = (k / 3, k % 3);
    let flight = flight(from, to);
    let (_, since, start) = turn_of(place, time, from, to);
    let late = [0.0, 0.055, 0.105][part];
    let small = [1.0, 0.5, 0.34][part];
    let t = since - late;
    if t < SWELL {
        if part > 0 {
            return (start, Vec3::splat(0.001));
        }
        let k = (t / SWELL).max(0.0);
        let size = 0.2 + 0.8 * k.powf(0.6);
        // It draws out to a neck before it goes.
        let long = 1.0 + 0.35 * k + 0.9 * k.powi(8);
        (
            start - Vec3::Y * (0.014 * k + 0.02 * k.powi(8)),
            Vec3::new(size, size * long, size),
        )
    } else if t < SWELL + flight {
        let s = t - SWELL;
        let long = 1.25 + (s / flight) * 1.1;
        (
            start - Vec3::Y * (0.034 + 0.5 * 9.81 * s * s).min(start.y - to.y - 0.01),
            Vec3::new(0.92, long, 0.92) * small,
        )
    } else {
        // Flat on the surface for a moment, then gone into it.
        let k = ((t - SWELL - flight) / FLAT * 4.0).min(1.0);
        let wide = (1.2 + 0.9 * k) * small * (1.0 - k * k).max(0.001);
        let at = Vec3::new(start.x, to.y + 0.004, start.z);
        (
            at,
            Vec3::new(wide, 0.45 * wide * (1.0 - k).max(0.005), wide),
        )
    }
}

/// The haze of the room, and the much thicker one of the room when it is full.
pub(super) fn haze(full: bool) -> Fog {
    if full {
        Fog::new(0x2b534c, 2.0, 38.0)
    } else {
        Fog::new(0x9fb3b4, 7.0, 120.0)
    }
}

/// Puts the one or the other into the room.
fn fill(scene: &mut Scene, full: bool) {
    if let Some(fog) = &mut scene.fog {
        let Fog {
            color, near, far, ..
        } = haze(full);
        (fog.color, fog.near, fog.far) = (color, near, far);
    }
}

/// The zone's animation hook.
pub(super) fn animator(mut moving: Moving) -> Animator {
    let mut baked = Baked::default();
    let mut last = 0.0;
    Box::new(move |scene, time| {
        // After a pause, or the first time, everything goes on from where it was.
        let dt = (time - last).clamp(0.0, 0.1);
        last = time;
        let visit = moving.cues.visit(scene);
        moving.afloat.air.level = level::of_visit(visit);
        moving.afloat.air.awash = visit == 1;
        moving.afloat.air.drained = visit == level::LOW;
        let then = shown(scene, moving.cues.then);
        let hour = sun::hour(visit, shown(scene, moving.cues.mercy), then);
        let shine = Shine {
            tubes: moving.lamps(scene, time),
            glass: hour.glass(),
            way: hour.way().to_array(),
        };
        baked.set(scene, hour.baked);
        let full = visit == level::FULL && !then;
        moving
            .sun
            .show(scene, hour, full.then_some(level::STAND[level::FULL]), then);
        moving.tenth(scene, time);
        moving
            .visitor
            .step(scene, &mut moving.afloat.air, &shine, dt);
        moving
            .afloat
            .step(scene, &moving.cues, &moving.tenth, time, dt);
        fill(scene, full);
        moving.brim.show(scene, full);
        moving.afloat.air.show(scene, &shine, then);
    })
}
