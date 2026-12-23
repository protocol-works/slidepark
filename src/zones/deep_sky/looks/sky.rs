//! The night: stars, a low moon, the great cloud under everything, and the light of both worlds.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::plan::CLOUD;
use super::super::state::Sky;
use super::unseen;
use crate::assets::{TexKind, register};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};

/// The way to the moon.
pub const MOON: Vec3 = Vec3::new(0.640, 0.390, -0.662);

/// Texture 0 = the moon, uniform 0 = the way to it, uniform 1.x = how much of the stars is left.
const NIGHT_WGSL: &str = r#"
fn stars(dir: vec3<f32>, many: f32, size: f32) -> f32 {
    // Over the sides of a cube, so that they are as large everywhere.
    let a = abs(dir);
    var q = dir.xy / a.z;
    var side = 1.0;
    if (a.x > max(a.y, a.z)) { q = dir.zy / a.x; side = 2.0; } else if (a.y > a.z) { q = dir.xz / a.y; side = 3.0; }
    let p = q * many + side * 71.0;
    let i = floor(p);
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    let bright = hash21(i + 9.7);
    return smoothstep(size * (0.45 + 0.55 * bright), 0.0, r) * pow(bright, 9.0);
}
fn wool(p: vec3<f32>) -> f32 {
    return noise2(p.xy * 2.1 + p.z * vec2<f32>(1.7, 0.9)) * 0.5 + noise2(p.zy * 4.7 + p.x * vec2<f32>(2.9, 1.3)) * 0.3 + noise2(p.xz * 10.3 + p.y * 5.1) * 0.2;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let moon = normalize(model.custom[0].xyz);
    let up = max(dir.y + 0.02, 0.0);
    var c = mix(vec3<f32>(0.0150, 0.0260, 0.0780), vec3<f32>(0.0900, 0.1150, 0.2300), exp(-up * 2.6));
    // What is left of the evening, all round the edge of the cloud.
    let west = dot(normalize(dir.xz + 1e-4), normalize(vec2<f32>(-0.66, 0.75))) * 0.5 + 0.5;
    c += vec3<f32>(0.110, 0.045, 0.070) * exp(-up * 7.5) * (0.25 + 0.9 * west * west);
    // The Milky Way stands up out of the cloud behind her and goes over her back.
    let across = dot(dir, normalize(vec3<f32>(0.80, -0.36, -0.10)));
    let lane = wool(dir * 1.7 + 3.0);
    let milky = exp(-pow((across + (lane - 0.5) * 0.30) / 0.27, 2.0));
    let dark = smoothstep(0.42, 0.62, wool(dir * 2.9 + 8.0)) * exp(-pow(across / 0.13, 2.0));
    let glow = smoothstep(0.30, 0.78, lane) * milky * (1.0 - 0.75 * dark);
    c += mix(vec3<f32>(0.040, 0.042, 0.090), vec3<f32>(0.115, 0.070, 0.105), smoothstep(0.45, 0.8, lane)) * glow;
    let many = stars(dir, 46.0, 0.060) * 3.4 + stars(dir.zxy, 96.0, 0.095) * 1.5 + stars(dir.yzx, 170.0, 0.17) * (0.35 + 1.6 * milky);
    let warm = noise2(dir.xy * 31.0 + dir.z * 17.0);
    c += mix(vec3<f32>(0.70, 0.82, 1.0), vec3<f32>(1.0, 0.84, 0.66), smoothstep(0.55, 0.85, warm)) * many * smoothstep(-0.02, 0.10, dir.y);
    // The moon, a day or two before it is full, in the thin top of the cloud.
    let toward = dot(dir, moon);
    let right = normalize(cross(moon, vec3<f32>(0.0, 1.0, 0.0)));
    let over = cross(right, moon);
    let on = vec2<f32>(dot(dir, right), dot(dir, over)) / 0.034;
    let r2 = dot(on, on);
    let face = textureSampleLevel(tex0, tex_sampler, 0.5 + vec2<f32>(on.x, -on.y) * 0.47, 0.0).rgb;
    if (toward > 0.0) {
        let shade = smoothstep(-0.55, 0.35, on.x * 0.75 + on.y * 0.35 + sqrt(max(1.0 - r2, 0.0)) * 0.9);
        let disc = smoothstep(1.0, 0.95, r2);
        c = mix(c, (0.35 + face * face * 1.5) * vec3<f32>(1.55, 1.48, 1.30) * (0.04 + 0.96 * shade), disc);
        c += vec3<f32>(0.30, 0.33, 0.50) * (pow(toward, 900.0) * 0.55 + pow(toward, 90.0) * 0.30 + pow(toward, 9.0) * 0.22) * (1.0 - disc);
    }
    return vec4<f32>(c, 1.0);
}
"#;

/// The top of the cloud: folds that meet in creases and round out between them. Uniform 0 = (its
/// middle, how high it is), 1 = the way to the moon, 2 = (where somebody is in it, how deep), 3 = (a
/// light over it: where, how strong), 4 = its colour.
const CLOUD_WGSL: &str = r#"
fn fold(p: vec2<f32>) -> f32 { return abs(noise2(p) * 2.0 - 1.0); }
// Billows of three sizes, larger further out, where they stand up along the edge of the world.
fn billows(p: vec2<f32>, fine: f32) -> f32 {
    let t = scene.time.x * 0.012;
    let out = smoothstep(50.0, 260.0, length(p - model.custom[0].xz));
    let warp = p + 3.0 * vec2<f32>(noise2(p / 11.0 + t), noise2(p / 11.0 + 9.0 - t));
    var h = (1.0 + 2.2 * out) * 2.1 * fold(warp / 19.0 + t) + 1.25 * fold(warp / 7.3 - t * 1.7) + 20.0 * out * fold(p / 83.0 + 4.0);
    h += (0.50 * fold(warp / 2.7 + t * 3.0) + 0.21 * fold(warp / 1.13 + 5.0) * fine) * fine;
    return h;
}
fn top(p: vec2<f32>, fine: f32) -> f32 {
    let dent = model.custom[2];
    let off = p - dent.xy;
    return model.custom[0].y - 2.6 + billows(p, fine) - dent.z * exp(-dot(off, off) / 5.0);
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let at = model.custom[0].xz + v.pos.xz;
    let h = top(at, smoothstep(60.0, 12.0, length(v.pos.xz)));
    return shown(vec3<f32>(at.x, h, at.y), vec3<f32>(0.0, 1.0, 0.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let away = in.world_pos - scene.camera_pos.xyz;
    let far = length(away);
    let view = -away / max(far, 0.01);
    let fine = clamp(1.25 - far / 70.0, 0.0, 1.0);
    let e = 0.16 + far * 0.010;
    let h = top(p, fine);
    var n = normalize(vec3<f32>(h - top(p + vec2<f32>(e, 0.0), fine), e, h - top(p + vec2<f32>(0.0, e), fine)));
    n = normalize(mix(vec3<f32>(0.0, 1.0, 0.0), n, 0.78));
    let moon = normalize(model.custom[1].xyz);
    // Light goes a way into it: the shaded side of a fold is never black, and its thin rim glows.
    let deep = clamp((h - model.custom[0].y + 2.6) / 4.2, 0.0, 1.0);
    let wrap = clamp(dot(n, moon) * 0.62 + 0.38, 0.0, 1.0);
    let toward = max(dot(-view, moon), 0.0);
    var c = mix(vec3<f32>(0.0300, 0.0400, 0.0980), vec3<f32>(0.0950, 0.1150, 0.2100), deep) * (0.55 + 0.45 * n.y);
    c += vec3<f32>(0.560, 0.620, 0.780) * wrap * wrap * (0.30 + 0.70 * deep);
    c += vec3<f32>(0.420, 0.450, 0.560) * pow(1.0 - max(dot(n, view), 0.0), 3.0) * (0.12 + 0.88 * pow(toward, 3.0)) * deep;
    let lamp = model.custom[3];
    let off = lamp.xyz - in.world_pos;
    c += model.custom[4].rgb * lamp.w * (0.35 + 0.65 * max(dot(n, normalize(off)), 0.0)) / (1.0 + dot(off, off) * 0.004);
    let west = dot(normalize(away.xz + 1e-4), normalize(vec2<f32>(-0.66, 0.75))) * 0.5 + 0.5;
    let edge = vec3<f32>(0.0900, 0.1150, 0.2300) + vec3<f32>(0.110, 0.045, 0.070) * (0.25 + 0.9 * west * west);
    c = mix(c, edge, smoothstep(60.0, 460.0, far) * 0.93);
    return vec4<f32>(c, 1.0);
}
"#;

/// How far the top of the cloud reaches.
const REACH: f32 = 560.0;

/// A round sheet, close-meshed in the middle.
fn sheet() -> MeshData {
    const RINGS: u16 = 150;
    const ROUND: u16 = 180;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let k = f32::from(ring) / f32::from(RINGS);
        let r = REACH * (0.10 * k + 0.90 * k * k * k);
        for turn in 0..=ROUND {
            let a = f32::from(turn) / f32::from(ROUND) * std::f32::consts::TAU;
            let at = [a.cos() * r, 0.0, a.sin() * r];
            (mesh.vertices).push(Vertex::new(at, [0.0, 1.0, 0.0], [k, 0.0]));
        }
    }
    let across = ROUND + 1;
    for ring in 0..RINGS {
        for turn in 0..ROUND {
            let a = ring * across + turn;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// The dome over either world.
pub fn dome() -> Geometry {
    Geometry::custom(sphere_mesh(620.0, 16, 32))
}

/// What one sees by, in one of the two worlds.
struct Light {
    way: Vec3,
    colour: u32,
    strength: f32,
    /// From above, from below, and how much.
    round: (u32, u32, f32),
    /// Its colour, where it begins and where everything is it.
    fog: (u32, f32, f32),
}

const AIR: Light = Light {
    way: MOON,
    colour: 0xc3d2ff,
    strength: 4.2,
    round: (0x7f92d8, 0x9aa0cc, 1.35),
    fog: (0x3a4a78, 30.0, 420.0),
};
const SEA: Light = Light {
    way: super::water::SUN,
    colour: 0xd2fff0,
    strength: 3.4,
    round: (0x63c9c4, 0x0f4a5c, 1.05),
    fog: (0x15495c, 1.0, 88.0),
};

/// The night, and which world's light there is.
pub struct Heavens {
    dome: NodeId,
    cloud: NodeId,
    wet: Option<bool>,
}

impl Heavens {
    /// `middle` is the middle of the great cloud, as high as its top.
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, middle: Vec3) -> BuildResult<Self> {
        let moon = register(
            scene,
            &ctx.assets.texture("pier/moon_albedo.jpg", TexKind::Color)?,
        );
        let sky = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{NIGHT_WGSL}"))
            .with_uniform(0, MOON.extend(0.0).to_array())
            .with_texture(0, moon)
            .with_double_sided(true)
            .with_depth_write(false);
        let dome = scene.add(unseen(dome(), sky, "night"));
        let top = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{CLOUD_WGSL}"))
            .with_uniform(0, middle.extend(0.0).to_array())
            .with_uniform(1, MOON.extend(0.0).to_array())
            .with_double_sided(true);
        let cloud = scene.add(unseen(Geometry::custom(sheet()), top, "great-cloud"));
        let mut all = Self {
            dome,
            cloud,
            wet: None,
        };
        all.light(scene, false);
        Ok(all)
    }

    /// The light of one world or the other, and only what belongs to it.
    pub fn light(&mut self, scene: &mut Scene, wet: bool) {
        if self.wet == Some(wet) {
            return;
        }
        self.wet = Some(wet);
        let light = if wet { SEA } else { AIR };
        scene.directional_light = DirectionalLight::new(light.way.normalize(), light.strength)
            .with_color_hex(light.colour)
            .with_cast_shadow(true)
            .with_shadow_bias(0.0025)
            .with_csm(3, 90.0);
        let (above, below, much) = light.round;
        scene.hemisphere_light = Some(HemisphereLight::new(above, below, much));
        let (colour, near, far) = light.fog;
        scene.fog = Some(Fog::new(colour, near, far));
        scene.set_visible(self.dome, !wet);
        scene.set_visible(self.cloud, !wet);
    }

    /// Leaves only `share` of the light of the night, for whoever is somewhere it does not get to.
    pub fn dim(&self, scene: &mut Scene, share: f32) {
        scene.directional_light.intensity = AIR.strength * share;
        let (above, below, much) = AIR.round;
        scene.hemisphere_light = Some(HemisphereLight::new(above, below, much * share));
    }

    /// Presses the cloud in by `deep` metres round `at`.
    pub fn dent(&self, scene: &mut Scene, at: Vec3, deep: f32) {
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[2] = [at.x, at.z, deep, 0.0];
        }
    }

    /// `glow` is what lights the cloud from above: where, its colour and how strong.
    pub fn show(&mut self, scene: &mut Scene, sky: &Sky, (at, colour, much): (Vec3, Vec3, f32)) {
        self.light(scene, sky.wet);
        self.dent(scene, sky.feet, (CLOUD + 0.5 - sky.feet.y).clamp(0.0, 3.0));
        if let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[3] = at.extend(much).to_array();
            shader.uniforms[4] = colour.extend(0.0).to_array();
        }
    }
}
