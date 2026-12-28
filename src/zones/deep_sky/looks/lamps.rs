//! What lights the night besides the moon and the whale: every lamp the park left burning, and the stars.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::plan::{self, BENCH_LAMP, ISLANDS, JETTY, MOUTH, STAND};
use super::super::state::Sky;
use super::super::state::thing::At;
use super::ground;

/// The colour of a bulb, and of a star.
const BULB: u32 = 0xffcf9c;
const STAR: u32 = 0xffac50;

/// How strong a star is in its place, let go, in a hand, in the sea, there in its place, and
/// in the net: no more than lets one see through the cord which of the two it is that shines.
const STARS: (f32, f32, f32, f32, f32, f32) = (74.0, 15.0, 4.5, 6.0, 1.3, 15.0);
/// The one that sinks: the sand under it shines from afar.
const SINKS: f32 = 14.0;

/// How much brighter the lamps at the end of the jetty are, by night and in the sea, while she is to come there.
const BECKONS: (f32, f32) = (20.0, 6.0);

/// A lamp: which of the scene's lights it is, and how strong by night and in the sea.
struct Lamp {
    light: usize,
    night: f32,
    sea: f32,
}

pub struct Lamps {
    all: Vec<Lamp>,
    /// Which of them stand at the end of the jetty.
    jetty: std::ops::Range<usize>,
    stars: [usize; 3],
}

impl Lamps {
    /// `lookout` is where the lamp of the telescope hangs.
    pub fn new(scene: &mut Scene, lookout: Vec3) -> Self {
        let mut all = Vec::new();
        let mut hang = |scene: &mut Scene, at: Vec3, (night, sea): (f32, f32), far: f32| {
            let light = scene.add_point_light(PointLight::new(at, BULB, night, far));
            all.push(Lamp { light, night, sea });
        };
        hang(scene, lookout, (13.0, 4.5), 12.0);
        let stand = ISLANDS[STAND].at + Vec3::new(1.7, 2.1, -1.0);
        hang(scene, stand, (5.0, 2.2), 9.0);
        hang(scene, BENCH_LAMP + Vec3::Y * 0.12, (1.5, 0.0), 6.5);
        // The three above.
        let jetty = 3..5;
        for side in [-1.0, 1.0] {
            let post = MOUTH + Vec3::new(0.35, 0.70, side * (JETTY - 0.05));
            hang(scene, post, (3.8, 0.0), 11.0);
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
            hang(scene, at, (28.0, 0.0), 13.0 * size.sqrt());
        }
        let stars =
            [0; 3].map(|_| scene.add_point_light(PointLight::new(Vec3::ZERO, STAR, 0.0, 17.0)));
        Self { all, jetty, stars }
    }

    pub fn show(&self, scene: &mut Scene, sky: &Sky) {
        let lights = scene.point_lights_mut();
        let beckons = sky.show.beckons();
        for (k, lamp) in self.all.iter().enumerate() {
            let more = if self.jetty.contains(&k) {
                beckons
            } else {
                0.0
            };
            if let Some(light) = lights.get_mut(lamp.light) {
                light.intensity = if sky.wet {
                    lamp.sea + BECKONS.1 * more
                } else {
                    lamp.night + BECKONS.0 * more
                };
            }
        }
        for (k, star) in self.stars.iter().enumerate() {
            let thing = &sky.things[k];
            let much = match thing.at {
                At::Shines(_) => 0.0,
                At::Falls(_) if !thing.seen(sky.wet) => 0.0,
                At::Sinks(_) => SINKS,
                At::Home if sky.wet => STARS.4,
                _ if sky.wet => STARS.3,
                At::Home => STARS.0,
                At::Falls(_) if thing.netted() => STARS.5,
                At::Held => STARS.2,
                _ => STARS.1,
            };
            if let Some(light) = lights.get_mut(*star) {
                // Right in the middle of the net it would make its cord brighter than the star.
                let over = if thing.netted() { 0.8 } else { 0.0 };
                light.position = thing.pose.position + Vec3::Y * over;
                light.intensity = much;
            }
        }
    }
}
