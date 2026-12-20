//! The sheeting round the building site: daylight through it, the lamps strung up inside, and the
//! shadow of something on its way past.

use std::f32::consts::PI;

use relic::prelude::*;

use super::site::BAY;
use super::stretch::Stretch;
use crate::links::meshkit::Batch;

/// The sheeting across the stretch, from one foot to the other: to the right and up, metres.
const TENT: [(f32, f32); 8] = [
    (-2.75, -1.6),
    (-2.75, 2.0),
    (-2.55, 2.45),
    (-2.1, 2.72),
    (2.1, 2.72),
    (2.55, 2.45),
    (2.75, 2.0),
    (2.75, -1.6),
];
/// The light of the day outside, as it comes through.
pub(super) const DAY: [f32; 4] = [0.86, 0.94, 0.84, 0.0];

/// The shadow on the sheeting: a whale from above, between the sheets and the sun. `q` = metres
/// along the stretch and across the sheeting from its middle; how dark it is there.
pub(super) const SHADOW_WGSL: &str = r#"
fn limb(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, ra: f32, rb: f32) -> f32 {
    let t = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0);
    return length(p - mix(a, b, t)) - mix(ra, rb, t * t);
}
fn passing(q: vec2<f32>) -> f32 {
    let t = scene.time.x;
    let on = dot(scene.camera_pos.xyz - model.custom[1].xyz, model.custom[2].xyz);
    // It comes from behind the rider's left shoulder, over him, keeps ahead of him for a while,
    // and is gone.
    let ahead = -7.0 + 14.6 * smoothstep(-5.0, 9.5, on) + 13.0 * smoothstep(17.0, 29.0, on);
    let heart = vec2<f32>(on + ahead, -3.6 + 3.2 * smoothstep(-1.0, 10.0, on) + 1.6 * smoothstep(13.0, 26.0, on));
    let way = normalize(vec2<f32>(1.0, 0.16 * (1.0 - smoothstep(2.0, 24.0, on))));
    const SIZE = 0.56;
    var p = vec2<f32>(dot(q - heart, way), dot(q - heart, vec2<f32>(-way.y, way.x))) / SIZE;
    // The beat of the tail shortens and lengthens it a little, seen from here.
    let beat = sin(t * 1.9 + p.x * 0.45);
    p.y += 0.16 * sin(p.x * 0.34 - t * 0.8);
    let u = clamp((7.6 - p.x) / 14.6, 0.0, 1.0);
    let wide = 1.50 * pow(smoothstep(-0.02, 0.30, u), 0.55) * pow(1.0 - smoothstep(0.30, 1.04, u), 0.85) + 0.13;
    var d = max(abs(p.y) - wide, max(p.x - 7.5, -7.4 - p.x));
    d = min(d, length(vec2<f32>(max(p.x - 6.6, 0.0) * 1.1, p.y)) - 0.95 + step(p.x, 6.5) * 9.0);
    let m = vec2<f32>(p.x, abs(p.y));
    let row = 0.35 * sin(t * 0.9 + sign(p.y) * 0.5);
    d = min(d, limb(m, vec2<f32>(2.9, 1.0), vec2<f32>(1.3 + row, 3.0), 0.52, 0.40));
    d = min(d, limb(m, vec2<f32>(1.3 + row, 3.0), vec2<f32>(-0.7 + row * 1.6, 4.5), 0.40, 0.10));
    let flick = 0.35 * beat;
    d = min(d, limb(m, vec2<f32>(-6.6, 0.0), vec2<f32>(-7.6 + flick, 1.35), 0.42, 0.34));
    d = min(d, limb(m, vec2<f32>(-7.6 + flick, 1.35), vec2<f32>(-8.5 + flick, 2.35), 0.34, 0.06));
    // It swims a way off, so that its edge is soft.
    return smoothstep(0.30, -0.26, d);
}
"#;

/// The lamps strung along the scaffold: the first, metres between them, and where they hang, to
/// the right and up. [`TENT_LIGHT_WGSL`] knows them too.
pub(super) const STRING: [f32; 4] = [1.7, 2.4, 1.36, 2.10];

/// The light inside: day through the sheets on both sides and overhead, dimmed where the shadow
/// is, darker towards the ground; and the lamps of [`STRING`].
pub(super) const TENT_LIGHT_WGSL: &str = r#"
const WARM = vec3<f32>(1.0, 0.66, 0.30);
fn string_light(q: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = 1.7 + 2.4 * clamp(floor((q.x - 1.7) / 2.4 + 0.5), 0.0, floor((model.custom[2].w - 2.4) / 2.4));
    let way = vec3<f32>(s, 1.36, 2.10) - q;
    let far = dot(way, way);
    return WARM * max(dot(d, way / sqrt(far)) * 0.8 + 0.2, 0.0) * 0.62 / (far + 0.16);
}
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let u = model.custom[3].xyz;
    let a = model.custom[2].xyz;
    let q = at - model.custom[1].xyz;
    let side = dot(d, cross(a, u));
    let up = dot(d, u);
    let sky = 0.14 + 0.62 * smoothstep(-0.55, 0.85, up) + 0.30 * side * side;
    let over = passing(vec2<f32>(dot(q, a), dot(q, cross(a, u)) * 0.9));
    let here = vec3<f32>(dot(q, a), dot(q, cross(a, u)), dot(q, u));
    let lamps = string_light(here, vec3<f32>(dot(d, a), side, up));
    return model.custom[4].rgb * sky * (1.0 - 0.45 * over) + lamps;
}
"#;

/// Reinforced polythene with the day behind it. `uv` = metres along the stretch and across the
/// sheeting from its middle, plus 100 across for the ends, which no shadow reaches. Texture 0 =
/// its folds and the net in it.
pub(super) const SHEET_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let end = step(50.0, in.uv.y);
    let q = vec2<f32>(in.uv.x, in.uv.y - 100.0 * end);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let folds = textureSample(tex0, tex_sampler, q / vec2<f32>(3.1, 3.1)).r;
    let wide = textureSample(tex0, tex_sampler, q.yx / vec2<f32>(7.3, 8.9) + 0.37).r;
    // The sun is high on the left, behind cloud of its own.
    let sun = exp(-pow((q.y + 2.6) / 2.6, 2.0)) * (1.0 - end);
    let drift = noise2(vec2<f32>(q.x * 0.35 + scene.time.x * 0.12, q.y * 0.5));
    var day = 0.50 + 0.52 * sun + 0.12 * drift + 0.16 * end;
    // Towards the ground there is something standing outside.
    day *= mix(1.0, 0.42, smoothstep(3.6, 5.9, abs(q.y)) * (1.0 - end));
    day *= 0.48 + 0.72 * folds + 0.34 * wide;
    // Two sheets lap at every pole, taped; a batten holds them.
    let lap = abs(fract(q.x / 4.8 + 0.5) - 0.5) * 4.8;
    day *= 1.0 - 0.34 * smoothstep(0.17, 0.155, lap) * (1.0 - end);
    let tape = smoothstep(0.030, 0.026, abs(lap - 0.16)) * (1.0 - end);
    // Old paste and plaster thrown on it from inside.
    let splash = smoothstep(0.66, 0.90, noise2(q * vec2<f32>(5.1, 2.2)) * 0.5 + noise2(q * vec2<f32>(21.0, 9.0)) * 0.5);
    day *= 1.0 - 0.22 * splash;
    let dark = passing(q) * (1.0 - end);
    var color = model.custom[4].rgb * day * mix(vec3<f32>(1.0), vec3<f32>(0.19, 0.215, 0.225), dark);
    color = mix(color, vec3<f32>(0.20, 0.19, 0.15) * (0.4 + day), tape * 0.8);
    // Its folds shine where they lean the right way.
    let gloss = pow(max(dot(n, to_eye), 0.0), 3.0) * smoothstep(0.60, 0.85, folds) * 0.07;
    color += gloss * model.custom[4].rgb;
    // The lamps stand against it.
    let o = in.world_pos - model.custom[1].xyz;
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    let right = cross(a, u);
    let at = vec3<f32>(dot(o, a), dot(o, right), dot(o, u));
    let facing = vec3<f32>(dot(n, a), dot(n, right), dot(n, u));
    color += string_light(at, facing) * (0.55 + 0.5 * folds);
    return vec4<f32>(color, 1.0);
}
"#;

/// The sheeting: round the stretch, hanging in a little between the poles, and across both ends
/// with the tube going through.
pub(super) fn sheeting(stretch: &Stretch) -> Vec<MeshData> {
    let mut batch = Batch::new();
    // The line across, close enough together to hang in curves.
    let mut line: Vec<(Vec2, f32)> = Vec::new();
    let mut gone = 0.0;
    for pair in TENT.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let pieces = ((b - a).length() / 0.30).ceil() as u32;
        for i in 0..pieces {
            line.push((a.lerp(b, i as f32 / pieces as f32), gone));
            gone += (b - a).length() / pieces as f32;
        }
    }
    line.push((Vec2::from(TENT[TENT.len() - 1]), gone));
    let middle = gone * 0.5;
    let steps = (stretch.length / 0.24).ceil() as u32;
    let count = line.len();
    let point = |i: u32, j: usize| {
        let s = stretch.length * i as f32 / steps as f32;
        let (p, v) = line[j];
        let ends = (v / gone * PI).sin();
        // Blown out between the poles, and it has slipped here and there.
        let belly = (s / BAY * PI).sin().abs() * 0.11
            + 0.035 * (s * 2.9 + v * 1.7).sin()
            + 0.020 * (v * 5.1 - s * 4.3).sin();
        let out = (p - Vec2::new(0.0, 0.4)).normalize_or(Vec2::Y);
        let p = p + out * (belly * ends + 0.04);
        (stretch.at(s, p.x, p.y), [s, v - middle])
    };
    for i in 0..steps {
        for j in 0..count - 1 {
            let quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| point(i, j));
            let p = quad.map(|q| q.0);
            let heart = stretch.at(0.0, 0.0, 0.4)
                + stretch.along * (p[0] - stretch.origin).dot(stretch.along);
            batch.quad(
                p,
                quad.map(|q| q.1),
                (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(heart - p[0]),
            );
        }
    }
    for s in [0.04, stretch.length - 0.04] {
        for j in 0..count - 1 {
            let edge = |j: usize| {
                let p = line[j].0 * 1.04;
                let inner = p.normalize_or(Vec2::Y) * 0.90;
                [inner, p].map(|p| (stretch.at(s, p.x, p.y), [p.x * 1.3 + s, p.y * 1.3 + 100.0]))
            };
            let ([a, b], [d, c]) = (edge(j), edge(j + 1));
            batch.quad([a.0, b.0, c.0, d.0], [a.1, b.1, c.1, d.1], stretch.along);
        }
    }
    batch.finish()
}
