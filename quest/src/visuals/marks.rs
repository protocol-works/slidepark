//! The small unlit overlay meshes spawned into every zone: aim rays, teleport and valve beads,
//! halo rings and the ride-comfort vignette.

use std::f32::consts::TAU;

use relic::prelude::*;
use slidepark::interact::kit::Parts;

/// Unit-length (`1.0 m` along `-Z`) unlit glowing ray rod scaled dynamically along `Z`.
pub(super) fn spawn_ray_mesh(scene: &mut Scene, name: &str) -> NodeId {
    let mut parts = Parts::new();
    parts.rod(Vec3::ZERO, Vec3::NEG_Z, 0.0045, 6);
    let mat = StandardMaterial::from_hex(0xffd485)
        .with_emissive(-1.35)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

pub(super) fn spawn_bead_mesh(scene: &mut Scene, hex: u32, radius: f32, index: usize) -> NodeId {
    let mut parts = Parts::new();
    parts.cuboid(Vec3::splat(radius * 2.0), Vec3::ZERO, Quat::IDENTITY);
    let mat = StandardMaterial::from_hex(hex).with_emissive(-1.4);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(format!("vr-bead-{index}"))
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

pub(super) fn spawn_ring_mesh(scene: &mut Scene, name: &str, hex: u32, radius: f32, tube: f32) -> NodeId {
    let mut parts = Parts::new();
    parts.ring(Vec3::ZERO, Vec3::Y, radius, tube);
    let mat = StandardMaterial::from_hex(hex).with_emissive(-1.3);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

/// 1-draw-call flat annular dark mask positioned in front of the headset for ride comfort.
pub(super) fn spawn_vignette_mesh(scene: &mut Scene) -> NodeId {
    let mesh = annulus_mesh(0.11, 0.36, 24);
    let mat = StandardMaterial::from_hex(0x040507)
        .with_emissive(-1.0)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false)
        .with_double_sided(true);
    let node = scene.add(
        Mesh::new(Geometry::custom(mesh), mat)
            .with_name("vr-comfort-vignette")
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

fn annulus_mesh(inner_r: f32, outer_r: f32, segments: u16) -> MeshData {
    let mut vertices = Vec::with_capacity((segments as usize + 1) * 2);
    let mut indices = Vec::with_capacity(segments as usize * 6);
    for i in 0..=segments {
        let a = i as f32 / segments as f32 * TAU;
        let (c, s) = (a.cos(), a.sin());
        vertices.push(Vertex {
            pos: [c * inner_r, s * inner_r, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
        });
        vertices.push(Vertex {
            pos: [c * outer_r, s * outer_r, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [1.0, 0.0],
        });
    }
    for i in 0..segments {
        let base = i * 2;
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    }
    MeshData::new(vertices, indices)
}
