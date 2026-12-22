//! Dust in the beam: specks that hang there and drift by like stars. They are moved and turned to
//! the camera by their shader; it is one mesh.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::line::Line;
use crate::links::meshkit::hash1;

/// How many there are.
const SPECKS: u32 = 3000;
/// Where it starts, and how wide it is at the most.
const OPEN: f32 = 3.0;
const WIDE: f32 = 3.4;

/// Adds them, told the same as `like`.
pub(super) fn add(scene: &mut Scene, line: &Line, like: &ShaderMaterial, glass: f32) -> NodeId {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..SPECKS {
        let x = OPEN + (glass - OPEN - 1.0) * hash1(i, 1);
        let wide = (0.6 + 0.4 * (x - OPEN)).min(WIDE);
        let (out, turn) = (
            hash1(i, 2).sqrt() * wide,
            hash1(i, 3) * std::f32::consts::TAU,
        );
        let at = Vec3::new(x, out * turn.sin(), out * turn.cos());
        let base = mesh.vertices.len() as u16;
        for corner in 0..4_u8 {
            mesh.vertices.push(Vertex::new(
                at.to_array(),
                [0.0, 1.0, 0.0],
                [f32::from(corner), hash1(i, 4)],
            ));
        }
        mesh.indices.extend([0, 1, 3, 0, 3, 2].map(|k| base + k));
    }
    let mut look = ShaderMaterial::new(DUST_WGSL)
        .additive()
        .with_double_sided(true);
    look.uniforms = like.uniforms;
    line.put(scene, mesh, look, "light-dust")
}

const DUST_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) light: f32,
};
@vertex
fn vs_main(in: VertIn) -> VertOut {
    let t = model.custom[3].w;
    let h = in.uv.y;
    let drift = vec3<f32>(sin(t * 0.23 + h * 40.0), sin(t * 0.31 + h * 71.0) - t * 0.0, cos(t * 0.19 + h * 113.0)) * 0.22;
    let middle = (model.world * vec4<f32>(in.pos + drift, 1.0)).xyz;
    let away = distance(middle, scene.camera_pos.xyz);
    let see = (middle - scene.camera_pos.xyz) / max(away, 1e-3);
    let side = normalize(cross(see, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(side, see);
    let corner = vec2<f32>(select(-1.0, 1.0, fract(in.uv.x * 0.5) > 0.25), select(-1.0, 1.0, in.uv.x > 1.5));
    // Never smaller than a pixel or so, but then the fainter for it.
    let own = 0.0022 + 0.0050 * h * h * h;
    let size = max(own, away * 0.0011);
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(middle + (side * corner.x + up * corner.y) * size, 1.0);
    out.at = corner;
    let twinkle = 0.75 + 0.25 * sin(t * 1.1 + h * 200.0);
    let faint = own / size;
    out.light = twinkle * faint * smoothstep(0.35, 1.2, away) * smoothstep(34.0, 14.0, away);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let k = pow(max(1.0 - length(in.at), 0.0), 1.5);
    return vec4<f32>(vec3<f32>(1.0, 0.90, 0.72) * k * in.light * 0.9, 1.0);
}
"#;
