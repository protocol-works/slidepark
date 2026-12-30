//! What the evening of 1988 does without, so that there is room in a frame for everybody who is there: what is small
//! throws no shadow of its own and is in no puddle. In the other years it does both. Nor is anything in a puddle
//! whose old self is in none: the back of a board would be there without its face.

use relic::prelude::*;

use crate::assets::uv;
use crate::interact::kit::Parts;
use crate::shared::Shared;

/// How large something may be at most, along its longest side, to be small, in metres.
const SMALL: f32 = 1.3;

/// A board of `size` with its edges taken off by `edge`: a fifth of what a round edge takes, and of a crate one sees no
/// more than that.
pub fn board(parts: &mut Parts, size: Vec3, edge: f32, at: Vec3, turn: Quat) {
    parts.add(&uv::rounded_box_m(size, edge, 1), Mat4::from_rotation_translation(turn, at));
}

pub struct Sparing {
    /// The small things, and whether each throws a shadow and is in the puddles in the other years.
    small: Vec<(NodeId, bool, bool)>,
    /// What has a fresh coat and is in the puddles, though in its old one it is not.
    coated: Vec<NodeId>,
    on: Shared<bool>,
}

impl Sparing {
    /// Finds what is small in `scene`.
    pub fn new(scene: &Scene) -> Self {
        let small = |mesh: &&MeshEntry| {
            let shape = mesh.geometry.to_mesh_data();
            let ends = shape.vertices.iter().map(|vertex| Vec3::from(vertex.pos));
            let (low, high) = ends.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| (low.min(at), high.max(at)));
            (high - low).max_element() < SMALL
        };
        let small = (scene.meshes().iter())
            .filter(|mesh| mesh.cast_shadow || mesh.reflect_in_mirrors)
            .filter(small)
            .map(|mesh| (mesh.node, mesh.cast_shadow, mesh.reflect_in_mirrors))
            .collect();
        let shape = |mesh: &MeshEntry| match &mesh.geometry {
            Geometry::Custom(shape) => Some(std::sync::Arc::as_ptr(shape)),
            _ => None,
        };
        let dull: Vec<_> = (scene.meshes().iter()).filter(|mesh| !mesh.reflect_in_mirrors).filter_map(shape).collect();
        let coated = (scene.meshes().iter())
            .filter(|mesh| mesh.reflect_in_mirrors && shape(mesh).is_some_and(|own| dull.contains(&own)))
            .map(|mesh| mesh.node)
            .collect();
        Self { small, coated, on: Shared::new(false) }
    }

    /// Does without them, or no longer.
    pub fn draw(&self, scene: &mut Scene, on: bool) {
        if self.on.replace(on) == on {
            return;
        }
        for &(node, casts, mirrored) in &self.small {
            if let Some(mesh) = scene.mesh_mut(node) {
                (mesh.cast_shadow, mesh.reflect_in_mirrors) = (casts && !on, mirrored && !on);
            }
        }
        for node in &self.coated {
            if let Some(mesh) = scene.mesh_mut(*node) {
                mesh.reflect_in_mirrors = !on;
            }
        }
    }
}
