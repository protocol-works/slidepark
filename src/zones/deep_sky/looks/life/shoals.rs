//! The shoals: silver fish in the sea, and by night a swarm of shooting stars on the same rounds.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::sparks::quads;
use super::super::unseen;
use super::super::water::sunken;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// Where number `id` of a shoal is, and which way it swims. Uniform 0 = (the middle of its rounds, how
/// wide they are), 1 = (metres a second, how much of the round the shoal takes up, how thick it is, how
/// tall), 2 = (how far its rounds go up and down, how large one of them is, a number of its own, how
/// long a streak is), 3 = who they give way to.
const ROUND_WGSL: &str = r#"
struct Way { at: vec3<f32>, on: vec3<f32> };
fn round_at(id: f32, t: f32) -> vec3<f32> {
    let a = model.custom[0];
    let b = model.custom[1];
    let c = model.custom[2];
    let h = hash22(vec2<f32>(id, 3.0 + c.z));
    let g = hash22(vec2<f32>(id, 9.0 + c.z));
    // Thick in the middle, a few ahead and behind.
    let late = (g.x + g.y - 1.0) * b.y;
    let turn = t * b.x / a.w + c.z * 2.4 + late;
    let wide = a.w + (h.x + g.x - 1.0) * b.z + 0.22 * a.w * sin(turn * 2.0 + c.z);
    let tall = (h.y + g.y - 1.0) * b.w + c.x * sin(turn + c.z * 1.7) + 0.4 * sin(t * 0.7 + id);
    return a.xyz + vec3<f32>(cos(turn) * wide, tall, sin(turn) * wide);
}
fn way_of(id: f32) -> Way {
    let t = scene.time.x;
    var at = round_at(id, t);
    let next = round_at(id, t + 0.12);
    // Whoever swims into them parts them.
    let off = at - model.custom[3].xyz;
    let near = exp(-dot(off, off) / 9.0) * 3.4;
    let give = normalize(off + vec3<f32>(0.01, 0.02, 0.0)) * near;
    let on = normalize(next - at + give * 0.10);
    at += give;
    return Way(at, on);
}
"#;

/// `uv.x` runs from nose to tail and `uv.y` from back to belly; the number of the fish is in `pos.x`,
/// because a `uv` is too coarse for it. Uniform 4 =
/// the colour of its flank, 5 = of its back, 6 = of the band along it.
const FISH_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let id = floor(v.pos.x + 0.5);
    let h = hash22(vec2<f32>(id, 5.0));
    let way = way_of(id);
    let size = model.custom[2].y * (0.7 + 0.6 * h.x);
    var p = (v.pos - vec3<f32>(id, 0.0, 0.0)) * size;
    var n = unpacked(v.normal_oct);
    let wag = v.uv.x * v.uv.x * 0.13 * size * sin(t * (9.0 + 4.0 * h.x) + h.y * 6.28 - v.uv.x * 3.6);
    p.x += wag;
    n = normalize(n + vec3<f32>(0.0, 0.0, 1.0) * wag * 3.0 / size * sign(n.x));
    let back = -way.on;
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), back));
    let up = cross(back, right);
    return shown(way.at + right * p.x + up * p.y + back * p.z, right * n.x + up * n.y + back * n.z, vec2<f32>(v.uv.x, v.uv.y));
}
"#;

/// What a fish looks like in the sea; its colours are in uniforms 4 to 6.
pub const SCALES_WGSL: &str = r#"
fn scaly(in: VertOut) -> vec3<f32> {
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let v = in.uv.y;
    let scales = 0.8 + 0.4 * noise2(vec2<f32>(in.uv.x * 60.0, v * 40.0));
    let band = smoothstep(0.030, 0.0, abs(v - 0.43)) * 0.8;
    let flank = mix(model.custom[4].rgb, model.custom[6].rgb, band) * scales;
    var albedo = mix(model.custom[5].rgb, flank, smoothstep(0.22, 0.46, v));
    // Silver: it shows whatever is where it happens to point.
    let r = reflect(-to_eye, n);
    let mirror = water_colour(r) * 1.5 + vec3<f32>(0.6, 0.9, 0.8) * pow(max(dot(r, SUN), 0.0), 6.0);
    let eye = smoothstep(0.028, 0.018, length(vec2<f32>(in.uv.x - 0.105, (v - 0.40) * 0.30)));
    albedo = mix(albedo, vec3<f32>(0.004), eye);
    let silver = smoothstep(0.25, 0.5, v) * model.custom[4].w * (1.0 - eye);
    return albedo * daylight(in.world_pos, n) * 0.9 + mirror * silver;
}
"#;
const SWIMS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    return vec4<f32>(drowned(scaly(in), in.world_pos), 1.0);
}
"#;

/// The same by night: a streak of light for every fish, blue and white, as what is gold here is hers. `uv.y` runs from its head to its tail.
const STREAK_WGSL: &str = r#"
struct Streak {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) much: f32,
};
@vertex
fn vs_main(v: VertIn) -> Streak {
    let id = v.pos.x;
    let h = hash22(vec2<f32>(id, 5.0));
    let way = way_of(id);
    let long = model.custom[2].w * (0.5 + h.x) * 1.15;
    let back = 0.5 + 0.5 * v.uv.y;
    // A little ahead of the head too, for the glow round it.
    let p = way.at - way.on * long * (back * 1.08 - 0.08);
    let look = p - scene.camera_pos.xyz;
    let far = length(look);
    let side = normalize(cross(way.on, look));
    let wide = max(0.050 * (0.6 + 0.8 * h.y), far * 0.0017);
    var out: Streak;
    out.clip_pos = scene.view_proj * vec4<f32>(p + side * v.uv.x * wide, 1.0);
    out.at = vec2<f32>(v.uv.x, back);
    // None of them right before the eye.
    // Few of them, and no two alike: a sky full of the same stroke is straw.
    let kept = smoothstep(0.42, 0.50, fract(h.x * 7.3 + h.y * 3.1));
    out.much = kept * (0.25 + 1.05 * h.y * h.y) * clamp(0.060 / wide, 0.35, 1.0) * smoothstep(model.custom[7].y, model.custom[7].z, far) * model.custom[7].x;
    return out;
}
@fragment
fn fs_main(in: Streak) -> @location(0) vec4<f32> {
    let across = exp(-in.at.x * in.at.x * 9.0);
    let along = in.at.y * 1.08 - 0.08;
    let tail = pow(clamp(1.0 - along, 0.0, 1.0), 3.6) * smoothstep(-0.03, 0.02, along);
    let head = exp(-along * along * 1600.0) * exp(-in.at.x * in.at.x * 7.0) * 3.4;
    let c = mix(vec3<f32>(0.40, 0.58, 1.0), vec3<f32>(0.80, 0.90, 1.0), tail);
    return vec4<f32>(c * (across * tail * 0.80 + head) * in.much * 0.72, 1.0);
}
"#;

/// A shoal: the uniforms of its rounds, and its three colours with how silver it is.
pub struct Shoal {
    pub round: [[f32; 4]; 3],
    pub colours: [[f32; 4]; 3],
}

pub const SILVER: [[f32; 4]; 3] = [
    [0.46, 0.55, 0.55, 0.60],
    [0.04, 0.12, 0.16, 0.0],
    [0.62, 0.52, 0.16, 0.0],
];
pub const GOLD: [[f32; 4]; 3] = [
    [0.80, 0.42, 0.08, 0.16],
    [0.55, 0.16, 0.05, 0.0],
    [0.95, 0.80, 0.50, 0.0],
];
pub const BLUE: [[f32; 4]; 3] = [
    [0.12, 0.30, 0.62, 0.30],
    [0.02, 0.05, 0.16, 0.0],
    [0.90, 0.72, 0.12, 0.0],
];

pub const SHOALS: [Shoal; 7] = [
    // Round the lawn and under her, close enough to swim into.
    Shoal {
        round: [
            [3.0, 5.0, 2.0, 15.0],
            [2.6, 0.95, 5.0, 3.4],
            [2.2, 0.34, 1.0, 2.6],
        ],
        colours: SILVER,
    },
    Shoal {
        round: [
            [-4.0, 13.0, -14.0, 24.0],
            [3.4, 0.80, 6.0, 5.0],
            [5.0, 0.46, 2.0, 4.2],
        ],
        colours: SILVER,
    },
    Shoal {
        round: [
            [-6.0, -14.0, 4.0, 11.0],
            [1.6, 1.30, 4.0, 3.0],
            [2.5, 0.30, 3.0, 2.0],
        ],
        colours: GOLD,
    },
    Shoal {
        round: [
            [12.0, 1.0, 3.0, 8.0],
            [1.4, 1.70, 2.6, 4.0],
            [1.2, 0.26, 4.0, 1.7],
        ],
        colours: BLUE,
    },
    Shoal {
        round: [
            [-8.0, 27.0, -13.0, 9.5],
            [-1.8, 1.50, 3.0, 2.6],
            [1.4, 0.28, 5.0, 1.9],
        ],
        colours: GOLD,
    },
    Shoal {
        round: [
            [2.0, -6.0, 6.0, 40.0],
            [4.2, 0.62, 9.0, 6.0],
            [7.0, 0.60, 6.0, 5.6],
        ],
        colours: SILVER,
    },
    Shoal {
        round: [
            [0.0, 24.0, 0.0, 47.0],
            [-4.6, 0.70, 11.0, 7.0],
            [8.0, 0.62, 7.0, 6.4],
        ],
        colours: SILVER,
    },
];
/// How many there are in each.
const MANY: usize = 115;

/// A fish that swims along `-Z`, one metre long, as number `id`.
fn fish(id: f32) -> MeshData {
    const ROUND: u16 = 6;
    // Where along it, half its height and half its width.
    const BODY: [(f32, f32, f32); 7] = [
        (0.00, 0.006, 0.006),
        (0.05, 0.050, 0.030),
        (0.14, 0.092, 0.048),
        (0.28, 0.124, 0.056),
        (0.50, 0.107, 0.046),
        (0.76, 0.040, 0.018),
        (0.88, 0.026, 0.005),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut push = |p: Vec3, n: Vec3, u: f32, v: f32| {
        let uv = [u, v];
        let n = n.normalize_or(Vec3::Y);
        (mesh.vertices).push(Vertex::new((p + Vec3::X * id).to_array(), n.to_array(), uv));
    };
    for (z, tall, wide) in BODY {
        for k in 0..=ROUND {
            let a = f32::from(k) / f32::from(ROUND) * TAU;
            let (sin, cos) = a.sin_cos();
            let n = Vec3::new(sin / wide.max(0.01), cos / tall.max(0.01), 0.0);
            let p = Vec3::new(sin * wide, cos * tall, z - 0.45);
            push(p, n, z, a.min(TAU - a) / PI);
        }
    }
    // The tail, the fins on the back and the belly: flat, seen from both sides.
    let flat: [[(f32, f32); 3]; 5] = [
        [(0.86, 0.02), (1.04, 0.150), (0.955, 0.0)],
        [(0.86, -0.02), (0.955, 0.0), (1.04, -0.150)],
        [(0.32, 0.112), (0.46, 0.185), (0.62, 0.07)],
        [(0.42, -0.10), (0.56, -0.165), (0.62, -0.07)],
        [(0.24, -0.02), (0.40, -0.09), (0.38, -0.01)],
    ];
    for tri in flat {
        for (z, y) in tri {
            push(Vec3::new(0.0, y, z - 0.45), Vec3::X, z.min(1.0), 0.18);
        }
    }
    let stride = ROUND + 1;
    for j in 0..BODY.len() as u16 - 1 {
        for k in 0..ROUND {
            let a = j * stride + k;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    let base = BODY.len() as u16 * stride;
    (mesh.indices).extend((0..flat.len() as u16 * 3).map(|k| base + k));
    mesh
}

/// What every shoal has in common: the meshes and the two ways to see them.
pub struct School {
    fish: Geometry,
    lights: Geometry,
    scales: ShaderMaterial,
    streak: ShaderMaterial,
}

impl School {
    pub fn new() -> Self {
        let mut fishes = Parts::new();
        for id in 0..MANY {
            fishes.add(&fish(id as f32), Mat4::IDENTITY);
        }
        let lights = quads(MANY, |id, corner| {
            Vertex::new([id as f32, 0.0, 0.0], [0.0, 1.0, 0.0], corner)
        });
        let streak =
            ShaderMaterial::new([MODULE_WGSL, COMMON_WGSL, ROUND_WGSL, STREAK_WGSL].concat())
                .additive()
                .with_depth_write(false)
                .with_double_sided(true);
        Self {
            fish: Geometry::custom(fishes.mesh()),
            lights: Geometry::custom(lights),
            scales: sunken(true, &[ROUND_WGSL, SCALES_WGSL, FISH_WGSL, SWIMS_WGSL])
                .with_double_sided(true),
            streak,
        }
    }

    /// The meshes: of the fish, and of a streak of light for each. The number of the fish is in `pos.x`.
    pub fn shapes(&self) -> (Geometry, Geometry) {
        (self.fish.clone(), self.lights.clone())
    }

    /// Adds `shoal` as fish.
    pub fn fish(&self, scene: &mut Scene, shoal: &Shoal) -> NodeId {
        let look = on_round(self.scales.clone(), shoal);
        scene.add(unseen(self.fish.clone(), look, "shoal"))
    }

    /// Adds `shoal` as shooting stars.
    pub fn streaks(&self, scene: &mut Scene, shoal: &Shoal) -> NodeId {
        let look = on_round(self.streak.clone(), shoal);
        scene.add(unseen(self.lights.clone(), look, "star-shoal"))
    }
}

fn on_round(mut look: ShaderMaterial, shoal: &Shoal) -> ShaderMaterial {
    look.uniforms[..3].copy_from_slice(&shoal.round);
    look.uniforms[4..7].copy_from_slice(&shoal.colours);
    look.uniforms[7] = [1.0, 1.5, 7.0, 0.0];
    look
}
