//! The far end of the last tube, where it goes under: in the sea like everything else.

use relic::prelude::*;

use super::super::{CORAL, Passage, style};
use super::solid;
use crate::interact::kit::find;
use crate::links::rail::Rail;

/// Metres from the first window past which the tube is seen from outside, going under.
const OPEN_ENDS: f32 = 68.0;

/// Puts the end of the tube into the sea, with `paint` on it.
pub(super) fn sink(scene: &mut Scene, rail: &Rail, line: &Passage, paint: TextureId) {
    // From the trough one sees its lining and its hoops; what holds it together outside is left out.
    for node in find(scene, "tube-flanges") {
        let Some(entry) = scene.mesh_mut(node) else {
            continue;
        };
        let mut mesh = entry.geometry.to_mesh_data();
        let near = |i: &u16| line.on(Vec3::from(mesh.vertices[usize::from(*i)].pos)) < OPEN_ENDS;
        let left: Vec<u16> = (mesh.indices.as_chunks::<3>().0.iter())
            .filter(|tri| tri.iter().all(near))
            .flatten()
            .copied()
            .collect();
        if left.is_empty() {
            scene.remove_node(node);
        } else if left.len() < mesh.indices.len() {
            mesh.indices = left;
            entry.geometry = Geometry::custom(mesh);
        }
    }
    unbolt(scene, rail, line);
    let coral = solid(line, rail, paint, (CORAL, 0.6, 0.9));
    let buried: Vec<NodeId> = (scene.meshes().iter())
        .filter(|mesh| {
            let name = scene.graph().node(mesh.node).map(|n| n.name.as_str());
            match name {
                Some("tube-sleeve" | "tube-end") => true,
                Some("tube-section") => mesh
                    .geometry
                    .to_mesh_data()
                    .vertices
                    .first()
                    .is_some_and(|v| line.on(Vec3::from(v.pos)) > OPEN_ENDS),
                _ => false,
            }
        })
        .map(|mesh| mesh.node)
        .collect();
    for node in buried {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(coral.clone());
        }
    }
}

/// Takes the bolts off the flanges that are left out at the far end. Those inside stay.
fn unbolt(scene: &mut Scene, rail: &Rail, line: &Passage) {
    let outside = style().radius;
    let axis: Vec<Vec3> = (0..)
        .map(|k| line.from + OPEN_ENDS - 2.0 + 0.25 * k as f32)
        .take_while(|s| *s < rail.length())
        .map(|s| rail.position(s))
        .collect();
    let bolts: Vec<NodeId> = (scene.instanced_meshes().iter())
        .filter(|entry| entry.mesh.name == "tube-bolts")
        .map(|entry| entry.node)
        .collect();
    for node in bolts {
        let Some(mesh) = scene.instanced_mesh_mut(node) else {
            continue;
        };
        let left: Vec<Mat4> = (mesh.matrices().iter().copied())
            .filter(|m| {
                let at = m.w_axis.truncate();
                let off = (axis.iter()).fold(f32::MAX, |least, p| least.min(p.distance(at)));
                line.on(at) < OPEN_ENDS || off < outside
            })
            .collect();
        mesh.set_instance_count(left.len());
        mesh.update_matrices(|i, m| *m = left[i]);
    }
}
