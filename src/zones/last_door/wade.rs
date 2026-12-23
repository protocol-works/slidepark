//! Somebody wades through the sea: every step leaves a ring on the water, and so do the things that stand in it when
//! one of those gets to them. As the way goes on for ever under those who walk it, the rings stay behind with it.

use relic::prelude::*;

use super::{DOOR, OPENING, TABLE};

/// Rings there are at a time, how long one lasts, and how far a step is.
const RINGS: usize = 9;
const LASTS: f32 = 3.4;
const STEP: f32 = 0.72;
/// How fast they spread, in metres in a second, as in the shader.
const SPREADS: f32 = 0.62;
/// The two posts of the door and the legs of the table.
const STANDS: [Vec2; 4] = [
    Vec2::new(DOOR.x - OPENING.x * 0.5, DOOR.z + 0.08),
    Vec2::new(TABLE.x + 0.26, TABLE.z + 0.17),
    Vec2::new(DOOR.x + OPENING.x * 0.5, DOOR.z + 0.08),
    Vec2::new(TABLE.x - 0.26, TABLE.z + 0.17),
];
/// Half the size of the sheet they are drawn on.
const SHEET: f32 = 9.0;

/// Uniforms: 0 = the time and how much of it is night; from 1 on the rings: where, how old, how strong.
const RINGS_WGSL: &str = r"
fn ring(p: vec2<f32>, one: vec4<f32>) -> f32 {
    if (one.w <= 0.0) { return 0.0; }
    let far = length(p - one.xy);
    let front = 0.10 + one.z * 0.62;
    let off = far - front;
    // A crest, a trough and a smaller crest, that grow wider and weaker.
    let wide = 0.045 + one.z * 0.045;
    let wave = cos(off / wide * 2.2) * exp(-off * off / (wide * wide * 5.0));
    let fades = exp(-one.z * 1.1) * smoothstep(0.0, 0.12, one.z) * (1.0 - smoothstep(2.6, 3.4, one.z));
    return wave * fades * one.w;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let night = model.custom[0].y;
    var h = 0.0;
    for (var i = 1; i < 10; i++) {
        h += ring(in.world_pos.xz, model.custom[i]);
    }
    let light = mix(vec3<f32>(0.95, 0.86, 0.74), vec3<f32>(0.34, 0.20, 0.30), night);
    let dark = mix(vec3<f32>(0.20, 0.25, 0.31), vec3<f32>(0.012, 0.008, 0.02), night);
    let c = select(dark, light, h > 0.0);
    return vec4<f32>(c, clamp(abs(h) * 0.40, 0.0, 0.45));
}
";

/// A ring: where it began, how old it is, and how strong.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Ring {
    at: Vec2,
    age: f32,
    strong: f32,
}

/// The steps somebody has made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Wade {
    rings: [Ring; RINGS],
    /// Which of them is the next to begin anew.
    next: usize,
    /// Where they were, and how far they have gone since the last step.
    was: Option<Vec3>,
    gone: f32,
    /// Which foot is next, and seconds until something that stands there can send one back.
    left: bool,
    idle: f32,
}

impl Wade {
    fn add(&mut self, at: Vec2, strong: f32) {
        self.rings[self.next] = Ring {
            at,
            age: 0.0,
            strong,
        };
        self.next = (self.next + 1) % RINGS;
    }

    /// Goes on for `dt` with the feet at `feet`, that are then taken along by `carry`. The ground itself has gone by
    /// for `slid` metres under them, and `bare` says that there are a door and a table within reach.
    pub fn step(&mut self, dt: f32, feet: Vec3, carry: Vec3, slid: Vec2, bare: bool) {
        let mut meets = None;
        for ring in &mut self.rings {
            let front = |age: f32| 0.10 + age * SPREADS;
            let (was, now) = (front(ring.age), front(ring.age + dt));
            if ring.strong >= 1.0 && ring.age < 1.8 {
                let far = |at: &Vec2| at.distance(ring.at);
                let met = STANDS.iter().find(|at| (was..now).contains(&far(at)));
                meets = meets.or(met.copied());
            }
            ring.age += dt;
            ring.at += slid;
            if ring.age > LASTS {
                ring.strong = 0.0;
            }
        }
        // Whoever has been put somewhere else has not waded there.
        let far = self
            .was
            .map_or(0.0, |was| (feet - was).with_y(0.0).length());
        if far < 0.5 {
            self.gone += far;
        }
        if self.gone > STEP {
            self.gone -= STEP;
            self.left = !self.left;
            let side = if self.left { -0.11 } else { 0.11 };
            let at = feet + carry;
            self.add(Vec2::new(at.x + side, at.z), 1.0);
        }
        self.was = Some(feet + carry);
        self.idle -= dt;
        if let Some(at) = meets.filter(|_| bare && self.idle < 0.0) {
            self.add(at, 0.4);
            self.idle = 0.5;
        }
    }
}

/// What the rings are drawn on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheet(NodeId);

impl Sheet {
    pub fn new(scene: &mut Scene) -> Self {
        let sheet = ShaderMaterial::from_fragment(RINGS_WGSL)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false);
        Self(
            scene.add(
                Mesh::from_shader(PlaneGeometry::new(SHEET * 2.0, SHEET * 2.0), sheet)
                    .with_name("rings")
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_reflect_in_mirrors(false),
            ),
        )
    }

    pub fn draw(self, scene: &mut Scene, wade: &Wade, night: f32, time: f32) {
        if let Some(place) = scene.transform_mut(self.0) {
            let at = wade.was.unwrap_or_default();
            place.position = Vec3::new(at.x, DOOR.y + 0.004, at.z);
        }
        if let Some(sheet) = scene.shader_mut(self.0) {
            sheet.uniforms[0] = [time, night, 0.0, 0.0];
            for (slot, ring) in sheet.uniforms[1..].iter_mut().zip(&wade.rings) {
                *slot = [ring.at.x, ring.at.y, ring.age, ring.strong];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_leaves_a_ring_and_none_lasts() {
        let mut wade = Wade::default();
        let there = |wade: &Wade| wade.rings.iter().filter(|ring| ring.strong > 0.0).count();
        for tick in 0..120 {
            let feet = Vec3::X * (tick as f32 * 1.5 / 60.0);
            wade.step(1.0 / 60.0, feet, Vec3::ZERO, Vec2::ZERO, false);
        }
        assert_eq!(there(&wade), 4);
        // To be put somewhere else is not a step.
        wade.step(1.0 / 60.0, Vec3::Z * 20.0, Vec3::ZERO, Vec2::ZERO, false);
        assert_eq!(there(&wade), 4);
        for _ in 0..240 {
            wade.step(1.0 / 60.0, Vec3::Z * 20.0, Vec3::ZERO, Vec2::ZERO, false);
        }
        assert_eq!(there(&wade), 0);
    }

    /// Still water stays still.
    #[test]
    fn what_stands_there_only_answers_a_step() {
        let mut wade = Wade::default();
        let from = Vec3::new(TABLE.x, 0.0, TABLE.z + 1.6);
        for _ in 0..600 {
            wade.step(1.0 / 60.0, from, Vec3::ZERO, Vec2::ZERO, true);
        }
        assert!(wade.rings.iter().all(|ring| ring.strong == 0.0));
        for tick in 0..60 {
            let feet = from + Vec3::NEG_Z * (tick as f32 * 0.8 / 60.0);
            wade.step(1.0 / 60.0, feet, Vec3::ZERO, Vec2::ZERO, true);
        }
        for _ in 0..90 {
            wade.step(
                1.0 / 60.0,
                from + Vec3::NEG_Z * 0.8,
                Vec3::ZERO,
                Vec2::ZERO,
                true,
            );
        }
        assert!(wade.rings.iter().any(|ring| ring.strong == 0.4));
    }
}
