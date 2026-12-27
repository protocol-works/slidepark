//! Points of light that face whoever looks at them: the stars the whale is drawn in, the glow round
//! the ones to throw, and what trails behind a thing. A bubble goes up from what is of the sea, gold
//! dust falls from what is of the air.

use relic::core::Vertex;
use relic::prelude::*;

use super::sky::VEIL_WGSL;
use super::unseen;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// One of them: where, how large its glow is in metres, and how warm its light, `0.0..=1.0`.
#[derive(Clone, Copy, Debug)]
pub struct Spark {
    pub at: Vec3,
    pub size: f32,
    pub warm: f32,
}

const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// `count` squares, each vertex of which `corner` says.
pub fn quads(count: usize, corner: impl Fn(usize, [f32; 2]) -> Vertex) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..count {
        let base = mesh.vertices.len() as u16;
        mesh.vertices.extend(CORNERS.map(|at| corner(k, at)));
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh
}

/// Uniform 0 = (how bright, how much they twinkle, how long their rays are, how large), 1 = (how far down
/// their row they have come on, how bright they are before that, `1.0` if they come on one by one, how golden all of them are).
const SPARK_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) tint: vec4<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Lit {
    let look = model.custom[0];
    let middle = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    let away = middle - scene.camera_pos.xyz;
    let far = length(away);
    let way = away / max(far, 0.01);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let over = cross(right, way);
    // Far off a star is still a few pixels wide, and dimmer for it.
    let own = abs(v.uv.x) * look.w;
    let size = max(own, far * 0.0035);
    let h = hash22(v.pos.xy * 7.1 + v.pos.z * 3.3);
    let twinkle = 1.0 - look.y * (0.5 + 0.5 * sin(scene.time.x * (0.5 + 0.9 * h.x) + h.y * 6.28));
    let looks = unpacked(v.normal_oct);
    let warm = mix(looks.y, 0.92, model.custom[1].w);
    var on = 1.0;
    if (model.custom[1].z > 0.5) {
        // A lamp comes on over a moment, a little too bright at first.
        let k = (model.custom[1].x - atan2(looks.z, looks.x) / 1.5707963) * 14.0;
        on = mix(model.custom[1].y, 1.0, smoothstep(0.0, 1.0, k)) + 0.7 * smoothstep(0.2, 1.0, k) * smoothstep(5.0, 1.0, k);
    }
    // Right before the eye a large one would be a white wall.
    let nigh = mix(0.22, 1.0, smoothstep(1.0, 9.0, far / max(own - 0.9, 0.01)));
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(middle + (right * sign(v.uv.x) + over * sign(v.uv.y)) * size, 1.0);
    out.at = sign(v.uv);
    out.tint = vec4<f32>(mix(vec3<f32>(0.55, 0.74, 1.0), vec3<f32>(1.0, 0.70, 0.30), warm), look.x * on * twinkle * own / size * (1.0 - veil(far)) * nigh);
    return out;
}
@fragment
fn fs_main(in: Lit) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let edge = max(1.0 - r, 0.0);
    let heart = exp(-r * r * 130.0) * 5.0;
    let halo = exp(-r * 6.0) * 0.42 * edge;
    let rays = (exp(-abs(in.at.x) * 46.0 - abs(in.at.y) * 5.0) + exp(-abs(in.at.y) * 46.0 - abs(in.at.x) * 5.0)) * model.custom[0].z * edge;
    return vec4<f32>((in.tint.rgb * (halo + rays) + mix(in.tint.rgb, vec3<f32>(1.0), 0.6) * heart) * in.tint.a, 1.0);
}
"#;

/// How a mesh of them looks: see the uniform of the shader.
pub fn lit(bright: f32, twinkle: f32, rays: f32) -> ShaderMaterial {
    ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{VEIL_WGSL}{SPARK_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, [bright, twinkle, rays, 1.0])
}

/// The mesh of `sparks`.
pub fn mesh(sparks: &[Spark]) -> MeshData {
    in_turn(sparks, |_| 0.0)
}

/// The same for some that come on one after the other: `turn` says when, `0.0..=1.0`.
pub fn in_turn(sparks: &[Spark], turn: impl Fn(usize) -> f32) -> MeshData {
    quads(sparks.len(), |k, [x, y]| {
        let spark = sparks[k];
        let level = (1.0 - spark.warm * spark.warm).max(0.0).sqrt();
        let round = turn(k) * std::f32::consts::FRAC_PI_2;
        Vertex::new(
            spark.at.to_array(),
            [level * round.cos(), spark.warm, level * round.sin()],
            [x * spark.size, y * spark.size],
        )
    })
}

/// Uniform 0 = (seconds, how much there is of it, `1.0` for what rises and `-1.0` for what falls, seconds one
/// lasts), 1 = (how far it goes in that, how wide it starts, how wide it ends, size), 2 = the way the
/// thing flies, times how long its tail is, and `1.0` for bubbles or nought for gold dust.
const TRAIL_WGSL: &str = r#"
struct Bit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) look: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Bit {
    let how = model.custom[0];
    let far_it = model.custom[1];
    let seed = v.pos;
    let life = fract(how.x / how.w * (0.75 + 0.5 * seed.y) + seed.z);
    let round = seed.x * 6.2831853;
    let wide = mix(far_it.y, far_it.z, life) * sqrt(seed.y);
    var p = model.world[3].xyz + vec3<f32>(cos(round) * wide, how.z * far_it.x * life * (0.7 + 0.6 * seed.x), sin(round) * wide);
    // Bubbles wobble up, dust goes down straight; a tail hangs behind what flies.
    p += vec3<f32>(sin(how.x * 2.1 + round * 5.0), 0.0, cos(how.x * 1.7 + round * 3.0)) * 0.035 * max(how.z, 0.15) * (0.5 + life);
    p -= model.custom[2].xyz * life;
    let way = normalize(p - scene.camera_pos.xyz);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let over = cross(right, way);
    let there = step(seed.z, how.y) * smoothstep(0.0, 0.08, life) * smoothstep(1.0, 0.75, life);
    let size = far_it.w * (0.35 + 0.65 * fract(seed.x * 17.3 + seed.y * 5.1)) * there * select(1.0, 0.55 + 0.6 * life, model.custom[2].w > 0.5);
    var out: Bit;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * v.uv.x + over * v.uv.y) * size, 1.0);
    out.at = v.uv;
    out.look = vec3<f32>(there, model.custom[2].w, 0.6 + 0.4 * sin(how.x * 3.0 + round * 9.0));
    return out;
}
@fragment
fn fs_main(in: Bit) -> @location(0) vec4<f32> {
    let r = length(in.at);
    if (r > 1.0) { discard; }
    if (in.look.y > 0.5) {
        // A bubble: its rim, a window in it above and the light from below.
        let rim = smoothstep(0.55, 0.93, r) * smoothstep(1.0, 0.94, r);
        let gleam = smoothstep(0.26, 0.10, length(in.at - vec2<f32>(-0.36, 0.42)));
        let below = smoothstep(0.55, 0.0, length(in.at - vec2<f32>(0.25, -0.55))) * 0.25;
        let hue = vec3<f32>(0.42, 0.74, 0.86) + 0.18 * vec3<f32>(sin(in.at.y * 5.0), sin(in.at.y * 5.0 + 2.0), sin(in.at.y * 5.0 + 4.0));
        return vec4<f32>((hue * (rim * 0.75 + below) + vec3<f32>(0.9, 1.0, 1.0) * gleam * 1.1) * in.look.x, 1.0);
    }
    let glow = exp(-r * r * 9.0) * 2.4 + exp(-r * 4.0) * 0.25 * (1.0 - r);
    return vec4<f32>(vec3<f32>(1.0, 0.66, 0.25) * glow * in.look.x * in.look.z, 1.0);
}
"#;

/// What rises from something or falls from it.
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    pub node: NodeId,
}

/// How a [`Trail`] looks at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    /// Whether it goes up, and whether it is bubbles, as there are in the sea, or gold dust.
    pub rises: bool,
    pub bubbles: bool,
    /// How much there is of it, `0.0..=1.0`, and seconds one bit of it lasts.
    pub much: f32,
    pub lasts: f32,
    /// How far it goes in that time, metres.
    pub far: f32,
    /// How wide it is where it starts and where it ends, and how large a bit is.
    pub wide: (f32, f32),
    pub size: f32,
    /// How the thing flies, times how long a tail it has.
    pub tail: Vec3,
}

impl Trail {
    /// Of `bits` pieces.
    pub fn new(scene: &mut Scene, bits: usize) -> Self {
        let hash = |k: usize, j: usize| {
            ((k as f32 + 1.0) * [0.754_877_7, 0.569_840_3, 0.618_034][j]).fract()
        };
        let mesh = quads(bits, |k, corner| {
            let at = [hash(k, 0), hash(k, 1), hash(k, 2)];
            Vertex::new(at, [0.0, 1.0, 0.0], corner)
        });
        let look = ShaderMaterial::new(format!("{MODULE_WGSL}{TRAIL_WGSL}"))
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let node = scene.add(unseen(Geometry::custom(mesh), look, "trail"));
        Self { node }
    }

    pub fn show(&self, scene: &mut Scene, time: f32, at: Vec3, how: Option<Drift>) {
        scene.set_visible(self.node, how.is_some());
        let Some(how) = how else {
            return;
        };
        if let Some(place) = scene.transform_mut(self.node) {
            place.position = at;
        }
        if let Some(shader) = scene.shader_mut(self.node) {
            let up = if how.rises { 1.0 } else { -1.0 };
            shader.uniforms[0] = [time, how.much, up, how.lasts];
            shader.uniforms[1] = [how.far, how.wide.0, how.wide.1, how.size];
            shader.uniforms[2] = how.tail.extend(f32::from(u8::from(how.bubbles))).to_array();
        }
    }
}
