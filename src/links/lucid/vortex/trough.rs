//! The trough of the vortex: glass, so that one lies in the middle of it all, with the slides below as well as
//! above. What the tube builder has laid there of plastic is hidden, and only its rings and its rim are left.

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::super::film::{Stock, module};
use super::{Axis, slides};
use crate::interact::kit::{Parts, find_all};
use crate::zones::deep_sky::looks::unseen;

/// Half of the arc there is of it, and how far its two faces are from the middle.
const ARC: f32 = 1.62;
const FACE: f32 = 0.846;
/// How long one piece of it is.
const PIECE: f32 = 6.0;

/// Uniform 0 = (how far the vortex has turned, how bright), 1 as for the slides.
const GLASS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    var n = normalize(in.world_normal);
    if (dot(n, view) < 0.0) { n = -n; }
    // Drawn, not ground: it is never quite even.
    let wave = noise2(in.uv * vec2<f32>(3.1, 0.55)) - 0.5;
    let rough = noise2(in.uv * vec2<f32>(9.0, 1.3) + 7.0) - 0.5;
    n = normalize(n + RIGHT * wave * 0.10 + ON * rough * 0.05);
    let cos = max(dot(n, view), 0.0);
    let f = 0.05 + 0.95 * pow(1.0 - cos, 5.0);
    let seen = mirrored(in.world_pos, reflect(-view, n), model.custom[0].x) * model.custom[0].y;
    // Bluish where one looks along it, and drops that the stream has thrown on it.
    let thick = pow(1.0 - cos, 2.0);
    let cell = floor(in.uv / 0.045);
    let h = hash22(cell);
    let spot = (fract(in.uv / 0.045) - 0.25 - 0.5 * h) * 0.045;
    let drop = step(0.86, fract(h.x * 17.0 + h.y)) * smoothstep(0.006, 0.003, length(spot)) * smoothstep(5.0, 2.0, far);
    let c = seen * (f * 1.5 + drop * 0.5) + vec3<f32>(0.020, 0.028, 0.050) * thick + drop * vec3<f32>(0.07, 0.08, 0.10);
    let alpha = clamp(f * 0.9 + 0.05 + 0.22 * thick + 0.35 * drop, 0.0, 0.92);
    return vec4<f32>(c / max(alpha, 0.05), alpha);
}
"#;

/// Lays it from `from` to `to` metres along `rail`.
pub fn add(
    scene: &mut Scene,
    axis: &Axis,
    rail: &Rail,
    sheet: TextureId,
    (from, to): (f32, f32),
) -> Vec<NodeId> {
    let along = |at: Vec3| (at - axis.origin).dot(axis.on);
    let plastic: Vec<NodeId> = (find_all(scene, |name| name == "tube-section").into_iter())
        .filter(|node| {
            (scene.node_world_aabb(*node))
                .is_some_and(|b| (0.0..to - from).contains(&along((b.min + b.max) * 0.5)))
        })
        .collect();
    for node in plastic {
        scene.set_visible(node, false);
    }
    // The stream is clear too.
    for node in find_all(scene, |name| name == "tube-water") {
        if let Some(shader) = scene.shader_mut(node) {
            let clear = format!(
                "return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0) * mix(1.0, 0.42, smoothstep(-2.0, 2.0, dot(in.world_pos - ORIGIN, ON)) * smoothstep({:.2}, {:.2}, dot(in.world_pos - ORIGIN, ON))));",
                to - from + 2.0,
                to - from - 2.0
            );
            let own = (shader.wgsl).replace(
                "return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0));",
                &clear,
            );
            shader.wgsl = format!("{}{own}", axis.wgsl()).into();
        }
    }
    let look = ShaderMaterial::new(module(
        Stock::Cool,
        &[
            &axis.wgsl(),
            slides::SWEPT_WGSL,
            &slides::mirror_wgsl(),
            GLASS_WGSL,
        ],
    ))
    .transparent()
    .with_depth_write(false)
    .with_double_sided(true)
    .with_texture(0, sheet);
    let pieces = ((to - from) / PIECE).ceil();
    (0..pieces as u32)
        .map(|piece| {
            let mut parts = Parts::new();
            parts.sheet(28, 12, |u, v| {
                let s = from + (to - from) * (piece as f32 + v) / pieces;
                let (_, right, up) = rail.frame(s);
                let a = (u * 2.0 - 1.0) * ARC;
                let at = rail.position(s) + (right * a.sin() - up * a.cos()) * FACE;
                (at, [a * FACE, s])
            });
            let mesh = unseen(Geometry::custom(parts.mesh()), look.clone(), "glass-trough");
            scene.add(mesh.with_frustum_culled(true))
        })
        .collect()
}

pub fn show(scene: &mut Scene, nodes: &[NodeId], spin: f32, bright: f32, over: (f32, f32)) {
    for node in nodes {
        if let Some(shader) = scene.shader_mut(*node) {
            shader.uniforms[0] = [spin, bright, 0.0, 0.0];
            shader.uniforms[1] = [over.0, over.1, 0.0, 0.0];
        }
    }
}
