//! What flies when a length is knocked home between its flanges.

use relic::prelude::*;

use super::super::kit::{Batch, sheet};
use super::{HALF, whole};

/// Cards for the dust, about the middle of a gap: three one before the other at either flange. The
/// whole part of `u` says which, the rest and `v` are metres from the flange, half a metre added.
pub fn puffs() -> MeshData {
    let mut batch = Batch::new();
    for side in [-1.0_f32, 1.0] {
        for n in 0..3 {
            // All of them in front of the flanges, so that none is cut off by one.
            let z = 0.250 - 0.028 * n as f32;
            let id = n as f32 + if side > 0.0 { 3.0 } else { 0.0 };
            let point = |u: f32, v: f32| {
                let (x, y) = ((u - 0.5) * 0.96, (v - 0.5) * 0.96);
                (
                    Vec3::new(side * HALF + x, y - 0.06, z),
                    [id + 0.02 + 0.96 * u, v],
                )
            };
            batch.add(&sheet(1, 1, point), Mat4::IDENTITY);
        }
    }
    whole(batch)
}

/// Dust off the flanges and the wall behind them: thrown out all round as they meet, then it sinks.
///
/// Uniform 0 = (seconds since the knock, where the gap is, -, -).
pub const DUST_WGSL: &str = r#"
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
    let seed = card * 5.3 + model.custom[0].y;
    var p = (vec2<f32>(fract(in.uv.x), in.uv.y) - 0.5) * vec2<f32>(1.0, 0.96);
    p.y -= 0.06;
    // Out fast, then held up by the air, then down.
    let grown = 1.0 - exp(-age * 7.0);
    let sunk = 0.05 * age * age;
    let q = vec2<f32>(p.x, p.y + sunk);
    let r = length(q);
    let a = atan2(q.y, q.x);
    // It comes out of the joint all round, thin along the pipe and wide across it.
    let reach = (0.15 + 0.20 * grown) * (0.75 + 0.5 * noise2(vec2<f32>(a * 1.7 + seed, age * 0.7)));
    let roll = q * (7.0 - 2.4 * grown) - normalize(q + 1e-4) * age * 0.7;
    let cloud = noise2(roll * 1.1 + seed) * 0.55 + noise2(roll * 2.7 - seed + age * 0.4) * 0.30 + noise2(roll * 6.1 + seed * 2.0) * 0.15;
    let body = smoothstep(reach + 0.10, reach - 0.12, r) * smoothstep(0.02, 0.13, r) * smoothstep(0.24 + 0.16 * grown, 0.02, abs(q.x));
    var alpha = body * smoothstep(0.28, 0.78, cloud + 0.16 * (1.0 - grown)) * exp(-age * 1.7) * 0.85;
    // Crumbs of mortar and rust that fall.
    for (var i = 0; i < 14; i++) {
        let k = f32(i) + seed * 3.1;
        let h = hash21(vec2<f32>(k, 1.0));
        let h2 = hash21(vec2<f32>(k, 2.0));
        let start = vec2<f32>((h - 0.5) * 0.05, -0.17 + 0.30 * h2);
        let fast = vec2<f32>((hash21(vec2<f32>(k, 3.0)) - 0.5) * 0.9, 0.5 * h - 0.1);
        let at = start + fast * age - vec2<f32>(0.0, 4.9 * age * age);
        let drop = p - at;
        let long = 0.0016 + 0.0022 * h2;
        let far = length(vec2<f32>(drop.x, drop.y / (1.0 + 2.2 * age)));
        alpha = max(alpha, smoothstep(long * 1.5, long * 0.6, far) * 0.9);
    }
    if (alpha < 0.004) { discard; }
    let light = relic_probe_light(in.world_pos, normalize(vec3<f32>(q.x, 0.6 + q.y, 0.5)));
    return vec4<f32>(vec3<f32>(1.02, 0.92, 0.76) * light * (0.85 + 0.5 * cloud), alpha);
}
"#;
