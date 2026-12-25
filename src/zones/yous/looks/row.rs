//! The same room again behind every arch: eleven more at either end, and one behind the arches under the sky, which
//! stands on its head.

use std::f32::consts::PI;

use relic::prelude::*;

use super::Works;
use super::mats::Of;
use crate::zones::yous::plan::{BALL, GAP, HALF, NEXT};

/// How many rooms follow at either end.
const DEEP: usize = 11;
/// In how many of them somebody is to be seen, the nearest first.
const PEOPLED: usize = 18;

/// Every room but this one, as seen from it.
pub struct Rooms {
    /// Behind the one end and behind the other, the nearest first.
    ends: [Vec<Mat4>; 2],
    /// Behind the arches under the sky.
    over: Mat4,
    /// All of them, the nearest first.
    all: Vec<Mat4>,
}

impl Rooms {
    pub fn new() -> Self {
        let ends = [-1.0, 1.0].map(|way: f32| {
            (1..=DEEP)
                .map(|k| Mat4::from_translation(Vec3::Z * (way * k as f32 * NEXT)))
                .collect::<Vec<_>>()
        });
        let over = Mat4::from_rotation_translation(
            Quat::from_rotation_z(PI),
            Vec3::X * (HALF.x * 2.0 + GAP),
        );
        let mut all: Vec<Mat4> = (ends[0].iter().zip(&ends[1]))
            .flat_map(|(a, b)| [*a, *b])
            .collect();
        all.insert(2, over);
        Self { ends, over, all }
    }

    /// The rooms in which `each` robes are drawn, if there are to be no more than `most` altogether.
    pub fn for_robes(&self, each: usize, most: usize) -> &[Mat4] {
        let count = (most / each.max(1)).min(PEOPLED).min(self.all.len());
        &self.all[..count]
    }

    /// The shell and everything that stands in it once more for every room, with the light that has been baked for
    /// this one. To be called after that. All of one material behind one end is one shape.
    pub fn furnish(
        &self,
        scene: &mut Scene,
        room: NodeId,
        still: &[(NodeId, Of)],
    ) -> Vec<(NodeId, Of)> {
        let shapes: Vec<(Mesh, MeshData, Of)> = (scene.meshes().iter())
            .filter_map(|mesh| {
                let (_, of) = still.iter().find(|(node, _)| *node == mesh.node)?;
                let mut twin =
                    Mesh::new(mesh.geometry.clone(), mesh.material).with_name("yous-again");
                twin.lightmap = mesh.lightmap;
                (twin.cast_shadow, twin.pickable) = (false, false);
                // On the wet floor one sees that there are more, not what stands in them.
                twin.reflect_in_mirrors = of.reach() >= DEEP;
                Some((twin, mesh.geometry.to_mesh_data(), *of))
            })
            .collect();
        let mut nodes = Vec::new();
        for (twin, shape, of) in &shapes {
            // What is thin or small is not to be seen from far off.
            let reach = of.reach().min(DEEP);
            let over = [self.over];
            let open = without_near_wall(shape);
            for (shape, rooms) in [
                (shape, &self.ends[0][..reach]),
                (&open, &self.ends[1][..reach]),
                (shape, &over[..]),
            ] {
                for mesh in joined(shape, rooms) {
                    let mut again = twin.clone();
                    again.geometry = Geometry::custom(mesh);
                    nodes.push((scene.add_mesh_to(room, again), *of));
                }
            }
        }
        nodes
    }

    /// The ball of water and its falls in the other rooms: simple shapes, for they are far off.
    pub fn waters(&self, works: &mut Works<'_>) {
        let mut mesh = InstancedMesh::new(
            Geometry::custom(sphere_mesh(1.0, 20, 32)),
            crate::interact::kit::plain(0x7f_c9_d2, 0.05, 0.0)
                .with_opacity(0.62)
                .with_clearcoat(1.0, 0.03)
                .with_rim(0.1),
            self.all.len(),
        )
        .with_name("yous-balls")
        .with_pickable(false)
        .with_cast_shadow(false);
        for (k, there) in self.all.iter().enumerate() {
            mesh.set_matrix_at(k, *there * Mat4::from_scale(Vec3::splat(BALL)));
        }
        works.crowd(mesh);
    }
}

/// `shape` without the wall at its `-Z` end. Of the rooms beyond the other end one only ever sees the back of that,
/// and the slide one arrives by goes through it.
fn without_near_wall(shape: &MeshData) -> MeshData {
    let mut open = shape.clone();
    let on = |index: &u16| {
        (shape.vertices.get(usize::from(*index)))
            .is_some_and(|v| (v.pos[2] + HALF.z).abs() < 1e-3 && v.normal[2] > 0.99)
    };
    open.indices = (shape.indices.as_chunks::<3>().0.iter())
        .filter(|corners| !corners.iter().all(on))
        .flatten()
        .copied()
        .collect();
    open
}

/// `shape` once in every one of `rooms`, in as few meshes as there have to be.
fn joined(shape: &MeshData, rooms: &[Mat4]) -> Vec<MeshData> {
    let each = shape.vertices.len().max(1);
    let most = (usize::from(u16::MAX) / each).max(1);
    let lit = shape.lightmap_uvs.len() == shape.vertices.len();
    (rooms.chunks(most))
        .map(|rooms| {
            let mut all = MeshData::new(Vec::new(), Vec::new());
            for room in rooms {
                let base = all.vertices.len() as u16;
                all.vertices.extend(shape.vertices.iter().map(|v| {
                    Vertex::new(
                        room.transform_point3(Vec3::from(v.pos)).to_array(),
                        room.transform_vector3(Vec3::from(v.normal)).to_array(),
                        v.uv,
                    )
                }));
                all.indices.extend(shape.indices.iter().map(|i| base + i));
                if lit {
                    all.lightmap_uvs.extend_from_slice(&shape.lightmap_uvs);
                }
            }
            all
        })
        .collect()
}
