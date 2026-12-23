//! A star to throw: a paper lantern of twenty-six points, as they hang in windows in winter, with a
//! light in it. What trails behind it says which way it falls: bubbles go up from one that has the sea
//! in it, gold dust comes down from one that has the air.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::plan::{self, STREAK};
use super::super::state::thing::At;
use super::super::state::{FALLING, ITEMS, STARS, Sky};
use super::sparks::{self, Drift, Spark, Trail};
use super::unseen;
use crate::sea::MODULE_WGSL;

/// How far the points of it reach, and how large the body is they stand on, in metres.
const TIP: f32 = 0.27;
const BODY: f32 = 0.088;

/// `uv.x` runs across a face of a point and `uv.y` from its foot to its tip.
const PAPER_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    // The light is in the middle of it: the paper is brightest at the foot of each point.
    let k = in.uv.y;
    var c = mix(vec3<f32>(1.0, 0.80, 0.46) * 3.6, vec3<f32>(1.0, 0.40, 0.10) * 1.15, smoothstep(0.0, 1.0, k));
    c *= 0.74 + 0.26 * dot(n, view);
    // The folds are doubled, and let less of it through.
    let fold = smoothstep(0.10, 0.02, min(in.uv.x, 1.0 - in.uv.x) * (1.15 - k));
    c *= 1.0 - 0.55 * fold;
    // Pin-holes along the middle of each face.
    let row = fract(k * 9.0) - 0.5;
    let pin = smoothstep(0.30, 0.14, length(vec2<f32>((in.uv.x - 0.5) * (1.0 - k) * 4.0, row)));
    c += vec3<f32>(1.0, 0.86, 0.60) * pin * 1.6 * step(k, 0.88);
    return vec4<f32>(c * model.custom[0].x, 1.0);
}
"#;

/// The lantern: a point over every face, edge and corner of a cube.
fn lantern() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut face = |a: Vec3, b: Vec3, tip: Vec3| {
        let n = (b - a).cross(tip - a).normalize_or(Vec3::Y).to_array();
        let base = mesh.vertices.len() as u16;
        for (at, uv) in [(a, [0.0, 0.0]), (b, [1.0, 0.0]), (tip, [0.5, 1.0])] {
            mesh.vertices.push(Vertex::new(at.to_array(), n, uv));
        }
        mesh.indices.extend([base, base + 1, base + 2]);
    };
    for k in 0..27_i32 {
        let way = Vec3::new(
            (k % 3 - 1) as f32,
            (k / 3 % 3 - 1) as f32,
            (k / 9 - 1) as f32,
        );
        let kind = way.length_squared().round() as i32;
        if kind == 0 {
            continue;
        }
        let way = way.normalize();
        let side = way.any_orthonormal_vector();
        // Faces and edges carry square points, corners three-cornered ones.
        let (sides, foot, tip) = match kind {
            1 => (4, 0.42, TIP),
            2 => (4, 0.40, TIP * 0.88),
            _ => (3, 0.36, TIP * 0.72),
        };
        let at = |i: i32| {
            let a = (i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
            way * BODY * 0.92 + Quat::from_axis_angle(way, a) * side * (BODY * foot * 1.42)
        };
        for i in 0..sides {
            face(at(i), at(i + 1), way * tip);
        }
    }
    mesh
}

/// Adds lantern number `index`.
pub fn add(scene: &mut Scene, home: Vec3) -> NodeId {
    let paper = ShaderMaterial::from_fragment(PAPER_WGSL)
        .with_uniform(0, [1.0, 0.0, 0.0, 0.0])
        .with_double_sided(true);
    let mut mesh = unseen(Geometry::custom(lantern()), paper, "star");
    mesh.transform = Transform::from_translation(home);
    scene.add(mesh)
}

/// The way of the falling star, which goes on glowing long after it. `uv.x` is when it was there, in
/// seconds; uniform 0 = (when it is now, how long the glow lasts, how wide it is, how bright).
const WAKE_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) seed: f32,
};
@vertex
fn vs_main(v: VertIn) -> Lit {
    let along = normalize(unpacked(v.normal_oct));
    let away = v.pos - scene.camera_pos.xyz;
    let side = normalize(cross(away, along));
    let look = model.custom[0];
    let age = max(look.x - v.uv.x, 0.0);
    let wide = max(look.z * (0.35 + 0.65 * smoothstep(0.0, 1.6, age)), length(away) * 0.0016);
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(v.pos + side * v.uv.y * wide, 1.0);
    out.at = v.uv;
    out.seed = dot(v.pos, along);
    return out;
}
@fragment
fn fs_main(in: Lit) -> @location(0) vec4<f32> {
    let look = model.custom[0];
    let age = look.x - in.at.x;
    if (age < 0.0) { discard; }
    let left = pow(max(1.0 - age / look.y, 0.0), 1.7);
    let r = abs(in.at.y);
    let core = exp(-r * r * 90.0) * exp(-age * 2.6) * 1.5 * smoothstep(0.0, 0.10, age);
    let halo = exp(-r * 5.0) * (1.0 - r);
    // It comes to pieces as smoke does.
    let bits = 0.72 + 0.28 * sin(in.seed * 2.3 + sin(in.seed * 0.9) * 2.0) * smoothstep(0.4, 2.5, age);
    let tint = mix(vec3<f32>(0.55, 0.72, 1.0), vec3<f32>(1.0, 0.78, 0.45), exp(-age * 1.4));
    return vec4<f32>(tint * (core + halo * 0.8 * bits) * left * look.w, 1.0);
}
"#;

/// The mesh of it: a ribbon through where the star comes by.
fn wake(scene: &mut Scene) -> NodeId {
    const STEPS: u16 = 48;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=STEPS {
        let t = STREAK * f32::from(i) / f32::from(STEPS);
        let (at, way) = (plan::streak(t).to_array(), plan::streak_way().to_array());
        for side in [-1.0, 1.0] {
            mesh.vertices.push(Vertex::new(at, way, [t, side]));
        }
        if i < STEPS {
            let a = i * 2;
            mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{WAKE_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(mesh), look, "star-wake"))
}

/// The colour of its light.
const WARM: u32 = 0xffb468;

/// The glow round each star, and what rises from every thing or falls from it.
pub struct Glows {
    halos: [NodeId; STARS],
    trails: [Trail; ITEMS],
    wake: NodeId,
    /// What rises off the balloon stand to the hole in her belly, and the sand that runs through the
    /// beach onto the one in her back: which way a star has to come there.
    hints: [Trail; 2],
    /// The light of the star of the lamp post on what is round it.
    shines: usize,
}

impl Glows {
    pub fn new(scene: &mut Scene) -> Self {
        let halo = Geometry::custom(sparks::mesh(&[Spark {
            at: Vec3::ZERO,
            size: 1.5,
            warm: 0.9,
        }]));
        let halos = std::array::from_fn(|_| {
            let look = sparks::lit(0.55, 0.10, 0.5);
            scene.add(unseen(halo.clone(), look, "star-glow"))
        });
        let trails = std::array::from_fn(|k| Trail::new(scene, if k < STARS { 46 } else { 22 }));
        let wake = wake(scene);
        let shines = scene.add_point_light(PointLight::new(Vec3::ZERO, WARM, 0.0, 14.0));
        Self {
            halos,
            trails,
            wake,
            hints: [70, 90].map(|bits| Trail::new(scene, bits)),
            shines,
        }
    }

    pub fn show(&self, scene: &mut Scene, time: f32, sky: &Sky) {
        let empty = sky.alight().map(|lit| !lit);
        let stand = plan::ISLANDS[plan::STAND].at + Vec3::Y * 0.9;
        let falls = plan::FUNNEL - Vec3::Y * 0.6;
        let hole = |k: usize| sky.berth().place(plan::hole(k).0).y;
        let waits = !sky.show.under_way();
        let ways = [
            (
                plan::BELLY,
                stand,
                hole(plan::BELLY) - stand.y,
                (0.10, 0.42),
                0.036,
            ),
            (
                plan::BACK,
                falls,
                falls.y - hole(plan::BACK),
                (0.10, 0.20),
                0.030,
            ),
        ];
        for (trail, (k, from, far, wide, size)) in self.hints.iter().zip(ways) {
            let how = (empty[k] && waits).then_some(Drift {
                bubbles: k == plan::BELLY,
                much: 1.0,
                lasts: far / 1.5,
                far: far / 0.95,
                wide,
                size,
                tail: Vec3::ZERO,
            });
            trail.show(scene, time, from, how);
        }
        let star = &sky.things[1];
        if let Some(light) = scene.point_lights_mut().get_mut(self.shines) {
            let much = match star.at {
                At::Shines(_) => 0.0,
                _ if sky.wet => 6.0,
                At::Home => 26.0,
                _ => 12.0,
            };
            *light = PointLight::new(star.pose.position, WARM, much, 15.0);
        }
        let passed = sky.things[FALLING].passed().filter(|_| !sky.wet);
        scene.set_visible(self.wake, passed.is_some());
        if let (Some(t), Some(shader)) = (passed, scene.shader_mut(self.wake)) {
            shader.uniforms[0] = [t, 3.4, 0.42, 1.0];
        }
        for (index, trail) in self.trails.iter().enumerate() {
            let thing = &sky.things[index];
            let is_star = index < STARS;
            let there = thing.seen(sky.wet);
            if let Some(halo) = self.halos.get(index) {
                scene.set_visible(*halo, there);
                if let Some(place) = scene.transform_mut(*halo) {
                    place.position = thing.pose.position;
                }
            }
            let tail = (thing.velocity * 0.32).clamp_length_max(4.5);
            let how = Drift {
                bubbles: thing.wet,
                much: if is_star { 1.0 } else { 0.55 },
                lasts: if thing.wet { 1.5 } else { 1.9 },
                far: if thing.wet { 1.5 } else { 0.95 },
                wide: (if is_star { 0.12 } else { 0.24 }, 0.30),
                size: if thing.wet { 0.026 } else { 0.034 },
                tail,
            };
            trail.show(scene, time, thing.pose.position, there.then_some(how));
        }
    }
}
