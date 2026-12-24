//! What the rooms and rides of the third lap leave out on the headset: details that their builders
//! have marked for the flat screen alone, and shadows nobody would miss.

use relic::prelude::*;

use super::super::lamps;
use super::geometry::clear_custom_mesh;

/// How the name of a mesh begins that is only there on a flat screen.
const FLAT: &str = "flat-";
/// What is marked so and stays: with nothing between the posts, the stairs of the lighthouse would have
/// an invisible wall beside a drop.
const RAILING: &str = "flat-stair-rope";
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

/// What is never still in a room. A shadow map is drawn once and kept, until one thing in it moves:
/// these would have all of it drawn again in every frame.
const RESTLESS: [(&str, &[&str]); 1] = [(
    "miniature",
    &["conductor", "curtain", "guest-coat", "headlamps", "tram"],
)];

/// The black drapes of the pier, and the paint they have here. The lamps that lie on every fold of them
/// are baked, and a baked lamp puts no highlight on cloth: they would be a hole.
const DRAPES: (&str, u32) = ("film-drape", 0x494d58);

/// What has weaker bumps here, how it is known, and how strong they are left. The engine takes too few
/// samples of the small bright lamps in the picture of a room, so the light jumps from one direction to
/// the next, and every bump shows it: enamel looks like hammered tin, varnish like bark, and in a dark
/// corner fresh plaster looks like foil. The plaster of today has the same name and rougher bumps, and
/// keeps them.
const SMOOTH: [(&str, &str, f32, f32); 5] = [
    ("miniature", "reel", 1.0, 0.0),
    ("miniature", "jug", 1.0, 0.0),
    ("miniature", "shell-plaster", 0.5, 0.1),
    ("house", "new-shells", 1.1, 0.0),
    ("house", "new-armrests", 1.1, 0.0),
];

/// Paints what the baked lamps of 1936 would show as it is not, in the scene called `name`.
/// Doing it twice changes nothing more.
pub(super) fn paint(scene: &mut Scene, name: &str) {
    let many = scene.instanced_meshes().iter().map(|mesh| mesh.node);
    let named: Vec<(NodeId, String)> = (scene.meshes().iter().map(|mesh| mesh.node))
        .chain(many)
        .filter_map(|node| Some((node, scene.graph().node(node)?.name.clone())))
        .collect();
    for (node, called) in named {
        let Some(look) = scene.material_mut(node) else {
            continue;
        };
        if called.starts_with(DRAPES.0) {
            look.color = StandardMaterial::from_hex(DRAPES.1).color;
        }
        for (room, thing, below, left) in SMOOTH {
            if room == name && thing == called && look.normal_scale < below {
                look.normal_scale = look.normal_scale.min(left);
            }
        }
    }
}

/// Leaves out what `scene`, the zone or link called `name`, can do without.
pub(super) fn prune(scene: &mut Scene, name: &str) {
    if !lamps::are_chosen(name) {
        return;
    }
    let called = |scene: &Scene, node: NodeId, is: &dyn Fn(&str) -> bool| {
        (scene.graph().node(node)).is_some_and(|n| is(n.name.as_str()))
    };
    let flat = |name: &str| name.starts_with(FLAT) && name != RAILING;
    let restless = (RESTLESS.iter().find(|(room, _)| *room == name)).map_or(&[][..], |r| r.1);
    let slight = |scene: &Scene, node: NodeId| {
        called(scene, node, &|name| {
            ON_A_COAT.contains(&name)
                || FURNISHED.contains(&name)
                || restless.contains(&name)
                || name == RAILING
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
        let [flat, rope, small, ball, wall] = [
            ("flat-a", 2.0),
            (RAILING, 2.0),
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
        assert_eq!(
            [rope, small, ball, wall].map(&mut casts),
            [false, false, true, true]
        );
        let gone = [flat, rope].map(|node| scene.mesh_mut(node).map(|m| m.geometry.is_empty()));
        assert_eq!(gone, [Some(true), Some(false)]);
    }

    #[test]
    fn what_baked_lamps_show_wrongly_is_painted_once() {
        let mut scene = blank_scene(0);
        let mut add = |name: &str, bumps: f32| {
            let look = StandardMaterial::from_hex(0x23252b).with_normal_scale(bumps);
            scene.add(Mesh::new(BoxGeometry::cube(1.0), look).with_name(name))
        };
        let nodes = [
            add("film-drape-foot", 1.0),
            add("coat", 0.3),
            add("reel", 0.3),
            add("shell-plaster", 0.35),
            add("shell-plaster", 0.6),
        ];
        let mut looks = |name: &str| {
            paint(&mut scene, name);
            nodes.map(|node| {
                let look = scene.material_mut(node).expect("a mesh");
                (look.color[0], look.normal_scale)
            })
        };
        let pier = looks("pier");
        assert!(pier[0].0 > pier[1].0 * 3.0, "the drapes are lighter");
        assert_eq!(pier.map(|(_, bumps)| bumps), [1.0, 0.3, 0.3, 0.35, 0.6]);
        let once = looks("miniature");
        assert_eq!(once.map(|(_, bumps)| bumps), [1.0, 0.3, 0.0, 0.1, 0.6]);
        assert_eq!(once, looks("miniature"), "a second time changes nothing");
        assert_eq!(once[0].0, pier[0].0);
    }

    #[test]
    fn a_whole_row_of_seats_is_as_smooth_as_one() {
        let mut scene = blank_scene(0);
        let shell = Geometry::custom(BoxGeometry::cube(1.0).to_mesh_data());
        let row = InstancedMesh::new(shell, StandardMaterial::from_hex(0x402818), 3);
        let row = scene.add_instanced_mesh(row.with_name("new-shells"));
        paint(&mut scene, "house");
        let look = scene.material_mut(row).expect("a mesh");
        assert!(look.normal_scale < 0.5, "{}", look.normal_scale);
    }

    #[test]
    fn timber_that_is_only_grain_keeps_it() {
        let mut scene = blank_scene(0);
        let grain = scene.add_texture(Texture2D::from_rgba8(1, 1, vec![128; 4]));
        let timber = StandardMaterial::from_hex(0x5a4733).with_detail_map(DetailMap::new(grain));
        let [plain, papered] = [timber, timber.with_albedo_map(grain)]
            .map(|look| scene.add(Mesh::new(BoxGeometry::cube(1.0), look)));
        let left = |name: &str| {
            let mut scene = scene.clone();
            crate::vr::VrPreset::Quest3Crisp
                .config()
                .apply_to_scene(&mut scene, name);
            [plain, papered].map(|n| {
                scene.material_mut(n).map_or(0, |m| {
                    assert!(m.detail_map.is_none());
                    u8::from(m.normal_map.is_some())
                })
            })
        };
        assert_eq!(left("pier"), [1, 0]);
        assert_eq!(left("depot"), [0, 0]);
    }
}
