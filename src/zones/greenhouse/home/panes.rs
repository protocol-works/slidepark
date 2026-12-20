//! The glass of the house from the first look on. The panes the house is built with take their dirt
//! from an atlas whose cells differ in tone, which before an even, bright sea makes a chequerboard
//! of the roof. Here every pane keeps its streaks, its cracks and its dirty edges, and loses its
//! tone. Behind the line of the water the glass is wet: a film that tears into runs, beads that
//! stay behind and go dry one by one. The sea has washed it, and it stays so for the visit.

use relic::prelude::*;

use super::super::sun_direction;
use super::brink::{LEVEL, LOW_SUN, WATER_WGSL};
use super::course::{Tide, passes};
use crate::interact::kit;
use crate::sea::COMMON_WGSL;

/// What it is called.
pub const PANES: &str = "washed-panes";
/// And what throws the shadows of it.
pub const SHADOWS: &str = "washed-shadows";
/// The glass the house is built with: clear, and whitewashed or green with the sun behind it and
/// without.
pub const BUILT: [&str; 3] = ["glass-clear", "glass-blind-sun", "glass-blind"];
/// At which heights it is told when the water passes, from the ridge to the sill.
const HEIGHTS: [f32; 8] = [10.3, 9.0, 7.7, 6.4, 5.1, 3.8, 2.5, 1.2];

/// Uniforms: 0 = seconds since the water began to go, how much of the dirt there is, whether the
/// sea is there, 1 and 2 = when the water passes each of `HEIGHTS`, 5 = the level, 6 = the sun.
const PANES_WGSL: &str = r#"
// Seconds since the water left the height `y`.
fn bare(y: f32) -> f32 {
    let x = clamp((10.3 - y) / 1.3, 0.0, 6.999);
    let i = i32(x);
    let a = model.custom[1 + i / 4][i % 4];
    let b = model.custom[1 + (i + 1) / 4][(i + 1) % 4];
    return model.custom[0].x - mix(a, b, x - f32(i));
}
// A drop is a lens: the sky stands in the foot of it and the ground in its top. `q` is the place
// on it from the middle, in its own size.
fn drop_in(q: vec2<f32>, sky: vec3<f32>, sun: vec3<f32>) -> vec4<f32> {
    let r2 = dot(q, q);
    if (r2 > 1.0) { return vec4<f32>(0.0); }
    let up = smoothstep(0.35, -0.75, q.y);
    let rim = smoothstep(0.45, 1.0, r2);
    let spark = smoothstep(0.34, 0.08, length(q - vec2<f32>(0.18, -0.48)));
    let color = mix(vec3<f32>(0.05, 0.05, 0.025), sky * 1.25, up) * (1.0 - 0.45 * rim) + sun * spark;
    return vec4<f32>(color, smoothstep(1.0, 0.72, r2) * (0.55 + 0.35 * rim));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let kind = floor(in.uv.x * 0.5);
    let uv = vec2<f32>(in.uv.x - kind * 2.0, in.uv.y);
    let grime = textureSample(tex0, tex_sampler, uv);
    let wash = textureSample(tex1, tex_sampler, uv);
    let cell = floor(uv * 8.0);
    let tone = textureSampleLevel(tex0, tex_sampler, (cell + 0.5) / 8.0, 7.0).a;
    let p = in.world_pos;
    let eye = scene.camera_pos.xyz;
    let n = normalize(in.world_normal);
    let d = normalize(p - eye);
    let pixel = length(p - eye) * 0.0016;
    let sea = model.custom[0].z;
    let dirt = model.custom[0].y;
    let level = model.custom[5].x;
    let sun = low_sun();
    let under = sea * smoothstep(-0.02, 0.02, level - p.y);
    let age = select(60.0, bare(p.y), sea > 0.0 || model.custom[0].x > 0.0);

    // What sticks to it, less what is the same all over the pane.
    let at = fract(uv * 8.0);
    let rand = min(min(at.x, 1.0 - at.x), min(at.y, 1.0 - at.y));
    let along = select(p.z, p.x, abs(n.z) > 0.7);
    // Down the glass, in metres: round the vault, down the roofs of the aisles, down the walls.
    var down = -p.y;
    if (p.y > 5.2 && abs(n.z) < 0.7) { down = 5.07 * atan2(abs(p.x), p.y - 5.2); }
    else if (abs(n.y) > 0.3) { down = abs(p.x) * 1.09; }
    let edges = smoothstep(0.16, 0.0, rand + 0.10 * (noise2(vec2<f32>(along, p.y) * 9.0) - 0.5));
    let marks = clamp(0.035 + 0.85 * (grime.a - tone) + 0.20 * edges, 0.0, 0.75) * dirt;
    let shine = max(dot(n, sun), 0.0);
    let dry = vec3<f32>(0.40, 0.36, 0.34) + vec3<f32>(1.25, 0.82, 0.42) * shine;
    let drowned = given(max(level - p.y, 0.0) + 0.6, normalize(d + vec3<f32>(0.0, 0.2, 0.0)), 2.5) * 1.6;
    var color = grime.rgb * mix(dry, drowned + 0.02, under);
    var alpha = marks * mix(0.85, 0.50, under);
    if (kind > 0.5) {
        // Whitewash: wet, the light goes through it; dry, it is white again, where the sea has
        // left any.
        let left = smoothstep(0.34, 0.62, wash.g + 0.55 * (noise2(vec2<f32>(along, p.y) * 3.1 + 5.0) - 0.5));
        let dries = smoothstep(2.0, 14.0, age) * (1.0 - under);
        let glow = mix(vec3<f32>(0.34, 0.33, 0.30), vec3<f32>(1.25, 0.87, 0.42), step(kind, 1.5));
        color = wash.rgb * mix(glow, drowned * 1.3 + 0.03, under);
        alpha = (0.05 + left * mix(0.14, 0.72, dries)) * dirt + marks * 0.3;
    }

    let wet = age * (1.0 - under);
    if (wet > 0.0 && wet < 34.0) {
        let sky = evening(normalize(vec3<f32>(d.x, max(abs(d.y), 0.25), d.z)), 4.0);
        let gold = vec3<f32>(3.2, 2.1, 1.0) * (0.12 + shine + 0.8 * max(dot(d, sun), 0.0));
        // Level glass holds its water longer than upright, and nothing runs on it.
        let steep = smoothstep(0.50, 0.88, sqrt(max(1.0 - n.y * n.y, 0.0)));
        // The film: it hangs on for a moment and tears from the top into runs.
        let tear = noise2(vec2<f32>(along * 14.0, down * 0.9)) * 0.75 + noise2(vec2<f32>(along * 41.0, down * 2.1)) * 0.25;
        let hangs = tear - wet * 0.62 + 0.10;
        let film = smoothstep(0.0, 0.12, hangs) * steep;
        let lip = film * smoothstep(0.30, 0.10, hangs);
        let sheen = 0.5 + 0.5 * noise2(vec2<f32>(along * 5.0, down * 1.4 + t * 1.6));
        color = mix(color, sky * (0.55 + 0.5 * sheen) + gold * lip * 0.30, film * 0.7);
        alpha = max(alpha, film * (0.05 + 0.07 * sheen + 0.30 * lip));

        // The runs: each in its own time, winding a little, thick in places.
        let bend = 0.020 * (noise2(vec2<f32>(floor(along * 8.0), down * 2.3)) - 0.5);
        let lane = (along + bend) / 0.085;
        let id = hash22(vec2<f32>(floor(lane), floor(p.x * 0.5) + 7.0));
        let lasts = 1.2 + 11.0 * id.x * id.x;
        let wide = (0.0035 + 0.0065 * id.y) * (1.0 - 0.6 * smoothstep(0.3, 1.0, wet / lasts));
        let side = (fract(lane) - 0.2 - 0.6 * id.y) * 0.085;
        let beads = noise2(vec2<f32>(id.x * 91.0, (down - t * (0.10 + 0.5 * id.y) * exp(-wet * 0.2)) * 7.0));
        let whole = smoothstep(-0.15, 0.15, beads - 0.85 * smoothstep(0.15, 0.95, wet / lasts));
        let thick = wide * (0.7 + 0.9 * beads);
        let on = smoothstep(thick + pixel * 0.6, max(thick - pixel * 0.6, 0.0), abs(side)) * whole * step(id.x, 0.62) * step(wet, lasts) * steep;
        let lit = smoothstep(-1.0, 1.0, side / max(thick, 1e-4) * sign(sun.x * n.z - sun.z * n.x + 0.01));
        let run = mix(vec3<f32>(0.07, 0.07, 0.04), sky * 1.2 + gold * 0.55, lit * lit);
        let fine = min(thick / pixel, 1.0);
        color = mix(color, run, on * fine);
        alpha = max(alpha, on * 0.62 * fine);

        // And beads that stay where they are until they are dry.
        for (var k = 0; k < 2; k++) {
            let size = select(0.034, 0.075, k == 1);
            let g = vec2<f32>(along, down) / size + f32(k) * 17.3;
            let i = floor(g);
            let a = hash22(i);
            let b = hash22(i + 91.7);
            let big = size * (0.10 + 0.17 * a.x) * smoothstep(0.05, 0.6, wet) * sqrt(max(1.0 - wet / (6.0 + 26.0 * b.y), 0.0));
            if (b.x < 0.55 && big > 0.0) {
                let q = (g - i - 0.3 - 0.4 * a) * size / max(big, pixel * 0.5);
                let bead = drop_in(vec2<f32>(q.x, -q.y * 0.86), sky, gold);
                let small = min(big / (pixel * 0.5), 1.0);
                color = mix(color, bead.rgb, bead.a * small);
                alpha = max(alpha, bead.a * small);
            }
        }
    }
    // Small air climbs the outside of the glass under the line.
    let h = level - p.y;
    if (under > 0.0 && h < 0.5 && model.custom[0].x > 0.0) {
        let air = noise2(vec2<f32>(along * 33.0, (h - t * 0.20) * 34.0)) * noise2(vec2<f32>(along * 12.0 + 5.0, (h - t * 0.16) * 13.0));
        let one = smoothstep(0.44, 0.62, air) * smoothstep(0.5, 0.06, h) * min(0.02 / pixel, 1.0);
        color = mix(color, vec3<f32>(0.85, 0.80, 0.55), one);
        alpha = max(alpha, one * 0.45);
    }
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// All the panes that are left in the house, with `sky` for what shows in the drops on them.
pub fn mesh(scene: &Scene, sky: TextureId) -> Option<Mesh> {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    let mut pictures = [None; 2];
    for (kind, name) in BUILT.iter().enumerate() {
        for node in kit::find(scene, name) {
            let Some(own) = scene.meshes().iter().find(|m| m.node == node) else {
                continue;
            };
            let one = own.geometry.to_mesh_data();
            if all.vertices.len() + one.vertices.len() > usize::from(u16::MAX) {
                continue;
            }
            let base = all.vertices.len() as u16;
            all.vertices.extend(one.vertices.iter().map(|v| {
                let mut v = *v;
                v.uv[0] += 2.0 * kind as f32;
                v
            }));
            all.indices.extend(one.indices.iter().map(|i| i + base));
            let picture = &mut pictures[usize::from(kind > 0)];
            *picture = picture.or(own.material.albedo_map);
        }
    }
    let [Some(grime), Some(wash)] = pictures else {
        return None;
    };
    let sun = sun_direction();
    let when = HEIGHTS.map(passes);
    let water = WATER_WGSL.replace("SKY", "tex2");
    let glass = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{water}{PANES_WGSL}"))
        .with_uniform(0, [0.0, 1.0, 0.0, 0.0])
        .with_uniform(1, [when[0], when[1], when[2], when[3]])
        .with_uniform(2, [when[4], when[5], when[6], when[7]])
        .with_uniform(LEVEL, [0.0; 4])
        .with_uniform(LOW_SUN, [sun.x, sun.y, sun.z, 0.0])
        .with_texture(0, grime)
        .with_texture(1, wash)
        .with_texture(2, sky)
        .with_double_sided(true)
        .transparent()
        .with_depth_write(false);
    Some(Mesh::from_shader(Geometry::custom(all), glass).with_name(PANES))
}

/// The shadow of the whitewash, which breaks the low sun into beams: the same panes a little
/// outside the glass with their backs to the house, so that nobody in it sees them.
pub fn shadows(scene: &Scene, dark: StandardMaterial) -> Mesh {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    for name in &BUILT[1..] {
        for node in kit::find(scene, name) {
            let Some(own) = scene.meshes().iter().find(|m| m.node == node) else {
                continue;
            };
            let one = own.geometry.to_mesh_data();
            let base = all.vertices.len() as u16;
            let off = |i: u16| {
                let v = one.vertices[usize::from(i)];
                Vec3::from(v.pos) + Vec3::from(v.normal) * 0.05
            };
            (all.vertices).extend((0..one.vertices.len() as u16).map(|i| {
                let own = one.vertices[usize::from(i)];
                relic::core::Vertex::new(off(i).to_array(), own.normal, own.uv)
            }));
            for [a, b, c] in one.indices.as_chunks::<3>().0.iter().copied() {
                let faces = (off(b) - off(a)).cross(off(c) - off(a));
                let out = faces.dot(Vec3::from(one.vertices[usize::from(a)].normal)) > 0.0;
                let (b, c) = if out { (b, c) } else { (c, b) };
                all.indices.extend([base + a, base + b, base + c]);
            }
        }
    }
    (Mesh::new(Geometry::custom(all), dark).with_name(SHADOWS)).with_reflect_in_mirrors(false)
}

/// Wets the glass up to `tide`, if there is a sea at all, and dries it behind it. `clean` is how it
/// looks through the goggles.
pub fn set_tide(shader: &mut ShaderMaterial, tide: &Tide, sea: bool, clean: bool) {
    let dirt = if clean { 0.45 } else { 1.0 };
    shader.uniforms[0] = [tide.since, dirt, f32::from(u8::from(sea)), 0.0];
    shader.uniforms[LEVEL] = [tide.level, 0.0, tide.late, tide.since];
}
