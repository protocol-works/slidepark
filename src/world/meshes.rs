//! Making the meshes of a finished scene small and fast to keep: their triangles in the order a
//! GPU likes, no spare room in their buffers, and the ones that are equal held only once.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Weak};

use relic::prelude::*;

use super::SceneMark;

/// Meshes with more triangles than this have them put in order for the GPU's vertex cache.
const ORDERED_OVER: usize = 256;

/// Gets every mesh `scene` has gained since `from` ready to be kept. Triangle indices of large
/// custom meshes are reordered with Forsyth's post-transform vertex-cache optimizer, and the room
/// a mesh was built with but does not fill (a fifth of the park's vertices) is given back. Runs
/// after lightmap baking so UV2 unwrapping and cache keys remain bit-identical.
pub(super) fn settle(scene: &mut Scene, from: SceneMark) {
    let ordered = |mesh: &MeshData| mesh.triangle_count() > ORDERED_OVER;
    let nodes: Vec<NodeId> = (scene.meshes().get(from.meshes..).unwrap_or_default().iter())
        .filter(|m| matches!(&m.geometry, Geometry::Custom(mesh) if ordered(mesh) || spare(mesh)))
        .map(|m| m.node)
        .collect();
    let mut trimmed = Trimmed::default();
    for node in nodes {
        if let Some(entry) = scene.mesh_mut(node)
            && let Geometry::Custom(mesh) = &mut entry.geometry
        {
            if ordered(mesh) {
                let mesh = Arc::make_mut(mesh);
                mesh.optimize_vertex_cache();
                trim(mesh);
            } else {
                *mesh = trimmed.of(mesh);
            }
        }
    }
    let instanced = scene.instanced_meshes().get(from.instanced..);
    let nodes: Vec<NodeId> = (instanced.unwrap_or_default().iter())
        .filter(|m| matches!(m.mesh.geometry(), Geometry::Custom(mesh) if spare(mesh)))
        .map(|m| m.node)
        .collect();
    for node in nodes {
        if let Some(instanced) = scene.instanced_mesh_mut(node)
            && let Geometry::Custom(mesh) = instanced.geometry()
        {
            instanced.set_geometry(Geometry::Custom(trimmed.of(mesh)));
        }
    }
}

/// The meshes given back without spare room, beside what they were: what several nodes shared
/// they go on sharing.
#[derive(Default)]
struct Trimmed(HashMap<Held, (Arc<MeshData>, Arc<MeshData>)>);

impl Trimmed {
    fn of(&mut self, mesh: &Arc<MeshData>) -> Arc<MeshData> {
        let (_, trimmed) = self.0.entry(held(mesh)).or_insert_with(|| {
            let mut copy = MeshData::clone(mesh);
            trim(&mut copy);
            (Arc::clone(mesh), Arc::new(copy))
        });
        Arc::clone(trimmed)
    }
}

/// Whether the mesh's buffers have room they do not fill.
fn spare(mesh: &MeshData) -> bool {
    mesh.vertices.capacity() > mesh.vertices.len()
        || mesh.indices.capacity() > mesh.indices.len()
        || mesh.lightmap_uvs.capacity() > mesh.lightmap_uvs.len()
}

fn trim(mesh: &mut MeshData) {
    mesh.vertices.shrink_to_fit();
    mesh.indices.shrink_to_fit();
    mesh.lightmap_uvs.shrink_to_fit();
}

/// The meshes of every scene built so far, so that a later scene with an equal one takes that
/// instead of holding its own: rides that look out over the same hillside build the same ground,
/// trees and railings, and two rides through one tunnel are the same from end to end.
///
/// Equal meshes within one scene stay as many as they are. The renderer draws what has the same
/// mesh in one go, so merging them would change the order things are drawn in, and with it which
/// of two surfaces in the same place is seen.
#[derive(Debug, Default)]
pub(super) struct SharedMeshes(HashMap<u64, Vec<Weak<MeshData>>>);

impl SharedMeshes {
    /// Exchanges the custom meshes of `scene` for equal ones of earlier scenes.
    pub fn share(&mut self, scene: &mut Scene) {
        let mut exchange = Exchange::of(scene);
        let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(entry) = scene.mesh_mut(node)
                && let Geometry::Custom(mesh) = &mut entry.geometry
                && let Some(earlier) = exchange.earlier(self, mesh)
            {
                *mesh = earlier;
            }
        }
        let nodes: Vec<NodeId> = scene.instanced_meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(instanced) = scene.instanced_mesh_mut(node)
                && let Geometry::Custom(mesh) = instanced.geometry()
                && let Some(earlier) = exchange.earlier(self, mesh)
            {
                instanced.set_geometry(Geometry::Custom(earlier));
            }
        }
    }

    /// A mesh equal to `mesh` that is not among `taken`; without one, `mesh` is remembered.
    fn find(&mut self, mesh: &Arc<MeshData>, taken: &HashSet<Held>) -> Option<Arc<MeshData>> {
        let alike = self.0.entry(digest(mesh)).or_default();
        alike.retain(|seen| seen.strong_count() > 0);
        let known = (alike.iter()).any(|seen| std::ptr::eq(seen.as_ptr(), Arc::as_ptr(mesh)));
        if known {
            return None;
        }
        let earlier = (alike.iter().filter_map(Weak::upgrade))
            .find(|seen| !taken.contains(&held(seen)) && **seen == **mesh);
        if earlier.is_none() {
            alike.push(Arc::downgrade(mesh));
        }
        earlier
    }
}

/// Which mesh this is, as opposed to one equal to it.
type Held = *const MeshData;

fn held(mesh: &Arc<MeshData>) -> Held {
    Arc::as_ptr(mesh)
}

/// The exchange of one scene's meshes, one for one: what had one mesh has one afterwards, and
/// what had two has two.
struct Exchange {
    /// The meshes the scene has now.
    taken: HashSet<Held>,
    /// What was found for each mesh the scene had. Both are kept until the end, so that no two
    /// meshes are ever in the same place.
    found: HashMap<Held, (Arc<MeshData>, Option<Arc<MeshData>>)>,
}

impl Exchange {
    fn of(scene: &Scene) -> Self {
        let own = scene.meshes().iter().map(|m| &m.geometry);
        let instanced = scene.instanced_meshes().iter().map(|m| m.mesh.geometry());
        let taken = own.chain(instanced).filter_map(|geometry| match geometry {
            Geometry::Custom(mesh) => Some(held(mesh)),
            _ => None,
        });
        Self {
            taken: taken.collect(),
            found: HashMap::new(),
        }
    }

    /// The mesh of an earlier scene that takes the place of `mesh`, if there is one.
    fn earlier(
        &mut self,
        shared: &mut SharedMeshes,
        mesh: &Arc<MeshData>,
    ) -> Option<Arc<MeshData>> {
        if let Some((_, earlier)) = self.found.get(&held(mesh)) {
            return earlier.clone();
        }
        let earlier = shared.find(mesh, &self.taken);
        if let Some(earlier) = &earlier {
            self.taken.insert(held(earlier));
        }
        (self.found).insert(held(mesh), (Arc::clone(mesh), earlier.clone()));
        earlier
    }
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
    fn equal_meshes_are_held_once_for_all_scenes_and_as_often_as_before_in_each() {
        let strips = || [4, 5, 4].map(|length| Geometry::custom(strip(length)));
        let twice = Geometry::custom(strip(5));
        let mut scenes = [
            scene(&strips()),
            scene(&strips()),
            scene(&[twice.clone(), twice]),
        ];
        let first = meshes(&scenes[0]);
        let mut shared = SharedMeshes::default();
        for scene in &mut scenes {
            shared.share(scene);
        }
        assert_eq!(
            meshes(&scenes[0]),
            first,
            "the first scene has the originals"
        );
        assert_eq!(
            meshes(&scenes[1]),
            first,
            "the second takes them, one for one"
        );
        let third = meshes(&scenes[2]);
        assert_eq!(third[..2], [first[1], first[1]]);
        assert!(first.contains(&third[2]));
        let before = meshes(&scenes[1]);
        shared.share(&mut scenes[1]);
        assert_eq!(meshes(&scenes[1]), before, "doing it again changes nothing");
    }
}
