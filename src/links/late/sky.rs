//! The hour of the last tram: the evening of the first lap, then the inside of a cloud, dusk over the
//! top of it, and night.
//!
//! One dome does it all: the painted panorama of the hill goes over into a sky that is worked out.
//! With it go the sun, the light from the sky and the fog, so that car and guests are always lit by
//! what is outside their windows.

use relic::core::Vertex;
use relic::prelude::*;

use super::evening;
use super::line::{self, along};
use super::night;
use super::passage;
use super::train::Drawn;
use super::whale::covers;
use crate::links::hill::{GOLDEN, Hour};
use crate::links::meshkit::{hash1, noise, smooth, tint};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// How far into the cloud it is, second by second: thick from the first wisps to the last.
const CLOUD: [(f32, f32); 4] = [(36.5, 0.0), (40.0, 1.0), (42.0, 1.0), (46.0, 0.0)];
/// How much of the evening has gone over into dusk. It does so where nobody can see it.
const DUSK: [(f32, f32); 2] = [(39.4, 0.0), (41.6, 1.0)];
/// And into night.
const NIGHT: [(f32, f32); 2] = [(54.0, 0.0), (69.0, 1.0)];
/// The hill is gone from here, and the top of the cloud is there from here.
pub(super) const GONE: f32 = 41.0;
/// How bright the last of the night is.
const LATE: [(f32, f32); 2] = [(86.0, 1.0), (94.0, 0.70)];

/// The colour of the night between the panes of the tunnel, linear.
const NIGHT_AIR: [f32; 3] = [0.020, 0.012, 0.048];
/// The colour of the cloud from within, linear.
const MILK: [f32; 3] = [0.92, 0.66, 0.50];

/// What is over the dome of the hill (`hill/sky.rs`). Uniforms 0 to 3 are that one's; 4 = (cloud,
/// dusk, night, seconds), 5 = (metres ridden, how bright the night is, how far below the valley is, by
/// what angle the scene is turned against the hill), 6 = how far the evening has gone into the blue
/// hour.
pub(super) const DOME_WGSL: &str = r#"
fn evening(dir: vec3<f32>) -> vec3<f32> {
    let sun = model.custom[0].xyz;
    let horizon = model.custom[0].w;
    let azimuth = atan2(dir.z, dir.x) - model.custom[1].w;
    let u = fract(azimuth / 6.2831853 + 0.5);
    let elevation = asin(clamp(dir.y, -1.0, 1.0));
    let t = clamp((elevation - horizon) / (1.5707963 - horizon), 0.0, 1.0);
    let v = clamp(1.0 - t, 0.004, 0.996);
    var color = textureSampleLevel(tex0, tex_sampler, vec2<f32>(u, v), 0.0).rgb;
    // Where the painting ends it begins again, and the two do not meet: they go over into each other.
    let join = min(u, 1.0 - u);
    if (join < 0.05) {
        let other = textureSampleLevel(tex0, tex_sampler, vec2<f32>(1.0 - u, v), 0.0).rgb;
        color = mix(color, other, 0.5 * (1.0 - smoothstep(0.0, 0.05, join)));
    }
    color *= model.custom[1].rgb;
    let sink = smoothstep(horizon, horizon - 0.3, elevation);
    color = mix(color, model.custom[2].rgb, sink * 0.8);
    let toward = max(dot(dir, sun), 0.0);
        let disc = smoothstep(0.99993, 0.99998, toward);
    let gone = model.custom[6].x;
    color += model.custom[3].rgb * (disc * 120.0 + pow(toward, 3000.0) * 6.0 + pow(toward, 200.0) * 0.6) * (1.0 - smoothstep(0.15, 0.45, gone));
    if (gone > 0.0) {
        // The painted clouds stay, first red from below and then dark before what light there is.
        let up = max(dir.y, 0.0);
        let west = dot(normalize(dir.xz + vec2<f32>(1e-4, 0.0)), normalize(sun.xz)) * 0.5 + 0.5;
        let grey = dot(color, vec3<f32>(0.3, 0.5, 0.2));
        var blue = mix(vec3<f32>(0.022, 0.048, 0.190), vec3<f32>(0.095, 0.125, 0.300), exp(-up * 3.8));
        blue += vec3<f32>(0.95, 0.34, 0.13) * pow(west, 3.0) * exp(-up * 8.0) * 0.75;
        blue += vec3<f32>(0.45, 0.16, 0.24) * pow(west, 1.5) * exp(-up * 3.6) * 0.30;
        blue *= mix(1.25, 0.62, smoothstep(0.12, 0.62, grey));
        let red = color * vec3<f32>(1.02, 0.66, 0.56) + vec3<f32>(0.05, 0.0, 0.02);
        color = mix(mix(color, red, smoothstep(0.0, 0.45, gone)), blue, smoothstep(0.30, 1.0, gone));
    }
    return color;
}
// Most are faint, some are not, and one in fifty is a star with a name. `dense` is how many of the places
// have one at all.
fn stars(dir: vec3<f32>, many: f32, size: f32, dense: f32) -> vec3<f32> {
    // Over the sides of a cube, so that they are as large everywhere.
    let a = abs(dir);
    var q = dir.xy / a.z;
    var side = 1.0;
    if (a.x > max(a.y, a.z)) { q = dir.zy / a.x; side = 2.0; } else if (a.y > a.z) { q = dir.xz / a.y; side = 3.0; }
    let p = q * many + side * 71.0;
    let i = floor(p);
    if (hash21(i + 31.3) > dense) { return vec3<f32>(0.0); }
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    let class_ = hash21(i + 9.7);
    let middling = step(0.85, class_);
    let named = step(0.98, class_);
    let bright = 0.25 * (0.6 + 0.8 * fract(class_ * 37.0)) + middling * 0.35 + named * 0.55;
    let wide = size * (0.72 + 0.28 * middling + 0.5 * named);
    let point = smoothstep(wide, 0.0, r) + named * 0.10 * smoothstep(wide * 3.2, 0.0, r);
    // From blue white to amber.
    let warm = fract(class_ * 71.0 + h.x);
    let hue = mix(vec3<f32>(0.72, 0.84, 1.10), vec3<f32>(1.12, 0.84, 0.60), smoothstep(0.35, 1.0, warm) * (0.45 + 0.55 * middling));
    return hue * point * bright;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let when = model.custom[4];
    let look = normalize(in.world_pos - scene.camera_pos.xyz);
    let turned = vec2<f32>(cos(model.custom[5].w), sin(model.custom[5].w));
    let dir = vec3<f32>(turned.x * look.x + turned.y * look.z, look.y, turned.x * look.z - turned.y * look.x);
    var color = vec3<f32>(0.0);
    if (when.y < 1.0) {
        color = evening(dir);
        // The haze of the valley, up to where it thins out.
        let haze = (1.0 - smoothstep(-0.02, 0.24, dir.y)) * model.custom[5].z;
        color = mix(color, scene.fog_color.rgb, haze);
    }
    if (when.y > 0.0) {
        let sun = normalize(model.custom[0].xz);
        let flat = normalize(dir.xz + vec2<f32>(1e-4, 0.0));
        let west = dot(flat, sun) * 0.5 + 0.5;
        let up = max(dir.y + 0.03, 0.0);
        let left = 1.0 - when.z;
        // Dusk: indigo overhead, a band of rose, and what is left of the sun along the edge.
        var dusk = mix(vec3<f32>(0.018, 0.026, 0.098), vec3<f32>(0.150, 0.085, 0.215), exp(-up * 3.6));
        dusk += vec3<f32>(0.62, 0.20, 0.20) * pow(west, 1.6) * exp(-up * 5.5) * 0.62;
        dusk += vec3<f32>(1.30, 0.52, 0.17) * pow(west, 4.0) * exp(-up * 13.0) * 1.05;
        // High thin cloud, lit from below.
        let veil = noise2(flat * 3.0 + vec2<f32>(up * 9.0, when.w * 0.006)) * 0.6 + noise2(flat * 7.0 + vec2<f32>(up * 26.0, 3.0)) * 0.4;
        dusk += vec3<f32>(0.50, 0.19, 0.17) * smoothstep(0.52, 0.82, veil) * exp(-up * 3.0) * smoothstep(0.02, 0.12, up) * (0.25 + west) * 0.55;
        var night = mix(vec3<f32>(0.0045, 0.0070, 0.024), vec3<f32>(0.020, 0.016, 0.050), exp(-up * 3.0));
        night += vec3<f32>(0.10, 0.035, 0.045) * pow(west, 3.0) * exp(-up * 9.0);
        // The Milky Way, over the line and across it.
        let band = dot(dir, normalize(vec3<f32>(0.62, 0.42, -0.66)));
        let milky = exp(-band * band * 11.0) * smoothstep(0.0, 0.25, dir.y);
        // They are lost in the haze over the cloud, and thickest along the band.
        let clear = smoothstep(0.10, 0.34, dir.y);
        let glitter = (stars(dir, 46.0, 0.070, 0.24 + 0.50 * milky) * 3.4 + stars(dir.zxy, 128.0, 0.15, 0.62 * milky) * 0.9) * clear;
        let dust = noise2(dir.xz * 5.0 + dir.y * 3.0) * 0.6 + noise2(dir.zx * 13.0 + dir.y * 9.0) * 0.4;
        night += vec3<f32>(0.040, 0.032, 0.058) * milky * smoothstep(0.30, 0.78, dust);
        night += glitter;
        dusk += glitter * smoothstep(0.25, 0.7, dir.y) * 0.5;
        let sky = (dusk * left * left + night * (1.0 - left * left)) * mix(1.0, model.custom[5].y, when.z);
        color = mix(color, sky, when.y);
    }
    if (when.x > 0.0) {
        // Within the cloud: milk, thinner and thicker as one goes on.
        let flat = vec2<f32>(atan2(dir.z, dir.x) * 1.6, dir.y * 3.0 + 4.0);
        let drift = model.custom[5].x * 0.055;
        let thick = noise2(flat * 1.4 + vec2<f32>(drift, 0.0)) * 0.6 + noise2(flat * 3.6 + vec2<f32>(drift * 1.9, 5.0)) * 0.4;
                let early = mix(vec3<f32>(0.92, 0.66, 0.50), vec3<f32>(0.215, 0.225, 0.345), model.custom[6].x);
        let day = mix(early, vec3<f32>(0.46, 0.27, 0.36), when.y);
        let milk = day * (0.62 + 0.5 * thick + 0.25 * dir.y);
        color = mix(color, milk, smoothstep(0.0, 0.8, when.x * (0.75 + 0.5 * thick)));
    }
    return vec4<f32>(color, 1.0);
}
"#;

/// The woods on the hills across the valley, some hundred metres off: crowns of six metres that are only just told apart,
/// stands of them, and the haze of the evening before it all. Uniform 0 = (towards the sun, how far the evening has
/// gone).
const WOODS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let gone = model.custom[0].w;
    let sun = normalize(model.custom[0].xyz);
    // On a slope the crowns stand one over the other.
    let p = in.world_pos.xz + in.world_pos.y * vec2<f32>(0.6, 0.45);
    let near = clamp(1.0 - (far - 90.0) / 420.0, 0.0, 1.0);
    let crowns = mix(0.5, noise2(p / 3.1) * 0.6 + noise2(p / 1.3 + 9.0) * 0.4, near);
    let stands = noise2(p / 34.0 + 3.0) * 0.6 + noise2(p / 13.0) * 0.4;
    let n = normalize(in.world_normal);
    let faces = clamp(dot(n, sun) * 0.8 + 0.2, 0.0, 1.0) * (1.0 - smoothstep(0.15, 0.80, gone));
    var color = mix(vec3<f32>(0.020, 0.032, 0.022), vec3<f32>(0.052, 0.058, 0.030), stands);
    color *= 0.62 + 0.76 * crowns;
    let sky = mix(vec3<f32>(1.05, 0.95, 1.25), vec3<f32>(0.30, 0.42, 0.95), gone);
    color *= sky + vec3<f32>(5.2, 2.7, 1.3) * faces;
    // The air between, thicker down in the valley and against the light.
    let along = max(dot(-to_eye / max(far, 0.01), sun), 0.0);
    let deep = 1.0 - smoothstep(0.0, 70.0, in.world_pos.y);
    let air = 1.0 - exp(-max(far - 30.0, 0.0) * (0.0019 + 0.0013 * deep));
    let day = mix(vec3<f32>(0.255, 0.190, 0.265), vec3<f32>(0.62, 0.36, 0.25), pow(along, 3.0));
    let haze = mix(day, vec3<f32>(0.052, 0.070, 0.175), gone);
    color = mix(color, haze, clamp(air, 0.0, 0.80));
    // What the cloud puts before it is as thick here as everywhere.
    let milk = clamp((far - scene.fog_params.x) / max(scene.fog_params.y, 0.01), 0.0, 1.0);
    color = mix(color, scene.fog_color.rgb, milk * smoothstep(300.0, 60.0, scene.fog_params.y));
    return vec4<f32>(color, 1.0);
}
"#;

/// The heaps of cloud over the summit, before the car is in them. Uniform 0 = (how much there is of
/// them, seconds, how far the evening has gone).
const HEAP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let n = normalize(in.world_normal);
    let sun = normalize(vec3<f32>(-0.66, 0.24, 0.751));
    let p = in.world_pos * 0.11;
    let fluff = noise2(p.xy + p.z * vec2<f32>(0.7, 0.3)) * 0.55 + noise2(p.zy * 2.3 + p.x) * 0.3 + noise2(p.xz * 5.1 + p.y * 2.0) * 0.15;
    let lit = clamp(dot(n, sun) * 0.6 + 0.42 + (fluff - 0.5) * 0.5, 0.0, 1.0);
        let gone = model.custom[0].z;
    let color = mix(mix(vec3<f32>(0.34, 0.33, 0.46), vec3<f32>(0.105, 0.115, 0.215), gone), mix(vec3<f32>(1.15, 0.78, 0.52), vec3<f32>(0.46, 0.27, 0.33), gone), lit);
    let edge = max(dot(n, view), 0.0);
    let alpha = smoothstep(0.22, 1.0, edge + (fluff - 0.5) * 1.3) * smoothstep(3.0, 26.0, far) * model.custom[0].x;
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0) * 0.9);
}
"#;

/// The top of the cloud. It lies round the car wherever that is, and its swells stay where they are.
/// Uniform 0 = (the middle of it, how much of the night has come), 1 = (towards the last light, how
/// bright the night is), 2 = (the light of the car and of the lantern: where, how strong), 3 to 6 = two
/// more lamps, where and how strong and then their colour, 7 = how much moonlight there is on its crests.
pub(super) const TOP_WGSL: &str = r#"
fn swell(p: vec2<f32>) -> f32 {
    return 5.4 * noise2(p / 41.0) + 3.0 * noise2(p / 17.0 + 7.0) + 1.3 * noise2(p / 6.5 + 3.0);
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let mid = model.custom[0].xyz;
    let at = mid.xz + v.pos.xz;
    let h = swell(at);
    let e = max(0.6, length(v.pos.xz) * 0.03);
    let slope = vec2<f32>(swell(at + vec2<f32>(e, 0.0)) - h, swell(at + vec2<f32>(0.0, e)) - h) / e;
    return shown(vec3<f32>(at.x, mid.y - 9.7 + h, at.y), vec3<f32>(-slope.x, 1.0, -slope.y), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let night = model.custom[0].w;
    let p = in.world_pos.xz;
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let view = (scene.camera_pos.xyz - in.world_pos) / max(far, 0.01);
    let fine = clamp(1.0 - far / 120.0, 0.0, 1.0);
    let wool = noise2(p * 0.42) * 0.55 + noise2(p * 1.1 + 4.0) * 0.3 * fine + noise2(p * 2.9) * 0.15 * fine;
    let gx = noise2(p * 0.42 + vec2<f32>(0.2, 0.0)) - noise2(p * 0.42 - vec2<f32>(0.2, 0.0));
    let gz = noise2(p * 0.42 + vec2<f32>(0.0, 0.2)) - noise2(p * 0.42 - vec2<f32>(0.0, 0.2));
    let n = normalize(normalize(in.world_normal) - vec3<f32>(gx, 0.0, gz) * 0.9 * fine);
    let last = normalize(model.custom[1].xyz);
    let rim = clamp(dot(n, last) * 0.75 + 0.30, 0.0, 1.0);
    let deep = smoothstep(-9.0, -1.5, in.world_pos.y - model.custom[0].y);
    var dusk = mix(vec3<f32>(0.060, 0.050, 0.120), vec3<f32>(0.205, 0.145, 0.255), deep * (0.55 + 0.6 * wool));
    dusk += vec3<f32>(0.95, 0.40, 0.26) * rim * rim * (0.45 + 0.8 * wool) * 0.85;
    // Seen along, against the light, it glows.
    dusk += vec3<f32>(0.75, 0.28, 0.16) * pow(max(dot(-view, last), 0.0), 5.0) * 0.5;
    var dark = mix(vec3<f32>(0.006, 0.007, 0.018), vec3<f32>(0.026, 0.027, 0.060), deep * (0.5 + 0.7 * wool));
    // Near by it has hollows and heads, and the lamps up here are somewhere behind it.
    let close = 1.0 - smoothstep(24.0, 95.0, far);
    dark *= mix(1.0, 0.45 + 1.5 * smoothstep(0.30, 0.78, wool) * deep, close);
    dark += vec3<f32>(0.10, 0.04, 0.05) * rim * rim * (0.25 + 0.45 * close * wool);
    // The moon is low behind the crests: they shine along their edges, and their wool a little.
    let moon = normalize(vec3<f32>(last.x, 0.42, last.z));
    let along = pow(1.0 - clamp(dot(n, view), 0.0, 1.0), 3.0);
    let silver = clamp(dot(n, moon) * 1.2 - 0.1, 0.0, 1.0) * deep * (0.25 + 0.9 * wool);
    dark += vec3<f32>(0.30, 0.38, 0.62) * model.custom[7].x * (silver * silver * 0.10 + along * silver * 0.42);
    var color = mix(dusk, dark * model.custom[1].w, 1.0 - (1.0 - night) * (1.0 - night));
    // Lamplight falls out of the windows on what is near.
    let lamp = model.custom[2];
    let off = lamp.xyz - in.world_pos;
    color += vec3<f32>(1.0, 0.56, 0.24) * lamp.w * (0.5 + 0.6 * wool) * clamp(dot(n, normalize(off)) * 0.6 + 0.4, 0.0, 1.0) / (1.0 + dot(off, off) * 0.09);
        for (var k = 3; k < 7; k += 2) {
        let glow = model.custom[k];
        let to = glow.xyz - in.world_pos;
        color += model.custom[k + 1].rgb * glow.w * (0.35 + 0.9 * wool) * clamp(dot(n, normalize(to + vec3<f32>(0.0, 0.01, 0.0))) * 0.6 + 0.4, 0.0, 1.0) / (30.0 + dot(to, to)) * 0.10;
    }
    // Far out it goes over into the sky.
    let west = dot(normalize(-view.xz + vec2<f32>(1e-4, 0.0)), normalize(last.xz)) * 0.5 + 0.5;
    let left = (1.0 - night) * (1.0 - night);
    let edge = (vec3<f32>(0.150, 0.085, 0.215) + vec3<f32>(0.62, 0.20, 0.20) * pow(west, 1.6) * 0.58 + vec3<f32>(1.30, 0.52, 0.17) * pow(west, 4.0) * 0.80) * left
        + (vec3<f32>(0.020, 0.016, 0.050) + vec3<f32>(0.10, 0.035, 0.045) * pow(west, 3.0)) * (1.0 - left) * model.custom[1].w;
    color = mix(color, edge, smoothstep(70.0, 430.0, far) * 0.94);
    return vec4<f32>(color, 1.0);
}
"#;

/// How far the top of the cloud reaches.
const REACH: f32 = 560.0;

/// A round sheet, close-meshed in the middle.
pub(super) fn sheet() -> MeshData {
    const RINGS: u16 = 74;
    const ROUND: u16 = 100;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let k = f32::from(ring) / f32::from(RINGS);
        let r = REACH * (0.12 * k + 0.88 * k * k * k);
        for turn in 0..=ROUND {
            // The last corner is the first again, to the bit: the night shows through the finest crack.
            let a = f32::from(turn % ROUND) / f32::from(ROUND) * std::f32::consts::TAU;
            mesh.vertices.push(Vertex::new(
                [a.cos() * r, 0.0, a.sin() * r],
                [0.0, 1.0, 0.0],
                [k, 0.0],
            ));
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

/// Heaps of cloud round the line where it goes up into them.
fn heaps() -> MeshData {
    let rail = line::middle();
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    const RINGS: u16 = 14;
    const ROUND: u16 = 26;
    for heap in 0..34_u32 {
        let roll = |k: u32| hash1(heap, 700 + k);
        let s = 345.0 + 130.0 * roll(1);
        let radius = 9.0 + 15.0 * roll(2);
        let aside = (roll(3) - 0.5) * 120.0;
        let (_, right, _) = rail.level_frame(s);
        // None hangs in the way before the car is among them.
        let over = 6.0 + 20.0 * roll(4) + if aside.abs() < radius { 9.0 } else { 0.0 };
        let at = rail.position(s) + right * aside + Vec3::Y * (over - 6.0);
        let base = mesh.vertices.len() as u16;
        for ring in 0..=RINGS {
            let polar = f32::from(ring) / f32::from(RINGS) * std::f32::consts::PI;
            for turn in 0..=ROUND {
                let a = f32::from(turn) / f32::from(ROUND) * std::f32::consts::TAU;
                let n = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
                // Lumps on it, the same wherever one starts to go round.
                let lump = |size: f32| {
                    let q = n * size + Vec3::splat(heap as f32 * 3.7);
                    noise(q.x + q.y * 0.6, q.z - q.y * 0.8, 720)
                };
                let r = radius * (0.62 + 0.55 * lump(1.6) + 0.28 * lump(3.9));
                let p = at + n * r * Vec3::new(1.25, 0.72, 1.25);
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), [0.0, 0.0]));
            }
        }
        let across = ROUND + 1;
        for ring in 0..RINGS {
            for turn in 0..ROUND {
                let a = base + ring * across + turn;
                let (b, c, d) = (a + 1, a + across, a + across + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

/// How much of the haze of the valley is under the car.
fn high(ride: f32) -> f32 {
    smooth(17.0, 33.0, ride)
}

/// What the light of the hour is, between two or three hours of it.
fn between(hours: [[f32; 3]; 3], dusk: f32, night: f32) -> [f32; 3] {
    let [a, b, c] = hours.map(Vec3::from);
    a.lerp(b, dusk).lerp(c, night).to_array()
}

/// The sky, its light and the cloud.
pub(super) struct Sky {
    dome: Vec<NodeId>,
    heaps: NodeId,
    top: NodeId,
    lanterns: NodeId,
    /// Everything of the hill.
    hill: Vec<NodeId>,
    /// The woods on the hills round it, which stand nearer here than on any other ride.
    woods: Vec<NodeId>,
    /// Where each of the paper lanterns is before it has risen.
    paper: Vec<Vec3>,
}

/// Where the car is for one picture, and when.
#[derive(Clone, Copy, Debug)]
pub(super) struct Now {
    /// Seconds of the ride, and of the scene.
    pub ride: f32,
    pub time: f32,
    /// Metres from the start, the middle of the car on the rails, and the way it goes.
    pub s: f32,
    pub at: Vec3,
    pub way: Vec3,
}

impl Sky {
    /// Takes over the sky of `scene`, which holds the hill and nothing else yet.
    pub(super) fn new(scene: &mut Scene) -> Self {
        let named = |scene: &Scene, node: NodeId| {
            (scene.graph().node(node)).is_some_and(|node| node.name == "sky-dome")
        };
        let all: Vec<NodeId> = (scene.meshes().iter().map(|mesh| mesh.node))
            .chain(scene.instanced_meshes().iter().map(|mesh| mesh.node))
            .collect();
        let (dome, mut hill): (Vec<_>, Vec<_>) = all.into_iter().partition(|node| named(scene, *node));
        // On the other rides the hills round the site are far off, and a picture of crowns from above does for them.
        let far: Vec<(NodeId, Geometry)> = (scene.meshes().iter())
            .filter(|mesh| (scene.graph().node(mesh.node)).is_some_and(|node| node.name == "canopy-hills"))
            .map(|mesh| (mesh.node, mesh.geometry.clone()))
            .collect();
        let mut woods = Vec::new();
        for (node, shape) in far {
            scene.set_visible(node, false);
            hill.retain(|other| *other != node);
            let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WOODS_WGSL}"));
            woods.push(scene.add(
                Mesh::from_shader(shape, shader)
                    .with_name("late-woods")
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false),
            ));
        }
        for node in &dome {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.wgsl = format!("{COMMON_WGSL}{DOME_WGSL}").into();
            }
        }
        let unseen = |mesh: Mesh, name: &str| {
            mesh.with_name(name)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false)
        };
        let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{HEAP_WGSL}"))
            .transparent()
            .with_depth_write(false);
        let heaps = scene.add(unseen(
            Mesh::from_shader(Geometry::custom(heaps()), shader),
            "late-heaps",
        ));
        let shader = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{TOP_WGSL}"))
            .with_double_sided(true);
        let top = scene.add(unseen(
            Mesh::from_shader(Geometry::custom(sheet()), shader),
            "late-cloud",
        ));
        let paper = paper();
        let glow = StandardMaterial::from_hex(0xffb45c).with_emissive(2.6);
        let lanterns = scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(lantern()), glow, paper.len())
                .with_name("late-lanterns")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        Self {
            dome,
            heaps,
            top,
            lanterns,
            hill,
            woods,
            paper,
        }
    }

    /// How far into the cloud it is.
    pub(super) fn cloud(ride: f32) -> f32 {
        along(&CLOUD, ride)
    }

    /// How much of the evening has gone, and of the dusk.
    pub(super) fn hours(ride: f32) -> (f32, f32) {
        (along(&DUSK, ride), along(&NIGHT, ride))
    }

    /// Makes it as late as it is.
    pub(super) fn show(&self, scene: &mut Scene, now: &Now) {
        let (ride, time) = (now.ride, now.time);
        let (dusk, night) = Self::hours(ride);
        let cloud = along(&CLOUD, ride);
        let late = along(&LATE, ride);
        for node in &self.dome {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = now.at;
            }
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[4] = [cloud, dusk, night, time];
                shader.uniforms[5] = [now.s, late, high(ride), 0.0];
                shader.uniforms[6] = [evening::gone(ride), 0.0, 0.0, 0.0];
            }
        }
        let below = ride < GONE;
        for node in &self.hill {
            scene.set_visible(*node, below && passage::opens(ride));
        }
        for node in &self.woods {
            scene.set_visible(*node, below && passage::opens(ride));
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = GOLDEN.sun_dir.extend(evening::gone(ride)).to_array();
            }
        }
        scene.set_visible(self.heaps, (17.0..GONE).contains(&ride));
        if let Some(shader) = scene.shader_mut(self.heaps) {
            shader.uniforms[0] = [smooth(17.0, 24.0, ride), time, evening::gone(ride), 0.0];
        }
        scene.set_visible(self.top, !below);
        let sun = GOLDEN.sun_dir;
        if let Some(shader) = scene.shader_mut(self.top) {
            shader.uniforms[0] = now.at.extend(night).to_array();
            shader.uniforms[1] = sun.with_y(0.10).normalize().extend(late).to_array();
            let lamps = 0.05 + 0.10 * night;
            shader.uniforms[2] = (now.at + Vec3::Y * 1.5).extend(lamps).to_array();
            shader.uniforms[7][0] = night;
        }
        self.light(scene, &GOLDEN, ride, (dusk, night, cloud, late));
        self.rise(scene, now, below);
    }

    /// Lets what stands beside the line colour the cloud under it.
    pub(super) fn lit_by(&self, scene: &mut Scene, lamps: [(Vec3, f32, Vec3); 2]) {
        if let Some(shader) = scene.shader_mut(self.top) {
            for (k, (at, bright, colour)) in lamps.into_iter().enumerate() {
                shader.uniforms[3 + 2 * k] = at.extend(bright).to_array();
                shader.uniforms[4 + 2 * k] = colour.extend(0.0).to_array();
            }
        }
    }

    /// The sun, the sky and the fog.
    fn light(
        &self,
        scene: &mut Scene,
        hour: &Hour,
        ride: f32,
        (dusk, night, cloud, late): (f32, f32, f32, f32),
    ) {
        let gone = evening::gone(ride);
        let inside = passage::inside(ride);
        let toward = |from: [f32; 3], to: [f32; 3], k: f32| {
            Vec3::from(from).lerp(Vec3::from(to), k).to_array()
        };
        let red = smooth(0.0, 0.6, gone);
        let sun = toward(tint(hour.sun_color, 1.0), [1.0, 0.30, 0.11], red);
        // What the whale leaves of it while she is before the windows.
        let past = 1.0 - 0.80 * covers(ride);
        let light = &mut scene.directional_light;
        light.color = between([sun, [1.0, 0.42, 0.30], [0.42, 0.50, 1.0]], dusk, night);
        // Milk has no shadows.
        let set = 1.0 - 0.97 * smooth(0.30, 0.88, gone);
        let full =
            hour.sun_intensity * set * (1.0 - dusk) + 1.5 * dusk * (1.0 - night) + 0.16 * night;
        light.intensity = full * (1.0 - 0.94 * cloud * (1.0 - 0.6 * dusk)) * past;
        let low = hour.sun_dir.y * (1.0 - 0.72 * smooth(0.0, 0.85, gone));
        let height = low * (1.0 - dusk) + 0.13 * dusk + 0.5 * night;
        light.direction = hour.sun_dir.with_y(height).normalize();
        if let Some(sky) = &mut scene.hemisphere_light {
            let above = toward(tint(hour.hemisphere.0, 1.0), [0.095, 0.165, 0.47], gone);
            let below = toward(tint(hour.hemisphere.1, 1.0), [0.040, 0.046, 0.085], gone);
            sky.sky_color = between([above, [0.40, 0.26, 0.52], [0.10, 0.12, 0.30]], dusk, night);
            sky.ground_color =
                between([below, [0.42, 0.20, 0.24], [0.07, 0.06, 0.13]], dusk, night);
            sky.intensity =
                hour.hemisphere.2 * (1.0 + 1.1 * cloud) * (1.0 - night * (1.0 - 0.8 * late)) * past;
        }
        scene.environment_intensity = hour.environment
            * (1.0 - 0.60 * gone * (1.0 - dusk))
            * (1.0 - 0.62 * dusk)
            * (1.0 - 0.72 * night)
            * (1.0 - 0.3 * night * (1.0 - late))
            * past;
        if let Some(fog) = &mut scene.fog {
            // From high up the valley lies in the evening, and the woods beyond it are its colour.
            let high = high(ride) * (1.0 - dusk);
            let day = Vec3::from(tint(hour.haze, 1.0)).lerp(Vec3::new(0.46, 0.28, 0.235), high);
            let day = day.lerp(Vec3::new(0.050, 0.072, 0.190), gone);
            let clear = between(
                [day.to_array(), [0.21, 0.12, 0.23], [0.016, 0.014, 0.040]],
                dusk,
                night,
            );
            let milk = Vec3::from(MILK).lerp(Vec3::new(0.215, 0.225, 0.345), gone);
            let milk = milk.lerp(Vec3::new(0.46, 0.27, 0.36), dusk);
            fog.color = Vec3::from(clear).lerp(milk, cloud).to_array();
            // The far end of the car stays clear in it.
            let (near, far) = (
                hour.fog.0 + (45.0 - hour.fog.0) * high,
                hour.fog.1 + (330.0 - hour.fog.1) * high,
            );
            fog.near = near + (9.0 - near) * cloud.sqrt();
            fog.far = far * (24.0 / far).powf(cloud.sqrt());
            // Down the train the same car goes over into the haze of its own lamps.
            let haze = (Drawn::at(ride, 0.0).count / 3.0).min(1.0);
            // As that goes back it is the haze of the night, out of which Terminus comes.
            let lamplit = Vec3::new(0.088, 0.054, 0.031);
            let lamplit = lamplit.lerp(Vec3::new(0.017, 0.014, 0.040), smooth(89.5, 92.0, ride));
            fog.color = Vec3::from(fog.color).lerp(lamplit, haze).to_array();
            fog.near += (11.0 - fog.near) * haze;
            fog.far *= (50.0 / fog.far).powf(haze);
            fog.color = (Vec3::from(fog.color).lerp(Vec3::from(NIGHT_AIR), inside)).to_array();
        }
        // In the tunnel it is still the night of the depot.
        scene.directional_light.intensity *= 1.0 - inside;
        if let Some(sky) = &mut scene.hemisphere_light {
            let toward = |from: [f32; 3], to: Vec3| Vec3::from(from).lerp(to, inside).to_array();
            sky.sky_color = toward(sky.sky_color, Vec3::new(0.30, 0.26, 0.62));
            sky.ground_color = toward(sky.ground_color, Vec3::new(0.26, 0.14, 0.24));
            // What the lamps do not light is all but dark while they are out.
            sky.intensity *= (1.0 - 0.72 * inside) * (0.12 + 0.88 * night::lamps(ride));
        }
        scene.environment_intensity *= (1.0 - 0.80 * inside) * (0.30 + 0.70 * night::lamps(ride));
    }

    /// Lets the paper lanterns rise out of the cloud, on both sides of the line.
    fn rise(&self, scene: &mut Scene, now: &Now, below: bool) {
        // Not before the whale has gone by: one of them stood over somebody's shoulders like a flame.
        let lit = smooth(54.0, 58.5, now.ride);
        let there = !below && lit > 0.0 && now.ride < 93.0;
        scene.set_visible(self.lanterns, there);
        if !there {
            return;
        }
        let gone = 1.0 - along(&LATE, now.ride);
        if let Some(mesh) = scene.instanced_mesh_mut(self.lanterns) {
            mesh.refit_matrices(|index, matrix| {
                let Some(from) = self.paper.get(index) else {
                    return;
                };
                let whim = index as f32 * 2.4;
                let up = (now.ride - 41.0) * (0.35 + 0.2 * (whim.sin() * 0.5 + 0.5));
                let sway = Vec3::new(
                    (now.time * 0.31 + whim).sin(),
                    0.0,
                    (now.time * 0.27 + whim).cos(),
                );
                let size =
                    lit * (1.0 - gone * 1.8).max(0.0) * (0.85 + 0.3 * (whim * 1.7).sin().abs());
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size.max(1e-3)),
                    Quat::from_rotation_y(whim + now.time * 0.1),
                    *from + Vec3::Y * up + sway * 0.35,
                );
            });
        }
    }
}

/// Where the paper lanterns come from: along the top of the cloud, none of them near the glass.
fn paper() -> Vec<Vec3> {
    let rail = line::middle();
    (0..54_u32)
        .map(|k| {
            let roll = |salt: u32| hash1(k, 800 + salt);
            let s = 430.0 + 420.0 * (k as f32 + roll(1)) / 54.0;
            let side = if k % 3 == 0 { 1.0 } else { -1.0 };
            // Far enough off that none looks like a flame on somebody's shoulders.
            let aside = side * (17.0 + 44.0 * roll(2) * roll(2));
            let (_, right, _) = rail.level_frame(s);
            rail.position(s) + right * aside + Vec3::Y * (-5.0 + 7.0 * roll(3))
        })
        .collect()
}

/// A bag of paper over a small flame, 60 cm high.
fn lantern() -> MeshData {
    const ROUND: u16 = 12;
    let rings = [
        (0.15_f32, 0.0_f32),
        (0.20, 0.16),
        (0.23, 0.36),
        (0.20, 0.52),
        (0.10, 0.60),
        (0.0, 0.62),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (ring, (r, y)) in rings.iter().enumerate() {
        for turn in 0..=ROUND {
            let a = f32::from(turn) / f32::from(ROUND) * std::f32::consts::TAU;
            let n = Vec3::new(a.cos(), if ring > 3 { 1.0 } else { 0.0 }, a.sin()).normalize();
            mesh.vertices.push(Vertex::new(
                [a.cos() * r, *y, a.sin() * r],
                n.to_array(),
                [f32::from(turn) / f32::from(ROUND), *y],
            ));
        }
    }
    let across = ROUND + 1;
    for ring in 0..rings.len() as u16 - 1 {
        for turn in 0..ROUND {
            let a = ring * across + turn;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}
