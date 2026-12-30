//! A star to throw: a paper lantern of twenty-six points, as they hang in windows in winter, with a
//! light in it. What trails behind it says which way it falls: up from one that has the sea in it, down
//! from one that has the air; in the sea that is bubbles, by night gold dust.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::plan::{self, HOLES, STREAK};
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
    let away = scene.camera_pos.xyz - in.world_pos;
    let view = normalize(away);
    let n = normalize(in.world_normal);
    // The light is in the middle of it: the paper is brightest at the foot of each point.
    let k = in.uv.y;
    var c = mix(vec3<f32>(1.0, 0.72, 0.30) * 3.3, vec3<f32>(1.0, 0.38, 0.06) * 1.35, smoothstep(0.0, 1.0, k));
    c *= 0.74 + 0.26 * dot(n, view);
    // The folds are doubled, and let less of it through.
    let fold = smoothstep(0.10, 0.02, min(in.uv.x, 1.0 - in.uv.x) * (1.15 - k));
    c *= 1.0 - 0.55 * fold;
    // Pin-holes along the middle of each face.
    let row = fract(k * 9.0) - 0.5;
    let pin = smoothstep(0.30, 0.14, length(vec2<f32>((in.uv.x - 0.5) * (1.0 - k) * 4.0, row)));
    c += vec3<f32>(1.0, 0.86, 0.60) * pin * 1.6 * step(k, 0.88);
    // In a hand it is right before the eyes, and they get used to it.
    let near = mix(0.46, 1.0, smoothstep(0.8, 2.4, length(away)));
    return vec4<f32>(c * model.custom[0].x * near, 1.0);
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

/// The gold round a star that is hers: all the others are blue and white. Uniform 0 = (how bright, how
/// wide, how long its four rays are, `1.0` for a ring of it: where a star of hers is missing), 1 = (how high the sand
/// is it goes out over, instead of being cut off by it).
const GOLD_WGSL: &str = r#"
struct Gold {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) high: f32,
};
@vertex
fn vs_main(v: VertIn) -> Gold {
    let middle = model.world[3].xyz;
    let way = normalize(middle - scene.camera_pos.xyz);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let over = cross(right, way);
    var out: Gold;
    let here = middle + (right * v.uv.x + over * v.uv.y) * model.custom[0].y;
    out.clip_pos = scene.view_proj * vec4<f32>(here, 1.0);
    out.at = v.uv;
    out.high = here.y - model.custom[1].x;
    return out;
}
@fragment
fn fs_main(in: Gold) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let edge = max(1.0 - r, 0.0) * smoothstep(0.0, 1.0, in.high);
    let p = abs(in.at);
    let rays = (exp(-p.x * 40.0 - p.y * 4.0) + exp(-p.y * 40.0 - p.x * 4.0)) * model.custom[0].z;
    if (model.custom[0].w > 0.5) {
        let off = abs(r - 0.52);
        let ring = exp(-off * off * 900.0) * 0.55 + exp(-off * 11.0) * 0.42;
        return vec4<f32>(mix(vec3<f32>(1.0, 0.34, 0.05), vec3<f32>(1.0, 0.62, 0.20), exp(-off * 20.0)) * ring * smoothstep(1.0, 0.8, r) * model.custom[0].x, 1.0);
    }
    let glow = exp(-r * 7.0) * 1.5 + exp(-r * 2.6) * 0.20 + rays;
    return vec4<f32>(mix(vec3<f32>(1.0, 0.34, 0.05), vec3<f32>(1.0, 0.62, 0.20), exp(-r * 6.0)) * glow * edge * model.custom[0].x, 1.0);
}
"#;

/// The way of the falling star, which goes on glowing long after it. `uv.x` is when it was there, in
/// seconds; uniform 0 = (when it is now, how long the glow lasts, how wide it is, how bright).
const WAKE_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) seed: f32,
    @location(2) left: f32,
};
@vertex
fn vs_main(v: VertIn) -> Lit {
    let along = normalize(unpacked(v.normal_oct));
    let away = v.pos - scene.camera_pos.xyz;
    let side = normalize(cross(away, along));
    let look = model.custom[0];
    let age = max(look.x - v.uv.x, 0.0);
    // It runs out to nothing behind the star. What gets thinner than a point of the picture gets fainter.
    let runs = pow(max(1.0 - age / look.y, 0.0), 1.6);
    let own = look.z * (0.35 + 0.65 * smoothstep(0.0, 1.6, age)) * runs * smoothstep(0.0, 0.8, v.uv.x);
    let wide = max(own, length(away) * 0.0016);
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(v.pos + side * v.uv.y * wide, 1.0);
    out.at = v.uv;
    out.seed = dot(v.pos, along);
    out.left = own / wide;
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
    return vec4<f32>(tint * (core + halo * 0.8 * bits) * left * in.left * look.w, 1.0);
}
"#;

/// The way of a star that nobody holds, from one end to the other: a ribbon that glows where the star has
/// been and goes out again from its beginning. `uv.x` is how far along; uniforms 0 to 3 = the four points of
/// the curve, 4 = (how far the star is, how bright it is, how wide).
const WAY_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) left: f32,
};
fn along(k: f32) -> vec3<f32> {
    let j = 1.0 - k;
    return model.custom[0].xyz * j * j * j + (model.custom[1].xyz * j * j * k + model.custom[2].xyz * j * k * k) * 3.0 + model.custom[3].xyz * k * k * k;
}
@vertex
fn vs_main(v: VertIn) -> Lit {
    let look = model.custom[4];
    let k = v.uv.x * min(look.x, 1.0);
    let p = along(k);
    let way = normalize(along(k + 0.01) - along(k - 0.01));
    let away = p - scene.camera_pos.xyz;
    let side = normalize(cross(away, way));
    // Far off it stays a few points of the picture wide.
    let wide = max(look.z, length(away) * 0.007);
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(p + side * v.uv.y * wide, 1.0);
    out.at = vec2<f32>(k, v.uv.y);
    out.left = mix(0.25, 1.0, v.uv.x) * smoothstep(0.0, 0.08, v.uv.x);
    return out;
}
@fragment
fn fs_main(in: Lit) -> @location(0) vec4<f32> {
    let r = abs(in.at.y);
    let glow = exp(-r * r * 60.0) * 1.3 + exp(-r * 4.5) * (1.0 - r) * 0.55;
    // Dust in it, that stays where it is.
    let dust = 0.75 + 0.25 * sin(in.at.x * 190.0) * sin(in.at.x * 71.0 + in.at.y * 5.0);
    return vec4<f32>(mix(vec3<f32>(1.0, 0.40, 0.08), vec3<f32>(1.0, 0.74, 0.34), exp(-r * 9.0)) * glow * dust * in.left * model.custom[4].y, 1.0);
}
"#;

/// The mesh of such a way.
fn way(scene: &mut Scene) -> NodeId {
    const STEPS: u16 = 72;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=STEPS {
        let k = f32::from(i) / f32::from(STEPS);
        for side in [-1.0, 1.0] {
            (mesh.vertices).push(Vertex::new([k, 0.0, 0.0], [0.0, 1.0, 0.0], [k, side]));
        }
        if i < STEPS {
            let a = i * 2;
            mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{WAY_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(mesh), look, "star-way"))
}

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

/// The outline of a star of eight points, in dots, about `Y`.
fn outline() -> Vec<Spark> {
    const DOTS: u32 = 4;
    let corner = |k: u32| {
        let a = k as f32 / 16.0 * std::f32::consts::TAU;
        let far = if k.is_multiple_of(2) { 1.05 } else { 0.62 };
        Vec3::new(a.cos() * far, 0.0, a.sin() * far)
    };
    (0..16 * DOTS)
        .map(|k| {
            let (side, on) = (k / DOTS, (k % DOTS) as f32 / DOTS as f32);
            let tip = k.is_multiple_of(2 * DOTS);
            Spark {
                at: corner(side).lerp(corner(side + 1), on),
                size: if tip { 0.26 } else { 0.10 },
                warm: if tip { 1.0 } else { 0.92 },
            }
        })
        .collect()
}

/// The glow round each star, and what rises from every thing or falls from it.
pub struct Glows {
    halos: [NodeId; STARS],
    /// What marks them as hers from afar.
    gold: [NodeId; STARS],
    /// And where they are missing.
    rings: [NodeId; HOLES],
    trails: [Trail; ITEMS],
    /// What the one that is leaving her draws behind it.
    comet: Trail,
    wake: NodeId,
    /// The way each star is on, or was on last, and how much of that glows yet.
    ways: [(NodeId, f32); STARS],
    /// What rises off the balloon stand to the hole in her belly, and the sand that runs through the
    /// beach onto the one in her back: which way a star has to come there.
    hints: [Trail; 2],
    /// Round each hole that is empty, the shape of what is missing there, in dots of light.
    places: [NodeId; HOLES],
    /// How much of its glow each star has: less in a hand, right before the eyes.
    nears: [f32; STARS],
    /// How much each hole answers the star in the hand.
    calls: [f32; HOLES],
    /// How much light there is under the cloud, over the pedal boat.
    pub under: f32,
    then: f32,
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
        let square = Geometry::custom(sparks::quads(1, |_, corner| {
            Vertex::new([0.0; 3], [0.0, 1.0, 0.0], corner)
        }));
        let mut golden = || {
            let mut look = ShaderMaterial::new(format!("{MODULE_WGSL}{GOLD_WGSL}"))
                .additive()
                .with_depth_write(false)
                .with_double_sided(true);
            look.uniforms[1][0] = plan::BED;
            scene.add(unseen(square.clone(), look, "star-gold"))
        };
        let gold = std::array::from_fn(|_| golden());
        let rings = std::array::from_fn(|_| golden());
        let dots = Geometry::custom(sparks::mesh(&outline()));
        let places = std::array::from_fn(|_| {
            let look = sparks::lit(0.8, 0.35, 0.2);
            scene.add(unseen(dots.clone(), look, "star-place"))
        });
        let trails = std::array::from_fn(|k| Trail::new(scene, [110, 110, 80, 22, 22, 22][k]));
        let wake = wake(scene);
        let ways = std::array::from_fn(|_| (way(scene), 0.0));
        Self {
            halos,
            gold,
            rings,
            comet: Trail::new(scene, 220),
            trails,
            wake,
            ways,
            places,
            hints: [70, 90].map(|bits| Trail::new(scene, bits)),
            nears: [1.0; STARS],
            calls: [0.0; HOLES],
            under: 0.0,
            then: 0.0,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let empty = sky.bright().map(|there| !there);
        // The place that waits for the star in the hand answers it.
        let brings = sky.brings();
        let beat = 0.5 + 0.5 * (time * 2.4).sin();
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
            let how = (empty[k] && waits && !sky.wet).then_some(Drift {
                rises: k == plan::BELLY,
                bubbles: false,
                much: 1.0,
                lasts: far / 1.5,
                far: far / 0.95,
                wide,
                size,
                tail: Vec3::ZERO,
            });
            trail.show(scene, time, from, how);
        }
        for (k, node) in self.places.iter().enumerate() {
            scene.set_visible(*node, empty[k] && waits);
            let (at, out) = plan::hole(k);
            let berth = sky.berth();
            let calls = brings.is_some_and(|(_, hole)| hole == k);
            let to = f32::from(u8::from(calls));
            let calls = &mut self.calls[k];
            *calls += (to - *calls) * (1.0 - (-dt * 2.0).exp());
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = 1.0 + *calls * (0.5 + 1.1 * beat);
                // Seen from the lawn it is no smaller.
                let far = berth.place(plan::hole(k).0).distance(sky.eye) / 11.0;
                shader.uniforms[0][3] = far.clamp(1.0, 2.6);
            }
            // From afar it is a ring of gold, that breathes; close by the dots are enough.
            let ring = self.rings[k];
            scene.set_visible(ring, empty[k] && waits);
            let from = berth.place(plan::hole(k).0) + berth.turn * out * 0.7;
            let off = from.distance(sky.eye);
            if let Some(place) = scene.transform_mut(ring) {
                place.position = from;
            }
            if let Some(shader) = scene.shader_mut(ring) {
                let breath = 0.75 + 0.25 * (time * 1.3 + k as f32 * 2.1).sin();
                let near = ((off - 5.0) / 14.0).clamp(0.0, 1.0);
                let much = (0.75 * breath + 0.7 * *calls * beat) * near;
                let much = if sky.wet { much * 0.4 } else { much };
                shader.uniforms[0] = [much, 1.9 * (off / 13.0).clamp(1.0, 2.2), 0.0, 1.0];
            }
            if let Some(place) = scene.transform_mut(*node) {
                place.scale = Vec3::splat(1.0 + *calls * (0.18 + 0.14 * beat));
                let out = berth.turn * out;
                place.position = berth.place(at) + out * 0.12;
                place.rotation =
                    Quat::from_rotation_arc(Vec3::Y, out) * Quat::from_rotation_y(0.05 * time);
            }
        }
        // Where a star has gone through the cloud, it still shines under it.
        let sunk = &sky.things[0];
        let there = sunk.untouched() || sunk.leaves() && sunk.pose.position.y < plan::CLOUD;
        let to = f32::from(u8::from(there && !sky.wet));
        self.under += (to - self.under) * (1.0 - (-dt * 1.6).exp());
        let passed = sky.things[FALLING].passed().filter(|_| !sky.wet);
        scene.set_visible(self.wake, passed.is_some());
        if let (Some(t), Some(shader)) = (passed, scene.shader_mut(self.wake)) {
            shader.uniforms[0] = [t, 1.6, 0.42, 1.0];
        }
        for (thing, (node, glows)) in sky.things.iter().zip(&mut self.ways) {
            let on = thing.way();
            // It goes out in its own time once the star is there.
            *glows = if on.is_some() {
                1.0
            } else {
                *glows * (-dt * 0.9).exp()
            };
            scene.set_visible(*node, *glows > 0.02);
            let Some(shader) = scene.shader_mut(*node) else {
                continue;
            };
            if let Some((way, k)) = on {
                for (row, at) in [way.from, way.leaves, way.comes, way.to].iter().enumerate() {
                    shader.uniforms[row] = at.extend(0.0).to_array();
                }
                shader.uniforms[4][0] = k;
            }
            let much = if sky.wet { 0.55 } else { 0.9 };
            shader.uniforms[4][1] = *glows * much;
            shader.uniforms[4][2] = 0.16;
        }
        for (index, node) in self.gold.iter().enumerate() {
            let thing = &sky.things[index];
            let there = thing.seen(sky.wet) && thing.at != At::Held;
            scene.set_visible(*node, there);
            if let Some(place) = scene.transform_mut(*node) {
                // In her it stands before the cup, which would hide it.
                let there = thing.hole().filter(|_| thing.shines());
                let out = (thing.still(index).or(there))
                    .map_or(Vec3::ZERO, |hole| sky.berth().turn * plan::hole(hole).1);
                place.position = thing.pose.position + out * 0.8;
            }
            if let Some(shader) = scene.shader_mut(*node) {
                let far = (thing.pose.position.distance(sky.eye) / 9.0).clamp(0.6, 4.2);
                let breath = 1.0 + 0.10 * (time * 1.1 + index as f32 * 2.0).sin();
                // The water keeps most of it, but for the one that sinks: that is to be seen from afar.
                let sinks = matches!(thing.at, At::Sinks(_));
                let much = match (sky.wet, sinks) {
                    (_, true) => 0.85,
                    (true, _) => 0.45,
                    _ => 0.95,
                };
                // In the net one is to see the star, and not only that there is a light.
                let near = ((thing.pose.position.distance(sky.eye) - 3.0) / 12.0).clamp(0.0, 1.0);
                let much = if thing.netted() {
                    much * (0.30 + 0.70 * near)
                } else {
                    much
                };
                // Where one is to be found it has rays, as no lamp has.
                let rays = if thing.waits() { 1.7 } else { 0.8 };
                shader.uniforms[0] = [much * breath, 1.05 * far, rays, 0.0];
            }
        }
        // One leaves her after the other; the next is still slow when the last has come to its place.
        let flies = (sky.things[..STARS].iter())
            .filter(|star| star.leaves() && star.velocity.length() > 1.0)
            .max_by(|a, b| a.velocity.length().total_cmp(&b.velocity.length()));
        let at = flies.map_or(Vec3::ZERO, |star| star.pose.position);
        let comet = flies.map(|star| Drift {
            rises: false,
            bubbles: false,
            much: (star.velocity.length() / 5.0).min(1.0),
            lasts: 2.6,
            far: 1.4,
            wide: (0.06, 0.85),
            size: (0.013 * at.distance(sky.eye)).clamp(0.10, 0.60),
            tail: (star.velocity * 1.2).clamp_length_max(13.0),
        });
        self.comet.show(scene, time, at, comet);
        for (index, trail) in self.trails.iter().enumerate() {
            let thing = &sky.things[index];
            let is_star = index < STARS;
            let there = thing.seen(sky.wet);
            if let Some(halo) = self.halos.get(index) {
                scene.set_visible(*halo, there);
                if let Some(place) = scene.transform_mut(*halo) {
                    place.position = thing.pose.position;
                }
                let to = if thing.at == At::Held { 0.36 } else { 1.0 };
                self.nears[index] += (to - self.nears[index]) * (1.0 - (-dt / 0.35).exp());
                if let Some(shader) = scene.shader_mut(*halo) {
                    let near = self.nears[index];
                    // From further off than ten metres it is no smaller: one always finds them.
                    let far = (thing.pose.position.distance(sky.feet) / 10.0).max(1.0);
                    shader.uniforms[0] = [0.55 * near, 0.10, 0.5, (0.4 + 0.6 * near) * far];
                }
            }
            let tail = (thing.velocity * 0.32).clamp_length_max(4.5);
            // The boat leaks: its bubbles, and by night its light, go all the way up to the lawn.
            let boat = index == 0 && thing.untouched();
            // Gold falls from the one over the lamp post, halfway down to the lawn.
            let post = index == 1 && thing.untouched();
            // The one that sinks leaves gold over it, all the way it has come.
            let sinks = matches!(thing.at, At::Sinks(_));
            let how = Drift {
                rises: thing.wet || boat || sinks,
                // By night it is light that goes up.
                bubbles: sky.wet && (thing.wet || boat) && !sinks,
                much: if is_star { 1.0 } else { 0.55 },
                lasts: match (boat, post, thing.wet) {
                    (true, ..) => 15.0,
                    (_, true, _) => 4.2,
                    (.., true) => 1.5,
                    _ => 1.9,
                },
                far: match (boat, post, thing.wet) {
                    (true, ..) => 25.0,
                    (_, true, _) => 3.4,
                    (.., true) => 1.5,
                    _ => 0.95,
                },
                wide: match (boat, post, is_star) {
                    (true, ..) => (0.10, 0.75),
                    (_, true, _) => (0.20, 0.62),
                    (.., true) => (0.12, 0.30),
                    _ => (0.24, 0.30),
                },
                size: match (boat, post, thing.wet) {
                    (true, ..) => 0.075,
                    (_, true, _) => 0.060,
                    (.., true) => 0.026,
                    _ => 0.034,
                },
                tail,
            };
            let how = if sinks {
                Drift {
                    lasts: 9.0,
                    far: 6.5,
                    wide: (0.10, 0.55),
                    size: 0.085,
                    ..how
                }
            } else {
                how
            };
            // What comes off the one in the hand goes ahead of it, to where it belongs.
            let how = match brings {
                Some((star, hole)) if star == index => Drift {
                    far: how.far * 0.35,
                    tail: (thing.pose.position - sky.berth().place(plan::hole(hole).0))
                        .clamp_length_max(2.4),
                    ..how
                },
                _ => how,
            };
            trail.show(scene, time, thing.pose.position, there.then_some(how));
        }
    }
}
