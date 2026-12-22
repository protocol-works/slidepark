//! The frame that sticks: as large as the house, with the holes of the film at its sides. It jumps,
//! stands, blisters and burns open as the ride creeps up to it; behind it there are only scraps.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::line::Line;
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;

/// How many scraps of film fly about behind it, and over how many metres.
const SCRAPS: u32 = 150;
const SCATTER: f32 = 13.0;

/// Adds the frame at `at` metres, and what is left of it.
pub(super) fn build(
    scene: &mut Scene,
    line: &Line,
    at: f32,
    shared: &dyn Fn(&str) -> ShaderMaterial,
    nodes: &mut Vec<NodeId>,
) {
    let mut frame = Parts::new();
    frame.card(
        Vec3::new(at, 1.2, 0.0),
        Vec3::Z * 13.0,
        Vec3::Y * 7.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let look = shared(include_str!("burn.wgsl"))
        .transparent()
        .with_double_sided(true);
    nodes.push(line.put(scene, frame.mesh(), look, "film-burns"));

    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..SCRAPS {
        let x = at + 0.6 + SCATTER * hash1(i, 61).powf(1.4);
        let turn = hash1(i, 62) * std::f32::consts::TAU;
        // None in the rider's face.
        let far = 1.05 + 3.2 * hash1(i, 63);
        let middle = Vec3::new(x, 0.3 + far * turn.sin(), far * turn.cos());
        let base = mesh.vertices.len() as u16;
        for corner in 0..4_u8 {
            mesh.vertices.push(Vertex::new(
                middle.to_array(),
                [0.0, 1.0, 0.0],
                [f32::from(corner), hash1(i, 64)],
            ));
        }
        mesh.indices.extend([0, 1, 3, 0, 3, 2].map(|k| base + k));
    }
    let mut look = ShaderMaterial::new(include_str!("scraps.wgsl"))
        .transparent()
        .with_double_sided(true);
    look.uniforms = shared("").uniforms;
    nodes.push(line.put(scene, mesh, look, "light-scraps"));
}
