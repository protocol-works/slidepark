//! The sand of the beach as the swell leaves it: combed into ripples that bend and run out, with
//! the dust of weed lying between them and the light of the surface wandering over them.

use relic::prelude::*;

use crate::sea::{COMMON_WGSL, Sea};

/// Uniforms: 0 to 3 = the sea, as in `crate::sea`.
const SAND_WGSL: &str = r#"
// How far on in its row of ripples `p` is: rows a hand apart that bend, close up and run out.
fn row(p: vec2<f32>, wide: f32, bend: f32) -> f32 {
    let drift = (noise2(p * 0.21 / wide + 3.0) + 0.45 * noise2(p * 0.62 / wide - 7.0)) * bend;
    return dot(p, vec2<f32>(0.83, 0.56)) / wide + drift;
}
// Sharp crests and broad troughs, from 0 to 1.
fn crest(q: f32) -> f32 {
    let k = 1.0 - abs(sin(q * 3.14159));
    return k * (0.35 + 0.65 * k);
}
fn combed(p: vec2<f32>) -> f32 { return smoothstep(0.22, 0.60, noise2(p * 0.13 + 11.0)); }
// The height of it, with the ripples too small to see from here left out: x the small, y the large.
fn lies(p: vec2<f32>, keep: vec2<f32>) -> f32 {
    let small = 0.030 * crest(row(p, 0.26, 3.2)) * keep.x * combed(p);
    return small + 0.115 * crest(row(p.yx + 40.0, 1.9, 2.3)) * keep.y;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let p = in.world_pos.xz;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let d = -to_eye / max(far, 0.01);
    let uv = p / 1.9;
    let grain = textureSample(tex0, tex_sampler, uv).rgb * 0.62 + textureSample(tex0, tex_sampler, uv.yx * 0.37 + 0.3).rgb * 0.38;
    let h0 = textureSample(tex1, tex_sampler, uv).r;
    let hx = textureSample(tex1, tex_sampler, uv + vec2<f32>(0.004, 0.0)).r;
    let hy = textureSample(tex1, tex_sampler, uv + vec2<f32>(0.0, 0.004)).r;

    let pixel = max(length(dpdx(p)), length(dpdy(p)));
    let keep = vec2<f32>(1.0 - smoothstep(0.05, 0.13, pixel), 1.0 - smoothstep(0.4, 1.0, pixel));
    let e = max(0.012, pixel * 0.5);
    let l0 = lies(p, keep);
    let slope = vec2<f32>(lies(p + vec2<f32>(e, 0.0), keep) - l0, lies(p + vec2<f32>(0.0, e), keep) - l0) / e;
    var n = normalize(in.world_normal);
    n = normalize(n - vec3<f32>(slope.x, 0.0, slope.y) * 1.15 - vec3<f32>(hx - h0, 0.0, hy - h0) * 1.3);

    // Pale on the crests; the dust of weed and broken shell gathers in the troughs, and lies in
    // whole drifts where the water turns.
    let small = crest(row(p, 0.26, 3.2)) * combed(p);
    let trough = mix(0.45, 1.0 - small, keep.x);
    let drifts = smoothstep(0.46, 0.80, noise2(p * 0.29 - 5.0) * 0.6 + noise2(p * 1.1) * 0.28 + noise2(p * 4.7) * 0.12);
    var albedo = grain * vec3<f32>(0.80, 0.74, 0.62) * (1.0 + 0.30 * (small - 0.4) * keep.x);
    let dust = vec3<f32>(0.085, 0.082, 0.045) * (0.6 + 0.8 * noise2(p * 23.0));
    albedo = mix(albedo, dust, clamp(0.30 * trough * trough + drifts * (0.30 + 0.55 * trough), 0.0, 0.88));
    let shell = smoothstep(0.80, 0.86, noise2(p * 31.0)) * smoothstep(0.35, 0.7, noise2(p * 0.8 + 19.0)) * (1.0 - smoothstep(0.010, 0.035, pixel));
    albedo = mix(albedo, vec3<f32>(0.62, 0.58, 0.48), shell * 0.75);

    let down = max(dot(n, sun), 0.0);
    let q = p - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    // The swell gathers the light twice over: a wide mesh, and a fine one inside it.
    let threads = 0.40 + 0.95 * net(q / 1.25, t * 0.75) + 0.55 * net(q / 0.45 + 7.0, t * 0.9) * (1.0 - smoothstep(0.04, 0.12, pixel));
    let hollow = 0.62 + 0.38 * mix(0.6, l0 / 0.1, min(keep.y, 1.0));
    let soft = mix(deep * 1.6, haze, 0.5 + 0.5 * n.y) * 0.56 * clamp(hollow, 0.5, 1.0);
    let color = albedo * (soft + day * vec3<f32>(1.0, 0.97, 0.86) * down * threads);
    let left = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far);
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(d.y, 0.0)), 1.25));
    return vec4<f32>((color * left + (vec3<f32>(1.0) - left) * veil) * model.custom[3].w, 1.0);
}
"#;

/// `shader` knowing about `sea`, as the shaders of `crate::sea` do.
pub(super) fn under(shader: ShaderMaterial, sea: &Sea) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    shader
        .with_uniform(0, [sun.x, sun.y, sun.z, sea.depth])
        .with_uniform_color_hex(1, sea.deep, sea.murk)
        .with_uniform_color_hex(2, sea.haze, 0.0)
        .with_uniform_color_hex(3, sea.day, sea.gain)
}

/// The sand under `sea`; `maps` are its colour and the height of its grains.
pub(super) fn material(sea: &Sea, maps: (TextureId, TextureId)) -> ShaderMaterial {
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SAND_WGSL}"));
    under(shader, sea)
        .with_texture(0, maps.0)
        .with_texture(1, maps.1)
        .with_double_sided(true)
}
