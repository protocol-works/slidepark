//! Film as the rides of the Cutting Room show it: pictures that the game made of its own rooms, on black
//! film with holes along its edges, and light behind it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::rail::Rail;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zones::deep_sky::looks::unseen;

/// Texture 0 is a sheet of pictures, five across and six down, with a margin round each. A place on a picture is
/// `0.0..=1.0` from its upper left corner, a place on film is from its middle and in shares of its width.
/// `lod` is how blurred it is.
const FILM_WGSL: &str = r#"
fn picture(cell: f32, at: vec2<f32>, lod: f32) -> vec3<f32> {
    let k = i32(cell + 0.5);
    let place = vec2<f32>(f32(k % 5), f32(k / 5));
    // Four by three, in the middle of its part of the sheet.
    let inside = 0.5 + (clamp(at, vec2<f32>(0.004), vec2<f32>(0.996)) - 0.5) * vec2<f32>(400.0 / 409.6, 300.0 / 341.333);
    return textureSampleLevel(tex0, tex_sampler, (place + inside) / vec2<f32>(5.0, 6.0), lod).rgb;
}
fn rounded(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let d = abs(p) - half + r;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
}
// How far a pixel is over the film, as a share of its width, and how blurred a picture `wide` of it is then.
fn blur_of(pixel: f32, wide: f32) -> f32 { return clamp(log2(max(pixel * 400.0 / wide, 1e-4)) - 0.35, 0.0, 7.0); }
const HOLE: vec3<f32> = vec3<f32>(0.62, 0.33, 0.125);
const BASE: vec3<f32> = vec3<f32>(0.022, 0.012, 0.007);
// One picture with the film round it. `q.y` is up; a picture is 0.94 by 0.705, and the holes are over it and
// under it.
fn frame(q: vec2<f32>, cell: f32, pixel: f32, more: f32) -> vec3<f32> {
    let soft = max(pixel, 0.0015);
    var c = BASE;
    let p = vec2<f32>(q.x, -q.y);
    let inside = smoothstep(soft, -soft, rounded(p, vec2<f32>(0.470, 0.3525), 0.045));
    if (inside > 0.0) {
        let lamp = 0.80 + 0.45 * exp(-dot(q, q) * 4.0);
        let seen = picture(cell, vec2<f32>(p.x / 0.94, p.y / 0.705) + 0.5, max(blur_of(pixel, 0.94), more));
        c = mix(c, seen * lamp, inside);
    }
    let along = vec2<f32>((fract(q.x * 8.0) - 0.5) / 8.0, abs(q.y) - 0.408);
    c = mix(c, HOLE, smoothstep(soft, -soft, rounded(along, vec2<f32>(0.030, 0.034), 0.010)) * smoothstep(0.030, 0.004, pixel));
    return c;
}
// The same as a projector has it: one picture over the other, with the holes at the sides. `x` is a share of
// the film's width from its middle, `y` counts pictures, and the middle of one is at a whole number.
const CINE: vec2<f32> = vec2<f32>(0.40, 0.30);
const CINE_PITCH = 0.6643;
fn cine_hole(x: f32, y: f32) -> f32 {
    let p = vec2<f32>(abs(x) - 0.452, (fract(y * 4.0 + 0.5) - 0.5) / 4.0 * CINE_PITCH);
    return rounded(p, vec2<f32>(0.024, 0.030), 0.009);
}
fn cine(x: f32, y: f32, cell: f32, pixel: f32, more: f32) -> vec3<f32> {
    let q = vec2<f32>(x, (y - floor(y + 0.5)) * CINE_PITCH);
    let soft = max(pixel, 0.0012);
    let inside = smoothstep(soft, -soft, rounded(q, CINE, 0.030));
    if (inside <= 0.0) { return BASE; }
    let lamp = 0.82 + 0.40 * exp(-dot(q, q) * 6.0);
    let seen = picture(cell, vec2<f32>(q.x, -q.y) / (2.0 * CINE) + 0.5, max(blur_of(pixel, 0.80), more));
    return mix(BASE, seen * lamp, inside);
}
"#;

/// The plain way to put a mesh where its node is.
pub const PLACED_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let at = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    return shown(at, (model.normal_mat * vec4<f32>(unpacked(v.normal_oct), 0.0)).xyz, v.uv);
}
"#;

/// A module with all that a shader of film needs, and `own` after it.
pub fn module(own: &[&str]) -> String {
    [MODULE_WGSL, COMMON_WGSL, FILM_WGSL]
        .into_iter()
        .chain(own.iter().copied())
        .collect()
}

/// `uv` = (strips round the wall, metres from where the film begins or ends). Uniform 0 = (seconds, how far
/// in it reaches, how bright, how much of it there is).
///
/// Nothing on it may flicker for whoever slides past, a metre away at five metres a second: its pictures are so
/// long that no more than three go by in a second, and close by neither the bars between them nor the holes
/// stand out.
const LINING_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    // Two strips of film run along it, one at either side, each a little against the other.
    let strip = floor(in.uv.x);
    let x = in.uv.x - strip - 0.5;
    let y = in.uv.y / PICTURE + (1.0 - 2.0 * strip) * how.x * 0.05 + strip * 0.37;
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y) / PICTURE * CINE_PITCH);
    let cell = floor(hash21(vec2<f32>(floor(y + 0.5), strip + 3.0)) * 25.99);
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let near = smoothstep(2.0, 0.95, far);
    var c = cine(x, y, cell, min(pixel, 0.2), 0.0);
    let wide = smoothstep(0.004, -0.004, abs(x) - CINE.x);
    let run = picture(cell, vec2<f32>(x, -(y - floor(y + 0.5)) * CINE_PITCH) / (2.0 * CINE) + 0.5, 3.5);
    c = mix(c, run, near * wide);
    let edge = smoothstep(0.004, -0.004, abs(abs(x) - 0.452) - 0.024);
    c = mix(c, HOLE, mix(smoothstep(0.003, -0.003, cine_hole(x, y)), 0.36 * edge, max(near, smoothstep(0.02, 0.05, pixel))));
    let much = pow(clamp(1.0 - in.uv.y / how.y, 0.0, 1.0), 1.7);
    return vec4<f32>(c * how.z * (0.35 + 0.9 * much) * mix(1.0, 0.5, smoothstep(2.4, 0.9, far)), smoothstep(0.0, 0.35, much) * how.w);
}
"#;

/// How many strips of film go round the inside of a tube, and how far that is from its middle.
const STRIPS: f32 = 2.0;
const BORE: f32 = 0.828;

/// Lines the closed tube round `rail` with film from `from` metres on, `way` forward or back along the ride,
/// as far as `reach` metres in: pictures on its walls, as in the slide that leaves the Cutting Room, that thin
/// out further in.
pub fn add_lining(
    scene: &mut Scene,
    rail: &Rail,
    sheet: TextureId,
    from: f32,
    way: f32,
    reach: f32,
) -> NodeId {
    // How long a picture with its bar is, metres.
    let picture = format!("const PICTURE = {:.4};\n", 0.6643 * TAU * BORE / STRIPS);
    let mut parts = Parts::new();
    for piece in 0..2 {
        parts.sheet(40, 18, |u, v| {
            let off = reach * (piece as f32 + v) / 2.0;
            let s = from + way * off;
            let (_, right, up) = rail.frame(s);
            let a = (u * 2.0 - 1.0) * PI;
            let at = rail.position(s) + (right * a.sin() - up * a.cos()) * BORE;
            (at, [u * STRIPS, off])
        });
    }
    let look = ShaderMaterial::new(module(&[&picture, LINING_WGSL]))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_texture(0, sheet)
        .with_uniform(0, [0.0, reach, 1.0, 1.0]);
    scene.add(unseen(Geometry::custom(parts.mesh()), look, "film-lining"))
}

/// Shows it at `time`, so `much` of it, so `bright`.
pub fn show_lining(scene: &mut Scene, node: NodeId, time: f32, much: f32, bright: f32) {
    scene.set_visible(node, much > 0.01);
    if let Some(shader) = scene.shader_mut(node) {
        shader.uniforms[0][0] = time;
        shader.uniforms[0][2] = bright;
        shader.uniforms[0][3] = 0.94 * much;
    }
}
