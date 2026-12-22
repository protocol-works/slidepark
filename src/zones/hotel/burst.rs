//! What flies when half a ton lands: keys, and the dust of a hotel.

use relic::prelude::*;

use super::kit::hash;
use super::plan::{EDGE, GALLERY, RAIL, down_at};
use super::state::Bang;
use crate::interact::kit::Parts;

/// Keys in the air at once, every third of them black, and clouds of dust.
const KEYS: usize = 120;
const BLACK: usize = KEYS / 3;
pub const CLOUDS: usize = 5;
/// The last of them is for the one that rolls over the floor of the lobby.
const FLOOD: usize = CLOUDS - 1;
/// Keys that come off at a crash.
const SHED: f32 = 15.0;
/// Seconds a cloud hangs about.
const HANGS: f32 = 3.2;
/// Seconds the ring takes to run over the floor and settle, how far it gets, and from where.
const RUNS: f32 = 3.4;
const REACHES: f32 = 8.5;
const HEART: Vec3 = Vec3::new(0.0, 0.02, -5.7);

/// One key.
#[derive(Clone, Copy, Debug, Default)]
struct Key {
    at: Vec3,
    speed: Vec3,
    age: f32,
    /// It lies still.
    rests: bool,
    out: bool,
}

/// One cloud: where, towards what, how long ago, how big.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cloud {
    pub at: Vec3,
    pub into: Vec3,
    pub age: f32,
    pub size: f32,
    /// How thick it is: what comes off a safe that has stood there for years is thicker.
    pub thick: f32,
}

/// All of it.
#[derive(Clone, Debug)]
pub struct Burst {
    keys: [Key; KEYS],
    pub clouds: [Cloud; CLOUDS],
    /// Seconds since a ring of dust ran out over the floor from under the safe.
    ring: f32,
    next: usize,
    seen: u32,
}

impl Default for Burst {
    fn default() -> Self {
        Self {
            keys: [Key::default(); KEYS],
            clouds: [Cloud {
                age: HANGS * 2.0,
                ..Cloud::default()
            }; CLOUDS],
            ring: RUNS * 2.0,
            next: 0,
            seen: 0,
        }
    }
}

impl Burst {
    /// Moves on by `dt`; `bang` is the last that happened.
    pub fn step(&mut self, dt: f32, bang: Option<Bang>) {
        if let Some(bang) = bang.filter(|bang| bang.number != self.seen) {
            self.seen = bang.number;
            self.start(bang);
        }
        for cloud in &mut self.clouds {
            cloud.age += dt;
        }
        self.ring += dt;
        for key in self.keys.iter_mut().filter(|key| key.out && !key.rests) {
            key.age += dt;
            // Every key falls the way things fall in the room it is in.
            key.speed += down_at(key.at) * (9.0 * dt);
            let mut to = key.at + key.speed * dt;
            let rail = EDGE - 0.1;
            if key.at.z < rail && to.z >= rail && to.y < RAIL {
                // Rattling against the balusters.
                key.speed.z *= -0.35;
                to.z = key.at.z;
            }
            let floor = key.age > 0.25 && lands(key.at, to);
            if floor {
                key.speed *= -0.28;
                key.rests = key.speed.length() < 0.7;
            } else {
                key.at = to;
            }
            key.out = key.age < 24.0;
        }
    }

    fn start(&mut self, bang: Bang) {
        let slot = bang.number as usize % FLOOD;
        self.clouds[slot] = Cloud {
            at: bang.at,
            into: bang.into,
            age: 0.0,
            size: 0.35 + bang.strength.min(1.4),
            thick: if bang.strength > 2.5 { 2.8 } else { 1.0 },
        };
        if !bang.keys {
            return;
        }
        for _ in 0..(SHED * bang.strength * bang.strength) as u32 {
            let index = self.next;
            self.next = (index + 1) % KEYS;
            let h = |salt: u32| hash(bang.number * 131 + index as u32, salt) - 0.5;
            let way = Vec3::new(h(1), h(2), h(3) + 0.35) * 2.0;
            // Off whatever was hit, and out to the front.
            let away = -bang.into;
            // The last crash throws them as far as the gallery.
            let far = (bang.strength - 1.0).max(0.0) * h(7).abs().sqrt();
            let far = Vec3::new(1.6 * h(8), 4.6, 9.5) * far;
            self.keys[index] = Key {
                at: bang.at + away * 0.5 + Vec3::new(h(4) * 1.2, h(5) * 0.3, 0.7),
                speed: away * (2.6 + 2.0 * h(6)) + way * 1.7 + far,
                age: 0.0,
                rests: false,
                out: true,
            };
        }
    }

    /// Dust over the whole floor of the lobby, from what came down at `at`.
    pub fn flood(&mut self, at: Vec3) {
        self.clouds[FLOOD] = Cloud {
            at: Vec3::new(at.x, 0.02, -3.4),
            into: Vec3::NEG_Y,
            age: 0.0,
            size: 2.9,
            thick: 1.6,
        };
        self.ring = 0.0;
    }

    /// Puts the keys where they are in `nodes`, the ivory ones and the black.
    pub fn draw(&self, scene: &mut Scene, nodes: [NodeId; 2]) {
        for (black, node) in nodes.into_iter().enumerate() {
            let Some(mesh) = scene.instanced_mesh_mut(node) else {
                continue;
            };
            mesh.refit_matrices(|index, matrix| {
                // They come off mixed, as they are on a keyboard: two of ivory and a black one.
                let index = if black == 1 {
                    index * 3 + 2
                } else {
                    index / 2 * 3 + index % 2
                };
                let Some(key) = self.keys.get(index) else {
                    return;
                };
                let h = |salt: u32| hash(index as u32, 40 + salt);
                // End over end, every one about an axis of its own; at rest it lies flat.
                let yaw = Quat::from_rotation_y(h(1) * std::f32::consts::TAU);
                let turn = if key.rests {
                    yaw
                } else {
                    let lean = Quat::from_rotation_z((h(2) - 0.5) * 2.4);
                    yaw * lean * Quat::from_rotation_x(key.age * (6.0 + 11.0 * h(3)))
                };
                let scale = Vec3::splat(if key.out { 1.0 } else { 1e-4 });
                *matrix = Mat4::from_scale_rotation_translation(scale, turn, key.at);
            });
        }
    }
}

/// Whether something on its way from `from` to `to` meets a floor there.
fn lands(from: Vec3, to: Vec3) -> bool {
    use super::plan::{Cell, FRONT};
    if from.z > EDGE && from.y > GALLERY {
        return to.y < GALLERY + 0.02;
    }
    if to.z > FRONT || to.y > super::plan::FLOORS[3] {
        return to.y < 0.015;
    }
    let down = down_at(from);
    Cell::ALL.iter().any(|cell| {
        let (low, high) = cell.air();
        let inside = from.cmpge(low).all() && from.cmple(high).all();
        inside && (to - cell.foot()).dot(down) > -0.02
    })
}

/// The keys: ivory, and black.
pub fn keys(scene: &mut Scene, [ivory, black]: [StandardMaterial; 2]) -> [NodeId; 2] {
    // Before anything has come off they wait in the middle of the room, too small to be seen.
    let hidden =
        Mat4::from_scale_rotation_translation(Vec3::splat(1e-4), Quat::IDENTITY, Vec3::Y * 2.0);
    [
        (Vec3::new(0.03, 0.022, 0.165), KEYS - BLACK, ivory),
        (Vec3::new(0.017, 0.028, 0.115), BLACK, black),
    ]
    .map(|(size, count, coat)| {
        let mut key = Parts::new();
        key.cuboid(size, Vec3::ZERO, Quat::IDENTITY);
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(Geometry::custom(key.mesh()), coat, vec![hidden; count])
                .with_name("piano-keys-loose")
                .with_cast_shadow(false)
                .with_frustum_culled(false),
        )
    })
}

/// The ring of dust that runs out over the floor from under the safe: three rows of puffs that all
/// face the gallery, a metre in radius. Whoever draws it makes it as wide as it has come, and the
/// puffs grow with it.
pub fn ring(scene: &mut Scene) -> NodeId {
    let mut ring = Parts::new();
    // Towards whoever looks down on it from behind the rail.
    let up = Vec3::new(0.0, 0.84, -0.54);
    let mut id = 0.0_f32;
    for (row, count) in [(1.0_f32, 30_u32), (0.82, 24), (0.6, 16)] {
        for k in 0..count {
            let h = |salt: u32| hash(k + (row * 100.0) as u32 * 64, 2900 + salt);
            let turn = (k as f32 + 0.8 * h(1)) / count as f32 - 0.5;
            let (s, c) = (turn * 1.25 * std::f32::consts::PI).sin_cos();
            let half = 0.15 + 0.07 * h(2);
            let at = Vec3::new(s, 0.0, c) * (row - 0.06 * h(3)) + Vec3::Y * half * 0.82;
            ring.sheet(1, 1, |u, v| {
                let across = Vec3::X * ((2.0 * u - 1.0) * half);
                let high = up * ((2.0 * v - 1.0) * half);
                (at + across + high, [id + 0.01 + 0.98 * u, v])
            });
            id += 1.0;
        }
    }
    let shader = ShaderMaterial::from_fragment(RING_WGSL)
        .with_uniform(0, [100.0, RUNS, 0.0, 1.0])
        .transparent();
    scene.add(
        Mesh::from_shader(Geometry::custom(ring.mesh()), shader)
            .with_name("hotel-dust-ring")
            .with_cast_shadow(false),
    )
}

/// Moves the ring on.
pub fn draw_ring(scene: &mut Scene, node: NodeId, burst: &Burst, light: f32) {
    let there = burst.ring < RUNS;
    scene.set_visible(node, there);
    let Some(mut node) = scene.node_mut_by_id(node).filter(|_| there) else {
        return;
    };
    // Off like a shot, and slower and slower.
    let out = 1.0 - (-burst.ring * 1.2).exp();
    let wide = 1.3 + REACHES * out;
    node.set_position(HEART);
    node.set_scale(Vec3::splat(wide));
    if let Some(shader) = node.shader_mut() {
        shader.uniforms[0] = [burst.ring, RUNS, light, 1.0];
    }
}

/// One node of cards for every cloud.
pub fn clouds(scene: &mut Scene) -> [NodeId; CLOUDS] {
    [0_u32, 1, 2, 3, 4].map(|n| {
        let mut cards = Parts::new();
        for k in 0..5_u8 {
            let deep = f32::from(k) * 0.22 - 0.3;
            let id = f32::from(k);
            cards.sheet(1, 1, |u, v| {
                (
                    Vec3::new((u - 0.5) * 3.4, (v - 0.5) * 3.4, deep),
                    [id + 0.01 + 0.98 * u, v],
                )
            });
        }
        let shader = ShaderMaterial::from_fragment(DUST_WGSL)
            .with_uniform(0, [100.0, n as f32, 0.0, 1.0])
            .with_uniform(1, [0.0, -1.0, 0.0, 0.0])
            .transparent();
        scene.add(
            Mesh::from_shader(Geometry::custom(cards.mesh()), shader)
                .with_name("hotel-dust")
                .with_cast_shadow(false),
        )
    })
}

/// Moves the clouds in their nodes on.
pub fn draw_clouds(scene: &mut Scene, nodes: &[NodeId; CLOUDS], burst: &Burst, light: f32) {
    for (node, cloud) in nodes.iter().zip(&burst.clouds) {
        let Some(mut node) = scene.node_mut_by_id(*node) else {
            continue;
        };
        let there = cloud.age < HANGS;
        node.set_position(cloud.at);
        node.set_scale(Vec3::splat(if there { cloud.size } else { 1e-3 }));
        if let Some(shader) = node.shader_mut() {
            shader.uniforms[0] = [cloud.age, shader.uniforms[0][1], light, cloud.thick];
            shader.uniforms[1] = cloud.into.extend(0.0).to_array();
        }
    }
}

/// Dust, thrown out along the floor that was hit and curling up from it.
///
/// Uniform 0 = (seconds since, which cloud, how bright the lamps are, how thick), 1 = (towards the floor).
const DUST_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let age = model.custom[0].x;
    let card = floor(in.uv.x);
    let seed = card * 7.7 + model.custom[0].y * 3.1;
    let p = (vec2<f32>(fract(in.uv.x), in.uv.y) - 0.5) * 2.0;
    // Along the floor and away from it.
    let floorward = normalize(model.custom[1].xy + vec2<f32>(1e-4, 0.0));
    let up = -dot(p, floorward);
    let along = dot(p, vec2<f32>(-floorward.y, floorward.x));
    let out = 1.0 - exp(-age * 3.4);
    let wide = 0.22 + 0.62 * out;
    let high = 0.12 + 0.34 * out + 0.10 * age;
    let q = vec2<f32>(along / wide, (up - 0.35 * high) / high);
    let roll = vec2<f32>(along * 4.2 - sign(along) * age * 0.55, up * 4.2 - age * 0.5);
    let cloud = noise2(roll + seed) * 0.5 + noise2(roll * 2.3 - seed) * 0.32 + noise2(roll * 5.1 + seed) * 0.18;
    let body = smoothstep(1.0, 0.25, length(q));
    // Nothing goes through the floor.
    let above = smoothstep(-0.02, 0.10, up + 0.02);
    let edge = smoothstep(1.0, 0.8, max(abs(p.x), abs(p.y)));
    let gone = exp(-age * 1.15) * smoothstep(3.2, 2.2, age);
    let alpha = body * above * edge * smoothstep(0.30, 0.72, cloud + 0.12) * gone
        * min(0.19 * model.custom[0].w, 0.6);
    let light = relic_probe_light(in.world_pos, vec3<f32>(0.0, 0.6, 0.8)) + vec3<f32>(0.42) * model.custom[0].z;
    let tone = vec3<f32>(0.92, 0.86, 0.76) * light * (0.42 + 0.5 * cloud);
    if (alpha < 0.004) { discard; }
    return vec4<f32>(tone, alpha);
}
"#;

/// Dust that rolls over the floor in a ring.
///
/// Uniform 0 = (seconds since, seconds it lasts, how bright the lamps are, -).
const RING_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let age = model.custom[0].x;
    let card = floor(in.uv.x);
    let p = in.world_pos;
    let c = (vec2<f32>(fract(in.uv.x), in.uv.y) - 0.5) * 2.0;
    // Every puff rolls over forwards, and frays.
    let q = c * 1.7 + vec2<f32>(card * 5.31, card * 2.17 + age * 0.9);
    let cloud = noise2(q) * 0.5 + noise2(q * 2.2 + 7.0) * 0.3 + noise2(q * 4.9 - 3.0) * 0.2;
    let body = smoothstep(1.0, 0.1, length(c) + (cloud - 0.5) * 0.7) * smoothstep(1.0, 0.8, length(c));
    // The walls to either side of the safe keep it out of the rooms there.
    let walls = 1.0 - step(p.z, -4.5) * step(2.15, abs(p.x));
    let gone = smoothstep(model.custom[0].y, 0.4, age) * smoothstep(0.0, 0.08, age);
    let alpha = body * walls * gone * (0.25 + 0.5 * cloud);
    if (alpha < 0.004) { discard; }
    let light = relic_probe_light(p, vec3<f32>(0.0, 0.7, 0.7)) + vec3<f32>(0.5) * model.custom[0].z;
    let tone = vec3<f32>(0.92, 0.87, 0.78) * light * (0.4 + 0.6 * cloud);
    return vec4<f32>(tone, alpha);
}
"#;
