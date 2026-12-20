//! The end of the ride from the Deep End: the duck is expected. Her young come up the slide to
//! meet her, against the stream, in a line; and one more who is late.

use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::bore::ROUND;
use super::super::stretch::{PLACE_WGSL, Stretch, WALL_LAMPS_WGSL};
use super::super::toys::{FOAM_WGSL, PLASTIC_WGSL, TOY_WGSL, duck, wake};
use super::put_down;
use crate::sea::COMMON_WGSL;

/// How many there are, and how large beside the duck.
const MANY: u32 = 7;
const SIZE: f32 = 0.50;
/// Where the duck stops, in metres before the end of the tiles; where the rider is when the first
/// of them is with her, in metres before that; and how far they come for each metre of the ride.
const STOPS: f32 = 3.2;
const MET: f32 = 5.4;
const PACE: f32 = 0.60;

/// Uniforms: 0 = how wide one is, their size; 5 = the light beyond the tiles, `w` = how far in
/// the sleeve of the hall stands; 6 = where they are expected, their pace, where the rider is when
/// the first is there, and how high its middle is off the wall.
const COMING_WGSL: &str = r#"
// Where each of them ends, on from the duck and round from the bottom, and how far it is behind
// the first when that one is there. The last never makes it.
const PLACES = array<vec3<f32>, 7>(
    vec3<f32>(0.22, -0.36, 0.0), vec3<f32>(0.10, 0.34, 0.46), vec3<f32>(0.52, -0.52, 0.88),
    vec3<f32>(0.46, 0.46, 1.36), vec3<f32>(0.84, -0.40, 1.80), vec3<f32>(1.06, 0.36, 2.28),
    vec3<f32>(1.10, -0.10, 13.6));
struct Pose { at: vec3<f32>, ahead: vec3<f32>, up: vec3<f32>, s: f32 };
fn soft(x: f32) -> f32 {
    return log(1.0 + exp(min(x, 12.0) * 2.5)) / 2.5 + max(x - 12.0, 0.0);
}
fn left(k: i32) -> f32 {
    let on = dot(scene.camera_pos.xyz - model.custom[1].xyz, model.custom[2].xyz);
    let w = model.custom[6];
    return soft(PLACES[k].z + w.y * (w.z - on));
}
fn sway(k: i32, s: f32, to_go: f32) -> f32 {
    let own = hash22(vec2<f32>(f32(k), 3.0));
    let file = 0.40 * sin(s * 0.95 + 1.2) + (own.y - 0.5) * 0.10 + 0.03 * sin(s * 9.0 + own.x * 6.0);
    return mix(PLACES[k].y, file, smoothstep(0.0, 1.5, to_go));
}
// The wall they sit on: the hall's sleeve stands in front of the slide's own.
fn wall(s: f32) -> f32 {
    let joint = model.custom[2].w - model.custom[5].w;
    return model.custom[3].w - 0.055 * smoothstep(joint - 0.12, joint + 0.02, s);
}
fn pose_of(k: i32, behind: f32) -> Pose {
    let t = scene.time.x;
    let own = hash22(vec2<f32>(f32(k), 8.0));
    let to_go = left(k);
    // A swimmer's pace: a stroke and a glide.
    let s = model.custom[6].x + PLACES[k].x + to_go + behind + 0.03 * sin(t * 7.0 + own.x * 6.3) * smoothstep(0.1, 0.8, to_go);
    let r = wall(s) - model.custom[6].w;
    let phi = sway(k, s, to_go);
    let at = spot(s, phi, r);
    let next = spot(s - 0.06, sway(k, s - 0.06, max(to_go - 0.06, 0.0)), r);
    let up = normalize(spot(s, phi, 0.0) - at);
    let way = normalize(next - at);
    return Pose(at, normalize(way - up * dot(way, up)), up, s);
}
// Round the bend that comes after the slide they are not to be seen yet.
fn grown(s: f32) -> f32 {
    let end = model.custom[2].w - model.custom[5].w + 6.6;
    return model.custom[0].y * smoothstep(end + 0.2, end - 0.5, s);
}
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = dot(at - model.custom[1].xyz, model.custom[2].xyz);
    let off = (fract((s + model.custom[1].w) / 6.0) - 0.5) * 6.0;
    let above = 0.5 + 0.5 * dot(d, model.custom[3].xyz);
    let hall = model.custom[5].rgb * (0.20 + (0.07 + 0.93 * exp(-off * off * 0.55)) * (0.34 + 0.46 * above));
    return mix(tiles_at(at, d), hall, smoothstep(model.custom[2].w - 1.4, model.custom[2].w - 0.2, s));
}
"#;

/// The toy of `TOY_WGSL`, `SIZE` as large. `uv.x` = the part's number, and eight for each before.
const SWIMS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> ToyOut {
    let t = scene.time.x;
    let k = i32(v.uv.x + 0.5) / 8;
    let own = hash22(vec2<f32>(f32(k), 5.0));
    let me = pose_of(k, 0.0);
    let hurry = smoothstep(0.1, 0.8, left(k));
    // It waggles as it swims, and nods over the ripples; there, it looks about.
    let angle = mix(0.35 * sin(t * 0.9 + own.x * 6.3), 0.22 * sin(t * (9.0 + 2.0 * own.y) + own.x * 6.3), hurry);
    let nod = mix(0.06, 0.13, hurry) * sin(t * (5.0 + 4.5 * hurry) + own.y * 6.3);
    let c = cos(angle);
    let s = sin(angle);
    let turn = mat3x3<f32>(vec3<f32>(c, 0.0, -s), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(s, 0.0, c));
    let faces = unpacked(v.normal_oct);
    var p = turn * v.pos;
    var n = turn * faces;
    p = vec3<f32>(p.x, p.y - p.z * nod, p.z + p.y * nod) * grown(me.s);
    n = vec3<f32>(n.x, n.y - n.z * nod, n.z + n.y * nod);
    let side = cross(me.ahead, me.up);
    let at = me.at + side * p.x + me.up * (p.y + 0.004 * sin(t * 6.1 + own.x * 6.3)) + me.ahead * p.z;
    let flat = shown(at, side * n.x + me.up * n.y + me.ahead * n.z, v.uv);
    let part = v.uv.x - f32(k * 8);
    return ToyOut(flat.clip_pos, flat.world_pos, flat.world_normal, vec2<f32>(part, v.uv.y), v.pos, faces);
}
"#;

/// The water each pushes aside, as `WAKE_WGSL` has it. `uv.x` = which of them.
const WAKES_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let k = i32(v.uv.x + 0.5);
    let to_go = left(k);
    let me = pose_of(k, 0.0);
    let size = grown(me.s);
    let s = me.s + v.pos.z * size;
    let phi = sway(k, s, to_go) + v.pos.x * size / model.custom[3].w;
    let at = spot(s, phi, wall(s) - 0.016);
    // Nothing is pushed aside by one who sits.
    let goes = mix(0.45, 1.0, smoothstep(0.05, 0.6, to_go));
    return shown(at, normalize(spot(s, phi, 0.0) - at), vec2<f32>(v.pos.x, v.pos.z / goes));
}
"#;

/// Sets them going up the tiles of `stretch`.
pub(in crate::links::under::returns) fn set_off(scene: &mut Scene, stretch: &Stretch) {
    let tiles = WALL_LAMPS_WGSL.replace("fn light_at(", "fn tiles_at(");
    let common = format!("{BINDINGS_WGSL}{COMMON_WGSL}{PLACE_WGSL}{tiles}{COMING_WGSL}");
    let wide = 0.10;
    let end = stretch.length;
    let told = |material: ShaderMaterial| {
        (stretch.tell(material))
            .with_uniform(0, [wide, SIZE, 0.0, 0.0])
            .with_uniform(4, ROUND)
            .with_uniform(5, [0.95, 1.0, 0.72, INTO_THE_SLEEVE])
            .with_uniform(6, [end - STOPS, PACE, end - STOPS - MET, 0.115 * SIZE])
            .with_double_sided(true)
    };
    let many = |one: &MeshData, number: &dyn Fn(u32, f32) -> f32| {
        let mut all = MeshData::new(Vec::new(), Vec::new());
        for k in 0..MANY {
            let base = all.vertices.len() as u16;
            all.vertices.extend(one.vertices.iter().map(|v| {
                let mut v = *v;
                v.uv[0] = number(k, v.uv[0]);
                v
            }));
            all.indices.extend(one.indices.iter().map(|i| base + i));
        }
        all
    };
    let water = told(ShaderMaterial::new(format!(
        "{common}{WAKES_WGSL}{FOAM_WGSL}"
    )))
    .with_depth_write(false)
    .transparent();
    put_down(scene, many(&wake(), &|k, _| k as f32), water, "ducklings");
    let toy = format!("{common}{TOY_WGSL}{SWIMS_WGSL}{PLASTIC_WGSL}");
    let young = many(&duck(), &|k, part| part + 8.0 * k as f32);
    put_down(scene, young, told(ShaderMaterial::new(toy)), "ducklings");
}

/// How far the hall's sleeve reaches into the last section of the tiles, in metres.
const INTO_THE_SLEEVE: f32 = 0.64;
