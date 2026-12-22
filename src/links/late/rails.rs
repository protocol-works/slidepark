//! The rails of the line, in lengths of three sleepers: on the bed of the first lap to begin with,
//! then in the air, and at last on the top of the cloud. And what of the hill the line does not need.

use relic::prelude::*;

use super::line;
use crate::assets::uv::box_m;
use crate::links::meshkit::{Batch, hash1, tint};
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// How long a length is, and how far apart its sleepers are.
const LONG: f32 = 2.04;
const APART: f32 = 0.68;
/// Half the gauge.
const HALF: f32 = 0.72;

/// How far the car reaches before and behind its middle, with its buffers.
const CAR: f32 = 5.3;

/// How far under the line the rails lie `s` metres on. The car stays level where they climb, as that
/// of a funicular does on its wedge of a frame: none of what lies under its front may come through
/// the floor.
fn under(rail: &Rail, s: f32) -> f32 {
    let own = rail.position(s).y;
    (0..=8)
        .map(|k| {
            rail.position((s - CAR + CAR * k as f32 / 4.0).clamp(0.0, rail.length()))
                .y
        })
        .fold(own, f32::min)
        - own
}

/// Lays them.
pub(super) fn lay(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let rail = line::middle();
    let lengths: Vec<Mat4> = (0..(rail.length() / LONG) as u32)
        // The first of them lie there already.
        .filter(|k| *k as f32 * LONG > line::ON_THE_GROUND)
        .map(|k| {
            let s = (k as f32 + 0.5) * LONG;
            let place = |s: f32| rail.position(s) + Vec3::Y * under(rail, s);
            let along = (place(s + LONG * 0.5) - place(s - LONG * 0.5)).normalize_or(Vec3::X);
            // In the air nothing holds them quite straight.
            let loose = ((s - 60.0) / 60.0).clamp(0.0, 1.0);
            let roll = |salt: u32| (hash1(k, salt) - 0.5) * loose;
            let turn = Quat::from_rotation_y(along.x.atan2(along.z) + roll(1) * 0.012)
                * Quat::from_rotation_x(-along.y.asin() + roll(2) * 0.02)
                * Quat::from_rotation_z(roll(3) * 0.03);
            Mat4::from_rotation_translation(turn, place(s) + Vec3::Y * roll(4) * 0.03)
        })
        .collect();
    let (mut wood, mut steel) = (Batch::new(), Batch::new());
    let sleeper = box_m(Vec3::new(2.15, 0.13, 0.24));
    for k in 0..3 {
        let at = Vec3::new(0.0, -0.17, (k as f32 - 1.0) * APART);
        wood.append(&sleeper, Mat4::from_translation(at));
    }
    for side in [-HALF, HALF] {
        steel.cuboid(
            Vec3::new(side, -0.06, 0.0),
            Vec3::new(0.032, 0.06, LONG * 0.5 + 0.004),
            Quat::IDENTITY,
        );
    }
    let mut timber = ctx.material(scene, "hill_sleeper", 2.2)?;
    timber.color = [0.8, 0.76, 0.72];
    let mut rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.7);
    rust.color = tint(0xd8c4b4, 1.0);
    for (batch, look, name) in [(wood, timber, "late-sleepers"), (steel, rust, "late-rails")] {
        for mesh in batch.finish() {
            scene.add_instanced_mesh(
                InstancedMesh::from_matrices(Geometry::custom(mesh), look, lengths.clone())
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_pickable(false),
            );
        }
    }
    Ok(())
}

/// How near the line a plant has to be to be planted here at all, by what it is called.
fn reach(name: &str) -> Option<f32> {
    match name {
        // Blades of grass, that nobody can tell apart from higher up.
        "meadow" => Some(42.0),
        _ => None,
    }
}

/// Leaves out what of the hill cannot be told from here, and what stands in the way.
pub(super) fn clear(scene: &mut Scene) {
    let rail = line::middle();
    // Where the line is still near enough to the ground to see a blade of grass, and where it is
    // near enough to touch a tree.
    let points: Vec<(Vec3, f32)> = (0..(rail.length() / 4.0) as u32)
        .map(|k| (rail.position(k as f32 * 4.0), k as f32 * 4.0))
        .filter(|(_, s)| *s < 420.0)
        .collect();
    let rows: Vec<(NodeId, String)> = (scene.instanced_meshes().iter())
        .map(|entry| (entry.node, entry.mesh.name.clone()))
        .collect();
    for (node, name) in rows {
        let reach = reach(&name);
        let Some(mesh) = scene.instanced_mesh_mut(node) else {
            continue;
        };
        let kept: Vec<Mat4> = (mesh.matrices().iter())
            .filter(|matrix| {
                let at = matrix.w_axis.truncate();
                let aside = |p: Vec3| (p - at).with_y(0.0).length();
                let blocks = (points.iter()).any(|(p, _)| {
                    let size = matrix.y_axis.truncate().length();
                    aside(*p) < if *s > 300.0 { 13.0 } else { 3.4 }
                        && p.y - at.y < 16.0 * size.max(0.7)
                        && p.y - at.y > -2.0
                });
                let seen = reach.is_none_or(|reach| {
                    points.iter().any(|(p, s)| *s < 170.0 && aside(*p) < reach)
                });
                seen && !(blocks && !name.starts_with("track"))
            })
            .copied()
            .collect();
        if kept.len() == mesh.instance_count() {
            continue;
        }
        if kept.is_empty() {
            scene.remove_node(node);
            continue;
        }
        mesh.set_instance_count(kept.len());
        for (index, matrix) in kept.iter().enumerate() {
            mesh.set_matrix_at(index, *matrix);
        }
    }
}
