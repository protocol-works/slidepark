//! The pieces a tube is assembled from: wall shells, flange rings, seam strips, the water
//! film and the leaves stuck to the wet plastic.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, hash1};
use super::super::rail::Rail;
use super::{Form, TubeStyle};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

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
fn frame(rail: &Rail, s: f32) -> (Vec3, Vec3, Vec3) {
    let (center, _) = sample(rail, s);
    let (_, right, up) = rail.frame(s.clamp(0.0, rail.length()));
    (center, right, up)
}

/// The direction from the axis towards the wall at `phi` radians round from the bottom.
fn outward(right: Vec3, up: Vec3, phi: f32) -> Vec3 {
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

/// A flat ring around the tube at `center`: radii `radii.0..radii.1`, `half` thick either way
/// along `tangent`, over the arc `half_arc` from the bottom.
#[allow(
    clippy::too_many_arguments,
    reason = "a ring in a frame has this many dimensions"
)]
pub(super) fn band(
    batch: &mut Batch,
    center: Vec3,
    tangent: Vec3,
    right: Vec3,
    up: Vec3,
    radii: (f32, f32),
    half: f32,
    half_arc: f32,
    segments: u32,
) {
    let (inner, outer) = radii;
    for k in 0..segments {
        let phi = |j: u32| -half_arc + 2.0 * half_arc * j as f32 / segments as f32;
        let (o0, o1) = (outward(right, up, phi(k)), outward(right, up, phi(k + 1)));
        let p = |o: Vec3, r: f32, side: f32| center + o * r + tangent * (side * half);
        let (u0, u1) = (phi(k) * outer, phi(k + 1) * outer);
        // Outer and inner faces.
        batch.quad_n(
            [
                p(o0, outer, -1.0),
                p(o1, outer, -1.0),
                p(o1, outer, 1.0),
                p(o0, outer, 1.0),
            ],
            [[u0, 0.0], [u1, 0.0], [u1, 2.0 * half], [u0, 2.0 * half]],
            [o0, o1, o1, o0],
            o0 + o1,
        );
        batch.quad_n(
            [
                p(o0, inner, -1.0),
                p(o1, inner, -1.0),
                p(o1, inner, 1.0),
                p(o0, inner, 1.0),
            ],
            [[u0, 0.0], [u1, 0.0], [u1, 2.0 * half], [u0, 2.0 * half]],
            [-o0, -o1, -o1, -o0],
            -(o0 + o1),
        );
        // The two flat faces.
        for side in [-1.0_f32, 1.0] {
            batch.quad(
                [
                    p(o0, inner, side),
                    p(o1, inner, side),
                    p(o1, outer, side),
                    p(o0, outer, side),
                ],
                [
                    [u0, 0.0],
                    [u1, 0.0],
                    [u1, outer - inner],
                    [u0, outer - inner],
                ],
                tangent * side,
            );
        }
    }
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

/// The water film between `from` and `to`: a shallow strip in the bottom of the tube.
pub(super) fn water(rail: &Rail, from: f32, to: f32, radius: f32) -> MeshData {
    const ACROSS: u32 = 6;
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 400);
    let half_arc = 0.47_f32;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let s = from + (to - from) * (i as f32 / rings as f32);
        let (center, right, up) = frame(rail, s);
        for k in 0..=ACROSS {
            let turn = k as f32 / ACROSS as f32 * 2.0 - 1.0;
            let phi = turn * half_arc;
            // The surface is nearly flat: it lifts off the wall towards the middle.
            let lift = 0.006 + (half_arc.cos() - phi.cos()).abs() * radius * 0.75;
            let p = center + outward(right, up, phi) * (radius - lift);
            mesh.vertices
                .push(Vertex::new(p.to_array(), up.to_array(), [phi * radius, s]));
        }
    }
    let stride = (ACROSS + 1) as u16;
    for i in 0..rings as u16 {
        for k in 0..ACROSS as u16 {
            let (a, b) = (i * stride + k, i * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
    let n = Vec3::from(mesh.vertices[0].normal);
    if (p(mesh.indices[1]) - p(mesh.indices[0]))
        .cross(p(mesh.indices[2]) - p(mesh.indices[0]))
        .dot(n)
        < 0.0
    {
        for tri in mesh.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
    mesh
}

/// Scatters fallen leaves over the lower half of the tube, thickest along the water's edge.
pub(super) fn add_leaves(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    forms: &[Form],
    step: f32,
) -> BuildResult<()> {
    let texture = ctx
        .assets
        .texture("links/leaves_albedo.png", TexKind::Color)?;
    let material = StandardMaterial::new([0.7, 0.64, 0.55], 0.0, 0.55)
        .with_albedo_map(register(scene, &texture))
        .with_alpha_cutoff(0.45)
        .with_double_sided(true);
    let mut batch = Batch::new();
    let count = (rail.length() * 7.0) as u32;
    for i in 0..count {
        let s = hash1(i, 21) * rail.length();
        let form = forms
            .get((s / step) as usize)
            .copied()
            .unwrap_or(Form::Sleeve);
        if form == Form::Sleeve {
            continue;
        }
        // Most leaves wash up beside the water; open sections collect more of them.
        let spread = hash1(i, 22) * 2.0 - 1.0;
        let reach = if form == Form::Open || i % 3 == 0 {
            1.5
        } else {
            0.42
        };
        let phi = spread.signum() * (0.4 + spread.abs().powf(1.6) * reach);
        let (center, right, up) = frame(rail, s);
        let out = outward(right, up, phi);
        let at = center + out * (style.radius - 0.009);
        let along = rail.tangent(s);
        let spin = Quat::from_axis_angle(out, hash1(i, 23) * TAU);
        let size = 0.032 + 0.034 * hash1(i, 24);
        let (a, b) = (spin * along * size, spin * along.cross(out) * size);
        // One of the twelve leaves on the 4 x 3 sheet.
        let cell = (hash1(i, 25) * 12.0) as u32 % 12;
        let (u0, v0) = ((cell % 4) as f32 * 0.25, (cell / 4) as f32 / 3.0);
        batch.quad(
            [at - a - b, at + a - b, at + a + b, at - a + b],
            [
                [u0, v0 + 1.0 / 3.0],
                [u0 + 0.25, v0 + 1.0 / 3.0],
                [u0 + 0.25, v0],
                [u0, v0],
            ],
            -out,
        );
    }
    for mesh in batch.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), material)
                .with_name("tube-leaves")
                .with_cast_shadow(false),
        );
    }
    let _ = PI;
    Ok(())
}
