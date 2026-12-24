//! What lights the night besides the moon: every lamp the park left burning, the stars, and the whale,
//! whose light on the islands grows with every star she gets.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::plan::{self, BENCH_LAMP, ISLANDS, JETTY, MOUTH, STAND};
use super::super::state::Sky;
use super::super::state::thing::At;
use super::{ground, hash};

/// The colour of a bulb, and of a star.
const BULB: u32 = 0xffb060;
const STAR: u32 = 0xffb468;

/// How strong a star is in its place, let go, in a hand, in the sea, and there in its place.
const STARS: (f32, f32, f32, f32, f32) = (74.0, 15.0, 4.5, 6.0, 1.3);

/// Her own light: its colour, and how strong it is with none of her stars, for each of them, and once
/// she is awake.
pub const HERS: Vec3 = Vec3::new(0.55, 0.42, 1.0);
const GROWS: (f32, f32, f32) = (26.0, 430.0, 500.0);

/// A lamp: which of the scene's lights it is, and how strong by night and in the sea.
struct Lamp {
    light: usize,
    night: f32,
    sea: f32,
}

pub struct Lamps {
    all: Vec<Lamp>,
    stars: [usize; 3],
    her: usize,
    /// How much of the light of her stars she has by now, in stars.
    has: f32,
    then: f32,
}

impl Lamps {
    /// `lookout` is where the lamp of the telescope hangs.
    pub fn new(scene: &mut Scene, lookout: Vec3) -> Self {
        let mut all = Vec::new();
        let mut hang = |scene: &mut Scene, at: Vec3, (night, sea): (f32, f32), far: f32| {
            let light = scene.add_point_light(PointLight::new(at, BULB, night, far));
            all.push(Lamp { light, night, sea });
        };
        hang(scene, lookout, (24.0, 9.0), 12.0);
        let stand = ISLANDS[STAND].at + Vec3::new(1.7, 2.1, -1.0);
        hang(scene, stand, (15.0, 6.0), 9.0);
        hang(scene, BENCH_LAMP + Vec3::Y * 0.12, (3.4, 0.0), 6.5);
        for side in [-1.0, 1.0] {
            let post = MOUTH + Vec3::new(0.35, 0.70, side * (JETTY - 0.05));
            hang(scene, post, (7.0, 0.0), 8.0);
        }
        // The bulbs of a hoop light its iron and the poles beside it.
        for (at, way) in plan::hoops() {
            let side = way.cross(Vec3::Y);
            for a in [0.0, 0.72, -0.72_f32] {
                let on = side * (a * PI).sin() + Vec3::Y * (a * PI).cos();
                hang(scene, at + on * (plan::HOOP - 0.55), (1.5, 0.4), 3.2);
            }
        }
        for (at, size) in ground::far_lamps() {
            hang(scene, at, (46.0, 0.0), 13.0 * size.sqrt());
        }
        let stars =
            [0; 3].map(|_| scene.add_point_light(PointLight::new(Vec3::ZERO, STAR, 0.0, 17.0)));
        let mut hers = PointLight::new(plan::ROOST.at, 0xff_ff_ff, 0.0, 64.0);
        hers.color = HERS.to_array();
        let her = scene.add_point_light(hers);
        Self {
            all,
            stars,
            her,
            has: 0.0,
            then: 0.0,
        }
    }

    /// Moves her light on. Returns how strong it is on the cloud below, and how far the night has woken,
    /// `0.0..=1.0`.
    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) -> (f32, f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let has = sky.lit() as f32;
        self.has += (has - self.has) * (1.0 - (-dt * 0.9).exp());
        let galaxy = sky.show.galaxy();
        let at = sky.berth().at;
        let lights = scene.point_lights_mut();
        for lamp in &self.all {
            if let Some(light) = lights.get_mut(lamp.light) {
                light.intensity = if sky.wet { lamp.sea } else { lamp.night };
            }
        }
        for (k, star) in self.stars.iter().enumerate() {
            let thing = &sky.things[k];
            let much = match thing.at {
                At::Shines(_) => 0.0,
                At::Falls(_) if !thing.seen(sky.wet) => 0.0,
                At::Home if sky.wet => STARS.4,
                _ if sky.wet => STARS.3,
                At::Home => STARS.0,
                At::Held => STARS.2,
                _ => STARS.1,
            };
            if let Some(light) = lights.get_mut(*star) {
                (light.position, light.intensity) = (thing.pose.position, much);
            }
        }
        if let Some(light) = lights.get_mut(self.her) {
            light.position = at;
            light.intensity = if sky.wet {
                0.0
            } else {
                // It breathes, more slowly than anybody does.
                let breath = 1.0 + 0.07 * (time * 0.55 + hash(3, 7)).sin();
                (GROWS.0 + GROWS.1 * self.has + GROWS.2 * galaxy) * breath
            };
        }
        let woken = 0.26 * self.has + 0.22 * galaxy;
        (0.32 + 0.85 * self.has + 0.6 * galaxy, woken)
    }
}
