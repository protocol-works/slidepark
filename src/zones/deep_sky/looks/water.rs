//! The sea that the night turns into: what it looks like with nothing in it, how it lights and
//! swallows what is, its bright skin far overhead, and the light that comes down through it.

use relic::core::Vertex;
use relic::prelude::*;

use super::sky::{VEIL_WGSL, dome};
use super::sparks::quads;
use super::{hash, unseen};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// The way to the sun over the water.
pub const SUN: Vec3 = Vec3::new(0.255, 0.932, -0.258);

/// The light down there, for every shader of what is in it. Needs `COMMON_WGSL`.
pub const SEA_WGSL: &str = r#"
const SUN = vec3<f32>(0.255, 0.932, -0.258);
// Endless water, looking along `d`.
fn water_colour(d: vec3<f32>) -> vec3<f32> {
    var c = mix(vec3<f32>(0.0012, 0.0100, 0.0220), vec3<f32>(0.0070, 0.0660, 0.1080), smoothstep(-0.95, 0.10, d.y));
    c = mix(c, vec3<f32>(0.080, 0.360, 0.420), pow(smoothstep(0.0, 1.0, d.y), 1.25));
    return c + vec3<f32>(0.26, 0.38, 0.30) * pow(max(dot(d, SUN), 0.0), 9.0) * 0.75;
}
// What is left of `color`, at `at`, by the time it has come through the water to the eye.
fn drowned(color: vec3<f32>, at: vec3<f32>) -> vec3<f32> {
    let way = at - scene.camera_pos.xyz;
    let far = length(way);
    let keep = exp(-vec3<f32>(0.058, 0.021, 0.0165) * max(far - 0.8, 0.0));
    return color * keep + water_colour(way / max(far, 0.01)) * (1.0 - keep);
}
// The light that falls on a surface at `at` facing `n`: the water all round it, and the sun,
// gathered into threads by the swell above.
fn daylight(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let t = scene.time.x;
    let q = (at.xz - SUN.xz / SUN.y * at.y) / 2.1;
    let threads = net(q, t * 0.7);
    let down = clamp(dot(n, SUN) * 0.85 + 0.15, 0.0, 1.0);
    let dim = clamp(exp((at.y - 12.0) * 0.022), 0.42, 1.5);
    return (water_colour(n) * 1.25 + vec3<f32>(0.44, 0.92, 0.80) * down * (0.45 + 1.9 * threads)) * dim;
}
"#;

/// The skin of the sea from below, and the water under it. Uniform 0 = how high it is.
const OVER_WGSL: &str = r#"
// Waves of a lattice of slopes: no cell of it shows, as the squares of plain noise do.
fn leans(i: vec2<f32>) -> vec2<f32> {
    let a = hash21(i) * 6.2831853;
    return vec2<f32>(cos(a), sin(a));
}
fn ripple(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = mix(dot(leans(i), f), dot(leans(i + vec2<f32>(1.0, 0.0)), f - vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(dot(leans(i + vec2<f32>(0.0, 1.0)), f - vec2<f32>(0.0, 1.0)), dot(leans(i + 1.0), f - 1.0), u.x);
    return mix(a, b, u.y);
}
fn turned37(p: vec2<f32>) -> vec2<f32> { return vec2<f32>(p.x * 0.7986 - p.y * 0.6018, p.x * 0.6018 + p.y * 0.7986); }
fn swell(p: vec2<f32>, t: f32, far: f32) -> f32 {
    let q = turned37(p);
    let r = turned37(q);
    return 0.75 * sin(p.x * 0.21 + p.y * 0.12 + t * 0.52) + 0.50 * sin(p.x * -0.17 + p.y * 0.33 - t * 0.66)
        + 1.25 * ripple(p * 0.30 + t * vec2<f32>(0.11, 0.06))
        + 0.85 * ripple(q * 0.71 - t * vec2<f32>(0.18, 0.14)) * (1.0 - smoothstep(50.0, 130.0, far))
        + 0.30 * ripple(r * 1.9 + t * vec2<f32>(0.30, -0.24)) * (1.0 - smoothstep(15.0, 45.0, far));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let d = normalize(in.world_pos - scene.camera_pos.xyz);
    var color = water_colour(d);
    let turn = atan2(d.z, d.x);
    // Clouds in it, and broad light far off that leans the way the sun does.
    let broad = smoothstep(0.45, 0.95, noise2(vec2<f32>(turn * 7.0 + d.y * 2.6, t * 0.06)));
    let fine = noise2(vec2<f32>((turn * 7.0 + d.y * 2.6) * 3.7, t * 0.12 + 4.0));
    color += vec3<f32>(0.035, 0.120, 0.115) * broad * (0.3 + 0.9 * fine) * smoothstep(-0.25, 0.5, d.y);
    let cloud = noise2(vec2<f32>(turn * 4.0, d.y * 4.0)) * 0.6 + noise2(vec2<f32>(turn * 12.0, d.y * 11.0 + 5.0)) * 0.4;
    color *= 0.86 + 0.28 * cloud;
    var way = 1000.0;
    if (d.y > 0.02) {
        let far = max(model.custom[0].x - scene.camera_pos.y, 0.3) / d.y;
        let p = scene.camera_pos.xz + d.xz * far;
        let e = max(0.12, far * 0.006);
        let s0 = swell(p, t, far);
        let slope = vec2<f32>(swell(p + vec2<f32>(e, 0.0), t, far) - s0, swell(p + vec2<f32>(0.0, e), t, far) - s0) / e;
        let n = normalize(vec3<f32>(-slope.x * 0.42, 1.0, -slope.y * 0.42));
        let cosi = clamp(dot(d, n), 0.0, 1.0);
        let sin2 = 1.33 * 1.33 * (1.0 - cosi * cosi);
        // Inside the round window the sky, outside it the deep, mirrored; the swell tears its edge.
        let through = 1.0 - smoothstep(0.48, 1.22, sin2);
        let r = normalize(1.33 * d + (sqrt(max(1.0 - sin2, 0.0)) - 1.33 * cosi) * n);
        let sun = max(dot(r, SUN), 0.0);
        let sky = vec3<f32>(0.80, 1.40, 1.48) * (0.42 + 0.75 * pow(max(r.y, 0.0), 1.6) + 0.30 * net(p * 0.10 + 3.0, t * 0.4)) + vec3<f32>(1.0, 0.93, 0.76) * (pow(sun, 700.0) * 60.0 + pow(sun, 50.0) * 3.2 + pow(sun, 7.0) * 0.7);
        let under = vec3<f32>(0.010, 0.095, 0.125) * (0.6 + 1.6 * net(p * 0.13, t * 0.5));
        let keep = exp(-vec3<f32>(0.044, 0.0150, 0.0120) * far);
        color = mix(under, sky, through) * keep + color * (1.0 - keep);
        way = far;
    }
    return vec4<f32>(veiled(color, way), 1.0);
}
"#;

/// A beam stands on the line it was given and turns its flat side to whoever looks. `pos` is the foot
/// of it, `uv.x` -1 to 1 across and `uv.y` metres up it, `normal.x` its width.
const BEAM_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let foot = v.pos + SUN * v.uv.y;
    let side = normalize(cross(SUN, foot - scene.camera_pos.xyz));
    let wide = (0.7 + 3.4 * fract(v.pos.x * 7.31 + v.pos.z * 3.17)) * (0.55 + 0.45 * v.uv.y / 66.0);
    return shown(foot + side * v.uv.x * wide, side, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let foot = in.world_pos - SUN * in.uv.y;
    let own = floor(foot.x * 0.2) * 1.7 + floor(foot.z * 0.2) * 2.3;
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let threads = 0.30 + 1.2 * pow(noise2(vec2<f32>(in.uv.x * 2.6 + own * 5.0, t * 0.20 + own)), 2.0)
        + 0.6 * pow(noise2(vec2<f32>(in.uv.x * 9.0 - own, t * 0.4)), 2.0);
    let edge = smoothstep(1.0, 0.0, abs(in.uv.x));
    let comes = 0.45 + 0.55 * sin(t * 0.17 + own);
    let fade = smoothstep(2.5, 11.0, far) * exp(-far * 0.017);
    let high = smoothstep(2.0, 58.0, in.uv.y) * smoothstep(67.0, 60.0, in.uv.y);
    return vec4<f32>(vec3<f32>(0.17, 0.40, 0.36) * (threads * edge * comes * fade * high * 0.55 * (1.0 - veil(far))), 1.0);
}
"#;

/// Specks in a box of water that goes with whoever looks, repeated through the sea, so that a speck
/// stays where it is while one swims past it.
const DUST_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let eye = scene.camera_pos.xyz;
    let box = vec3<f32>(15.0, 11.0, 15.0);
    let drift = vec3<f32>(0.05, -0.035, 0.03) * t + 0.12 * sin(v.pos.zxy * 40.0 + t * 0.5);
    let at = eye + (fract(v.pos + (drift - eye) / box) - 0.5) * box;
    let way = normalize(at - eye);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, way);
    let size = 0.0018 + 0.0095 * pow(fract(v.pos.x * 91.7 + v.pos.y * 37.3), 5.0);
    return shown(at + (right * v.uv.x + up * v.uv.y) * size, v.pos + 0.1, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let body = smoothstep(1.0, 0.25, length(in.uv));
    let fade = smoothstep(0.3, 0.9, far) * smoothstep(7.4, 3.0, far);
    let lit = 0.55 + 0.45 * sin(scene.time.x * 0.9 + in.world_normal.x * 60.0);
    return vec4<f32>(vec3<f32>(0.26, 0.52, 0.48) * lit, body * fade * 0.7 * (1.0 - veil(far)));
}
"#;

/// A shader of `parts` that knows the sea; a whole module if `whole`, else a fragment stage.
pub fn sunken(whole: bool, parts: &[&str]) -> ShaderMaterial {
    let text: String = [COMMON_WGSL, VEIL_WGSL, SEA_WGSL]
        .into_iter()
        .chain(parts.iter().copied())
        .collect();
    if whole {
        ShaderMaterial::new(format!("{MODULE_WGSL}{text}"))
    } else {
        ShaderMaterial::from_fragment(text)
    }
}

/// The water: its dome, its beams and its dust.
///
/// `middle` is the middle of its bed; the beams stand round it. `surface` is how high the top of it is.
pub fn add(scene: &mut Scene, middle: Vec3, surface: f32) -> Vec<NodeId> {
    let over = sunken(false, &[OVER_WGSL])
        .with_uniform(0, [surface, 0.0, 0.0, 0.0])
        .with_double_sided(true)
        .with_depth_write(false);
    const BEAMS: usize = 46;
    const UP: usize = 6;
    let beams = quads(BEAMS * UP, |k, [x, y]| {
        let (beam, piece) = ((k / UP) as u32, (k % UP) as f32);
        let a = beam as f32 * 2.399;
        let far = 6.0 + 62.0 * ((beam as f32 + hash(beam, 11)) / BEAMS as f32).sqrt();
        let foot = middle + Vec3::new(a.cos() * far, -1.0, a.sin() * far);
        let up = 67.5 * (piece + 0.5 + 0.5 * y) / UP as f32;
        Vertex::new(foot.to_array(), [0.0, 1.0, 0.0], [x, up])
    });
    let beam = sunken(true, &[BEAM_WGSL])
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    let dust = quads(3400, |k, corner| {
        let k = k as u32;
        let at = [hash(k, 201), hash(k, 202), hash(k, 203)];
        Vertex::new(at, [0.0, 1.0, 0.0], corner)
    });
    let speck = sunken(true, &[DUST_WGSL])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
    vec![
        scene.add(unseen(dome(), over, "sea-dome")),
        scene.add(unseen(Geometry::custom(beams), beam, "sea-beams")),
        scene.add(unseen(Geometry::custom(dust), speck, "sea-dust")),
    ]
}
