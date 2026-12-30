//! The trough of the vortex: glass, so that one lies in the middle of it all, with the slides below as well as
//! above. What the tube builder has laid there of plastic is hidden, with the rims of it, and only its rings are
//! left; in place of the rims there is a slim polished rod at either side.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::super::film::Film;
use super::{Axis, slides};
use crate::interact::kit::{Parts, find_all};
use crate::zones::deep_sky::looks::unseen;

/// Half of the arc there is of it, and how far its two faces are from the middle.
const ARC: f32 = FRAC_PI_2;
const FACE: f32 = 0.846;
/// How long one piece of it is.
const PIECE: f32 = 6.0;

/// Uniform 1 as for the slides.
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
    n = normalize(n + RIGHT * wave * 0.10);
    let cos = max(dot(n, view), 0.0);
    let f = 0.05 + 0.95 * pow(1.0 - cos, 5.0);
    // Clear: what hangs below is seen through it. The light of everything lies on it only as long gleams.
    let x = dot(in.world_pos - ORIGIN, ON);
    let r = reflect(-view, n);
    let gleam = pow(max(dot(r, normalize(UP * 0.8 + RIGHT * 0.6)), 0.0), 40.0) + pow(max(dot(r, normalize(UP * 0.8 - RIGHT * 0.6)), 0.0), 40.0);
    let light = mix(vec3<f32>(0.10, 0.11, 0.16), vec3<f32>(0.20, 0.20, 0.28), swept(x));
    let thick = pow(1.0 - cos, 2.0);
    let cell = floor(in.uv / 0.045);
    let h = hash22(cell);
    let spot = (fract(in.uv / 0.045) - 0.25 - 0.5 * h) * 0.045;
    let drop = step(0.90, fract(h.x * 17.0 + h.y)) * smoothstep(0.006, 0.003, length(spot)) * smoothstep(2.4, 1.2, far);
    // Right beside whoever lies in it, it is a little milky: ribs and pictures go by below too fast to be sharp.
    let milky = 0.20 * smoothstep(3.0, 1.6, far);
    let alpha = clamp(min(f, 0.20) + 0.03 + milky + 0.06 * thick + 0.30 * drop + 0.25 * gleam, 0.0, 0.5);
    return vec4<f32>(light * (0.5 + 1.6 * gleam + drop), alpha);
}
"#;

/// The rods along both edges of it: polished, so that one sees the colours of all the pictures drawn out on them.
/// `uv` = (round it, metres along). Uniform 1 as for the slides.
const ROD_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    let n = normalize(in.world_normal);
    let r = reflect(-view, n);
    let then = swept(dot(in.world_pos - ORIGIN, ON));
    let round = atan2(dot(r, UP), dot(r, RIGHT));
    // What hangs at that side of it, with no more of it than its colour.
    let k = round * 2.2 + 20.0;
    let i = floor(k);
    let one = colour_of(any_cell(hash21(vec2<f32>(i, 9.0))));
    let next = colour_of(any_cell(hash21(vec2<f32>(i + 1.0, 9.0))));
    let seen = mix(one, next, smoothstep(0.2, 0.8, k - i));
    let f = 0.45 + 0.55 * pow(1.0 - abs(dot(n, view)), 3.0);
    let line = pow(0.5 + 0.5 * cos(round * 3.0), 12.0);
    let now = vec3<f32>(0.10, 0.11, 0.16) * (0.5 + 1.5 * line);
    return vec4<f32>(mix(now, seen * (0.35 + 0.9 * line), then) * f, 1.0);
}
"#;

/// Takes the rims, the painted seams with their bolts, and the dirt away from the open stretch. `place` tells of
/// anything how high over the middle of the tube it is, by the tube's own way up, and how far off that stretch: below
/// nought in it.
fn strip_bare(scene: &mut Scene, place: impl Fn(Vec3) -> (Vec3, f32)) {
    for node in find_all(scene, |name| name == "tube-lips") {
        scene.set_visible(node, false);
    }
    const CUT: f32 = 0.12;
    let level = |at: Vec3| place(at).0.length() < CUT;
    // The rims of the tube at both ends stay, without the leaves on them.
    let within = |at: Vec3| place(at).1 < -0.1;
    let near = |at: Vec3| place(at).1 < 0.8;
    let bolts: Vec<NodeId> = (scene.instanced_meshes().iter())
        .filter(|entry| entry.mesh.name == "tube-bolts")
        .map(|entry| entry.node)
        .collect();
    for node in bolts {
        if let Some(mesh) = scene.instanced_mesh_mut(node) {
            let left: Vec<Mat4> = (mesh.matrices().iter().copied())
                .filter(|m| !(level(m.w_axis.truncate()) && within(m.w_axis.truncate())))
                .collect();
            mesh.set_instance_count(left.len());
            mesh.update_matrices(|i, m| *m = left[i]);
        }
    }
    const SEAMS: [&str; 3] = ["tube-ribs", "tube-flanges", "tube-heads"];
    const DIRT: [&str; 2] = ["tube-wear", "tube-rim-litter"];
    for (names, dirt) in [(&SEAMS[..], false), (&DIRT[..], true)] {
        for node in find_all(scene, |name| names.contains(&name)) {
            let Some(entry) = scene.mesh_mut(node) else {
                continue;
            };
            let mut mesh = entry.geometry.to_mesh_data();
            let mut left = Vec::with_capacity(mesh.indices.len());
            for tri in mesh.indices.as_chunks::<3>().0 {
                let at = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                let middle = (at[0] + at[1] + at[2]) / 3.0;
                // One of a seam may reach as far as the rim of the tube that is left there.
                let gone = if dirt {
                    near(middle)
                } else {
                    within(middle) && at.iter().all(|at| level(*at))
                };
                if !gone {
                    left.extend_from_slice(tri);
                }
            }
            // What is left ends straight, and not wherever its triangles do.
            for vertex in &mut mesh.vertices {
                let at = Vec3::from(vertex.pos);
                if !dirt && within(at) && level(at) {
                    let high = place(at).0;
                    let up = high.normalize_or(Vec3::Y);
                    let up = if up.y < 0.0 { -up } else { up };
                    vertex.pos = (at - high - up * CUT).into();
                }
            }
            if left.is_empty() {
                scene.set_visible(node, false);
            } else if left.len() < mesh.indices.len() {
                mesh.indices = left;
                entry.geometry = Geometry::custom(mesh);
            }
        }
    }
}

/// Lays it where the tube has no roof: from `from` to `to` metres along `rail`.
pub fn add(
    scene: &mut Scene,
    axis: &Axis,
    rail: &Rail,
    film: &Film,
    (from, to): (f32, f32),
) -> Vec<NodeId> {
    let along = |at: Vec3| (at - axis.origin).dot(axis.on);
    let (first, last) = [from, to].map(|s| along(rail.position(s))).into();
    let plastic: Vec<NodeId> = (find_all(scene, |name| name == "tube-section").into_iter())
        .filter(|node| {
            (scene.node_world_aabb(*node))
                .is_some_and(|b| (first..last).contains(&along((b.min + b.max) * 0.5)))
        })
        .collect();
    for node in plastic {
        scene.set_visible(node, false);
    }
    strip_bare(scene, |at| {
        let on = along(at);
        // By the way itself: where it begins, it still leans out of the bend.
        let s = (from - first + on).clamp(0.0, rail.length());
        let up = rail.frame(s).2;
        (
            up * (at - rail.position(s)).dot(up),
            (first - on).max(on - last),
        )
    });
    // The stream is clear too.
    for node in find_all(scene, |name| name == "tube-water") {
        if let Some(shader) = scene.shader_mut(node) {
            let clear = format!(
                "return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0) * mix(1.0, 0.42, smoothstep(-2.0, 2.0, dot(in.world_pos - ORIGIN, ON)) * smoothstep({:.2}, {:.2}, dot(in.world_pos - ORIGIN, ON))));",
                last + 2.0,
                last - 2.0
            );
            let own = (shader.wgsl).replace(
                "return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0));",
                &clear,
            );
            shader.wgsl = format!("{}{own}", axis.wgsl()).into();
        }
    }
    let look = film
        .look(&[&axis.wgsl(), slides::SWEPT_WGSL, GLASS_WGSL])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
    // Round, and nowhere thicker than a thumb.
    const ROD: f32 = 0.024;
    let shine = film.look(&[&axis.wgsl(), slides::SWEPT_WGSL, ROD_WGSL]);
    let mut nodes: Vec<NodeId> = [-1.0, 1.0]
        .into_iter()
        .map(|side: f32| {
            let mut rod = Parts::new();
            rod.sheet(12, 90, |u, v| {
                let s = from + (to - from) * v;
                let (_, right, up) = rail.frame(s);
                let (sin, cos) = (u * TAU).sin_cos();
                let at = rail.position(s) + right * (side * FACE + cos * ROD) + up * (sin * ROD);
                (at, [u, s])
            });
            let mesh = unseen(Geometry::custom(rod.mesh()), shine.clone(), "trough-rod");
            scene.add(mesh)
        })
        .collect();
    let pieces = ((to - from) / PIECE).ceil();
    nodes.extend((0..pieces as u32).map(|piece| {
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
    }));
    nodes
}

pub fn show(scene: &mut Scene, nodes: &[NodeId], over: (f32, f32)) {
    for node in nodes {
        if let Some(shader) = scene.shader_mut(*node) {
            shader.uniforms[1] = [over.0, over.1, 0.0, 0.0];
        }
    }
}
