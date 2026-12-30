//! Making the meshes of a finished scene small and fast to keep: their triangles in the order a
//! GPU likes, no spare room in their buffers, and the ones that are equal held only once.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Weak};

use relic::prelude::*;

use super::SceneMark;

/// Meshes with more triangles than this have them put in order for the GPU's vertex cache.
const ORDERED_OVER: usize = 256;

/// Gets every mesh `scene` has gained since `from` ready to be kept. Triangle indices of large
/// custom meshes are reordered with Forsyth's post-transform vertex-cache optimizer, and vertices no
/// triangle has and the room a mesh was built with but does not fill (a fifth of the park's
/// vertices) are given back. Runs after lightmap baking so UV2 unwrapping and cache keys remain
/// bit-identical.
pub(super) fn settle(scene: &mut Scene, from: SceneMark) {
    let mut settled = Settled::default();
    let nodes: Vec<NodeId> = (scene.meshes().get(from.meshes..).unwrap_or_default().iter())
        // A morph target has a place for every vertex.
        .filter(|m| m.morph_targets.is_empty() && matches!(m.geometry, Geometry::Custom(_)))
        .map(|m| m.node)
        .collect();
    for node in nodes {
        if let Some(entry) = scene.mesh_mut(node)
            && let Geometry::Custom(mesh) = &mut entry.geometry
        {
            *mesh = settled.of(mesh, true);
        }
    }
    let instanced = scene.instanced_meshes().get(from.instanced..);
    let nodes: Vec<NodeId> = (instanced.unwrap_or_default().iter())
        .map(|m| m.node)
        .collect();
    for node in nodes {
        if let Some(instanced) = scene.instanced_mesh_mut(node) {
            exchange(instanced, |mesh| settled.of(mesh, false));
        }
    }
}

/// Exchanges the mesh of `instanced` and those of its levels of detail for what `other` has for
/// them.
fn exchange(instanced: &mut InstancedMesh, mut other: impl FnMut(&Arc<MeshData>) -> Arc<MeshData>) {
    let mut of = |geometry: &Geometry| match geometry {
        Geometry::Custom(mesh) => Some(other(mesh))
            .filter(|new| !Arc::ptr_eq(new, mesh))
            .map(Geometry::Custom),
        _ => None,
    };
    if let Some(geometry) = of(instanced.geometry()) {
        instanced.set_geometry(geometry);
    }
    let mut levels = instanced.lod_levels().to_vec();
    let mut changed = false;
    for level in &mut levels {
        if let Some(geometry) = of(&level.geometry) {
            level.geometry = geometry;
            changed = true;
        }
    }
    if changed {
        instanced.clear_lod_levels();
        for level in levels {
            instanced.push_lod_level_threshold(level.threshold, level.geometry);
        }
    }
}

/// The meshes that are settled, beside what they were: what several nodes shared they go on
/// sharing.
#[derive(Default)]
struct Settled(HashMap<Held, (Arc<MeshData>, Arc<MeshData>)>);

impl Settled {
    /// `mesh` ready to be kept, its triangles put in order if it is large and `ordered` asks for it.
    fn of(&mut self, mesh: &Arc<MeshData>, ordered: bool) -> Arc<MeshData> {
        let (_, settled) = self.0.entry(held(mesh)).or_insert_with(|| {
            let settled = if ordered && mesh.triangle_count() > ORDERED_OVER {
                let mut copy = MeshData::clone(mesh);
                copy.optimize_vertex_cache();
                packed(&copy)
            } else {
                packed(mesh)
            };
            let same = settled == **mesh && !spare(mesh);
            let settled = if same {
                Arc::clone(mesh)
            } else {
                Arc::new(settled)
            };
            (Arc::clone(mesh), settled)
        });
        Arc::clone(settled)
    }
}

/// Whether the mesh's buffers have room they do not fill.
fn spare(mesh: &MeshData) -> bool {
    mesh.vertices.capacity() > mesh.vertices.len()
        || mesh.indices.capacity() > mesh.indices.len()
        || mesh.lightmap_uvs.capacity() > mesh.lightmap_uvs.len()
}

/// The lowest and the highest place of `vertices`.
fn bounds<'a>(vertices: impl Iterator<Item = &'a Vertex>) -> (Vec3, Vec3) {
    vertices.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), v| {
        let at = Vec3::from(v.pos);
        (low.min(at), high.max(at))
    })
}

/// `mesh` without spare room, and without the vertices that neither a triangle nor its bounds need.
/// Vertices that are equal stay as many as they are: joining them changes pixels along the edges
/// that triangles then share, and would save only a fiftieth.
fn packed(mesh: &MeshData) -> MeshData {
    let mut kept = vec![false; mesh.vertices.len()];
    for index in &mesh.indices {
        if let Some(kept) = kept.get_mut(usize::from(*index)) {
            *kept = true;
        }
    }
    // Corners that no triangle has may be there for the bounds of what a shader moves.
    let (low, high) = bounds(mesh.vertices.iter());
    let drawn = mesh.vertices.iter().zip(&kept).filter(|(_, kept)| **kept);
    let (mut from, mut to) = bounds(drawn.map(|(vertex, _)| vertex));
    for (vertex, kept) in mesh.vertices.iter().zip(&mut kept) {
        let at = Vec3::from(vertex.pos);
        let lower = at.cmpeq(low) & from.cmpne(low);
        let higher = at.cmpeq(high) & to.cmpne(high);
        if (lower | higher).any() {
            *kept = true;
            (from, to) = (from.min(at), to.max(at));
        }
    }
    if kept.iter().all(|kept| *kept) {
        return mesh.clone();
    }
    let mut count = 0;
    let places: Vec<u16> = (kept.iter())
        .map(|kept| {
            let place = count;
            count += u16::from(*kept);
            place
        })
        .collect();
    let indices = (mesh.indices.iter())
        .map(|index| places.get(usize::from(*index)).copied().unwrap_or(u16::MAX))
        .collect();
    // A new one, so that nothing that was worked out from the old corners goes with it.
    let new = MeshData::new(only(&mesh.vertices, &kept), indices);
    if mesh.has_lightmap_uvs() {
        new.with_lightmap_uvs(only(&mesh.lightmap_uvs, &kept))
    } else {
        new
    }
}

/// Those of `all` that are `kept`, without spare room.
fn only<T: Copy>(all: &[T], kept: &[bool]) -> Vec<T> {
    let mut some: Vec<T> = (all.iter().zip(kept))
        .filter_map(|(one, kept)| kept.then_some(*one))
        .collect();
    some.shrink_to_fit();
    some
}

/// The meshes of every scene built so far, so that a later one that is equal gives way to the
/// first instead of being held as well: rides that look out over the same hillside build the same
/// ground, trees and railings, two rides through one tunnel are the same from end to end, and one
/// room has the same chair a dozen times.
#[derive(Debug, Default)]
pub(super) struct SharedMeshes(HashMap<u64, Vec<Weak<MeshData>>>);

impl SharedMeshes {
    /// Exchanges the custom meshes of `scene` for the first ones that were equal to them.
    pub fn share(&mut self, scene: &mut Scene) {
        let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(entry) = scene.mesh_mut(node)
                && let Geometry::Custom(mesh) = &mut entry.geometry
            {
                *mesh = self.first(mesh);
            }
        }
        let nodes: Vec<NodeId> = scene.instanced_meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(instanced) = scene.instanced_mesh_mut(node) {
                exchange(instanced, |mesh| self.first(mesh));
            }
        }
    }

    /// The first mesh equal to `mesh`, which is `mesh` itself if there was none.
    fn first(&mut self, mesh: &Arc<MeshData>) -> Arc<MeshData> {
        let alike = self.0.entry(digest(mesh)).or_default();
        alike.retain(|seen| seen.strong_count() > 0);
        let first = (alike.iter().filter_map(Weak::upgrade))
            .find(|seen| Arc::ptr_eq(seen, mesh) || **seen == **mesh);
        first.unwrap_or_else(|| {
            alike.push(Arc::downgrade(mesh));
            Arc::clone(mesh)
        })
    }
}

/// Which mesh this is, as opposed to one equal to it.
type Held = *const MeshData;

fn held(mesh: &Arc<MeshData>) -> Held {
    Arc::as_ptr(mesh)
}

/// A number that equal meshes have in common, from their sizes and a few of their vertices: the
/// few that share it by chance are told apart by comparing them whole.
fn digest(mesh: &MeshData) -> u64 {
    const LOOKED_AT: usize = 16;
    let mut hasher = DefaultHasher::new();
    (mesh.vertices.len(), mesh.indices.len()).hash(&mut hasher);
    let step = (mesh.vertices.len() / LOOKED_AT).max(1);
    for vertex in mesh.vertices.iter().step_by(step) {
        // Adding zero makes the two zeros one, as the comparison has them.
        vertex.pos.map(|x| (x + 0.0).to_bits()).hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(length: usize) -> MeshData {
        let mut vertices = Vec::with_capacity(length * 9);
        for k in 0..length * 3 {
            let at = Vec3::new(k as f32 * 0.1, (k % 3) as f32, 0.0);
            vertices.push(Vertex::new(at.to_array(), [0.0, 0.0, 1.0], [0.0, 0.0]));
        }
        MeshData::new(vertices, (0..length as u16 * 3).collect())
    }

    #[test]
    fn a_settled_mesh_has_no_spare_room_and_the_same_triangles() {
        let mut scene = Scene::new();
        let node = scene.add_mesh(Mesh::new(
            Geometry::custom(strip(300)),
            StandardMaterial::default(),
        ));
        settle(&mut scene, SceneMark::default());
        let entry = scene.mesh_mut(node).expect("it is there");
        let Geometry::Custom(mesh) = &entry.geometry else {
            panic!("it is a custom mesh");
        };
        assert!(!spare(mesh));
        assert_eq!(mesh.vertices, strip(300).vertices);
        assert_eq!(mesh.triangle_count(), 300);
    }

    /// The meshes of `scene`'s nodes, and of its instanced ones.
    fn meshes(scene: &Scene) -> Vec<Held> {
        let own = scene.meshes().iter().map(|m| &m.geometry);
        let instanced = scene.instanced_meshes().iter().map(|m| m.mesh.geometry());
        (own.chain(instanced))
            .map(|geometry| match geometry {
                Geometry::Custom(mesh) => held(mesh),
                _ => std::ptr::null(),
            })
            .collect()
    }

    fn scene(meshes: &[Geometry]) -> Scene {
        let mut scene = Scene::new();
        for mesh in meshes {
            scene.add_mesh(Mesh::new(mesh.clone(), StandardMaterial::default()));
        }
        scene.add_instanced_mesh(InstancedMesh::from_matrices(
            Geometry::custom(strip(4)),
            StandardMaterial::default(),
            [Mat4::IDENTITY],
        ));
        scene
    }

    #[test]
    fn nodes_with_one_small_mesh_still_have_one_when_it_is_settled() {
        let both = Geometry::custom(strip(4));
        let mut scene = scene(&[both.clone(), both, Geometry::custom(strip(4))]);
        settle(&mut scene, SceneMark::default());
        let held = meshes(&scene);
        assert_eq!(held[0], held[1]);
        assert_ne!(held[0], held[2]);
    }

    #[test]
    fn equal_meshes_are_held_once_for_all_scenes_and_in_each() {
        let strips = || [4, 5, 4].map(|length| Geometry::custom(strip(length)));
        let mut scenes = [scene(&strips()), scene(&strips())];
        let first = meshes(&scenes[0]);
        let mut shared = SharedMeshes::default();
        for scene in &mut scenes {
            shared.share(scene);
        }
        let one = [first[0], first[1], first[0], first[0]];
        assert_eq!(meshes(&scenes[0]), one, "the first of each kind stays");
        assert_eq!(meshes(&scenes[1]), one, "the second scene takes them");
        shared.share(&mut scenes[1]);
        assert_eq!(meshes(&scenes[1]), one, "doing it again changes nothing");
    }

    #[test]
    fn a_large_mesh_that_two_nodes_share_is_put_in_order_once() {
        let both = Geometry::custom(strip(300));
        let mut scene = scene(&[both.clone(), both]);
        settle(&mut scene, SceneMark::default());
        let held = meshes(&scene);
        assert_eq!(held[0], held[1]);
    }

    #[test]
    fn vertices_that_no_triangle_has_go_and_the_triangles_stay() {
        let mut mesh = strip(3);
        // Two corners that are equal are still two.
        mesh.vertices[4] = mesh.vertices[1];
        mesh.indices = vec![8, 1, 2, 2, 4, 1];
        let uvs: Vec<_> = (0..9_u8).map(|k| [f32::from(k); 2]).collect();
        let mesh = mesh.with_lightmap_uvs(uvs);
        let drawn = |mesh: &MeshData| -> Vec<(Vertex, [f32; 2])> {
            let of = |index: &u16| {
                let index = usize::from(*index);
                (mesh.vertices[index], mesh.lightmap_uvs[index])
            };
            mesh.indices.iter().map(of).collect()
        };
        let small = packed(&mesh);
        assert_eq!(drawn(&small), drawn(&mesh));
        assert!(!spare(&small));
        // The four, and the first one, which reaches out the farthest.
        assert_eq!(small.vertices.len(), 5);
    }

    #[test]
    fn corners_that_are_there_for_the_bounds_stay() {
        let at = |x: f32, y: f32| Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], [0.0; 2]);
        let mut vertices = vec![at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0)];
        vertices.extend([at(0.5, 0.5), at(-2.0, 0.5), at(3.0, 4.0), at(3.0, 2.0)]);
        let mesh = MeshData::new(vertices, vec![0, 1, 2]);
        let small = packed(&mesh);
        assert_eq!(small.vertices.len(), 5);
        assert_eq!(bounds(small.vertices.iter()), bounds(mesh.vertices.iter()));
    }

    #[test]
    fn levels_of_detail_are_settled_and_shared_too() {
        let mut row = InstancedMesh::from_matrices(
            Geometry::custom(strip(5)),
            StandardMaterial::default(),
            [Mat4::IDENTITY],
        );
        row.push_lod_level(0.5, Geometry::custom(strip(4)));
        let mut scene = scene(&[]);
        let node = scene.add_instanced_mesh(row);
        settle(&mut scene, SceneMark::default());
        SharedMeshes::default().share(&mut scene);
        let row = scene.instanced_mesh_mut(node).expect("it is there");
        let [level] = row.lod_levels() else {
            panic!("it has one level");
        };
        assert_eq!(level.min_distance, 0.5);
        let Geometry::Custom(mesh) = level.geometry.clone() else {
            panic!("it is a custom mesh");
        };
        assert!(!spare(&mesh));
        assert!(meshes(&scene).contains(&held(&mesh)));
    }
}
