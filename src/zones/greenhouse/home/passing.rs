//! What the house does while the sea is over it. The game has the clock ([`Ending`]), and
//! `course.rs` knows where she is: the first time high up, all of her against the light, the
//! second low and slow, close over the glass. Her shadow runs up through the house towards whoever
//! looks, the day goes green while she keeps the sky off it, everything in the house stirs, and
//! then the light comes back, the water goes down, and it is evening. Before any of it, her
//! shadow alone goes over the house now and then, and nothing in the sky to throw it.

use relic::prelude::*;

use super::super::{HALF_L, HALF_W};
use super::course::{GONE, RIDGE, Swim, Tide, ease, omen, swims, tide};
use super::parts::{Dry, Parts, TURNS, show};
use super::{bed, deep, net, whale};
use crate::game::Ending;
use crate::sea::Sea;

/// The sun through all that water: steeper than above it, and green. It goes out as the surface
/// comes down. From then on it is the evening sun, from where it always was, and the water itself
/// keeps it out of the house (`shade.rs`).
fn sun(dry: &DirectionalLight, direction: Vec3, covered: f32, level: f32) -> DirectionalLight {
    let mut sun = *dry;
    if level < TURNS {
        return sun;
    }
    let [r, g, b] = [0.58 - 0.22 * covered, 0.97, 0.74 - 0.10 * covered];
    sun.direction = direction;
    sun.color = [r, g, b];
    // The sun itself stays: it is her shadow that keeps it off.
    sun.intensity = (3.4 - 0.5 * covered) * ease(TURNS, 26.0, level);
    sun
}

/// How much of what was baked into the house is there: the light of an ordinary evening, which
/// comes back with the sun.
fn share(tide: &Tide, covers: f32) -> f32 {
    let left = 0.40 * (1.0 - 0.62 * covers);
    // The last of the sea is darker than the open one: there is no light from all round yet.
    let left = left - 0.10 * ease(24.0, RIDGE, tide.level);
    left + (1.0 - left) * ease(RIDGE, 0.6, tide.level).powf(1.15)
}

/// Brings the sea and takes it away again, and moves the whale and the light meanwhile.
pub struct Passing {
    /// The open sea, with the sun as it is down here for her way to `+Z`.
    sea: Sea,
    parts: Option<Parts>,
    dry: Option<Dry>,
    /// The way she swims: towards whoever looked first, so that her shadow comes before her.
    way: f32,
    /// What the baked light was last set to.
    shade: f32,
    /// How wet the leaves were made last.
    wet: f32,
    /// Seconds since the last of the water went, while the glass dries.
    dries: Option<f32>,
    /// Up to when the drops have been counted.
    dripped: f32,
    rings: u32,
}

impl Passing {
    /// Nobody has looked yet.
    pub fn new(sea: Sea) -> Self {
        Self {
            sea,
            parts: None,
            dry: None,
            way: 1.0,
            shade: f32::NAN,
            wet: 0.0,
            dries: None,
            dripped: 0.0,
            rings: 0,
        }
    }

    /// Puts the house in the state the game's end has come to. The game has the clock, not the
    /// seconds since the last picture.
    pub fn step(&mut self, scene: &mut Scene, dt: f32) {
        let parts = self.parts.get_or_insert_with(|| Parts::of(scene));
        let ending = parts
            .cue
            .map_or(Ending::default(), |cue| Ending::read(scene, cue));
        let omen = match ending {
            Ending::Ahead { t } => omen(t),
            _ => None,
        };
        let (swim, t) = match (swims(ending, self.way), omen, ending) {
            (Some(swim), _, Ending::Sea { t } | Ending::Again { t }) => (swim, t),
            (_, Some(swim), Ending::Ahead { t }) => {
                self.overcast(scene, &swim, t);
                return;
            }
            _ => {
                if let Some(dry) = self.dry.take() {
                    dry.restore(scene, parts);
                    self.wet = 0.0;
                    self.shade = f32::NAN;
                }
                match ending {
                    Ending::Evening { .. } | Ending::Over => {
                        let dries = self.dries.map_or(0.0, |t| t + dt);
                        self.dries = Some(dries);
                        let tide = Tide::gone(dries);
                        parts.glaze(scene, &tide, false);
                        self.drip(scene, tide.since);
                    }
                    _ => {
                        if self.dries.take().is_some() {
                            parts.reglaze(scene);
                        }
                    }
                }
                return;
            }
        };
        let tide = tide(ending);
        let sea = parts.sea.iter().any(|id| scene.graph().world_visible(*id));
        let dry = self.dry.get_or_insert_with(|| Dry::of(scene));
        if !sea {
            // The lamp the player carries points the way they look.
            let looks = scene.spot_lights().first().map_or(-1.0, |l| l.direction.z);
            self.way = if looks < 0.0 { 1.0 } else { -1.0 };
        }
        let sun = self.sea.sun * Vec3::new(1.0, 1.0, self.way);
        if !sea {
            show(scene, parts.glide.iter().copied(), false);
            parts.flood(scene, sun);
        }
        // Once the water is against the glass, whatever is behind it may change.
        let closed = tide.closed;
        show(scene, parts.net.iter().copied(), true);
        show(scene, parts.bed.iter().copied(), !closed);
        show(scene, parts.drowned.iter().copied(), closed);
        parts.shadow(scene, &tide);
        parts.line_up(scene);
        self.dries = Some(0.0);
        parts.glaze(scene, &tide, true);
        show(scene, parts.stranded.iter().copied(), closed);
        show(scene, parts.star.iter().copied(), true);
        show(scene, parts.outside.iter().copied(), closed);
        let near = swim.along.abs() < GONE && !closed;
        show(scene, parts.hers(), near);
        if near {
            parts.place(scene, &swim, t, self.way);
        }
        // Her wash comes after her head and dies away behind her.
        let wash = ease(-30.0, -8.0, swim.along) * (1.0 - ease(16.0, 62.0, swim.along));
        let wash = wash * swim.covers.max(0.25);
        // And a breath goes through it when the water lets go of the walls.
        let breath = ease(8.0, 3.0, tide.level) * ease(-2.2, 1.5, tide.level);
        scene.wind.strength = dry.wind.strength * 1.25 + 0.34 * wash + 0.22 * breath;
        scene.directional_light = self::sun(&dry.sun, sun, swim.covers, tide.level);
        for id in &parts.sea {
            if let Some(shader) = scene.shader_mut(*id) {
                deep::set_tide(shader, &tide, super::GAIN * (1.0 - 0.22 * swim.covers));
            }
        }
        for id in &parts.net {
            if let Some(shader) = scene.shader_mut(*id) {
                net::set_her(shader, &swim, self.way, ease(13.0, 34.0, tide.level));
                net::set_tide(shader, &tide);
            }
        }
        for id in &parts.drowned {
            if let Some(shader) = scene.shader_mut(*id) {
                bed::set_tide(shader, &tide);
            }
        }
        for id in &parts.bed {
            if let Some(shader) = scene.shader_mut(*id) {
                bed::sink(shader, &self.sea, &tide);
            }
        }
        let left = share(&tide, swim.covers);
        if (left - self.shade).abs() > 0.001 || self.shade.is_nan() {
            self.shade = left;
            parts.shade(scene, left, dry);
            // What is left comes through her shadow from the water round it, and is green.
            let green = (0.08 + 0.13 * swim.covers) * ease(0.5, 9.0, tide.level);
            scene.hemisphere_light = Some(HemisphereLight::new(0x7fd6b4, 0x2c5a48, green));
        }
        let wet = ease(0.5, 11.0, tide.level);
        if wet != self.wet {
            self.wet = wet;
            parts.soak(scene, wet);
        }
        self.shiver(scene, &swim, t);
        self.drip(scene, tide.since);
    }

    /// Lets drops fall from the ribs up to `since`, and throws their rings on the pool.
    fn drip(&mut self, scene: &mut Scene, since: f32) {
        let before = std::mem::replace(&mut self.dripped, since);
        let Some(parts) = &self.parts else { return };
        show(scene, parts.drips.iter().copied(), since > 0.0);
        for id in &parts.drips {
            if let Some(shader) = scene.shader_mut(*id) {
                shader.uniforms[0][0] = since;
            }
        }
        for drip in &parts.places {
            if let Some(at) = drip.hits(before, since) {
                scene.push_water_ripple(WaterRippleImpulse::new(at, 0.15, -0.22));
            }
        }
    }

    /// Lets her shadow go over the evening.
    fn overcast(&mut self, scene: &mut Scene, swim: &Swim, t: f32) {
        let Some(parts) = &self.parts else { return };
        let dry = self.dry.get_or_insert_with(|| Dry::of(scene));
        show(scene, parts.glide.iter().copied(), true);
        // It rocks a little with the strokes of its tail.
        let rock = 0.05 * (t * 1.1).sin();
        for id in &parts.glide {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                let turn =
                    swim.turn * Quat::from_rotation_x(rock) * Quat::from_rotation_z(rock * 1.6);
                node.set_position(swim.at).set_rotation(turn);
            }
        }
        scene.wind.strength = dry.wind.strength * (1.0 + 0.9 * swim.covers);
        let left = 1.0 - 0.42 * swim.covers;
        if (left - self.shade).abs() > 0.001 || self.shade.is_nan() {
            self.shade = left;
            parts.shade(scene, left, dry);
        }
    }

    /// The flood shivers while all that weight goes over.
    fn shiver(&mut self, scene: &mut Scene, swim: &Swim, t: f32) {
        let beat = (t / 0.17) as u32;
        if beat == self.rings {
            return;
        }
        self.rings = beat;
        let roll =
            |k: u32| (beat.wrapping_mul(2_654_435_761).rotate_left(k) >> 8) as f32 / 16_777_216.0;
        let z = swim.at.z + self.way * (roll(3) * 2.0 - 1.0) * whale::HALF;
        let x = (roll(11) * 2.0 - 1.0) * (HALF_W - 0.6);
        if swim.covers > 0.4 && z.abs() < HALF_L - 0.5 {
            let push = -0.20 * swim.covers;
            scene.push_water_ripple(WaterRippleImpulse::new([x, z], 0.34, push));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::EBB;

    /// Whatever the light was before, it is the same after, and gets there without a jump.
    #[test]
    fn the_evening_comes_back_smoothly() {
        let dry = DirectionalLight::new(Vec3::Y, 7.5);
        let at = |t: f32| tide(Ending::Sea { t });
        // How much of a sun is in the middle of the house: none under the water.
        let lights = |tide: &Tide| {
            let kept_out = (RIDGE..TURNS).contains(&tide.level) || tide.level < RIDGE;
            let sun = sun(&dry, Vec3::X, 0.0, tide.level);
            if kept_out { 0.0 } else { sun.intensity }
        };
        assert_eq!(at(0.0), at(EBB.0));
        assert!(at(0.0).level > 37.0 && at(0.0).late == 0.0);
        let first = at(EBB.0);
        let mut last = (first, lights(&first), share(&first, 0.0));
        for step in 1..=1200 {
            let now = at(EBB.0 + (EBB.1 - EBB.0) * step as f32 / 1200.0);
            let (light, left) = (lights(&now), share(&now, 0.0));
            assert!(now.level <= last.0.level && now.late >= last.0.late);
            assert!((light - last.1).abs() < 0.2, "{now:?}");
            assert!((left - last.2).abs() < 0.01, "{now:?}");
            // Nothing of the glass is bare before what stands outside is back, and the sky it is
            // seen against is the evening's.
            assert!(
                (now.closed && now.late == 1.0) || now.level > RIDGE,
                "{now:?}"
            );
            last = (now, light, left);
        }
        assert!(last.0.level < 0.0 && (last.2 - 1.0).abs() < 1e-3);
    }
}
