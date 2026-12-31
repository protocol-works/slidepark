//! Everything that moves by itself or in answer to something: the light that comes and goes with
//! the water, the boats, the drips, the splashes and the lamps.

use crate::shared::Shared;

use relic::core::WaterRippleImpulse;
use relic::prelude::*;

use super::boat::{self, Boat};
use super::ferry::Ferry;
use super::fittings::{Bulb, Burns, GLOW};
use super::fx::Drip;
use super::knock::Knock;
use super::liquid::Film;
use super::liquid::spill::POURS;
use super::pail::spill::Spill;
use super::pail::{self, Pail};
use super::penstock::{GATE, GATE_RISE, Gear};
use super::streams::Stream;
use super::swell::Swell;
use super::toll::{self, Toll};
use super::valves::{self, Valve};
use super::wet::{self, LAMP};
use super::winch::Winch;
use super::{BELL, DESCENT, EAST, HIGH, LOW, NORTH, SOUTH, WEST, glass, splash, water};
use crate::interact::kit;

/// What the puzzle's effects tell the zone: each is an empty node moved from 0 to 1 along `X`.
#[derive(Clone, Copy)]
pub(super) struct Signals {
    /// Goes back to 0 when the bell is struck.
    pub(super) struck: NodeId,
    /// The bucket's tap is open.
    pub(super) tap: NodeId,
    /// The lamps down the hall are switched on.
    pub(super) line: NodeId,
    /// The goggles are on.
    pub(super) then: NodeId,
    /// The gate is being wound up, and how far.
    pub(super) wound: NodeId,
}

impl Signals {
    pub(super) fn new(scene: &mut Scene) -> Self {
        let mut add = || scene.add_group("signal", Transform::default());
        Self {
            struck: add(),
            tap: add(),
            line: add(),
            then: add(),
            wound: add(),
        }
    }
}

/// What the puzzle adds to the hall once it has been baked, for [`Life`] to move.
#[derive(Default)]
pub(super) struct Added {
    /// A mesh of each, where it was a frame ago, whether it sinks, and how much it throws up.
    pub(super) things: Vec<(NodeId, f32, bool, f32)>,
    /// A mesh of each lantern and its light.
    pub(super) lanterns: Vec<(NodeId, usize)>,
    /// The crown of each splash, and its rings and foam.
    pub(super) splashes: Vec<(Film, NodeId)>,
    pub(super) toll: Option<Toll>,
    /// Where the two gauges' streams meet the ceiling.
    pub(super) boils: Vec<NodeId>,
    /// The water in the bucket, and what it throws at the ceiling.
    pub(super) face: Option<NodeId>,
    pub(super) spill: Option<Spill>,
    pub(super) ferry: Option<Ferry>,
    /// The streams of the two gauges, then the bucket's.
    pub(super) streams: Vec<Stream>,
    /// What is left of the bucket's where the bucket is in its way.
    pub(super) spatter: Option<Film>,
    /// What a turn of each gauge's wheel sends up its pipe.
    pub(super) gulps: Vec<Film>,
    /// What shows the water in the two gauge glasses.
    pub(super) glass: Option<NodeId>,
    pub(super) winch: Option<Winch>,
}

/// Something falling into the ceiling.
struct Splash {
    /// Its crown and drops, and its rings, once there are any.
    crown: Film,
    rings: NodeId,
    at: Vec2,
    age: f32,
    hard: f32,
}

impl Splash {
    /// Shows it as it is now, on water at `level`, lit by `lamps`.
    fn show(&self, scene: &mut Scene, level: f32, lamps: &[[f32; 4]]) {
        let here = Vec3::new(self.at.x, level, self.at.y);
        // What falls in gently throws up little, and it is over sooner.
        let size = 0.45 + 0.55 * self.hard;
        let up = if self.hard < 0.25 {
            1e3
        } else {
            self.age / size.sqrt()
        };
        self.crown.show(scene, up);
        if let Some(t) = scene.transform_mut(self.crown.node) {
            t.position = here;
            t.scale = Vec3::splat(size);
            t.rotation = Quat::from_rotation_y(self.at.x * 5.0 + self.at.y * 3.0);
        }
        scene.set_visible(self.rings, self.age < splash::RINGS);
        if let Some(t) = scene.transform_mut(self.rings) {
            t.position = here;
        }
        if let Some(shader) = scene.shader_mut(self.rings) {
            shader.uniforms[0][0] = self.age;
        }
        wet::light(scene, self.rings, here, lamps);
        wet::light(scene, self.crown.node, here, lamps);
    }
}

/// The living part of the zone.
pub(super) struct Life {
    pub(super) water: NodeId,
    pub(super) boats: Vec<Boat>,
    pub(super) valves: [Valve; 2],
    knocks: [Knock; 2],
    pub(super) pail: Pail,
    pub(super) bulbs: Vec<Bulb>,
    /// The skins of light on the brick, and how strong each is.
    pub(super) dapples: Vec<(NodeId, f32)>,
    pub(super) drips: (NodeId, Vec<Drip>),
    splashes: Vec<Splash>,
    /// Things that float and have nothing to do but rise and sink with the water.
    pub(super) afloat: Vec<NodeId>,
    /// The dust in the beam, and the weed that shades it.
    dust: NodeId,
    weed: Vec<NodeId>,
    /// Where the puzzle leaves what it has added, and what there is of it.
    pub(super) inbox: Shared<Option<Added>>,
    added: Added,
    /// Where every lamp is and how bright it is now, as loose water sees it.
    lit: Vec<[f32; 4]>,
    pub(super) signals: Signals,
    /// The light the water itself gives.
    glow: usize,
    gear: Gear,
    /// How far up the gate is.
    raised: f32,
    last: f32,
    level: f32,
    /// How far down the water was drawn a frame ago, `0.0..=1.0` in time.
    run: f32,
    stir: f32,
    /// The waves the boats lie on.
    swell: Swell,
    /// Seconds since the bell was struck, and its signal a frame ago.
    rung: (f32, f32),
    /// Where something heavy went through last, and how many seconds ago.
    sunk: (Vec2, f32),
    /// The nodes of all films of loose water.
    films: Vec<NodeId>,
    next: f32,
}

/// The parts of [`Life`] the zone has made.
pub(super) struct Parts {
    pub(super) water: NodeId,
    pub(super) boats: Vec<Boat>,
    pub(super) valves: [Valve; 2],
    pub(super) pail: Pail,
    pub(super) bulbs: Vec<Bulb>,
    pub(super) dapples: Vec<(NodeId, f32)>,
    pub(super) drips: (NodeId, Vec<Drip>),
    pub(super) afloat: Vec<NodeId>,
    pub(super) dust: NodeId,
    pub(super) weed: Vec<NodeId>,
    pub(super) glow: usize,
    pub(super) signals: Signals,
    pub(super) gear: Gear,
}

/// What a lantern throws on loose water.
const LANTERN: f32 = 0.5 * LAMP;
/// Metres per second beyond which a thing was not thrown into the water but put somewhere else.
const FASTEST: f32 = 25.0;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Life {
    pub(super) fn new(parts: Parts) -> Self {
        let lit = (parts.bulbs.iter())
            .map(|b| [b.at.x, b.at.y, b.at.z, 0.0])
            .collect();
        let swell = Swell::new(&parts.boats);
        Self {
            water: parts.water,
            boats: parts.boats,
            valves: parts.valves,
            knocks: Default::default(),
            pail: parts.pail,
            bulbs: parts.bulbs,
            dapples: parts.dapples,
            drips: parts.drips,
            splashes: Vec::new(),
            afloat: parts.afloat,
            dust: parts.dust,
            weed: parts.weed,
            inbox: Shared::default(),
            added: Added::default(),
            lit,
            signals: parts.signals,
            glow: parts.glow,
            gear: parts.gear,
            raised: 0.0,
            last: 0.0,
            level: HIGH,
            run: 0.0,
            stir: 0.0,
            swell,
            rung: (1e3, 0.0),
            sunk: (Vec2::ZERO, 1e3),
            films: Vec::new(),
            next: 0.0,
        }
    }

    /// One frame, at `time` seconds.
    pub(super) fn step(&mut self, scene: &mut Scene, time: f32) {
        let before = self.last;
        let dt = (time - before).clamp(0.0, 12.0);
        self.last = time;
        if let Some(mut added) = self.inbox.borrow_mut().take() {
            for (crown, rings) in added.splashes.drain(..) {
                self.splashes.push(Splash {
                    crown,
                    rings,
                    at: Vec2::ZERO,
                    age: splash::RINGS,
                    hard: 1.0,
                });
            }
            self.pail.take(scene, added.face, added.spill.take());
            self.films = ["stream-film", "gulp", "spatter", "splash", "pail-spill"]
                .map(|name| kit::find(scene, name))
                .concat();
            self.lit
                .extend(vec![[0.0, 0.0, 0.0, LANTERN]; added.lanterns.len()]);
            self.added = added;
        }
        let signal = |scene: &Scene, node: NodeId| scene.world_position(node).x;
        let then = signal(scene, self.signals.then);
        for node in &self.films {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][1] = then;
            }
        }
        let was = self.level;
        let level = self.tide(scene.world_position(self.water).y, dt);
        let speed = if dt > 0.0 {
            (level - was).abs() / dt
        } else {
            0.0
        };
        self.level = level;
        let rough = smooth(0.0, 0.3, speed).max(self.pail.shakes());
        // A hand on a wheel is felt at once, what else there is takes its time.
        let hand = self.knocks[0].fast.max(self.knocks[1].fast);
        let (to, quick) = if hand > self.stir.max(rough) {
            (hand, 9.0)
        } else {
            (rough.max(hand), 1.6)
        };
        self.stir += (to - self.stir) * (1.0 - (-dt * quick).exp());
        let down = (HIGH - level) / (HIGH - LOW);

        self.swell.step(dt.min(0.1));
        for (k, boat) in self.boats.iter().enumerate() {
            boat::place(scene, boat, level, time, self.stir, self.swell.lie(k));
        }
        if let Some(ferry) = &mut self.added.ferry {
            ferry.row(scene, level, time, then > 0.5);
        }
        for node in &self.afloat {
            if let Some(t) = scene.transform_mut(*node) {
                t.position.y = level;
            }
        }
        if let Some(shader) = scene.shader_mut(self.dust) {
            shader.uniforms[0][0] = level;
        }
        for node in &self.weed {
            if let Some(t) = scene.transform_mut(*node) {
                t.rotation =
                    Quat::from_rotation_y(0.2 * (time * 0.31).sin() + 0.08 * (time * 0.83).sin())
                        * Quat::from_rotation_x(0.09 * (time * 0.53).sin());
            }
        }
        for (k, valve) in self.valves.iter().enumerate() {
            valves::follow(scene, valve);
            let at = valve.lands(level);
            let Some(boil) = self.added.boils.get(k).copied() else {
                continue;
            };
            let here = Vec3::new(at.x, level, at.y);
            if let Some(t) = scene.transform_mut(boil) {
                t.position = here;
            }
            let full = valves::opened(scene, valve);
            if let Some(shader) = scene.shader_mut(boil) {
                shader.uniforms[0][1] = full;
            }
            wet::light(scene, boil, here, &self.lit);
        }
        self.surface(scene, then);
        for (node, strength) in &self.dapples {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = level;
                shader.uniforms[0][1] =
                    strength * (1.0 + 0.9 * down + 0.9 * self.stir + 0.7 * then);
            }
        }
        if let Some(light) = scene.rect_area_lights_mut().get_mut(self.glow) {
            light.position.y = level - 0.04;
            light.intensity = 0.42 * down * (1.0 + 0.4 * self.stir) + 0.5 * then;
        }

        if let Some(shader) = scene.shader_mut(self.drips.0) {
            shader.uniforms[0][0] = level;
        }
        for drip in &self.drips.1 {
            if let Some(at) = drip.lands(level, time - dt, time) {
                scene.push_water_ripple(WaterRippleImpulse::new(at.to_array(), 0.22, 0.5));
            }
        }
        self.lamps(scene, time, dt, then);
        self.spread(scene, level, dt);
        self.belch(scene, dt);
        self.strike(scene, level, dt);
        // While the hall fills or empties there is nothing left for the bucket's pipe.
        let open = signal(scene, self.signals.tap) * (1.0 - smooth(0.004, 0.05, speed));
        if let Some(slop) = self.pail.step(scene, open, level, dt) {
            if slop.since <= dt {
                self.splash(scene, slop.at, 1.35, slop.since);
            }
            if time > self.next {
                let wide = 0.4 + 1.1 * slop.since / POURS;
                scene.push_water_ripple(WaterRippleImpulse::new(slop.at.to_array(), wide, 1.4));
            }
        }
        if time > self.next {
            self.next = time + 0.16;
            for valve in &self.valves {
                let at = valve.lands(level).to_array();
                let force = 0.25 + 0.5 * valves::opened(scene, valve);
                scene.push_water_ripple(WaterRippleImpulse::new(at, 0.28, force));
            }
        }
        for k in 0..self.valves.len() {
            if let Some(at) = self.knocks[k].step(scene, &self.valves[k], (time, dt), level) {
                self.splash(scene, at, 1.05, 0.0);
            }
            if let Some(gulp) = self.added.gulps.get(k) {
                gulp.show(scene, time - self.knocks[k].left);
                wet::light(scene, gulp.node, self.valves[k].band(3.0), &self.lit);
            }
        }
        if let Some(node) = self.added.glass {
            glass::show(scene, node, &self.valves, self.knocks.map(|k| k.fast));
        }
        for (k, stream) in self.added.streams.iter().enumerate() {
            let full = self
                .valves
                .get(k)
                .map_or(open, |valve| 0.12 + 0.88 * valves::opened(scene, valve));
            stream.show(scene, time, full, &self.lit);
        }
        if let Some(spatter) = &self.added.spatter {
            let on = open > 0.3 && self.pail.tipped();
            scene.set_visible(spatter.node, on);
            if on {
                spatter.run(scene, time);
                wet::light(scene, spatter.node, pail::PIVOT, &self.lit);
            }
        }
        for (node, at) in self.pail.water() {
            wet::light(scene, node, at, &self.lit);
        }
        self.wind(scene, level, (time, dt));
    }

    /// Where the water will be drawn this frame. The effect that moves it is written after this, so
    /// `drawn` is a frame old: it is carried on along the same curve.
    fn tide(&mut self, drawn: f32, dt: f32) -> f32 {
        let eased = ((HIGH - drawn) / (HIGH - LOW)).clamp(0.0, 1.0);
        let at = 0.5 - ((1.0 - 2.0 * eased).asin() / 3.0).sin();
        let way = at - self.run;
        self.run = at;
        let on = if way.abs() < 1e-5 {
            at
        } else {
            (at + way.signum() * dt / DESCENT).clamp(0.0, 1.0)
        };
        HIGH - (HIGH - LOW) * smooth(0.0, 1.0, on)
    }

    /// The gate stands where the hand on its wheel has it, up or down.
    fn wind(&mut self, scene: &mut Scene, level: f32, when: (f32, f32)) {
        let raised = scene.world_position(self.signals.wound).x;
        if let Some(winch) = &mut self.added.winch {
            winch.step(scene, raised, level, when, &self.lit);
        }
        if raised == self.raised && when.1 > 0.0 {
            return;
        }
        self.raised = raised;
        for node in self.gear.rises {
            if let Some(t) = scene.transform_mut(node) {
                t.position.y = GATE.y + GATE_RISE * raised;
            }
        }
        if let Some(t) = scene.transform_mut(self.gear.shaft) {
            t.rotation = Quat::from_rotation_y(raised * std::f32::consts::TAU * 6.0);
        }
    }

    /// The water's own look: dark today, clear and lit in 1988, and rougher while it moves.
    fn surface(&self, scene: &mut Scene, then: f32) {
        if let Some(water) = scene.water_mut(self.water) {
            let surface = &mut water.surface;
            let was = water::still();
            let new = water::clean();
            let mix = |a: f32, b: f32| a + (b - a) * then;
            for k in 0..3 {
                surface.shallow_color[k] = mix(was.shallow_color[k], new.shallow_color[k]);
                surface.deep_color[k] = mix(was.deep_color[k], new.deep_color[k]);
            }
            surface.clarity = mix(was.clarity, new.clarity);
            for (layer, rest) in surface.layers.iter_mut().zip(was.layers) {
                layer.strength = rest.strength * (1.0 + 1.6 * self.stir);
            }
            surface.distortion = was.distortion * (1.0 + 0.8 * self.stir);
        }
    }

    /// Finds what has gone through the surface since the last frame.
    fn strike(&mut self, scene: &mut Scene, level: f32, dt: f32) {
        for k in 0..self.added.things.len() {
            let (node, from, sinks, wide) = self.added.things[k];
            let at = scene.world_position(node);
            let rise = at.y - from;
            self.added.things[k].1 = at.y;
            let inside = at.x > WEST - 0.2 && at.x < EAST && at.z < SOUTH && at.z > NORTH;
            let boats = self.boats.iter().any(|b| b.holds(at.x, at.z));
            if from < level
                && at.y >= level
                && rise > 0.9 * dt
                && rise < FASTEST * dt
                && inside
                && !boats
            {
                let hard = (rise / dt.max(1e-3) / 5.0).clamp(0.3, 1.2);
                let at = Vec2::new(at.x, at.z);
                self.splash(scene, at, hard * wide, 0.0);
                if sinks {
                    self.sunk = (at, 0.0);
                }
            }
        }
        let lit = self.lit.iter_mut().skip(self.bulbs.len());
        for ((node, light), lit) in self.added.lanterns.iter().zip(lit) {
            let at = scene.world_position(*node);
            *lit = [at.x, at.y, at.z, LANTERN];
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.position = at;
            }
        }
    }

    fn splash(&mut self, scene: &mut Scene, at: Vec2, hard: f32, age: f32) {
        self.swell.struck(at, hard);
        scene.push_water_ripple(WaterRippleImpulse::new(
            at.to_array(),
            0.35 + 0.3 * hard,
            1.6 * hard,
        ));
        let Some(splash) = self
            .splashes
            .iter_mut()
            .max_by(|a, b| a.age.total_cmp(&b.age))
        else {
            return;
        };
        splash.age = age;
        splash.at = at;
        splash.hard = hard;
        if let Some(shader) = scene.shader_mut(splash.rings) {
            shader.uniforms[0] = [age, hard, (at.x * 7.3 + at.y * 3.1).rem_euclid(1.0), 0.0];
        }
        splash.show(scene, self.level, &self.lit);
    }

    /// What sinks has air about it, which comes out of the water after it.
    fn belch(&mut self, scene: &mut Scene, dt: f32) {
        let (at, was) = self.sunk;
        let now = was + dt;
        self.sunk.1 = now;
        for (k, (when, hard)) in [(0.95, 0.20), (1.35, 0.13), (1.6, 0.18), (2.5, 0.12)]
            .into_iter()
            .enumerate()
        {
            if was < when && now >= when {
                let off = Vec2::from_angle(k as f32 * 2.4 + at.x) * (0.05 + 0.03 * k as f32);
                self.splash(scene, at + off, hard, 0.0);
            }
        }
    }

    /// Moves every splash on by `dt`, on water that may be moving itself.
    fn spread(&mut self, scene: &mut Scene, level: f32, dt: f32) {
        for splash in &mut self.splashes {
            if splash.age < splash::RINGS {
                splash.age += dt;
                splash.show(scene, level, &self.lit);
            }
        }
    }

    /// The lamps: the old ones, the switched line, and what the bell does to all of them.
    fn lamps(&mut self, scene: &mut Scene, time: f32, dt: f32, then: f32) {
        let struck = scene.world_position(self.signals.struck).x;
        let (mut since, seen) = self.rung;
        since += dt;
        if (struck < seen && seen > 0.0) || (seen == 0.0 && struck > 0.0) {
            since = 0.0;
            // The toll goes into the water too.
            let at = Vec2::new(BELL.x, BELL.z);
            scene.push_water_ripple(WaterRippleImpulse::new(at.to_array(), 0.7, 2.2));
            self.swell.struck(at, 1.0);
        }
        self.rung = (since, struck);
        if let Some(toll) = &self.added.toll {
            toll.show(scene, since, self.level, &self.lit);
        }
        let line = scene.world_position(self.signals.line).x;
        for (bulb, lit) in self.bulbs.iter().zip(&mut self.lit) {
            let own = match bulb.burns {
                Burns::Always => 1.0,
                Burns::Switched => {
                    let on = smooth(0.0, 0.08, line - 0.1 - bulb.place * 0.15);
                    // A cold filament stutters before it catches.
                    on * if on < 1.0 {
                        0.5 + 0.5 * (time * 61.0 + bulb.place).sin().signum()
                    } else {
                        1.0
                    }
                }
                Burns::Once => 0.0,
            };
            let steady = own.max(then);
            // The toll dips it, and it comes back too bright: the dead ones for a moment too.
            let (dip, flare) = if since < toll::LASTS {
                toll::passes(since, bulb.at.distance(BELL))
            } else {
                (0.0, 0.0)
            };
            let steady = steady * (1.0 - 0.92 * dip);
            if let Some(material) = scene.material_mut(bulb.glass) {
                material.emissive = GLOW * (steady + 2.4 * flare).min(3.4);
            }
            if let Some(light) = scene.point_lights_mut().get_mut(bulb.light) {
                light.intensity = bulb.rest * steady + bulb.flare * flare;
            }
            lit[3] = LAMP * (steady + 1.6 * flare);
        }
    }
}
