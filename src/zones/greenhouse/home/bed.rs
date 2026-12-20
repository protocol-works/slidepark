//! The drowned garden: the hillside, its trees and the bushes by the glass as they stand in the
//! last of the water. Each is the real one over again, drawn over it from a little nearer, lost in
//! the water with distance and cut off where the surface is.

use relic::prelude::*;

use super::super::sun_direction;
use super::brink::{LEVEL, LOW_SUN, WATER_WGSL};
use super::course::{Tide, ease};
use crate::interact::kit::{self, Parts};
use crate::sea::{COMMON_WGSL, MODULE_WGSL, Sea};

/// What all of it is called.
pub const DROWNED: &str = "home-drowned";
/// What is drowned, and how far away each is drawn: what stands in front comes last.
const THINGS: [&str; 3] = ["hillside", "trees", "bushes-outside"];

/// Uniforms: 0 = repeats of the picture, whether it is cut out of it, and how thick it grows, 1 =
/// its tint, 5 = the level of the water and how far the evening has come, 6 = the evening sun.
const DROWNED_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let eye = scene.camera_pos.xyz;
    var at = v.pos;
    // What grows leans with the water that leaves.
    let tall = max(at.y, 0.0) * model.custom[0].y;
    let t = scene.time.x;
    at += vec3<f32>(0.05, 0.0, 0.035) * tall * 0.4 * sin(t * 0.9 + at.x * 0.3 + at.z * 0.23);
    var out = shown(eye + (at - eye) * 0.992, unpacked(v.normal_oct), v.uv);
    out.world_pos = at;
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let eye = scene.camera_pos.xyz;
    let h = model.custom[5].x - p.y + 0.05 * (noise2(p.xz * 0.7 + t * 0.3) - 0.5);
    let leaf = textureSample(tex1, tex_sampler, in.uv * model.custom[0].x);
    let cut = mix(1.0, smoothstep(0.25, 0.55, leaf.a), model.custom[0].y);
    if (h <= 0.0 || cut <= 0.0) { discard; }
    let to = p - eye;
    let all = length(to);
    let d = to / max(all, 0.01);
    // It is in the water only from the glass on.
    let wall = vec2<f32>(8.04, 15.04) - sign(d.xz) * eye.xz;
    let flat = wall / max(abs(d.xz), vec2<f32>(1e-4));
    let s = max(all - min(flat.x, flat.y), 0.0);
    let sun = bent_sun();
    var n = normalize(in.world_normal);
    if (dot(n, d) > 0.0) { n = -n; }
    let hit = p.xz + sun.xz / sun.y * h;
    let threads = net(hit / mix(0.75, 1.1, model.custom[0].y), t * 0.8);
    let sunny = 0.30 + 0.70 * max(dot(n, sun), 0.0);
    let lit = (vec3<f32>(0.13, 0.15, 0.12) + vec3<f32>(1.25, 0.88, 0.46) * sunny * (0.08 + 1.15 * threads)) * fallen(h);
    let body = mix(leaf.rgb, vec3<f32>(dot(leaf.rgb, vec3<f32>(0.3, 0.6, 0.1))), 0.35) * model.custom[1].rgb * lit;
    let k = kept(s);
    let there = k.g * cut * model.custom[5].z;
    return vec4<f32>(body * k / max(k.g, 1e-4), there);
}
"#;

/// Everything outside that the water stands over, drowned.
pub fn meshes(scene: &Scene, sky: TextureId) -> Vec<Mesh> {
    let mut all = Vec::new();
    for (k, name) in THINGS.iter().enumerate() {
        let grows = k > 0;
        for node in kit::find(scene, name) {
            let own = scene.meshes().iter().find(|m| m.node == node);
            let grown = scene.instanced_meshes().iter().find(|m| m.node == node);
            let (geometry, look) = if let Some(own) = own {
                (own.geometry.clone(), own.material)
            } else if let Some(many) = grown {
                let one = many.mesh.geometry().to_mesh_data();
                let mut parts = Parts::new();
                for at in many.mesh.matrices() {
                    parts.add(&one, *at);
                }
                (Geometry::custom(parts.mesh()), many.mesh.material)
            } else {
                continue;
            };
            let Some(picture) = look.albedo_map else {
                continue;
            };
            let sun = sun_direction();
            let [r, g, b] = look.color;
            let shader = ShaderMaterial::new(format!(
                "{MODULE_WGSL}{COMMON_WGSL}{}{DROWNED_WGSL}",
                WATER_WGSL.replace("SKY", "tex0")
            ))
            .with_uniform(0, [look.uv_scale[0], f32::from(u8::from(grows)), 0.0, 0.0])
            .with_uniform(1, [r, g, b, 0.0])
            .with_uniform(LEVEL, [0.0; 4])
            .with_uniform(LOW_SUN, [sun.x, sun.y, sun.z, k as f32])
            .with_texture(0, sky)
            .with_texture(1, picture)
            .with_double_sided(true)
            .transparent()
            .with_depth_write(false);
            all.push(Mesh::from_shader(geometry, shader).with_name(DROWNED));
        }
    }
    all
}

/// Puts the water at `tide`. It is the garden again that comes out of the murk, not the bare
/// bottom of the sea.
pub fn set_tide(shader: &mut ShaderMaterial, tide: &Tide) {
    shader.uniforms[LEVEL] = [tide.level, 0.0, ease(13.0, 7.5, tide.level), tide.since];
}

/// Lets the bottom of the open sea go under in the murk that comes before the evening: `shader` is
/// that of [`crate::sea::sunken`] in `sea`.
pub fn sink(shader: &mut ShaderMaterial, sea: &Sea, tide: &Tide) {
    let k = ease(34.0, 19.0, tide.level);
    let open = StandardMaterial::from_hex(sea.deep).color;
    // What the last of the water sends back from its depth, for a floor that takes 0.55 of it.
    let murky = [0.030_f32, 0.105, 0.068];
    let hazy = [0.052_f32, 0.130, 0.085];
    let haze = StandardMaterial::from_hex(sea.haze).color;
    let mixed = |from: [f32; 3], to: [f32; 3]| {
        let [r, g, b]: [f32; 3] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * k);
        [r, g, b, 0.0]
    };
    shader.uniforms[1] = mixed(open, murky);
    shader.uniforms[1][3] = sea.murk + 0.5 * k * k;
    shader.uniforms[2] = mixed(haze, hazy);
}

/// How early it is drawn: the skin of water before all of it, and then from the back to the front.
/// The engine goes by how far ahead a node is, and nothing here is drawn where its node is.
pub fn turn_of(shader: &ShaderMaterial) -> f32 {
    800.0 - 100.0 * shader.uniforms[LOW_SUN][3]
}
