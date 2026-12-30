//! Her light on the place: violet, with every star she gets more of it, and all of it once she is awake.
//! She is sixty metres of lamp, so what shades itself takes it from the nearest of her whole length, and
//! what the engine lights gets it from her side of the sky, and from under her middle.

use relic::prelude::*;

use super::super::plan::{Berth, LAWN_MIDDLE};
use super::super::state::Sky;

/// Its colour.
pub const COLOUR: Vec3 = Vec3::new(0.44, 0.38, 1.0);
/// The same for what the engine lights, with more green in it: in violet alone grass is grey, like gravel, and
/// so it is a lawn in blue light.
const ON_GREEN: Vec3 = Vec3::new(0.25, 0.42, 1.08);
/// How much of it there is with none, one, two and three of her stars; awake it is all of it.
const GROWS: [f32; 4] = [0.03, 0.15, 0.35, 0.60];

/// How strong all of it is as it comes from her side of the sky, over the lawn when she is near, and
/// from her middle, and how far that reaches.
const KEY: f32 = 5.0;
const HEART: (f32, f32) = (2000.0, 180.0);
/// Within how many metres the key is as strong as that, and how low it stands at the least.
const NEAR: f32 = 46.0;
const LOW: f32 = 0.45;

/// For shaders: `a` = (one end of her, how much light she gives), `b` = her other end.
pub const HERS_WGSL: &str = r#"
const HERS: vec3<f32> = vec3<f32>(0.44, 0.38, 1.0);
fn on_her(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>) -> vec3<f32> {
    let way = b - a;
    return a + way * clamp(dot(p - a, way) / max(dot(way, way), 0.001), 0.0, 1.0);
}
// How much of it falls on `p`, whose surface looks along `n`; `through` of it gets there whatever that is.
fn her_light(p: vec3<f32>, n: vec3<f32>, through: f32, a: vec4<f32>, b: vec4<f32>) -> f32 {
    if (a.w <= 0.0) { return 0.0; }
    let off = on_her(p, a.xyz, b.xyz) - p;
    let far = dot(off, off);
    return a.w * (through + (1.0 - through) * max(dot(n, off) / sqrt(max(far, 0.01)), 0.0)) / (1.0 + far / 620.0);
}
// How much of the moon she takes from `p` as she goes by before it.
fn her_shade(p: vec3<f32>, moon: vec3<f32>, a: vec4<f32>, b: vec4<f32>) -> f32 {
    let up = (a.y + b.y) * 0.5 - p.y;
    if (up <= 0.0 || a.w <= 0.0) { return 1.0; }
    let q = p + moon * (up / moon.y);
    let off = (on_her(q, a.xyz, b.xyz) - q).xz;
    return 1.0 - 0.62 * smoothstep(13.0, 4.0, length(off));
}
"#;

/// Her light as it is now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shine {
    /// The ends of what shines of her.
    pub ends: [Vec3; 2],
    /// How much of it there is, `0.0..=1.0`: nothing in the sea.
    pub glow: f32,
}

impl Shine {
    /// What [`HERS_WGSL`] takes.
    pub fn rows(&self) -> [[f32; 4]; 2] {
        [
            self.ends[0].extend(self.glow).to_array(),
            self.ends[1].extend(0.0).to_array(),
        ]
    }

    /// The place on her that is nearest to `at`.
    pub fn nearest(&self, at: Vec3) -> Vec3 {
        let way = self.ends[1] - self.ends[0];
        let k = (at - self.ends[0]).dot(way) / way.length_squared().max(1e-3);
        self.ends[0] + way * k.clamp(0.0, 1.0)
    }

    /// How much of the light of the moon, which stands at `moon`, she leaves whoever is at `at`.
    pub fn leaves(&self, at: Vec3, moon: Vec3) -> f32 {
        let up = (self.ends[0].y + self.ends[1].y) * 0.5 - at.y;
        if up <= 2.0 || self.glow <= 0.0 {
            return 1.0;
        }
        let there = at + moon * (up / moon.y);
        let off = (self.nearest(there) - there).with_y(0.0).length();
        let k = ((17.0 - off) / 13.0).clamp(0.0, 1.0);
        1.0 - 0.68 * k * k * (3.0 - 2.0 * k)
    }
}

/// The two lights of the scene that are hers, and how far they have grown.
pub struct Hers {
    key: usize,
    heart: usize,
    /// How much of the light of her stars she has by now, in stars.
    has: f32,
    then: Option<f32>,
}

impl Hers {
    pub fn new(scene: &mut Scene) -> Self {
        // Without shadows: all that throws one would be drawn once more for them, and from a lamp of her
        // length they would hardly be seen.
        let mut key = DirectionalLight::new(Vec3::Y, 0.0);
        key.color = ON_GREEN.to_array();
        let heart = PointLight::from_linear(Vec3::ZERO, ON_GREEN.to_array(), 0.0, HEART.1);
        Self {
            key: scene.add_directional_light(key),
            heart: scene.add_point_light(heart),
            has: 0.0,
            then: None,
        }
    }

    /// Moves it on. Returns it, and how far the night has woken with it, `0.0..=1.0`.
    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) -> (Shine, f32) {
        let lit = sky.bright().iter().filter(|there| **there).count() as f32;
        // It grows, also before whoever has just come out of the tube; what she was given back earlier is there
        // from the first picture on.
        match self.then.replace(time) {
            None => self.has = sky.lit() as f32,
            Some(then) => {
                let dt = (time - then).clamp(0.0, 0.1);
                self.has += (lit - self.has) * (1.0 - (-dt * 0.8).exp());
            }
        }
        let galaxy = sky.show.galaxy();
        let from = self.has.clamp(0.0, 3.0);
        let k = (from as usize).min(2);
        let stars = GROWS[k] + (GROWS[k + 1] - GROWS[k]) * (from - k as f32);
        // It breathes, more slowly than anybody does.
        let breath = 1.0 + 0.05 * (time * 0.55 + 2.0).sin();
        let glow = if sky.wet {
            0.0
        } else {
            (stars + (1.0 - GROWS[3]) * galaxy) * breath
        };
        let berth: Berth = sky.berth();
        let shine = Shine {
            ends: [-6.4, 6.0].map(|z| berth.place(Vec3::Z * z)),
            glow,
        };
        let near = shine.nearest(LAWN_MIDDLE);
        let off = near - LAWN_MIDDLE;
        let far = off.length();
        if let Some(key) = scene.extra_directional_lights_mut().get_mut(self.key) {
            let way = off / far.max(0.1);
            key.direction = way.with_y(way.y.max(LOW)).normalize_or(Vec3::Y);
            key.intensity = KEY * glow / (1.0 + (far / NEAR).powi(4));
        }
        if let Some(heart) = scene.point_lights_mut().get_mut(self.heart) {
            heart.position = berth.at - Vec3::Y * 4.0;
            heart.intensity = HEART.0 * glow;
        }
        (shine, 0.26 * self.has + 0.22 * galaxy)
    }
}
