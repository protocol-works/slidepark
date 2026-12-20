//! The end of the way round that leads back: whoever was not in the office has come out by its
//! open door with wet feet, and gone on ahead along the ceiling. Their steps fall as one looks.

use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::stretch::{PLACE_WGSL, Stretch, THROUGH_THE_WALL_WGSL};
use super::{DOWN_WGSL, LEAD, aloft, beyond, inside, put_down};
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;

/// Metres from one step to the next, and how far to the side of the middle each foot comes down.
const STRIDE: f32 = 0.74;
const APART: f32 = 0.105;
/// Where the first one is, past the middle of the door, and the last, past the end of the course.
const FIRST: f32 = 1.5;
const LAST: f32 = 0.4;
/// Half the square a foot is drawn in: along it, and across.
const HALF: Vec2 = Vec2::new(0.185, 0.095);
/// How many drops fall from each.
const DROPS: u32 = 3;

/// When a foot comes down, for a place on it: so many metres ahead of the rider.
const STEP_WGSL: &str = r#"
fn down(far: f32) -> f32 { return smoothstep(5.10, 4.90, far); }
"#;

/// A wet foot. `uv` = metres on from its middle, and to its outer side.
const PRINT_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    return shown(brought_down(v.pos), unpacked(v.normal_oct), v.uv);
}
fn blob(p: vec2<f32>, at: vec2<f32>, half: vec2<f32>) -> f32 {
    let q = (p - at) / half;
    return (length(q) - 1.0) * min(half.x, half.y);
}
fn melted(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}
// Metres to the edge of a foot, less than nothing inside it.
fn foot(p: vec2<f32>) -> f32 {
    var d = blob(p, vec2<f32>(-0.092, 0.002), vec2<f32>(0.034, 0.028));
    d = melted(d, blob(p, vec2<f32>(-0.028, 0.017), vec2<f32>(0.068, 0.0180)), 0.022);
    d = melted(d, blob(p, vec2<f32>(0.052, 0.000), vec2<f32>(0.036, 0.043)), 0.030);
    d = min(d, blob(p, vec2<f32>(0.112, -0.031), vec2<f32>(0.0165, 0.0135)));
    d = min(d, blob(p, vec2<f32>(0.113, -0.008), vec2<f32>(0.0115, 0.0090)));
    d = min(d, blob(p, vec2<f32>(0.107, 0.011), vec2<f32>(0.0105, 0.0082)));
    d = min(d, blob(p, vec2<f32>(0.098, 0.027), vec2<f32>(0.0095, 0.0075)));
    return min(d, blob(p, vec2<f32>(0.085, 0.041), vec2<f32>(0.0088, 0.0070)));
}
// How thick the water stands there, in metres: a film with a round edge, drawn into beads.
fn film(p: vec2<f32>, own: vec2<f32>, t: f32) -> f32 {
    let ragged = (noise2(p * 70.0 + own) - 0.5) * 0.006 + (noise2(p * 210.0 + own) - 0.5) * 0.0025;
    let d = foot(p / 1.12) * 1.12 + ragged;
    var h = 0.0016 * sqrt(smoothstep(0.0, 0.010, -d));
    h += 0.0007 * noise2(p * 60.0 + own) * smoothstep(0.0, 0.006, -d);
    // What flew off it.
    let grid = p * 46.0 + own;
    let cell = floor(grid);
    let bead = length(fract(grid) - 0.5 - 0.5 * (hash22(cell) - 0.5)) - 0.05 - 0.17 * hash21(cell + 9.0);
    let near = step(0.83 + 2.0 * max(d - 0.02, 0.0) * 6.0, hash21(cell + 2.0)) * step(0.006, d);
    return h + near * 0.0016 * sqrt(smoothstep(0.0, 0.14, -bead));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let there = down(far + 0.5 * in.uv.x);
    let own = floor(in.world_pos.xz * 1.7);
    let h = film(in.uv, own, t);
    if (h <= 0.00002 || there <= 0.0) { discard; }
    let e = 0.0012;
    let slope = vec2<f32>(film(in.uv + vec2<f32>(e, 0.0), own, t) - h, film(in.uv + vec2<f32>(0.0, e), own, t) - h) / e;
    let n0 = normalize(in.world_normal);
    // On along the slide, and across it.
    let a = normalize(model.custom[2].xyz - n0 * dot(model.custom[2].xyz, n0));
    let b = cross(a, n0);
    let n = normalize(n0 - a * slope.x * 1.6 - b * slope.y * 1.6);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let thick = clamp(h / 0.0022, 0.0, 1.0);
    // Wet plastic is darker and deeper in colour; the round edge bends the light of the lamps.
    let lip = length(slope);
    let r = reflect(-v, n);
    let edge = 0.03 + 0.97 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let glint = pow(max(dot(r, normalize(vec3<f32>(0.25, 0.15, 0.1) - n0 * 0.2 + a * 0.9)), 0.0), 34.0);
    let lit = model.custom[4].rgb;
    let wet = vec3<f32>(0.046, 0.027, 0.002) * lit;
    let mirrored = vec3<f32>(0.42, 0.33, 0.085) * lit * (0.35 + 0.9 * smoothstep(-0.4, 0.9, dot(r, -n0)));
    let color = mix(wet, mirrored, clamp(edge + 0.12 * smoothstep(0.1, 0.5, lip), 0.0, 1.0)) + lit * glint * (0.35 + 1.4 * smoothstep(0.05, 0.5, lip));
    let cover = clamp(0.66 * smoothstep(0.0, 0.25, thick) + 0.22 * smoothstep(0.15, 0.6, lip) + glint, 0.0, 0.95);
    return vec4<f32>(color, cover * there);
}
"#;

/// Drops that let go of them. `uv` = the corner of its square, the normal = its own numbers,
/// and it hangs where it is.
const DROP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let from_there = brought_down(v.pos);
    let own = fract(unpacked(v.normal_oct) * 13.7);
    let long = 1.3 + 1.6 * own.x;
    let f = fract(t / long + own.y) * long;
    // It swells for a while, and then falls a metre and a half.
    let fall = max(f - long + 0.55, 0.0);
    let there = down(distance(from_there, scene.camera_pos.xyz) + 0.25);
    let at = from_there - vec3<f32>(0.0, 0.004 + 4.9 * fall * fall, 0.0);
    let see = normalize(scene.camera_pos.xyz - at);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see));
    let size = 0.0050 * smoothstep(0.0, long - 0.55, f) * there;
    return shown(at + x * v.uv.x * size + vec3<f32>(0.0, 1.0, 0.0) * v.uv.y * size * (1.25 + 3.5 * fall), see, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r > 1.0) { discard; }
    // It shows the slide upside down: dark on top, and the lamp at its foot.
    let lit = model.custom[4].rgb;
    let turned = smoothstep(0.7, -0.8, in.uv.y);
    let spark = smoothstep(0.34, 0.10, length(in.uv - vec2<f32>(0.25, 0.42)));
    let color = lit * (vec3<f32>(0.30, 0.22, 0.04) * (0.25 + 1.5 * turned) + 1.4 * spark);
    return vec4<f32>(color, clamp(0.45 + 0.45 * smoothstep(0.55, 1.0, r) + spark, 0.0, 1.0));
}
"#;

/// Where the feet come down along `rail`, whose last door is `door` metres along it: metres along
/// it, and which foot, as the side of the middle it is on for one who walks up there.
fn steps(rail: &Rail, door: f32) -> Vec<(f32, f32)> {
    let last = rail.length() + LAST;
    let many = ((last - door - FIRST) / STRIDE).floor();
    let mut all: Vec<(f32, f32)> = (0..=many as u32)
        .map(|k| {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let stray = (hash1(k, 91) - 0.5) * 0.07;
            (last - (many - k as f32) * STRIDE + stray, side)
        })
        .collect();
    // There they stand, both feet beside each other.
    if let Some(&(s, side)) = all.last() {
        all.push((s + 0.02, -side));
    }
    all
}

/// Leaves them on the ceiling of the slide along `rail` from its last door on.
pub(in crate::links::under::returns) fn leave(scene: &mut Scene, rail: &Rail, door: f32) {
    let (mut prints, mut drops) = (Batch::new(), Batch::new());
    for (k, (s, side)) in steps(rail, door).into_iter().enumerate() {
        let k = k as u32;
        // Straight on, with the toes out a little.
        let turn = side * (0.07 + 0.10 * hash1(k, 92));
        let middle = side * (APART + 0.03 * (hash1(k, 93) - 0.5));
        // The right hand of one who stands up there.
        let spot = |on: f32, out: f32| {
            let (c, n) = (turn.cos(), turn.sin());
            let (at, across) = (
                s + on * c - out * n * side,
                middle + (out * c * side + on * n),
            );
            let (p, along, up) = beyond(rail, at);
            let r = inside(rail, at);
            let phi = across / r;
            // To the left of the rider, who is the other way up.
            let left = up.cross(along);
            let out = up * phi.cos() + left * phi.sin();
            (p + out * r, -out)
        };
        const CUTS: (u32, u32) = (6, 4);
        let corner = |i: u32, j: u32| {
            let on = (2.0 * i as f32 / CUTS.0 as f32 - 1.0) * HALF.x;
            let out = (2.0 * j as f32 / CUTS.1 as f32 - 1.0) * HALF.y;
            let (p, n) = spot(on, out);
            (p, [on, out], n)
        };
        for j in 0..CUTS.1 {
            for i in 0..CUTS.0 {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| corner(i, j));
                prints.quad_n(c.map(|c| c.0), c.map(|c| c.1), c.map(|c| c.2), c[0].2);
            }
        }
        for d in 0..DROPS {
            let own = |n: u32| hash1(k * DROPS + d, n);
            let (p, _) = spot((own(94) - 0.6) * 0.2, (own(95) - 0.5) * 0.06);
            let numbers = Vec3::new(own(96) - 0.5, own(97) - 0.5, own(98) - 0.5);
            let numbers = numbers.normalize_or(Vec3::X);
            let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]];
            drops.quad_n([p; 4], corners, [numbers; 4], numbers);
        }
    }
    let place = Stretch::about(rail, rail.length());
    for (batch, text, name) in [
        (prints, PRINT_WGSL, "ceiling-feet"),
        (drops, DROP_WGSL, "ceiling-feet-drops"),
    ] {
        let text = format!(
            "{BINDINGS_WGSL}{COMMON_WGSL}{PLACE_WGSL}{THROUGH_THE_WALL_WGSL}{DOWN_WGSL}{STEP_WGSL}{text}"
        );
        let material = (place.tell(ShaderMaterial::new(text)))
            .with_uniform(4, [0.95, 1.0, 0.72, 0.0])
            .with_double_sided(true)
            .with_depth_write(false)
            .transparent();
        for mesh in batch.finish() {
            put_down(scene, aloft(mesh), material.clone(), name);
        }
    }
}

const _: () = assert!(
    LAST + HALF.x < LEAD,
    "all of them are behind the rider when the hall comes"
);
