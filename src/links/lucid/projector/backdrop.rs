//! What is far behind all of it: film again, as wide as houses, far out of focus, with light in the smoke
//! between it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::film::{PLACED_WGSL, Stock, module};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// How far away it is, in metres.
const FAR: f32 = 135.0;

/// `uv` = (round, up), in radians. Uniform 0 = (seconds, how bright).
const FAR_WGSL: &str = r#"
fn band(uv: vec2<f32>, slant: f32, wide: f32, seed: f32, t: f32) -> vec4<f32> {
    let c = cos(slant);
    let s = sin(slant);
    let p = vec2<f32>(uv.x * c + uv.y * s, uv.y * c - uv.x * s) / wide;
    let j = floor(p.x);
    let h = hash21(vec2<f32>(j, seed));
    if (h > 0.62) { return vec4<f32>(0.0); }
    let x = (fract(p.x) - 0.5) * 1.22;
    let y = p.y * 1.22 / CINE_PITCH + t * (h - 0.31) * 0.12;
    let cell = floor(hash21(vec2<f32>(floor(y + 0.5), j + seed)) * 25.99);
    let there = smoothstep(0.52, 0.46, abs(x));
    // Out of focus: the holes are only a glimmer, and the pictures are colours.
    let hole = smoothstep(0.034, -0.030, cine_hole(x, y));
    return vec4<f32>(cine(x, y, cell, 0.02, 4.2) * 0.9 + vec3<f32>(0.40, 0.24, 0.11) * hole, there);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let t = how.x;
    // Two layers of it, the nearer one larger and darker.
    let a = band(in.uv, 0.42, 0.34, 3.0, t);
    let b = band(in.uv, -0.75, 0.56, 8.0, t);
    let smoke = noise2(in.uv * vec2<f32>(2.2, 3.1) + vec2<f32>(t * 0.02, 0.0)) * 0.6 + noise2(in.uv * vec2<f32>(5.1, 6.7) - vec2<f32>(t * 0.03, 1.0)) * 0.4;
    var c = vec3<f32>(0.004, 0.003, 0.004) + vec3<f32>(0.018, 0.010, 0.006) * smoke * smoke;
    c = mix(c, a.rgb * 0.038 + c * 0.5, a.a);
    c = mix(c, b.rgb * 0.062 + c * 0.25, b.a);
    // The poles of it are not to be looked at.
    c *= smoothstep(1.45, 0.75, abs(in.uv.y)) * (0.35 + 0.95 * smoke) * how.y;
    return vec4<f32>(c, 1.0);
}
"#;

/// Hangs it round `middle`.
pub fn add(scene: &mut Scene, middle: Vec3, sheet: TextureId) -> NodeId {
    let mut shell = Parts::new();
    shell.sheet(72, 36, |u, v| {
        // A whole number of strips go round it, near enough: the seam is behind the wall of film.
        let (a, b) = ((u - 0.5) * TAU, (v - 0.5) * PI * 0.98);
        let out = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
        (middle + out * FAR, [a, b])
    });
    let look = ShaderMaterial::new(module(Stock::Amber, &[PLACED_WGSL, FAR_WGSL]))
        .with_double_sided(true)
        .with_texture(0, sheet)
        .with_uniform(0, [0.0, 1.0, 0.0, 0.0]);
    scene.add(unseen(Geometry::custom(shell.mesh()), look, "film-far"))
}

pub fn show(scene: &mut Scene, node: NodeId, time: f32, bright: f32) {
    if let Some(shader) = scene.shader_mut(node) {
        shader.uniforms[0] = [time, bright, 0.0, 0.0];
    }
}
