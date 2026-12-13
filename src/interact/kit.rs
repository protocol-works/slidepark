//! Small modelling helpers for puzzle props, shared by every zone's `puzzle.rs`: merge a few
//! primitives into one mesh and add it to the scene as a prop that can move.

#![allow(
    dead_code,
    reason = "a toolkit for the zones' puzzle files; not every helper is used by every zone"
)]

use relic::core::{Vertex, cylinder_mesh, torus_mesh};
use relic::prelude::*;

use super::spec::Pose3;
use crate::assets::uv;

/// Primitives merged into one mesh, modelled around the origin.
#[derive(Default)]
pub struct Parts {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Parts {
    /// Nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `mesh` placed by `world`. A mesh that would overflow the index range is skipped.
    pub fn add(&mut self, mesh: &MeshData, world: Mat4) -> &mut Self {
        if self.vertices.len() + mesh.vertices.len() > u16::MAX as usize {
            return self;
        }
        let base = self.vertices.len() as u16;
        let normal_matrix = world.inverse().transpose();
        for v in &mesh.vertices {
            let p = world.transform_point3(Vec3::from(v.pos));
            let n = normal_matrix
                .transform_vector3(Vec3::from(v.normal))
                .normalize_or(Vec3::Y);
            self.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), v.uv));
        }
        self.indices.extend(mesh.indices.iter().map(|i| base + i));
        self
    }

    /// A box of `size` (metre UVs) centred on `at`.
    pub fn cuboid(&mut self, size: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &uv::box_m(size),
            Mat4::from_rotation_translation(rotation, at),
        )
    }

    /// A round bar from `a` to `b`.
    pub fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) -> &mut Self {
        self.cone(a, b, radius, radius, sides)
    }

    /// A round bar from `a` (radius `ra`) to `b` (radius `rb`).
    pub fn cone(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: u32) -> &mut Self {
        let length = (b - a).length();
        if length < 1e-5 {
            return self;
        }
        let rotation = Quat::from_rotation_arc(Vec3::Y, (b - a) / length);
        let mut mesh = cylinder_mesh(rb, ra, length, sides, false);
        // Metre UVs: around the bar and along it.
        let around = std::f32::consts::TAU * ra.max(rb);
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * around, v.uv[1] * length];
        }
        self.add(
            &mesh,
            Mat4::from_rotation_translation(rotation, (a + b) * 0.5),
        )
    }

    /// A ring of `radius` and tube radius `tube` about `axis`, centred on `at`.
    pub fn ring(&mut self, at: Vec3, axis: Vec3, radius: f32, tube: f32) -> &mut Self {
        let rotation = Quat::from_rotation_arc(Vec3::Z, axis.normalize_or(Vec3::Z));
        let mut mesh = torus_mesh(radius, tube, 8, 28);
        let around = std::f32::consts::TAU * radius;
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * around, v.uv[1] * tube * 6.0];
        }
        self.add(&mesh, Mat4::from_rotation_translation(rotation, at))
    }

    /// The merged mesh.
    pub fn mesh(self) -> MeshData {
        MeshData::new(self.vertices, self.indices)
    }

    /// Adds the merged mesh to `scene` at `pose`.
    pub fn spawn(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        pose: Pose3,
    ) -> NodeId {
        scene.add(
            Mesh::new(Geometry::custom(self.mesh()), material)
                .with_name(name)
                .with_position(pose.position)
                .with_rotation(pose.rotation),
        )
    }
}

/// A plain painted or metal surface for small props, without the engine's rim glow.
pub fn plain(hex: u32, roughness: f32, metallic: f32) -> StandardMaterial {
    StandardMaterial::from_hex(hex)
        .with_roughness(roughness)
        .with_metallic(metallic)
        .with_rim(0.0)
}

/// Every mesh node of `scene` called `name`: how a puzzle takes hold of something the zone
/// built (the water in a slide mouth, a lamp) without the zone handing it over.
pub fn find(scene: &Scene, name: &str) -> Vec<NodeId> {
    scene
        .graph()
        .iter()
        .filter(|(_, node)| node.name == name)
        .map(|(id, _)| id)
        .collect()
}
