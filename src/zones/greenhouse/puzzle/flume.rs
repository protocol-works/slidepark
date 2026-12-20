//! The shapes of the timber flume and of the water in it.

use relic::core::plane_mesh;
use relic::prelude::*;

use crate::interact::kit::Parts;

/// Half the inner width of the flume.
pub(super) const HALF_WIDTH: f32 = 0.12;

/// One section of flume, `length` long along `X`: planked bottom and sides with top rail lips,
/// plus two weathered iron binding straps around the outside.
pub(super) fn section(length: f32) -> (Parts, Parts) {
    let mut boards = Parts::new();
    boards
        .cuboid(
            Vec3::new(length, 0.024, 2.0 * HALF_WIDTH + 0.04),
            Vec3::Y * -0.045,
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length, 0.11, 0.02),
            Vec3::new(0.0, 0.0, HALF_WIDTH + 0.01),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length, 0.11, 0.02),
            Vec3::new(0.0, 0.0, -HALF_WIDTH - 0.01),
            Quat::IDENTITY,
        )
        // Top rim battens along both sides.
        .cuboid(
            Vec3::new(length + 0.004, 0.018, 0.03),
            Vec3::new(0.0, 0.056, HALF_WIDTH + 0.012),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length + 0.004, 0.018, 0.03),
            Vec3::new(0.0, 0.056, -HALF_WIDTH - 0.012),
            Quat::IDENTITY,
        );
    let mut straps = Parts::new();
    for x in [-length * 0.32, length * 0.32] {
        straps
            .cuboid(
                Vec3::new(0.028, 0.012, 2.0 * HALF_WIDTH + 0.056),
                Vec3::new(x, -0.058, 0.0),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.028, 0.125, 0.01),
                Vec3::new(x, 0.0, HALF_WIDTH + 0.024),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.028, 0.125, 0.01),
                Vec3::new(x, 0.0, -HALF_WIDTH - 0.024),
                Quat::IDENTITY,
            );
    }
    (boards, straps)
}

/// A flat strip of water `length` long along `+X` (from `x = 0` to `x = length`) and `width`
/// across `Z`, facing up. Anchoring at `x = 0` lets `EffectKind::Scale` surge water smoothly
/// downstream from head to tail.
pub(super) fn strip_from_origin(length: f32, width: f32) -> MeshData {
    let mut mesh = plane_mesh(length, width);
    for v in &mut mesh.vertices {
        v.pos[0] += length * 0.5;
        v.uv = [v.uv[0] * length, v.uv[1] * width];
    }
    mesh
}

/// A vertical water jet `height` tall hanging down along `-Y` from `y = 0` (the spout nozzle)
/// so scaling `Y` from `0.01 -> 1.0` shoots the jet visibly downward into the flume head.
pub(super) fn jet_from_top(radius: f32, height: f32) -> MeshData {
    let mut mesh = cylinder_mesh(radius, radius * 1.15, height, 12, false);
    for v in &mut mesh.vertices {
        v.pos[1] -= height * 0.5;
    }
    mesh
}
