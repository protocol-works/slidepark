//! What flies when half a ton lands: keys, and the dust of a hotel.

use relic::prelude::*;

use super::kit::hash;
use super::plan::{EDGE, GALLERY, RAIL, down_at};
use super::state::Bang;
use crate::interact::kit::Parts;

/// Keys in the air at once, and clouds of dust.
const KEYS: usize = 96;
pub const CLOUDS: usize = 5;
/// The last of them is for the one that rolls over the floor of the lobby.
const FLOOD: usize = CLOUDS - 1;
/// Keys that come off at a crash.
const SHED: f32 = 15.0;
/// Seconds a cloud hangs about.
const HANGS: f32 = 3.2;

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
}

/// All of it.
#[derive(Clone, Debug)]
pub struct Burst {
    keys: [Key; KEYS],
    pub clouds: [Cloud; CLOUDS],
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
            key.out = key.age < 16.0;
        }
    }

    fn start(&mut self, bang: Bang) {
        let slot = bang.number as usize % FLOOD;
        self.clouds[slot] = Cloud {
            at: bang.at,
            into: bang.into,
            age: 0.0,
            size: 0.35 + bang.strength.min(1.4),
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
        };
    }

    /// Puts the keys where they are in `node`.
    pub fn draw(&self, scene: &mut Scene, node: NodeId) {
        let Some(mesh) = scene.instanced_mesh_mut(node) else {
            return;
        };
        mesh.refit_matrices(|index, matrix| {
            let Some(key) = self.keys.get(index) else {
                return;
            };
            let n = index as f32;
            let spin = if key.rests { 0.0 } else { key.age * 9.0 };
            let turn = Quat::from_rotation_y(n * 2.4) * Quat::from_rotation_x(spin);
            let scale = if key.out {
                Vec3::ONE
            } else {
                Vec3::splat(1e-4)
            };
            *matrix = Mat4::from_scale_rotation_translation(scale, turn, key.at);
        });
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

/// The keys.
pub fn keys(scene: &mut Scene, ivory: StandardMaterial) -> NodeId {
    let mut key = Parts::new();
    key.block(
        Vec3::new(0.03, 0.022, 0.165),
        0.003,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let hidden = Mat4::from_scale(Vec3::splat(1e-4));
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(key.mesh()), ivory, vec![hidden; KEYS])
            .with_name("piano-keys-loose")
            .with_cast_shadow(false)
            .with_frustum_culled(false),
    )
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
            shader.uniforms[0] = [cloud.age, shader.uniforms[0][1], light, 1.0];
            shader.uniforms[1] = cloud.into.extend(0.0).to_array();
        }
    }
}

/// Dust, thrown out along the floor that was hit and curling up from it.
///
/// Uniform 0 = (seconds since, which cloud, how bright the lamps are, -), 1 = (towards the floor).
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
    let alpha = body * above * edge * smoothstep(0.30, 0.72, cloud + 0.12) * gone * 0.30;
    let light = relic_probe_light(in.world_pos, vec3<f32>(0.0, 0.6, 0.8)) + vec3<f32>(0.42) * model.custom[0].z;
    let tone = vec3<f32>(0.92, 0.86, 0.76) * light * (0.42 + 0.5 * cloud);
    if (alpha < 0.004) { discard; }
    return vec4<f32>(tone, alpha);
}
"#;
