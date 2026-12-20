//! What is laid over the bath's tiles and in its windows. Everything here is worked out where a
//! thing is in the bath as it was built, so that it goes round with it.

use relic::prelude::*;

use super::bath::Bath;
use crate::sea::COMMON_WGSL;

/// The engine's bindings, and a vertex stage that keeps where a point was before the bath turned.
/// Uniforms 0 to 2 are the bath's origin and the directions along it and to its right.
const HEAD_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
@group(1) @binding(1) var tex_sampler: sampler;
@group(1) @binding(2) var tex0: texture_2d<f32>;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) at: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32>) -> VertOut {
    var out: VertOut;
    out.world_pos = (model.world * vec4<f32>(pos, 1.0)).xyz;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    let d = pos - model.custom[0].xyz;
    let a = model.custom[1].xyz;
    let r = model.custom[2].xyz;
    out.at = vec3<f32>(dot(d, a), dot(d, cross(r, a)), dot(d, r));
    out.uv = uv;
    return out;
}
fn haze_at(p: vec3<f32>) -> f32 {
    let far = length(p - scene.camera_pos.xyz);
    return clamp((far - scene.fog_params.x) / max(scene.fog_params.y - scene.fog_params.x, 0.1), 0.0, 1.0);
}
"#;

/// Corners, what has run down the walls, and the light thrown up by the pool. Uniforms: 3 = (its
/// length, distance between piers, repeats of the tile per metre, how strong the light is).
const DAMP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.at;
    let size = model.custom[3];
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let z = abs(p.z);
    let wall = smoothstep(4.6, 4.68, z);
    let roof = smoothstep(2.9, 3.28, p.y);
    let deck = 1.0 - smoothstep(-1.94, -1.9, p.y);
    let ends = min(p.x, size.x - p.x);
    let pier = abs(fract(p.x / size.y + 0.5) - 0.5) * size.y;

    var dark = 0.5 * exp(-(p.y + 1.95) / 0.28) * (1.0 - deck);
    dark = max(dark, 0.5 * exp(-(4.7 - z) / 0.25) * deck);
    dark = max(dark, 0.45 * exp(-max(ends - 0.9, 0.0) / 0.4));
    dark = max(dark, 0.4 * smoothstep(4.71, 4.95, z));
    dark = max(dark, 0.42 * exp(-max(pier - 0.14, 0.0) / 0.13) * roof * step(1.3, z));

    let run = noise2(vec2<f32>(in.uv.x * 6.1, p.y * 0.3)) * 0.6 + noise2(vec2<f32>(in.uv.x * 19.0, p.y * 0.8)) * 0.4;
    let sill = smoothstep(0.55, 0.82, run) * exp(-max(-0.2 - p.y, 0.0) / 0.8) * step(p.y, -0.17) * smoothstep(1.2, 1.6, pier) * wall;
    let leak = smoothstep(0.6, 0.85, run) * exp(-max(2.75 - p.y, 0.0) / 0.7) * wall * (1.0 - smoothstep(0.3, 0.75, pier));
    let soot = smoothstep(0.4, 0.8, noise2(in.uv * 0.5 + 3.0) * 0.65 + noise2(in.uv * 2.1) * 0.35);
    let damp = smoothstep(0.45, 0.8, noise2(p.xz * 0.8 + 7.0) * 0.6 + noise2(p.xz * 3.3) * 0.4) * deck;
    let rust = clamp(sill * 0.6 + leak * 0.5, 0.0, 1.0);
    let keep = (1.0 - dark) * (1.0 - 0.14 * soot) * (1.0 - 0.3 * damp);

    // The swell of the pool on what is over it.
    let lines = net(in.uv / 0.36 + 2.0, t * 0.85) * (0.15 + 1.3 * smoothstep(0.25, 0.85, noise2(in.uv * 0.42 + t * vec2<f32>(0.1, 0.05))));
    let soft = mix(lines, 0.17, smoothstep(12.0, 34.0, far)) + 0.03;
    let reach = mix(exp(-(p.y + 2.2) / 3.2), 0.75, roof) * smoothstep(2.0, 5.0, ends);
    let tile = textureSample(tex0, tex_sampler, in.uv * size.z).rgb;
    let haze = haze_at(in.world_pos);
    let light = tile * vec3<f32>(0.62, 1.0, 0.94) * soft * reach * size.w * (1.0 - dark) * (1.0 - haze)
        + vec3<f32>(0.20, 0.10, 0.035) * rust * 0.35 * (1.0 - haze);
    let a = max((1.0 - keep * (1.0 - 0.6 * rust)) * (1.0 - haze), 0.02);
    return vec4<f32>(light / a, a);
}
"#;

/// Obscured glass with the sea behind it. `uv` is in metres. Uniforms: 3 = light.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.uv;
    // The glass is cast with a hammered back: each dimple shows the sea a little aside.
    let dimple = vec2<f32>(noise2(p * 46.0), noise2(p * 46.0 + 19.0)) - 0.5;
    let q = p + dimple * 0.09;
    let swell = net(q * 0.75 + 3.0, t * 0.55);
    let broad = noise2(q * 0.5 + t * vec2<f32>(0.09, 0.06));
    let pane = abs(fract(p / vec2<f32>(0.5, 0.55)) - 0.5);
    let dirt = smoothstep(0.3, 0.5, max(pane.x, pane.y)) * (0.4 + 0.6 * noise2(p * 9.0)) + 0.5 * smoothstep(0.55, 0.8, noise2(p * 1.7));
    var light = model.custom[3].rgb * (0.36 + 0.5 * broad + 0.7 * swell + 0.2 * dimple.x);
    light *= 1.0 - 0.38 * clamp(dirt, 0.0, 1.0);
    let fog = scene.fog_color.rgb;
    return vec4<f32>(mix(light, max(fog, light * 0.7), haze_at(in.world_pos)), 1.0);
}
"#;

/// The light standing under the roof's glazing, in one of many thin slices across the bath.
/// Uniforms: 3 = light; 4 = (where the glazing is, half its width).
const BEAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.at;
    // Not in the trough, where each slice would show as a ring.
    let axis = length(p.yz);
    if (axis < 1.0) { discard; }
    let down = model.custom[4].x - p.y;
    // It comes in a little from one side and spreads as it falls.
    let z = (p.z - 0.2 * down) / (1.0 + 0.11 * down);
    let wide = model.custom[4].y;
    let edge = smoothstep(wide, wide - 0.12 - 0.12 * down, abs(z));
    let bars = 1.0 - 0.5 * exp(-pow((fract(z / 0.45 + 0.5) - 0.5) * 0.45 / (0.03 + 0.016 * down), 2.0)) * exp(-down * 0.35);
    let swell = 0.35 + 1.1 * noise2(vec2<f32>(z * 1.7 + t * 0.16, p.x * 0.35 - t * 0.1)) * (0.5 + noise2(vec2<f32>(z * 5.3 - t * 0.2, p.x * 0.6)));
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let near = smoothstep(1.2, 6.0, far);
    let k = smoothstep(1.0, 1.7, axis) * edge * bars * swell * near * exp(-down / 3.4) * smoothstep(5.6, 4.6, down) * (1.0 - haze_at(in.world_pos));
    return vec4<f32>(model.custom[3].rgb * k, 1.0);
}
"#;

fn shader(bath: &Bath, body: &str) -> ShaderMaterial {
    ShaderMaterial::new(format!("{HEAD_WGSL}{COMMON_WGSL}{body}"))
        .with_uniform(0, bath.origin.extend(0.0).to_array())
        .with_uniform(1, bath.along.extend(0.0).to_array())
        .with_uniform(2, bath.right.extend(0.0).to_array())
}

/// The film over tiles `repeat` metres to a picture, whose colour is `map`.
pub(super) fn damp(bath: &Bath, map: TextureId, repeat: f32, strength: f32) -> ShaderMaterial {
    shader(bath, DAMP_WGSL)
        .with_uniform(3, [bath.length, super::bath::PITCH, 1.0 / repeat, strength])
        .with_texture(0, map)
        .transparent()
}

/// The glass of the windows and the roof.
pub(super) fn pane(bath: &Bath, light: [f32; 3]) -> ShaderMaterial {
    shader(bath, PANE_WGSL).with_uniform(3, [light[0], light[1], light[2], 0.0])
}

/// One slice of the light under the glazing, which is at height `top` and `half` as wide again.
pub(super) fn beam(bath: &Bath, top: f32, half: f32) -> ShaderMaterial {
    shader(bath, BEAM_WGSL)
        .with_uniform(3, [0.034, 0.052, 0.048, 0.0])
        .with_uniform(4, [top, half, 0.0, 0.0])
        .additive()
        .with_double_sided(true)
}
