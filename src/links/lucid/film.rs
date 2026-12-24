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

/// What the film itself is like, and the light in its holes.
#[derive(Clone, Copy, Debug)]
pub enum Stock {
    /// Brown, as old film is, before a warm lamp.
    Amber,
    /// Nearly black, before a cold one.
    Cool,
}

impl Stock {
    fn wgsl(self) -> &'static str {
        match self {
            Self::Amber => {
                "const HOLE: vec3<f32> = vec3<f32>(0.62, 0.33, 0.125);\nconst BASE: vec3<f32> = vec3<f32>(0.022, 0.012, 0.007);\n"
            }
            Self::Cool => {
                "const HOLE: vec3<f32> = vec3<f32>(0.150, 0.160, 0.215);\nconst BASE: vec3<f32> = vec3<f32>(0.010, 0.010, 0.016);\n"
            }
        }
    }
}

/// The colour of the light behind each picture of the sheet, all equally bright: `colours` of
/// `assets/links/late/tools/vortex.py` prints them.
const COLOURS: [[f32; 3]; 30] = [
    [0.93, 0.41, 0.08],
    [0.76, 0.46, 0.15],
    [0.82, 0.44, 0.19],
    [0.84, 0.42, 0.28],
    [0.80, 0.44, 0.18],
    [0.76, 0.44, 0.30],
    [0.79, 0.45, 0.16],
    [0.75, 0.46, 0.21],
    [0.65, 0.49, 0.18],
    [0.53, 0.51, 0.34],
    [0.71, 0.46, 0.29],
    [0.39, 0.54, 0.48],
    [0.67, 0.48, 0.19],
    [0.51, 0.51, 0.33],
    [0.12, 0.59, 0.69],
    [0.22, 0.57, 0.68],
    [0.62, 0.48, 0.37],
    [1.02, 0.38, 0.17],
    [0.52, 0.52, 0.26],
    [0.34, 0.53, 0.68],
    [0.48, 0.51, 0.41],
    [0.68, 0.48, 0.20],
    [0.36, 0.50, 0.95],
    [0.23, 0.34, 1.30],
    [0.14, 0.38, 1.30],
    [0.03, 0.53, 1.30],
    [0.57, 0.50, 0.27],
    [0.51, 0.49, 0.56],
    [1.30, 0.22, 0.04],
    [0.57, 0.49, 0.42],
];

/// A module with all that a shader of film needs, and `own` after it.
pub fn module(stock: Stock, own: &[&str]) -> String {
    let many = COLOURS.len();
    let colours: String = (COLOURS.iter())
        .map(|[r, g, b]| format!("vec3<f32>({r:.2}, {g:.2}, {b:.2}), "))
        .collect();
    let colours = format!(
        "var<private> COLOURS: array<vec3<f32>, {many}> = array<vec3<f32>, {many}>({colours});\n"
    );
    [MODULE_WGSL, COMMON_WGSL, stock.wgsl(), &colours, FILM_WGSL]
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
    let a = floor(hash21(vec2<f32>(i, strip + 3.0)) * 25.99);
    let b = floor(hash21(vec2<f32>(i + 1.0, strip + 3.0)) * 25.99);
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
    let cell = floor(hash21(vec2<f32>(floor(y + 0.5), strip + 3.0)) * 25.99);
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let near = smoothstep(3.6, 1.4, far);
    var c = cine(x, y, cell, min(pixel, 0.2), 0.0);
    let wide = smoothstep(0.004, -0.004, abs(x) - CINE.x);
    c = mix(c, drawn_out(x, y, strip), near * wide);
    let edge = smoothstep(0.004, -0.004, abs(abs(x) - 0.452) - 0.024);
    c = mix(c, HOLE, mix(smoothstep(0.003, -0.003, cine_hole(x, y)), 0.36 * edge, smoothstep(9.0, 6.0, far)));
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
    (sheet, stock): (TextureId, Stock),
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
    let look = ShaderMaterial::new(module(stock, &[&picture, LINING_WGSL]))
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
