//! Boulders: on the steeper ground and the banks of the terraces.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{fbm, hash2};
use super::KeepClear;
use super::terrain::{self, ground, ground_normal};
use crate::zone::{BuildCtx, BuildResult};

/// A boulder: a sphere pushed about by noise and sunk a little into the ground.
fn rock_mesh(seed: u32, segments: u32) -> MeshData {
    let mut mesh = SphereGeometry::new(1.0, segments).to_mesh_data();
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        let bump = fbm(p.x * 1.3 + seed as f32, p.z * 1.3 + p.y * 1.7, seed) * 0.32
            + fbm(p.x * 3.1, p.y * 3.1 + p.z * 2.3, seed + 5) * 0.1;
        let mut q = p * (1.0 + bump);
        q.y = q.y.max(-0.35) * 0.72;
        v.pos = q.to_array();
        v.normal = (p + Vec3::Y * 0.25).normalize().to_array();
    }
    crate::assets::uv::box_project(&mut mesh, Vec3::ONE);
    mesh
}

/// Scatters the boulders.
pub(super) fn add_rocks(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
) -> BuildResult<()> {
    let rock = ctx.material(scene, "rock_moss", 2.0)?;
    let mut rocks: [Vec<Mat4>; 3] = Default::default();
    for i in 0..520 {
        let x = -150.0 + hash2(i, 3, 91) * 300.0;
        let z = -40.0 + hash2(i, 4, 92) * 300.0;
        let steep = 1.0 - ground_normal(x, z).y;
        let bank = terrain::terrace_weight(x, z);
        if (steep < 0.035 + 0.05 * hash2(i, 5, 93) && !(0.05..0.6).contains(&bank))
            || bank > 0.9
            || terrain::track_near(x, z).0 < 3.0
            || clear.tube_distance(x, z, 4.0) < 2.0
        {
            continue;
        }
        let size = 0.35 + 1.5 * hash2(i, 6, 94).powi(3);
        let squash = Vec3::new(
            1.0 + 0.5 * hash2(i, 7, 95),
            0.7 + 0.4 * hash2(i, 8, 96),
            1.0,
        );
        rocks[(i % 3) as usize].push(Mat4::from_scale_rotation_translation(
            squash * size,
            Quat::from_rotation_y(hash2(i, 9, 97) * TAU),
            Vec3::new(x, ground(x, z) + size * 0.12, z),
        ));
    }
    for (seed, matrices) in rocks.into_iter().enumerate() {
        if !matrices.is_empty() {
            let rock_seed = seed as u32 * 7 + 3;
            scene.add_instanced_mesh(
                InstancedMesh::from_matrices(
                    Geometry::custom(rock_mesh(rock_seed, 14)),
                    rock,
                    matrices,
                )
                .with_lod_level(40.0, Geometry::custom(rock_mesh(rock_seed, 7)))
                .with_lod_level(95.0, Geometry::custom(rock_mesh(rock_seed, 5)))
                .with_name("rocks")
                .with_pickable(false)
                .with_cast_shadow(false),
            );
        }
    }
    Ok(())
}
