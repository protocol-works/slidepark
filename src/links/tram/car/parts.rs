//! Shapes the car is built from: timber with the grain running the right way, leather bands,
//! and the elliptical arch of the roof.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::super::meshkit::{Batch, hash2};
use super::{HALF_WIDTH, RISE, SPRING};

/// A piece of timber: a box whose texture grain (`v`) runs along local axis `grain` (0 = x,
/// 1 = y, 2 = z) on every face that contains it. UVs are in metres, shifted per piece so two
/// boards cut from one texture never match.
pub(super) fn timber(batch: &mut Batch, center: Vec3, half: Vec3, rotation: Quat, grain: usize) {
    let axes = [rotation * Vec3::X, rotation * Vec3::Y, rotation * Vec3::Z];
    let h = [half.x, half.y, half.z];
    let key = (center * 37.0).round().as_ivec3();
    let shift = [
        hash2(key.x + key.z * 7, key.y, 91) * 3.0,
        hash2(key.y - key.x * 5, key.z, 92) * 3.0,
    ];
    for n in 0..3 {
        let (mut u, mut v) = ((n + 1) % 3, (n + 2) % 3);
        if u == grain {
            std::mem::swap(&mut u, &mut v);
        }
        for sign in [-1.0_f32, 1.0] {
            let c = center + axes[n] * (h[n] * sign);
            let (du, dv) = (axes[u] * h[u], axes[v] * h[v]);
            let (u0, v0) = (shift[0] + sign * 0.31, shift[1]);
            batch.quad(
                [c - du - dv, c + du - dv, c + du + dv, c - du + dv],
                [
                    [u0, v0],
                    [u0 + 2.0 * h[u], v0],
                    [u0 + 2.0 * h[u], v0 + 2.0 * h[v]],
                    [u0, v0 + 2.0 * h[v]],
                ],
                axes[n] * sign,
            );
        }
    }
}

/// An axis-aligned [`timber`].
pub(super) fn board(batch: &mut Batch, center: Vec3, half: Vec3, grain: usize) {
    timber(batch, center, half, Quat::IDENTITY, grain);
}

/// A flat band following `path`, `width` wide along `across` and `thickness` thick, shaded
/// smoothly round its bends. `u` runs across the band (`0..1`), `v` along it in metres.
pub(super) fn band(batch: &mut Batch, path: &[Vec3], across: Vec3, width: f32, thickness: f32) {
    if path.len() < 2 {
        return;
    }
    let last = path.len() - 1;
    let normal = |i: usize| {
        let tangent = path[(i + 1).min(last)] - path[i.saturating_sub(1)];
        tangent.cross(across).normalize_or(Vec3::X)
    };
    let side = across * (width * 0.5);
    let mut along = 0.0;
    for i in 0..last {
        let (a, b) = (path[i], path[i + 1]);
        let (na, nb) = (normal(i), normal(i + 1));
        let (ta, tb) = (na * (thickness * 0.5), nb * (thickness * 0.5));
        let next = along + (b - a).length();
        for face in [1.0_f32, -1.0] {
            batch.quad_n(
                [
                    a + ta * face - side,
                    a + ta * face + side,
                    b + tb * face + side,
                    b + tb * face - side,
                ],
                [[0.0, along], [1.0, along], [1.0, next], [0.0, next]],
                [na * face, na * face, nb * face, nb * face],
                (na + nb) * face,
            );
        }
        for edge in [1.0_f32, -1.0] {
            let e = side * edge;
            batch.quad(
                [a - ta + e, a + ta + e, b + tb + e, b - tb + e],
                [[0.0, along], [0.12, along], [0.12, next], [0.0, next]],
                across * edge,
            );
        }
        along = next;
    }
}

/// A point of the roof arch: an ellipse sprung from the cant rail, `inset` metres inside the
/// ceiling line. `angle` runs from `0` at the left wall over the crown to `PI` at the right.
pub(super) fn arch(angle: f32, inset: f32) -> (f32, f32) {
    (
        -(HALF_WIDTH - inset) * angle.cos(),
        SPRING + (RISE - inset) * angle.sin(),
    )
}

/// The unit normal of the arch at `angle`, pointing into the car.
pub(super) fn arch_normal(angle: f32) -> Vec3 {
    Vec3::new(angle.cos() / HALF_WIDTH, -angle.sin() / RISE, 0.0).normalize()
}

/// Height of the ceiling above the rail at lateral position `x`.
pub(super) fn ceiling_height(x: f32) -> f32 {
    let t = (x / HALF_WIDTH).clamp(-1.0, 1.0);
    SPRING + RISE * (1.0 - t * t).sqrt()
}

/// One skin of the arch from `z0` to `z1` between two angles, `steps` facets round. `uv` maps
/// `(fraction round the arc, z)` to texture coordinates; `inward` picks the lit side.
#[allow(clippy::too_many_arguments)]
pub(super) fn arch_skin(
    batch: &mut Batch,
    (z0, z1): (f32, f32),
    (from, to): (f32, f32),
    steps: u32,
    inset: f32,
    inward: bool,
    uv: impl Fn(f32, f32) -> [f32; 2],
) {
    for i in 0..steps {
        let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
        let (a0, a1) = (from + (to - from) * t0, from + (to - from) * t1);
        let ((x0, y0), (x1, y1)) = (arch(a0, inset), arch(a1, inset));
        let flip = if inward { 1.0 } else { -1.0 };
        let (n0, n1) = (arch_normal(a0) * flip, arch_normal(a1) * flip);
        batch.quad_n(
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y1, z0),
                Vec3::new(x1, y1, z1),
                Vec3::new(x0, y0, z1),
            ],
            [uv(t0, z0), uv(t1, z0), uv(t1, z1), uv(t0, z1)],
            [n0, n1, n1, n0],
            n0 + n1,
        );
    }
}

/// A timber rib following the arch at `z`.
pub(super) fn rib(batch: &mut Batch, z: f32, width: f32, depth: f32) {
    const STEPS: u32 = 18;
    for i in 0..STEPS {
        let (a0, a1) = (
            i as f32 / STEPS as f32 * PI,
            (i + 1) as f32 / STEPS as f32 * PI,
        );
        let ((x0, y0), (x1, y1)) = (arch(a0, depth * 0.5), arch(a1, depth * 0.5));
        let (a, b) = (Vec3::new(x0, y0, z), Vec3::new(x1, y1, z));
        let along = b - a;
        let rotation = Quat::from_rotation_z(along.y.atan2(along.x));
        timber(
            batch,
            (a + b) * 0.5,
            Vec3::new(along.length() * 0.5 + 0.004, depth * 0.5, width * 0.5),
            rotation,
            0,
        );
    }
}

/// Fills the wall between `bottom` and the ceiling arch at `z` with boards, `thick` deep.
pub(super) fn lunette(batch: &mut Batch, z: f32, bottom: f32, thick: f32) {
    const STEPS: i32 = 14;
    let step = 2.0 * HALF_WIDTH / STEPS as f32;
    for i in 0..STEPS {
        let (x0, x1) = (
            -HALF_WIDTH + step * i as f32,
            -HALF_WIDTH + step * (i + 1) as f32,
        );
        let top = ceiling_height(x0).max(ceiling_height(x1)) + 0.01;
        board(
            batch,
            Vec3::new((x0 + x1) * 0.5, (bottom + top) * 0.5, z),
            Vec3::new(step * 0.5, (top - bottom) * 0.5, thick * 0.5),
            1,
        );
    }
}
