//! One draw for many things that move by themselves: guests of the hotel, chandeliers. All of one
//! material become one skinned mesh whose bones are the nodes they hang on, so the game goes on
//! moving and hiding those as it always did.

use relic::core::MAX_SKIN_JOINTS;
use relic::prelude::*;

/// What the meshes are called that take the place of others.
const GATHERED: &str = "gathered";
/// The most corners a mesh may have.
const CORNERS: usize = 65_535;

/// What there are many of in the zone or link called `name`, by the names of the meshes.
fn many(name: &str) -> &'static [&'static str] {
    match name {
        "hotel" => &["hotel-guest", "chandelier", "chandelier-shade"],
        _ => &[],
    }
}

/// Gathers what there are many of in `scene`, the zone or link called `name`.
pub(super) fn gather(scene: &mut Scene, name: &str) {
    for wanted in many(name) {
        while gather_one(scene, wanted) {}
    }
}

/// Gathers as many meshes called `wanted` as one can take, and says whether there were any.
fn gather_one(scene: &mut Scene, wanted: &str) -> bool {
    let mut base = MeshData::default();
    let (mut joints, mut nodes) = (Vec::new(), Vec::new());
    let mut look: Option<(StandardMaterial, bool)> = None;
    for entry in scene.meshes() {
        let Geometry::Custom(mesh) = &entry.geometry else {
            continue;
        };
        let called = scene
            .graph()
            .node(entry.node)
            .is_some_and(|n| n.name == wanted);
        let plain = entry.shader.is_none()
            && entry.lightmap.is_none()
            && entry.morph_targets.is_empty()
            && !entry.material.is_transparent();
        let fits =
            nodes.len() < MAX_SKIN_JOINTS && base.vertices.len() + mesh.vertices.len() <= CORNERS;
        if !called || !plain || !fits || mesh.indices.is_empty() {
            continue;
        }
        if *look.get_or_insert((entry.material, entry.receive_shadow))
            != (entry.material, entry.receive_shadow)
        {
            continue;
        }
        let first = base.vertices.len() as u16;
        base.vertices.extend_from_slice(&mesh.vertices);
        base.indices.extend(mesh.indices.iter().map(|i| i + first));
        joints.resize(base.vertices.len(), [nodes.len() as u16, 0, 0, 0]);
        nodes.push(entry.node);
    }
    let Some((material, receive_shadow)) = look.filter(|_| nodes.len() > 1) else {
        return false;
    };
    let weights = vec![[1.0, 0.0, 0.0, 0.0]; joints.len()];
    let bones = Skeleton::new(nodes.clone(), vec![Mat4::IDENTITY; nodes.len()]);
    let mut all = SkinnedMesh::new(base, joints, weights, bones, material)
        .with_name(GATHERED)
        .with_cast_shadow(false);
    all.receive_shadow = receive_shadow;
    all.pickable = false;
    all.frustum_culled = false;
    scene.add_skinned_mesh(all);
    for node in nodes {
        if let Some(entry) = scene.mesh_mut(node) {
            entry.geometry = Geometry::custom(MeshData::default());
            entry.cast_shadow = false;
        }
    }
    true
}

/// Hides of what was gathered whatever the game has hidden since. Call it before each frame.
pub(super) fn follow(scene: &mut Scene) {
    for at in 0..scene.skinned_meshes().len() {
        let entry = &scene.skinned_meshes()[at];
        let graph = scene.graph();
        if graph.node(entry.node).is_none_or(|n| n.name != GATHERED) {
            continue;
        }
        let node = entry.node;
        let mut seen = 0_u64;
        for (bit, joint) in entry.skeleton.joints.iter().enumerate() {
            seen |= u64::from(graph.world_visible(*joint)) << bit;
        }
        scene.set_visible(node, seen != 0);
        if let Some(entry) = scene.skinned_mesh_mut(node) {
            for (bit, bind) in entry.skeleton.inverse_bind_matrices.iter_mut().enumerate() {
                *bind = if seen >> bit & 1 == 1 {
                    Mat4::IDENTITY
                } else {
                    Mat4::from_scale(Vec3::ZERO)
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::blank_scene;

    fn hang(scene: &mut Scene, x: f32, name: &str) -> NodeId {
        let cube = Geometry::custom(BoxGeometry::cube(1.0).to_mesh_data());
        let look = StandardMaterial::from_hex(0xffffff);
        scene.add(
            Mesh::new(cube, look)
                .with_name(name)
                .with_position(Vec3::X * x),
        )
    }

    #[test]
    fn many_become_one_and_whoever_is_hidden_stays_hidden() {
        let mut scene = blank_scene(0);
        let [a, b, other] = [(0.0, "chandelier"), (3.0, "chandelier"), (6.0, "piano")]
            .map(|(x, name)| hang(&mut scene, x, name));
        gather(&mut scene, "whale");
        assert!(scene.skinned_meshes().is_empty());
        gather(&mut scene, "hotel");
        let [one] = scene.skinned_meshes() else {
            panic!("one mesh");
        };
        assert_eq!(one.skeleton.joints, [a, b]);
        assert_eq!(one.base_mesh.triangle_count(), 24);
        let count = |scene: &mut Scene, node| scene.mesh_mut(node).map(|m| m.geometry.is_empty());
        assert_eq!(
            [a, b, other].map(|n| count(&mut scene, n)),
            [Some(true), Some(true), Some(false)]
        );

        scene.set_visible(b, false);
        follow(&mut scene);
        let binds = &scene.skinned_meshes()[0].skeleton.inverse_bind_matrices;
        assert_eq!(binds[..], [Mat4::IDENTITY, Mat4::from_scale(Vec3::ZERO)]);
        let node = scene.skinned_meshes()[0].node;
        scene.set_visible(a, false);
        follow(&mut scene);
        assert!(!scene.graph().world_visible(node));
        scene.set_visible(b, true);
        follow(&mut scene);
        assert!(scene.graph().world_visible(node));
    }
}
