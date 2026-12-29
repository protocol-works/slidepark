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
    // Foreground mossy rock outcrops along the tram-climb verges (strictly outside the tram
    // track's clearance envelope and clear of all slide tubes and terraces).
    let track = super::track();
    for (idx, pair) in track.windows(2).enumerate().step_by(9) {
        let mid = (pair[0] + pair[1]) * 0.5;
        let along = Vec3::new(pair[1].x - pair[0].x, 0.0, pair[1].z - pair[0].z).normalize_or(Vec3::Z);
        let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
        let side = if hash2(idx as i32, 1, 141) < 0.5 {
            -1.0
        } else {
            1.0
        };
        let dist = 3.8 + 4.4 * hash2(idx as i32, 2, 142);
        let base = mid + right * (side * dist);
        if terrain::terrace_weight(base.x, base.z) > 0.25
            || terrain::track_near(base.x, base.z).0 < 3.4
            || clear.tube_distance(base.x, base.z, 5.0) < 2.5
        {
            continue;
        }
        // A primary boulder flanked by 1–2 smaller satellite stones.
        let count = 2 + (hash2(idx as i32, 3, 143) > 0.55) as usize;
        for c in 0..count {
            let off_a = (hash2(idx as i32 * 5 + c as i32, 4, 144) - 0.5) * 1.8;
            let off_r = (hash2(idx as i32 * 5 + c as i32, 5, 145) - 0.5) * 1.2;
            let p = base + along * off_a + right * (side * off_r.abs());
            if terrain::track_near(p.x, p.z).0 < 3.4 || terrain::terrace_weight(p.x, p.z) > 0.3 {
                continue;
            }
            let scale = if c == 0 {
                0.55 + 0.55 * hash2(idx as i32, 6, 146)
            } else {
                0.26 + 0.28 * hash2(idx as i32 * 3 + c as i32, 7, 147)
            };
            let squash = Vec3::new(
                1.0 + 0.45 * hash2(idx as i32 + c as i32, 8, 148),
                0.62 + 0.32 * hash2(idx as i32 + c as i32, 9, 149),
                0.95 + 0.3 * hash2(idx as i32 + c as i32, 10, 150),
            );
            rocks[(idx + c) % 3].push(Mat4::from_scale_rotation_translation(
                squash * scale,
                Quat::from_rotation_y(hash2(idx as i32 + c as i32, 11, 151) * TAU),
                Vec3::new(p.x, ground(p.x, p.z) + scale * 0.1, p.z),
            ));
        }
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
