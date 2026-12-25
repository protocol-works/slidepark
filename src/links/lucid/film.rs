//! Film as the rides of the Cutting Room show it: pictures that the game made of its own rooms, on black
//! film with holes along its edges, and light behind it.

mod stock;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

pub use stock::{CELLS, Film, Stock};

use super::super::meshkit::smooth;
use super::super::rail::Rail;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zones::deep_sky::looks::unseen;

/// Textures 0 to 2 are sheets of pictures, five across and six down, with a margin round each; the cells of the second
/// go on where those of the first end. A place on a picture is
/// `0.0..=1.0` from its upper left corner, a place on film is from its middle and in shares of its width.
/// `lod` is how blurred it is.
const FILM_WGSL: &str = r#"
fn picture(cell: f32, at: vec2<f32>, lod: f32) -> vec3<f32> {
    let all = i32(cell + 0.5);
    let k = all % CELLS;
    let place = vec2<f32>(f32(k % 5), f32(k / 5));
    // Four by three, in the middle of its part of the sheet.
    let inside = 0.5 + (clamp(at, vec2<f32>(0.004), vec2<f32>(0.996)) - 0.5) * vec2<f32>(400.0 / 409.6, 300.0 / 341.333);
    let uv = (place + inside) / vec2<f32>(5.0, 6.0);
    if (all >= 2 * CELLS) { return textureSampleLevel(tex2, tex_sampler, uv, lod).rgb; }
    if (all >= CELLS) { return textureSampleLevel(tex1, tex_sampler, uv, lod).rgb; }
    return textureSampleLevel(tex0, tex_sampler, uv, lod).rgb;
}
// Any picture of a room, by a number from 0 to 1.
fn any_cell(h: f32) -> f32 {
    let k = min(h, 0.9999) * SHEETS;
    return floor(k) * f32(CELLS) + floor(fract(k) * 25.99);
}
fn rounded(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let d = abs(p) - half + r;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
}
// How far a pixel is over the film, as a share of its width, and how blurred a picture `wide` of it is then.
fn blur_of(pixel: f32, wide: f32) -> f32 { return clamp(log2(max(pixel * 400.0 / wide, 1e-4)) - 0.35, 0.0, 7.0); }
fn colour_of(cell: f32) -> vec3<f32> { return COLOURS[i32(cell + 0.5)]; }
// What is on a picture as a lamp behind it shows it: weak and cold as things are now, and with `then` as it was
// on the day in August 1988.
fn day(seen: vec3<f32>, then: f32) -> vec3<f32> {
    let grey = vec3<f32>(dot(seen, vec3<f32>(0.2126, 0.7152, 0.0722)));
    let now = mix(grey, seen, 0.60) * vec3<f32>(0.84, 0.96, 1.20) * 0.55;
    let full = max(mix(grey, seen, 1.25), vec3<f32>(0.0)) * 1.9;
    // What is white on it anyway does not get twice as bright.
    return mix(now, full / (1.0 + 0.35 * grey), then);
}
// One picture with the film round it. `q.y` is up; a picture is 0.94 by 0.705, and the holes are over it and
// under it. `then` is as for `day`.
fn frame(q: vec2<f32>, cell: f32, pixel: f32, more: f32, then: f32) -> vec3<f32> {
    let soft = max(pixel, 0.0015);
    var c = BASE;
    let p = vec2<f32>(q.x, -q.y);
    let inside = smoothstep(soft, -soft, rounded(p, vec2<f32>(0.470, 0.3525), 0.045));
    if (inside > 0.0) {
        let lamp = 0.80 + 0.45 * exp(-dot(q, q) * 4.0);
        let seen = picture(cell, vec2<f32>(p.x / 0.94, p.y / 0.705) + 0.5, max(blur_of(pixel, 0.94), more));
        c = mix(c, day(seen, then) * lamp, inside);
    }
    // The lamp shines through its holes too: hardly now, and then in the colour of the picture.
    let hole = mix(HOLE, colour_of(cell) * 1.5, then);
    let along = vec2<f32>((fract(q.x * 8.0) - 0.5) / 8.0, abs(q.y) - 0.408);
    c = mix(c, hole, smoothstep(soft, -soft, rounded(along, vec2<f32>(0.030, 0.034), 0.010)) * smoothstep(0.030, 0.004, pixel));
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
pub fn module(stock: Stock, own: &[&str]) -> String {
    let consts = stock::consts();
    [MODULE_WGSL, COMMON_WGSL, stock.wgsl(), &consts, FILM_WGSL]
        .into_iter()
        .chain(own.iter().copied())
        .collect()
}

/// `uv` = (strips round the wall, metres from where the film begins or ends). Uniform 0 = (seconds, how far
/// in it reaches, how bright, how much of it there is).
///
/// Nothing on it may flicker for whoever slides past, a metre away at five metres a second: its pictures are so
/// long that no more than three go by in a second, and neither the holes nor, close by, the bars between them
/// stand out: six holes go by in the time of one picture, so that they are a band of light but for far ahead. And
/// close by a picture is drawn out along the way, as the eye draws out whatever goes past it: each is only its
/// colours across the film, and goes over into the next.
const LINING_WGSL: &str = r#"
fn drawn_out(x: f32, y: f32, strip: f32) -> vec3<f32> {
    let i = floor(y);
    let across = x / (2.0 * CINE.x) + 0.5;
    let a = any_cell(hash21(vec2<f32>(i, strip + 3.0)));
    let b = any_cell(hash21(vec2<f32>(i + 1.0, strip + 3.0)));
    var one = vec3<f32>(0.0);
    var next = vec3<f32>(0.0);
    for (var k = 0; k < 4; k++) {
        let at = vec2<f32>(across, 0.2 + 0.2 * f32(k));
        one += 0.25 * picture(a, at, 2.0);
        next += 0.25 * picture(b, at, 2.0);
    }
    return mix(one, next, smoothstep(0.1, 0.9, y - i));
}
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
    let cell = any_cell(hash21(vec2<f32>(floor(y + 0.5), strip + 3.0)));
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let near = smoothstep(3.6, 1.4, far);
    // Where it goes over into what is drawn out it is blurred first, or one would be a ghost in the other.
    var c = cine(x, y, cell, min(pixel, 0.2), 5.0 * smoothstep(5.0, 3.0, far));
    let wide = smoothstep(0.004, -0.004, abs(x) - CINE.x);
    c = mix(c, drawn_out(x, y, strip), near * wide);
    let edge = smoothstep(0.004, -0.004, abs(abs(x) - 0.452) - 0.024);
    c = mix(c, HOLE, mix(smoothstep(0.003, -0.003, cine_hole(x, y)), 0.36 * edge, smoothstep(9.0, 6.0, far)));
    // Whole for two thirds of the way.
    let much = smoothstep(how.y, how.y * 0.667, in.uv.y);
    return vec4<f32>(c * how.z * (0.35 + 0.9 * much) * mix(1.0, 0.36, smoothstep(2.6, 0.9, far)), smoothstep(0.0, 0.35, much) * how.w);
}
"#;

/// How many strips of film go round the inside of a tube, and how far that is from its middle.
const STRIPS: f32 = 2.0;
const BORE: f32 = 0.828;
/// And further in than so many metres: it hides the rings of the joints, and goes into the narrower tube at the
/// end of a ride.
const NARROW: (f32, f32) = (0.772, 1.6);

/// Lines the closed tube round `rail` with film from `from` metres on, `way` forward or back along the ride,
/// as far as `reach` metres in: pictures on its walls, as in the slide that leaves the Cutting Room, that thin
/// out over the last third of it.
pub fn add_lining(
    scene: &mut Scene,
    rail: &Rail,
    film: &Film,
    from: f32,
    way: f32,
    reach: f32,
) -> NodeId {
    // How long a picture with its bar is, metres.
    let picture = format!("const PICTURE = {:.4};\n", 0.6643 * TAU * BORE / STRIPS);
    let bore = |off: f32| {
        let (narrow, far) = NARROW;
        narrow + (BORE - narrow) * smooth(far, 0.0, off)
    };
    let mut parts = Parts::new();
    for piece in 0..2 {
        parts.sheet(40, 18, |u, v| {
            let off = reach * (piece as f32 + v) / 2.0;
            let s = from + way * off;
            let (_, right, up) = rail.frame(s);
            let a = (u * 2.0 - 1.0) * PI;
            let at = rail.position(s) + (right * a.sin() - up * a.cos()) * bore(off);
            (at, [u * STRIPS, off])
        });
    }
    let look = film
        .look(&[&picture, LINING_WGSL])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, [0.0, reach, 1.0, 1.0]);
    scene.add(unseen(Geometry::custom(parts.mesh()), look, "film-lining"))
}

/// Shows it at `time`, so `much` of it, so `bright`.
pub fn show_lining(scene: &mut Scene, node: NodeId, time: f32, much: f32, bright: f32) {
    scene.set_visible(node, much > 0.01);
    if let Some(shader) = scene.shader_mut(node) {
        shader.uniforms[0][0] = time;
        shader.uniforms[0][2] = bright;
        shader.uniforms[0][3] = much;
    }
}
