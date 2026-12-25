//! What the bore of the slide turns into once it is open: a tunnel of film, ring behind ring, that
//! lights up inwards and turns slowly, every ring against the next.

use std::f32::consts::TAU;

use relic::glam::Mat3;
use relic::prelude::*;

use super::echo::dye;
use super::mats::{Works, glows};
use super::plan::ease;
use super::slide::{BORE, FILMED, LONG, bore};
use super::splash::HIDDEN;
use super::state::Cutting;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// How many rings there are, how wide each of them is, and how far apart. The last is where the rider leaves the
/// slide: the ride goes on with film of its own.
const RINGS: usize = (FILMED / APART) as usize;
const WIDE: f32 = 0.60;
const APART: f32 = 0.625;
/// How far inside the bore they are: inside the lining of the ride's first bend as well, which lies in it.
const WITHIN: f32 = 0.085;
/// Seconds from one lighting up to the next, and for each.
const NEXT: f32 = 0.27;
const RISES: f32 = 1.4;
/// Seconds for a whole turn.
const ROUND: f32 = 34.0;

/// Builds it, out of sight.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let map = ctx.texture(works.scene, "film_a.jpg", TexKind::Color)?;
    let mut ring = Parts::new();
    ring.sheet(56, 2, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        // It bends in a little at both edges, as film does.
        let r = BORE - WITHIN - 0.008 * (2.0 * v - 1.0).powi(2);
        // Eight pictures round, of one of the four strips on the sheet.
        // It lies about its own middle, so that it keeps to the bend and under the water.
        (
            Vec3::new(c * r, s * r, WIDE * (0.5 - v)),
            [u * 2.0, 0.25 * v],
        )
    });
    let look = glows(works.scene, map, 1.0).with_roughness(0.65);
    Ok(works.scene.add_instanced_mesh(
        InstancedMesh::new(Geometry::custom(ring.mesh()), look, RINGS)
            .with_name("cutting-tunnel")
            .with_pickable(false)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_reflect_in_mirrors(false)
            .with_frustum_culled(false),
    ))
}

/// Draws it as `room` has it.
pub fn draw(node: NodeId, scene: &mut Scene, room: &Cutting) {
    let since = room.let_go();
    let Some(mesh) = scene.instanced_mesh_mut(node) else {
        return;
    };
    for slot in 0..RINGS {
        let lit = ease(since - NEXT * slot as f32, 0.0, RISES);
        if lit < 0.01 {
            if mesh.matrix_at(slot) != Some(HIDDEN) {
                mesh.set_matrix_at(slot, HIDDEN);
            }
            continue;
        }
        let (at, side, up) = bore((0.10 + 0.5 * WIDE + APART * slot as f32) / LONG);
        let turn = Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up)));
        let way = if slot % 2 == 0 { 1.0 } else { -1.0 };
        // Every other one is a little narrower: on the inside of the bend they slip into one another.
        let slim = if slot % 2 == 0 { 1.0 } else { 0.984 };
        let round = Quat::from_rotation_z(way * TAU * since / ROUND + 0.9 * slot as f32);
        mesh.set_matrix_at(
            slot,
            Mat4::from_scale_rotation_translation(Vec3::new(slim, slim, 1.0), turn * round, at),
        );
        // The further in the later in the evening.
        let k = slot as f32 / (RINGS - 1) as f32;
        let own = Vec3::from(dye(0.95 * k)).lerp(Vec3::ONE, 0.45);
        mesh.set_color_at(slot, (own * lit * (0.55 + 0.75 * k)).to_array());
    }
}
