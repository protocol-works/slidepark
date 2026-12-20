//! What rides on the sea and comes down with it: first overhead, seen from under, then past the
//! glass, and at last alongside the trough.

use relic::prelude::*;

use super::super::Passage;
use super::super::evening::put;
use super::street;
use crate::links::rail::Rail;
use crate::links::under::returns::toys::{ball, duck, ring};
use crate::links::under::to_cistern::boat::boat;

/// Uniform 7 = where it floats, `w` = how deep it sits; 8 = `(how far it is turned, its own time,
/// how far it leans over, 0)`. The mesh stands on its waterline.
const AFLOAT_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x + model.custom[8].y;
    let a = model.custom[8].x + 0.16 * sin(t * 0.31);
    let lean = vec2<f32>(sin(t * 1.13), cos(t * 0.93)) * 0.075 * model.custom[8].z;
    let n = unpacked(v.normal_oct);
    var p = vec3<f32>(v.pos.x * cos(a) + v.pos.z * sin(a), v.pos.y, -v.pos.x * sin(a) + v.pos.z * cos(a));
    var m = vec3<f32>(n.x * cos(a) + n.z * sin(a), n.y, -n.x * sin(a) + n.z * cos(a));
    p = vec3<f32>(p.x - p.y * lean.x, p.y + p.x * lean.x + p.z * lean.y, p.z - p.y * lean.y);
    m = vec3<f32>(m.x - m.y * lean.x, m.y + m.x * lean.x + m.z * lean.y, m.z - m.y * lean.y);
    let at = vec3<f32>(model.custom[7].x, level() + 0.022 * sin(t * 1.7) - model.custom[7].w, model.custom[7].z);
    return shown(at + p, m, v.uv);
}
"#;

/// Rubber and plastic: `uv.x` = the part's number, `uv.y` = how much light gets into a fold of it.
const TOY_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let part = i32(in.uv.x + 0.5);
    var albedo = vec3<f32>(0.80, 0.48, 0.012);
    if (part == 1) { albedo = vec3<f32>(0.66, 0.115, 0.022); }
    if (part == 2) { albedo = vec3<f32>(0.008); }
    if (part == 3) { albedo = vec3<f32>(0.72, 0.70, 0.62); }
    if (part == 4) { albedo = vec3<f32>(0.56, 0.040, 0.030); }
    if (part == 5) { albedo = vec3<f32>(0.020, 0.16, 0.36); }
    let n = normalize(in.world_normal);
    let at = in.world_pos;
    let to_eye = normalize(scene.camera_pos.xyz - at);
    let r = reflect(-to_eye, n);
    let edge = 0.04 + 0.6 * pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    let over = dry(at.y);
    let shone = mix(depths(r), min(sky(vec3<f32>(r.x, abs(r.y), r.z), 0.05), vec3<f32>(5.0)), over);
    let color = albedo * (light(at, n) + light(at, -n) * 0.22) * in.uv.y + shone * edge;
    return vec4<f32>(seen(color, at), 1.0);
}
"#;

/// Paint or timber. Uniform 5 = its colour, `w` = how much it shines.
const BOAT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    let to_eye = normalize(scene.camera_pos.xyz - at);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    var albedo = textureSample(tex0, tex_sampler, in.uv * 1.3).rgb * model.custom[5].rgb;
    let under = smoothstep(0.03, -0.03, at.y - level());
    albedo = mix(albedo, vec3<f32>(0.20, 0.035, 0.022) * (0.6 + 0.6 * noise2(in.uv * 12.0)), under * step(0.45, model.custom[5].w));
    let r = reflect(-to_eye, n);
    let edge = 0.04 + 0.6 * pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    let shone = mix(depths(r), min(sky(vec3<f32>(r.x, abs(r.y), r.z), 0.08), vec3<f32>(4.0)), dry(at.y));
    return vec4<f32>(seen(albedo * light(at, n) + shone * edge * model.custom[5].w, at), 1.0);
}
"#;

/// Puts them on the water.
pub(super) fn add(scene: &mut Scene, rail: &Rail, line: &Passage, paint: TextureId) {
    let toy = street(line, rail, true, &[AFLOAT_WGSL, TOY_WGSL]).with_double_sided(true);
    let place = |material: &ShaderMaterial, s: f32, aside: f32, deep: f32, own: [f32; 3]| {
        let at = line.at(s, aside, 0.0);
        material
            .clone()
            .with_uniform(7, [at.x, at.y, at.z, deep])
            .with_uniform(8, [own[0], own[1], own[2], 0.0])
    };
    let (duck, ring, ball) = (duck(), ring(), ball(0.19));
    for (k, (mesh, s, aside, deep)) in [
        (&ring, 11.0, 2.3, 0.02),
        (&duck, 18.5, -1.75, 0.02),
        (&ball, 25.0, 1.9, -0.11),
        (&duck, 31.5, 1.6, 0.02),
        (&ring, 39.0, -2.0, 0.02),
        (&duck, 54.0, 3.3, 0.02),
        (&duck, 55.3, 3.9, 0.02),
        (&duck, 56.4, 3.2, 0.02),
        (&duck, 57.8, 3.7, 0.02),
        (&ball, 63.0, -3.4, -0.11),
        (&ring, 71.0, 3.6, 0.02),
        (&duck, 72.0, -3.0, 0.02),
    ]
    .into_iter()
    .enumerate()
    {
        let own = [2.4 * k as f32, 1.7 * k as f32, 1.3];
        let material = place(&toy, s, aside, deep, own);
        put(scene, mesh.clone(), material, "sea-toy");
    }
    let hull = street(line, rail, true, &[AFLOAT_WGSL, BOAT_WGSL])
        .with_texture(0, paint)
        .with_double_sided(true);
    let (outside, inside) = boat();
    for (batch, color, shine) in [(outside, 0xd8dcd2, 0.5), (inside, 0x8a6238, 0.3)] {
        let own = [line.along.x.atan2(line.along.z) + 2.6, 0.4, 0.55];
        let material = place(&hull, 43.0, 3.1, 0.0, own).with_uniform_color_hex(5, color, shine);
        for mesh in batch.finish() {
            put(scene, mesh, material.clone(), "sea-boat");
        }
    }
}
