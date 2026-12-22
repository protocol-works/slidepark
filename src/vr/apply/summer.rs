//! What the rooms and rides of the third lap leave out on the headset: details that their builders
//! have marked for the flat screen alone, and shadows nobody would miss.

use relic::prelude::*;

use super::super::lamps;
use super::geometry::clear_custom_mesh;

/// How the name of a mesh begins that is only there on a flat screen.
const FLAT: &str = "flat-";
/// What is smaller throws no shadow, unless it is on the list.
const SMALL: f32 = 0.9;

/// Things small enough to be carried whose shadow tells where they are in the air.
const LOOSE: [&str; 7] = [
    "beach ball",
    "ball-white",
    "coconut",
    "reel",
    "cartwheel",
    "bucket-pail",
    "fish",
];
/// The parts of a guest that lie within the shadow of the coat.
const ON_A_COAT: [&str; 6] = [
    "guest-glove",
    "guest-sleeve",
    "guest-shoes",
    "guest-band",
    "guest-hat",
    "self",
];

/// What throws no shadow in the hotel: what stands in its rooms, whose lamps throw none either. The
/// floors, the walls and what hangs in the well do.
const FURNISHED: [&str; 14] = [
    "hotel-guest",
    "hotel-Both-Leather",
    "hotel-Both-Linen",
    "hotel-Both-Velvet",
    "hotel-Both-Curtain",
    "hotel-Both-Carpet",
    "hotel-Both-Soil",
    "hotel-Both-Ticking",
    "gives-hotel-Both-Ticking",
    "safe-door-brass",
    "piano-brass",
    "door-bed-brass",
    "door-bed-sheets",
    "door-stage-carpet",
];

/// Leaves out what `scene`, the zone or link called `name`, can do without.
pub(super) fn prune(scene: &mut Scene, name: &str) {
    if !lamps::are_chosen(name) {
        return;
    }
    let called = |scene: &Scene, node: NodeId, is: &dyn Fn(&str) -> bool| {
        (scene.graph().node(node)).is_some_and(|n| is(n.name.as_str()))
    };
    let flat = |name: &str| name.starts_with(FLAT);
    let slight = |scene: &Scene, node: NodeId| {
        called(scene, node, &|name| {
            ON_A_COAT.contains(&name) || FURNISHED.contains(&name)
        }) || (scene.node_world_aabb(node)).is_some_and(|b| b.size().max_element() < SMALL)
            && !called(scene, node, &|name| LOOSE.contains(&name))
    };
    let meshes: Vec<(NodeId, bool)> = (scene.meshes().iter())
        .map(|m| (m.node, called(scene, m.node, &flat)))
        .filter(|(node, flat)| *flat || slight(scene, *node))
        .collect();
    for (node, flat) in meshes {
        if flat {
            // Empty, so that nothing can bring it back by showing it.
            clear_custom_mesh(scene, node);
            scene.set_visible(node, false);
        }
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
    let instanced: Vec<(NodeId, bool)> = (scene.instanced_meshes().iter())
        .map(|m| (m.node, called(scene, m.node, &flat)))
        .filter(|(node, flat)| *flat || slight(scene, *node))
        .collect();
    for (node, flat) in instanced {
        if let Some(mesh) = scene.instanced_mesh_mut(node) {
            mesh.cast_shadow = false;
            if flat {
                mesh.set_geometry(Geometry::custom(MeshData::new(Vec::new(), Vec::new())));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::blank_scene;

    #[test]
    fn what_is_for_a_flat_screen_is_gone_and_small_things_throw_no_shadow() {
        let mut scene = blank_scene(0);
        let [flat, small, ball, wall] = [
            ("flat-a", 2.0),
            ("cup", 0.2),
            ("coconut", 0.2),
            ("wall", 3.0),
        ]
        .map(|(name, size)| {
            let mesh = BoxGeometry::cube(size).to_mesh_data();
            let look = StandardMaterial::from_hex(0xffffff);
            scene.add(Mesh::new(Geometry::custom(mesh), look).with_name(name))
        });
        let mut other = scene.clone();
        prune(&mut other, "greenhouse");
        assert!(other.meshes().iter().all(|m| m.cast_shadow));
        prune(&mut scene, "hotel");
        scene.set_visible(flat, true);
        let mut casts = |node| scene.mesh_mut(node).is_some_and(|m| m.cast_shadow);
        assert_eq!([small, ball, wall].map(&mut casts), [false, true, true]);
        let gone = scene.mesh_mut(flat).map(|m| m.geometry.is_empty());
        assert_eq!(gone, Some(true));
    }
}
