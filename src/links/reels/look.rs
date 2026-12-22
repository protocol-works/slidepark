//! What the shaders of these rides share. All of them work in the axes of the long straight
//! ([`super::line`]), light what they draw themselves, and read their textures outside branches.

use relic::core::FilmPatch;
use relic::prelude::*;

use super::line::Line;
use crate::assets::{TexKind, register};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// The straight's axes, noise and gloss. Uniforms 0 to 2 are its origin and the ways along it and to
/// the right; 3 = (where the rider is along it, a clock of the ride's own, its pace, seconds).
const SHARED_WGSL: &str = r#"
fn turned(v: vec3<f32>) -> vec3<f32> {
    let a = model.custom[1].xyz;
    let r = model.custom[2].xyz;
    return vec3<f32>(dot(v, a), dot(v, cross(r, a)), dot(v, r));
}
fn local(p: vec3<f32>) -> vec3<f32> { return turned(p - model.custom[0].xyz); }
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p.z);
    let f = fract(p.z);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(noise2(p.xy + i * vec2<f32>(37.0, 17.0)), noise2(p.xy + (i + 1.0) * vec2<f32>(37.0, 17.0)), u);
}
fn fbm2(p: vec2<f32>) -> f32 {
    return noise2(p) * 0.55 + noise2(p * 2.17 + 7.3) * 0.28 + noise2(p * 4.61 - 3.1) * 0.17;
}
// The gloss of a light along `l` on a surface of that roughness.
fn gloss(n: vec3<f32>, l: vec3<f32>, v: vec3<f32>, rough: f32) -> f32 {
    let h = normalize(l + v);
    let a = rough * rough;
    let d = max(dot(n, h), 0.0);
    let k = d * d * (a * a - 1.0) + 1.0;
    let f = 0.04 + 0.96 * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    return max(dot(n, l), 0.0) * f * a * a / (3.1416 * k * k) * 0.25 / max(0.25 * (dot(n, v) + dot(n, l)), 0.05);
}
// How far a point is inside a box with round corners, in the units of `half`.
fn slot(p: vec2<f32>, half: vec2<f32>, round: f32) -> f32 {
    let c = abs(p) - half + round;
    return length(max(c, vec2<f32>(0.0))) + min(max(c.x, c.y), 0.0) - round;
}
// A skin that creeps over the tube, or off it: 0 where there is none yet, 1 where all is covered.
fn covers(at: vec3<f32>, spread: f32) -> f32 {
    let p = vec2<f32>(at.x, atan2(at.z, -at.y) * 0.85);
    let q = vec2<f32>(p.x, cos(p.y / 0.85) * 1.7);
    return spread * 1.5 - 0.25 - (fbm2(vec2<f32>(q.x * 1.1, sin(p.y / 0.85) * 1.9 + q.y * 0.7)) - 0.5) * 1.5
        - (noise2(vec2<f32>(q.x * 9.0, sin(p.y / 0.85) * 11.0 + q.y * 3.0)) - 0.5) * 0.18;
}
"#;

/// A shader for something on the straight, from the fragment stage `body`.
pub(super) fn shader(line: &Line, body: &str) -> ShaderMaterial {
    ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHARED_WGSL}{body}"))
        .with_uniform(0, line.origin.extend(0.0).to_array())
        .with_uniform(1, line.along.extend(0.0).to_array())
        .with_uniform(2, line.right.extend(0.0).to_array())
        .with_uniform(3, [-10.0, 0.0, 0.0, 0.0])
}

/// The same for something that stands anywhere else: there are no axes to be read, only the noise.
pub(super) fn loose(body: &str) -> ShaderMaterial {
    ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHARED_WGSL}{body}"))
}

/// Lets a little of 1936 go round the rider: what is near them keeps its colours. It comes and goes
/// with the straight, since the rooms at the ends have patches of their own.
pub(super) fn colours(scene: &mut Scene, line: &Line, x: f32) {
    let ends = x.min(line.length() - x);
    let at = line
        .place()
        .transform_point3(Vec3::new(x + 0.9, line.height(x) - 0.5, 0.0));
    colours_at(scene, at, ends);
}

/// The same around `at`, which is `ends` metres from the nearer end of the open part.
pub(super) fn colours_at(scene: &mut Scene, at: Vec3, ends: f32) {
    let ends = ((ends - 1.0) / 8.0).clamp(0.0, 1.0);
    let ends = ends * ends * (3.0 - 2.0 * ends);
    if let Some(film) = &mut scene.film {
        film.patches[0] = if ends > 0.0 {
            FilmPatch::new(at, 1.05)
                .with_softness(0.75)
                .with_strength(ends)
        } else {
            FilmPatch::NONE
        };
    }
}

/// Tells the shaders of `nodes` where the rider is.
pub(super) fn tell(scene: &mut Scene, nodes: &[NodeId], what: [f32; 4]) {
    for node in nodes {
        if let Some(shader) = scene.shader_mut(*node) {
            shader.uniforms[3] = what;
        }
    }
}

/// A picture of the links' folder, ready for a shader.
pub(super) fn picture(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    file: &str,
    kind: TexKind,
) -> BuildResult<TextureId> {
    let texture = ctx.assets.texture(&format!("links/{file}"), kind)?;
    Ok(register(scene, &texture))
}
