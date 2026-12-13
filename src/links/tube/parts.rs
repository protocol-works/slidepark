//! The pieces a tube's wall is assembled from: shells and the strips that run along them.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::Batch;
use super::super::rail::Rail;

/// The cross-section of a wall: a full circle or, for an open flume, the arc left standing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    pub radius: f32,
    /// Half the arc kept, measured from the bottom: `PI` is a closed tube.
    pub half_arc: f32,
    pub segments: u32,
}

/// The point and direction `s` metres along `rail`, carried on straight past either end.
pub(super) fn sample(rail: &Rail, s: f32) -> (Vec3, Vec3) {
    let length = rail.length();
    let clamped = s.clamp(0.0, length);
    let tangent = rail.tangent(clamped);
    (rail.position(clamped) + tangent * (s - clamped), tangent)
}

/// The frame at `s` (see [`sample`]): `(centre, right, up)`.
pub(super) fn frame(rail: &Rail, s: f32) -> (Vec3, Vec3, Vec3) {
    let (center, _) = sample(rail, s);
    let (_, right, up) = rail.frame(s.clamp(0.0, rail.length()));
    (center, right, up)
}

/// The direction from the axis towards the wall at `phi` radians round from the bottom.
pub(super) fn outward(right: Vec3, up: Vec3, phi: f32) -> Vec3 {
    -up * phi.cos() + right * phi.sin()
}

/// One length of wall between rail distances `from` and `to`. `u` is metres along the tube and
/// `v` runs once around it. With `inside_out` the triangles face the axis but keep their
/// outward normals: the additive layer that glows where the sun strikes the tube from outside.
pub(super) fn shell(rail: &Rail, from: f32, to: f32, ring: &Ring, inside_out: bool) -> MeshData {
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 64);
    let radial = ring.segments.clamp(6, 96);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let s = from + (to - from) * (i as f32 / rings as f32);
        let (center, right, up) = frame(rail, s);
        for k in 0..=radial {
            let turn = k as f32 / radial as f32 * 2.0 - 1.0;
            let out = outward(right, up, turn * ring.half_arc);
            let p = center + out * ring.radius;
            let v = turn * ring.half_arc / TAU;
            mesh.vertices
                .push(Vertex::new(p.to_array(), out.to_array(), [s, v]));
        }
    }
    let stride = (radial + 1) as u16;
    for i in 0..rings as u16 {
        for k in 0..radial as u16 {
            let (a, b) = (i * stride + k, i * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    // Wind the triangles to face outward (or inward for the glow layer).
    let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
    let n = Vec3::from(mesh.vertices[0].normal);
    let faces_out = (p(mesh.indices[1]) - p(mesh.indices[0]))
        .cross(p(mesh.indices[2]) - p(mesh.indices[0]))
        .dot(n)
        > 0.0;
    if faces_out == inside_out {
        for tri in mesh.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
    mesh
}

/// A ribbon along the tube at `phi` radians round from the bottom on `radius`, `half_width`
/// either side, facing the axis (`inward`) or away from it.
#[allow(
    clippy::too_many_arguments,
    reason = "a ribbon on a tube has this many dimensions"
)]
pub(super) fn strip(
    batch: &mut Batch,
    rail: &Rail,
    from: f32,
    to: f32,
    radius: f32,
    phi: f32,
    half_width: f32,
    inward: bool,
) {
    let steps = (((to - from) / 0.3).ceil() as u32).max(1);
    let spread = half_width / radius;
    let edge = |s: f32, side: f32| {
        let (center, right, up) = frame(rail, s);
        let out = outward(right, up, phi + side * spread);
        (center + out * radius, out)
    };
    for i in 0..steps {
        let (a, b) = (
            from + (to - from) * i as f32 / steps as f32,
            from + (to - from) * (i + 1) as f32 / steps as f32,
        );
        let (p0, n0) = edge(a, -1.0);
        let (p1, n1) = edge(a, 1.0);
        let (p2, n2) = edge(b, 1.0);
        let (p3, n3) = edge(b, -1.0);
        let sign = if inward { -1.0 } else { 1.0 };
        batch.quad_n(
            [p0, p1, p2, p3],
            [
                [a, 0.0],
                [a, 2.0 * half_width],
                [b, 2.0 * half_width],
                [b, 0.0],
            ],
            [n0 * sign, n1 * sign, n2 * sign, n3 * sign],
            (n0 + n1) * sign,
        );
    }
}
