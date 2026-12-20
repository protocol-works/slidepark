//! What grows on the beach now: eelgrass in beds and bootlace weed standing up out of it, all of
//! it leaning and coming back with the swell.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::Ground;
use super::sand::under;
use crate::links::meshkit::{fbm, hash1};
use crate::sea::{COMMON_WGSL, MODULE_WGSL, Sea};

/// `uv.x` is the place across a blade and, in its whole part, how green it is; `uv.y` is metres up
/// from its root.
const WEED_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let up = v.uv.y;
    var p = v.pos;
    // The swell comes over the bed in fronts, and each blade is late by its own height.
    let front = dot(p.xz, vec2<f32>(0.31, 0.19));
    let sway = sin(t * 0.85 - front - up * 0.9) + 0.35 * sin(t * 1.9 - front * 2.3 - up * 1.7);
    let far = 0.16 * up * up / (0.35 + 0.42 * up);
    p += vec3<f32>(0.85, 0.0, 0.53) * (sway * far + 0.35 * far);
    p.y -= 0.10 * sway * sway * far;
    return shown(p, unpacked(v.normal_oct), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let d = -to_eye / max(far, 0.01);
    var n = normalize(in.world_normal);
    if (dot(n, d) > 0.0) { n = -n; }
    let across = fract(in.uv.x);
    let kind = floor(in.uv.x) / 7.0;
    let up = in.uv.y;
    var albedo = mix(vec3<f32>(0.050, 0.135, 0.034), vec3<f32>(0.175, 0.215, 0.045), kind);
    albedo = mix(albedo, vec3<f32>(0.18, 0.115, 0.040), smoothstep(0.62, 0.9, noise2(vec2<f32>(kind * 91.0 + up * 3.0, across * 2.0 + kind * 17.0))) * 0.8);
    // What has settled on the old blades, a rib down the middle, and the dark inside the bed.
    let fur = smoothstep(0.55, 0.75, noise2(vec2<f32>(up * 34.0, kind * 50.0 + across * 3.0)));
    albedo = mix(albedo, vec3<f32>(0.24, 0.24, 0.17), fur * 0.42 * smoothstep(0.1, 0.5, up));
    albedo *= 0.80 + 0.35 * abs(across - 0.5) * 2.0;
    let inside = 0.22 + 0.78 * smoothstep(0.0, 0.48, up);
    let q = in.world_pos.xz - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    let threads = 0.45 + 1.0 * net(q / 0.9, t * 0.75);
    let through = 0.35 + 0.65 * abs(dot(n, sun));
    let soft = mix(deep * 1.5, haze, 0.65) * 0.60;
    let color = albedo * inside * (soft + day * vec3<f32>(1.0, 0.97, 0.86) * through * threads * 1.15);
    let left = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far);
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(d.y, 0.0)), 1.25));
    return vec4<f32>((color * left + (vec3<f32>(1.0) - left) * veil) * model.custom[3].w, 1.0);
}
"#;

/// Adds a blade from `root`, `tall` metres high in `steps`, leaning to `lean`.
fn blade(
    mesh: &mut MeshData,
    root: Vec3,
    (tall, wide): (f32, f32),
    lean: Vec2,
    steps: u16,
    kind: f32,
) {
    let base = mesh.vertices.len() as u16;
    let side = Vec3::new(-lean.y, 0.0, lean.x).normalize_or(Vec3::X);
    for j in 0..=steps {
        let t = f32::from(j) / f32::from(steps);
        let at = root
            + Vec3::new(lean.x, 0.0, lean.y) * (tall * t * t)
            + Vec3::Y * (tall * (t - 0.18 * t * t));
        let half = wide * 0.5 * (1.0 - t.powi(3) * 0.85) * (0.6 + 0.4 * (t * 5.0).min(1.0));
        let n = (Vec3::new(lean.x, 0.0, lean.y).normalize_or(Vec3::Z) + Vec3::Y * 0.5).normalize();
        for (s, u) in [(-1.0_f32, 0.02_f32), (1.0, 0.98)] {
            mesh.vertices.push(Vertex::new(
                (at + side * (half * s)).to_array(),
                n.to_array(),
                [kind + u, tall * t],
            ));
        }
    }
    for j in 0..steps {
        let a = base + 2 * j;
        mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
}

/// The beds on both sides of the trough; `clear` says where something may grow.
pub(super) fn beds(ground: &Ground, clear: impl Fn(Vec3) -> bool) -> Vec<MeshData> {
    let mut all = vec![MeshData::new(Vec::new(), Vec::new())];
    let mut seed = 0_u32;
    let mut roll = || {
        seed += 1;
        hash1(seed, 131)
    };
    for side in [-1.0_f32, 1.0] {
        for _ in 0..1700 {
            let u = -2.0 + (ground.run + 22.0) * roll();
            // From where the rider sees the sand over the edge of the trough.
            let w = side * (4.5 + 19.0 * roll().powf(1.3));
            let at = ground.at(u, w);
            let bed = fbm(at.x * 0.23 + 8.0, at.z * 0.23 - 3.0, 21);
            let thin = roll();
            if bed < 0.07 + 0.22 * thin || !clear(at) {
                continue;
            }
            let full = all.last().is_none_or(|mesh| mesh.vertices.len() > 64_000);
            if full {
                all.push(MeshData::new(Vec::new(), Vec::new()));
            }
            let Some(mesh) = all.last_mut() else { continue };
            // Bootlace weed stands far above the grass here and there.
            let lace = thin > 0.86 || (u > 33.0 && thin > 0.72);
            let (blades, steps) = if lace { (4, 9) } else { (8, 4) };
            for _ in 0..blades {
                let (a, off) = (roll() * TAU, 0.16 * roll().sqrt());
                let way = Vec2::from_angle(a);
                let root = at + Vec3::new(way.x * off, -0.03, way.y * off);
                let (size, lean, kind) = (roll(), roll(), (roll() * 7.99).floor());
                let size = if lace {
                    (1.7 + 2.1 * size, 0.055)
                } else {
                    (
                        (0.48 + 0.72 * size) * (0.75 + 0.9 * bed),
                        0.018 + 0.012 * lean,
                    )
                };
                blade(mesh, root, size, way * (0.12 + 0.34 * lean), steps, kind);
            }
        }
    }
    all.retain(|mesh| !mesh.indices.is_empty());
    all
}

/// What it looks like under `sea`.
pub(super) fn material(sea: &Sea) -> ShaderMaterial {
    let shader = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{WEED_WGSL}"));
    under(shader, sea).with_double_sided(true)
}
