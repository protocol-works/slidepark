//! How loose water is lit: by the lamps nearest to it, as bright as they are at the moment, and by
//! the cold light that is in the water overhead. Every shader that draws water in the air starts
//! with [`head`], and [`light`] tells it where the lamps are.

use relic::prelude::*;

use super::fx::HEAD_WGSL;
use super::hall::OCULUS;

/// The first of the four uniforms the lamps are in.
const SLOT: usize = 12;
const LAMPS: usize = 4;
/// What a burning lamp throws on loose water, against its own strength in the room.
pub(super) const LAMP: f32 = 2.2;

/// Uniforms: 1 = the light in the water; 12 to 15 = the nearest lamps, (where, how bright).
const WET_WGSL: &str = r#"
const WARM: vec3<f32> = vec3<f32>(1.0, 0.56, 0.27);
// The light in the water: it comes down the shaft, and is gone a few bays on.
fn cold(p: vec3<f32>) -> vec3<f32> {
    let d = p.xz - vec2<f32>(0.0, SHAFT);
    return model.custom[1].rgb * (0.12 + 0.88 / (1.0 + 0.15 * dot(d, d)));
}
// What the lamps throw on something at `p` that faces `n`. Water scatters, so it wraps round.
fn lit(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = 0.0;
    for (var k = 0; k < 4; k++) {
        let l = model.custom[12 + k];
        let d = l.xyz - p;
        let far = length(d) + 1e-3;
        sum += l.w * (0.5 + 0.5 * dot(d / far, n)) / (0.35 + far * far);
    }
    return WARM * sum;
}
// The hall as a wet thing at `p` mirrors it: the cold light overhead, warm stone below, the lamps
// and the brick that glares round them.
fn around(p: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    var seen = mix(vec3<f32>(0.04, 0.028, 0.019), cold(p) * 0.36, smoothstep(-0.2, 0.9, way.y));
    for (var k = 0; k < 4; k++) {
        let l = model.custom[12 + k];
        let d = l.xyz - p;
        let far = length(d) + 1e-3;
        let at = dot(way, d / far);
        let wide = min(0.17 / far, 0.6);
        let glass = smoothstep(1.0 - 1.6 * wide * wide, 1.0 - 0.3 * wide * wide, at);
        let glare = pow(max(at, 0.0), 18.0) / (1.0 + 0.12 * far * far);
        seen += WARM * l.w * (1.5 * glass + 0.22 * glare);
    }
    return seen;
}
fn mirrored(n: vec3<f32>, see: vec3<f32>) -> f32 {
    return 0.03 + 0.97 * pow(1.0 - clamp(dot(n, see), 0.0, 1.0), 5.0);
}
// Clear water with `light` in it: it hides what is behind it as far as it shines, and by as much
// as it `bends` it away.
fn clear(light: vec3<f32>, bends: f32) -> vec4<f32> {
    let body = clamp(1.15 * max(light.r, max(light.g, light.b)) + bends, 0.02, 0.96);
    return vec4<f32>(light / body, body);
}
"#;

/// What every shader for water in the air starts with.
pub(super) fn head() -> String {
    let shaft = format!("{:.3}", OCULUS.y);
    format!("{HEAD_WGSL}{}", WET_WGSL.replace("SHAFT", &shaft))
}

/// Tells the water `node` at `at` which of `lamps` (where, how bright) are nearest to it.
pub(super) fn light(scene: &mut Scene, node: NodeId, at: Vec3, lamps: &[[f32; 4]]) {
    let Some(shader) = scene.shader_mut(node) else {
        return;
    };
    let far = |l: &[f32; 4]| Vec3::new(l[0], l[1], l[2]).distance_squared(at);
    let mut near = [[0.0; 4]; LAMPS];
    let mut reach = [f32::MAX; LAMPS];
    for lamp in lamps.iter().filter(|l| l[3] > 0.01) {
        let mut lamp = *lamp;
        let mut away = far(&lamp);
        for k in 0..LAMPS {
            if away < reach[k] {
                std::mem::swap(&mut away, &mut reach[k]);
                std::mem::swap(&mut lamp, &mut near[k]);
            }
        }
    }
    shader.uniforms[SLOT..SLOT + LAMPS].copy_from_slice(&near);
}
