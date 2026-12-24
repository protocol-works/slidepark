//! The plates that the film lies on, wound up flat, one inside each of the long bends: it turns under whoever goes
//! round it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_batch};
use super::super::film::{Film, PLACED_WGSL};
use super::super::kit::Metals;
use super::strips::RUNS;
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// How far out the film on it goes, where it begins, and how high it lies.
const WIDE: f32 = 8.2;
const HUB: f32 = 2.1;
const HIGH: f32 = 0.42;

/// Film wound up, from above and from the side. `uv` = metres from the middle, or for its edge (round, up from 2).
/// Uniform 0 = (how far it has turned, how bright).
const WOUND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    let r = length(in.uv);
    let round = atan2(in.uv.y, in.uv.x);
    // Every turn of it a fine line; from afar only the bundles of them.
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y));
    let fine = mix(0.5, noise2(vec2<f32>(r * 90.0, 3.0)), smoothstep(0.010, 0.003, pixel));
    let broad = noise2(vec2<f32>(r * 7.0, round * 0.4 + 5.0));
    var c = BASE + vec3<f32>(0.030, 0.018, 0.012) * broad;
    // Light lies on it as on a record: in a bow across the middle, that stands while it turns.
    let out = normalize(vec2<f32>(cos(round), sin(round)));
    let at = normalize(view.xz + 1e-4);
    let turned = vec2<f32>(out.x * cos(how.x) + out.y * sin(how.x), out.y * cos(how.x) - out.x * sin(how.x));
    let across = abs(dot(turned, at));
    c += vec3<f32>(1.0, 0.70, 0.40) * (pow(across, 60.0) * 0.30 + pow(across, 9.0) * 0.05) * (0.35 + 0.9 * fine * broad);
    // Where one reel ends and the next begins there is a leader of another colour.
    let leader = smoothstep(0.05, 0.03, abs(fract(r * 0.61) - 0.5) / 0.61);
    c = mix(c, vec3<f32>(0.34, 0.10, 0.05) * (0.4 + pow(across, 6.0)), leader * 0.8);
    // Light comes out between the turns where the film is wound loosely.
    let slit = smoothstep(0.55, 0.95, noise2(vec2<f32>(r * 2.3 + 11.0, round * 1.3)));
    c += vec3<f32>(1.0, 0.52, 0.20) * slit * fine * 0.12 * how.y;
    return vec4<f32>(c * smoothstep(0.0, 1.5, far), 1.0);
}
"#;

/// Its edge: the pictures of what lies on the outside of it. `uv` = (metres round, up from -0.5 to 0.5).
const EDGE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let lines = 0.6 + 0.4 * noise2(vec2<f32>(in.uv.x * 0.7, in.uv.y * 30.0));
    let holes = smoothstep(0.02, 0.0, rounded(vec2<f32>((fract(in.uv.x * 4.0) - 0.5) * 0.25, abs(in.uv.y) - 0.34), vec2<f32>(0.05, 0.045), 0.015));
    let c = mix(BASE * 2.0 * lines, vec3<f32>(1.0, 0.56, 0.24) * 0.9 * model.custom[0].y, holes);
    return vec4<f32>(c, 1.0);
}
"#;

pub struct Platters {
    nodes: Vec<(NodeId, Vec3, f32)>,
}

impl Platters {
    pub fn new(scene: &mut Scene, film: &Film, metals: &Metals, places: &[Vec3; 2]) -> Self {
        let (mut top, mut edge, mut hub) = (Parts::new(), Parts::new(), Batch::new());
        top.sheet(96, 6, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            let r = WIDE + (HUB - WIDE) * v;
            (Vec3::new(c * r, 0.0, s * r), [c * r, s * r])
        });
        edge.sheet(96, 1, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            (
                Vec3::new(c * WIDE, HIGH * (v - 1.0), s * WIDE),
                [u * TAU * WIDE, v - 0.5],
            )
        });
        let mut plate = Parts::new();
        plate.turned(
            &[
                (0.0, -HIGH - 0.16),
                (WIDE + 0.45, -HIGH - 0.16),
                (WIDE + 0.45, -HIGH),
                (0.0, -HIGH),
            ],
            96,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        plate.turned(
            &[
                (HUB, -HIGH),
                (HUB, 0.10),
                (HUB - 0.25, 0.22),
                (0.7, 0.22),
                (0.55, 0.60),
                (0.0, 0.66),
            ],
            64,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        hub.append(&plate.mesh(), Mat4::IDENTITY);
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            hub.rod(
                out * 0.7 + Vec3::Y * 0.27,
                out * (HUB - 0.3) + Vec3::Y * 0.27,
                0.07,
                10,
            );
        }
        let look = |own: &str| film.look(&[PLACED_WGSL, own]).with_double_sided(true);
        let shapes = [
            (Geometry::custom(top.mesh()), look(WOUND_WGSL)),
            (Geometry::custom(edge.mesh()), look(EDGE_WGSL)),
        ];
        let brass = (metals.gilt.with_roughness(0.32))
            .with_uv_scale(0.6, 0.6)
            .with_double_sided(true);
        let hub = hub.finish();
        let mut nodes = Vec::new();
        for (k, place) in places.iter().enumerate() {
            let way = if k == 0 { -1.0 } else { 1.0 };
            for (shape, look) in &shapes {
                let mesh = unseen(shape.clone(), look.clone(), "film-platter");
                nodes.push((scene.add(mesh.with_position(*place)), *place, way));
            }
            let mut batch = Batch::new();
            for mesh in &hub {
                batch.append(mesh, Mat4::IDENTITY);
            }
            for node in add_batch(scene, batch, brass, "film-platter", false) {
                nodes.push((node, *place, way));
            }
        }
        Self { nodes }
    }

    /// `wound` metres of film have run off it.
    pub fn show(&self, scene: &mut Scene, wound: f32, lit: f32) {
        // Slowly: it is the film at its edge that goes as fast as the rest.
        let turned = wound / RUNS * 0.085;
        for (node, place, way) in &self.nodes {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = *place;
                transform.rotation = Quat::from_rotation_y(way * turned);
            }
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [way * turned, 1.0 + 0.8 * lit, 0.0, 0.0];
            }
        }
    }
}
