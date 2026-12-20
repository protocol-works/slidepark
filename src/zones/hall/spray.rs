//! Loose water, mist and dust: small crowds of quads that a shader places from the time alone, so
//! that they cost one draw each and nothing per frame.

use relic::core::Vertex;
use relic::prelude::*;

/// What one quad of a crowd is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// A drop of water, drawn out along its way.
    Drop,
    /// A soft cloud of mist or dust.
    Puff,
    /// A flat crumb that tumbles.
    Crumb,
}

/// When a crowd is in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum When {
    /// All the time.
    Always,
    /// Once for every `Move` of its node from 0 to 1 along `+X` that takes `seconds`; its quads
    /// set out over the first `over` seconds.
    Once { seconds: f32, over: f32 },
}

/// A crowd of quads.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crowd {
    pub look: Look,
    pub when: When,
    pub count: usize,
    /// Middle and half size of the box they set out from.
    pub from: Vec3,
    pub spread: Vec3,
    /// Where every other one sets out from instead, against `from`.
    pub other: Vec3,
    /// Velocity, how much it differs each way, and the pull on them along `+Y`.
    pub way: Vec3,
    pub wild: Vec3,
    pub pull: f32,
    /// Nothing is drawn below this height.
    pub floor: f32,
    /// Seconds each one lasts, and its radius at its start and at its end.
    pub life: f32,
    pub size: [f32; 2],
    /// Its colour as it is seen, and how solid it is.
    pub light: [f32; 3],
    pub solid: f32,
}

/// The engine's bindings, for a shader with a vertex stage of its own.
const SHADER: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) look: vec4<f32>,
};

fn rnd(n: f32, k: f32) -> f32 { return fract(sin(n * 91.3458 + k * 47.137) * 47453.5453); }
fn rnd3(n: f32, k: f32) -> vec3<f32> { return vec3<f32>(rnd(n, k), rnd(n, k + 1.0), rnd(n, k + 2.0)) * 2.0 - 1.0; }

// Uniforms: 0 = (from, seconds of one go or 0), 1 = (colour, solid), 2 = (spread, life),
// 3 = (way, pull), 4 = (wild, floor), 5 = (first size, last size, look, over), 6 = other.
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let seed = v.uv.y;
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 1.0));
    let u = model.custom;
    let look = u[5].z;
    let life = u[2].w * (0.65 + 0.7 * rnd(seed, 1.0));
    var age = 0.0;
    var turn = 0.0;
    var gone = false;
    var base = u[0].xyz;
    if (u[0].w > 0.0) {
        // The node's way along X is eased: undo that to have the seconds back.
        let e = clamp(model.world[3].x, 0.0, 1.0);
        let k = 0.5 - sin(asin(1.0 - 2.0 * e) / 3.0);
        age = k * u[0].w - rnd(seed, 2.0) * rnd(seed, 7.0) * u[5].w;
        gone = k <= 0.0005 || k >= 0.9995 || age < 0.0 || age > life;
    } else {
        let clock = scene.time.x / life + rnd(seed, 2.0);
        turn = floor(clock) % 61.0;
        age = fract(clock) * life;
        base += model.world[3].xyz;
    }
    if (fract(seed * 0.5) > 0.25) { base += u[6].xyz; }
    let n = seed * 3.17 + turn * 1.618;
    let start = base + rnd3(n, 3.0) * u[2].xyz;
    let way = u[3].xyz + rnd3(n, 11.0) * u[4].xyz;
    var c = start + way * age + vec3<f32>(0.0, 0.5 * u[3].w * age * age, 0.0);
    let now = way + vec3<f32>(0.0, u[3].w * age, 0.0);
    let k = age / life;
    if (look != 1.0 && c.y < u[4].w) { gone = true; }
    var r = mix(u[5].x, u[5].y, k) * (0.55 + 0.9 * rnd(n, 21.0));
    var out: VertOut;
    let see = normalize(c - scene.camera_pos.xyz);
    var right = normalize(cross(see, vec3<f32>(0.0, 1.0, 0.0)) + vec3<f32>(1e-4, 0.0, 0.0));
    var up = cross(right, see);
    var p = corner;
    var shade = 1.0;
    if (look == 0.0) {
        // It blurs over a sixtieth of a second.
        let blur = now / 60.0;
        let long = max(length(blur), 1e-4);
        let along = normalize(blur - see * dot(blur, see) + up * 1e-5);
        right = normalize(cross(along, see));
        up = along * (1.0 + 0.5 * long / max(r, 1e-4));
    } else if (look == 1.0) {
        let a = rnd(n, 31.0) * 6.28 + age * (rnd(n, 32.0) - 0.5) * 0.5;
        p = vec2<f32>(corner.x * cos(a) - corner.y * sin(a), corner.x * sin(a) + corner.y * cos(a));
        // A cloud right before the eyes is not drawn as a wall.
        shade = smoothstep(0.0, 0.25, k) * smoothstep(1.0, 0.45, k) * smoothstep(0.25, 1.1, distance(c, scene.camera_pos.xyz));
    } else {
        let a = rnd(n, 31.0) * 6.28 + age * (rnd(n, 32.0) - 0.5) * 16.0;
        let flat = cos(rnd(n, 33.0) * 6.28 + age * (3.0 + 9.0 * rnd(n, 34.0)));
        p = vec2<f32>(corner.x * cos(a) - corner.y * sin(a) * flat, corner.x * sin(a) + corner.y * cos(a) * flat);
        shade = 0.55 + 0.45 * abs(flat);
    }
    if (gone) { r = 0.0; }
    let world = c + (right * p.x + up * p.y) * r;
    out.clip_pos = scene.view_proj * vec4<f32>(world, 1.0);
    out.at = corner;
    out.look = vec4<f32>(look, shade, n, r);
    return out;
}

fn cell(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn soft(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(cell(i), cell(i + vec2<f32>(1.0, 0.0)), u.x), mix(cell(i + vec2<f32>(0.0, 1.0)), cell(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let light = model.custom[1];
    let d = length(in.at);
    if (in.look.x < 0.5) {
        // Clear in its middle, bright where it gathers the lamps.
        let body = smoothstep(1.0, 0.7, d);
        let glint = smoothstep(0.55, 0.0, length(in.at - vec2<f32>(-0.25, 0.35)));
        return vec4<f32>(light.rgb * (0.55 + 0.35 * d + 2.2 * glint), body * light.a * (0.45 + 0.5 * glint));
    }
    if (in.look.x < 1.5) {
        let wisp = 0.55 + 0.75 * soft(in.at * 1.7 + in.look.z) * soft(in.at * 3.9 + in.look.z * 1.7);
        let fall = max(1.0 - d * d, 0.0);
        return vec4<f32>(light.rgb, fall * fall * wisp * light.a * in.look.y);
    }
    // A broken piece: a square with its corners off, each differently.
    let cut = abs(in.at.x) * (0.8 + 0.5 * fract(in.look.z * 3.1)) + abs(in.at.y) * (0.7 + 0.6 * fract(in.look.z * 5.7));
    if (cut > 1.0) { discard; }
    return vec4<f32>(light.rgb * in.look.y, light.a);
}
"#;

impl Crowd {
    /// Nothing, for the fields a crowd does not need.
    pub const EMPTY: Self = Self {
        look: Look::Puff,
        when: When::Always,
        count: 0,
        from: Vec3::ZERO,
        spread: Vec3::ZERO,
        other: Vec3::ZERO,
        way: Vec3::ZERO,
        wild: Vec3::ZERO,
        pull: 0.0,
        floor: -10.0,
        life: 1.0,
        size: [0.1, 0.1],
        light: [0.5; 3],
        solid: 0.5,
    };

    /// The quads: each corner of one is told apart by `u`, and each quad by `v`.
    fn mesh(&self) -> MeshData {
        // The corners of every quad span all the room the crowd can take, for culling.
        let reach = self.spread
            + self.other.abs()
            + (self.way.abs() + self.wild) * self.life * 1.35
            + Vec3::splat(self.size[0].max(self.size[1]) * 1.5)
            + Vec3::Y * (self.pull.abs() * self.life * self.life);
        let (lo, hi) = (self.from - reach, self.from + reach);
        let lo = lo.with_y(lo.y.max(self.floor - 0.1));
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        for k in 0..self.count {
            let base = vertices.len() as u16;
            for (u, p) in [(0.0, lo), (0.5, lo), (1.1, hi), (1.6, hi)] {
                vertices.push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [u, k as f32]));
            }
            indices.extend([0, 1, 2, 1, 3, 2].map(|i: u16| base + i));
        }
        MeshData::new(vertices, indices)
    }

    fn shader(&self) -> ShaderMaterial {
        let (seconds, over) = match self.when {
            When::Always => (0.0, 0.0),
            When::Once { seconds, over } => (seconds, over),
        };
        let look = match self.look {
            Look::Drop => 0.0,
            Look::Puff => 1.0,
            Look::Crumb => 2.0,
        };
        let [r, g, b] = self.light;
        ShaderMaterial::new(SHADER)
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true)
            .with_uniform(0, self.from.extend(seconds).to_array())
            .with_uniform(1, [r, g, b, self.solid])
            .with_uniform(2, self.spread.extend(self.life).to_array())
            .with_uniform(3, self.way.extend(self.pull).to_array())
            .with_uniform(4, self.wild.extend(self.floor).to_array())
            .with_uniform(5, [self.size[0], self.size[1], look, over])
            .with_uniform(6, self.other.extend(0.0).to_array())
    }

    /// Adds the crowd to `scene` under `name`.
    pub fn spawn(&self, scene: &mut Scene, name: &str) -> NodeId {
        scene.add(
            Mesh::from_shader(Geometry::custom(self.mesh()), self.shader())
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false),
        )
    }
}
