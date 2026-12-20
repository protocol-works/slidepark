//! The net of light that the water throws on the floor of the house, her shadow in it, and the
//! gold it throws at the last, from the low sun through its own edge.

use relic::prelude::*;

use super::super::sun_direction;
use super::brink::{LEVEL, LOW_SUN};
use super::course::{Swim, Tide, ease};
use crate::sea::{COMMON_WGSL, Sea};

/// The uniforms of the light on the floor that say where she is.
const HER: usize = 3;
/// How bright the gold is.
const GOLD: f32 = 1.3;

/// Uniforms: 0 = the sun and the size of the net, 1 = its colour and strength, 2 = how high the
/// water stands, 3 = the middle of her and the way she swims, 4 = half her length, how much of the
/// light is there at all, what her arc bends by, and how far she has rolled to look in, 5 = how high
/// the water stands against the glass and how bright the gold is, 6 = the evening sun.
const FLOOR_WGSL: &str = r#"
// How high the evening sun that falls on `p` came in through the glass.
fn came_in(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    let climb = sun.y / sun.x;
    let gable = p.y + sun.y * (-15.04 - p.z) / min(sun.z, -0.05);
    let wall = p.y + climb * (8.04 - p.x);
    if (wall < 3.64) { return min(wall, gable); }
    let eaves = (7.057 - p.y + climb * p.x) / (climb + 0.425);
    if (eaves > 5.1) { return min(p.y + climb * (eaves - p.x), gable); }
    let d = normalize(sun.xy);
    let o = vec2<f32>(p.x, p.y - 5.2);
    let b = dot(o, d);
    let s = sqrt(max(b * b - dot(o, o) + 25.7, 0.0)) - b;
    return min(p.y + d.y * s, gable);
}
// The low sun through the edge of the water: gold where the swell gathers it, and gone a little
// way down.
fn gold(p: vec3<f32>, n: vec3<f32>, t: f32) -> vec3<f32> {
    let sun = normalize(model.custom[6].xyz);
    let under = model.custom[5].x - came_in(p, sun);
    let into = smoothstep(-0.10, 0.06, under);
    if (into <= 0.0) { return vec3<f32>(0.0); }
    // It lies along the floor as it fell through the glass, drawn out by the low sun.
    let across = vec2<f32>(p.z - sun.z / sun.x * p.x, p.x * 0.42 + p.y);
    // The swell gathers it here and there, never in one web over everything.
    let gathers = smoothstep(0.36, 0.72, noise2(across * vec2<f32>(1.1, 1.9) + t * vec2<f32>(0.22, 0.13)));
    let threads = net(across / 0.46, t * 1.3) * gathers + 0.30 * net(across / 0.17 + 7.0, t * 1.7) * gathers * gathers;
    let facing = clamp(dot(n, sun) * 1.3 + 0.12, 0.0, 1.0);
    let tint = exp(-vec3<f32>(0.75, 0.95, 1.9) * max(under, 0.0)) * vec3<f32>(1.0, 0.74, 0.36);
    return tint * into * facing * (0.07 + 0.16 * gathers + 1.05 * threads) * model.custom[5].y;
}
// How much of the sun she keeps off `p`.
fn shadow(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    let her = model.custom[3];
    let own = model.custom[4];
    // Where the ray comes by her, and how far that is from the arc she lies along.
    let q = p.xz + sun.xz / sun.y * (her.y - p.y);
    let along = (q.y - her.z) * her.w / own.x;
    let aside = (q.x - her.x - own.z * (q.y * q.y - her.z * her.z)) / own.x;
    let across = abs(aside);
    // A body that swells and thins to its tail, two long arms and the flukes.
    let k = clamp(along * 0.5 + 0.5, 0.0, 1.0);
    let wide = 0.205 * pow(sin(3.14159 * pow(k, 0.62)), 0.85) + 0.018;
    let body = smoothstep(0.05, -0.05, max(across - wide, abs(along) - 0.98));
    // Rolled over, she holds the one on the far side up to the sun.
    let out = across / select(1.0, mix(1.0, 0.45, own.w), aside > 0.0);
    let arm = vec2<f32>(out - 0.36, along - 0.34 + 0.45 * across);
    let arms = smoothstep(1.25, 0.7, length(arm / vec2<f32>(0.26, 0.055)));
    let fluke = vec2<f32>(across - 0.15, along + 0.93 + 0.16 * across);
    let flukes = smoothstep(1.3, 0.7, length(fluke / vec2<f32>(0.18, 0.055)));
    return max(body, max(arms, flukes));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    if (model.custom[5].y > 0.0) {
        return vec4<f32>(gold(in.world_pos, normalize(in.world_normal), t), 1.0);
    }
    let sun = normalize(model.custom[0].xyz);
    // Where the ray that lands here came through the surface.
    let q = in.world_pos.xz - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    let soft = net(q / model.custom[0].w, t * 0.8);
    let facing = clamp(dot(normalize(in.world_normal), sun) * 0.8 + 0.3, 0.0, 1.0);
    // It comes and goes as the swell passes over.
    let passing = 0.55 + 0.6 * noise2(q * 0.21 + t * vec2<f32>(0.09, 0.05));
    let fade = smoothstep(-1.0, 0.0, in.world_pos.y) * model.custom[4].y * (1.0 - 0.96 * shadow(in.world_pos, sun));
    let near = 1.0 / (1.0 + pow(length(in.world_pos - scene.camera_pos.xyz) / 24.0, 2.0));
    return vec4<f32>(model.custom[1].rgb * (soft * facing * passing * model.custom[1].w * fade * near), 1.0);
}
"#;

/// The net of light under `sea`, to lay over a floor: a copy of its surface a little proud of it.
pub fn floor(sea: &Sea, tint: u32, strength: f32) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    let low = sun_direction();
    ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{FLOOR_WGSL}"))
        .with_uniform(0, [sun.x, sun.y, sun.z, 0.55])
        .with_uniform_color_hex(1, tint, strength)
        .with_uniform(HER, [0.0, 20.0, 1e4, 1.0])
        .with_uniform(HER + 1, [super::whale::HALF, 1.0, 0.0, 0.0])
        .with_uniform(LOW_SUN, [low.x, low.y, low.z, 0.0])
        .additive()
}

/// Puts her shadow into the light on the floor, of which `left` is there at all.
pub fn set_her(shader: &mut ShaderMaterial, swim: &Swim, way: f32, left: f32) {
    shader.uniforms[HER] = [swim.at.x, swim.at.y, swim.at.z, way];
    let arc = swim.bend / super::whale::GROWN;
    shader.uniforms[HER + 1] = [super::whale::HALF, left, arc, swim.looks];
}

/// Lets the low sun through the edge of the water on to the floor, once it is against the glass.
pub fn set_tide(shader: &mut ShaderMaterial, tide: &Tide) {
    let gold = if tide.closed {
        GOLD * ease(-0.4, 0.6, tide.level)
    } else {
        0.0
    };
    shader.uniforms[LEVEL] = [tide.level, gold, 0.0, 0.0];
}
