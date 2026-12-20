//! What stands on the beach in rows: the loungers and the parasols.

use std::f32::consts::{PI, TAU};

use relic::core::{Vertex, tube_mesh};
use relic::prelude::*;

use crate::interact::kit::Parts;

/// Adds a bent tube seen from a few metres off: no finer than it needs to be.
fn pipe(parts: &mut Parts, points: &[Vec3], radius: f32) {
    let options = TubeOptions::new(radius)
        .with_radial_segments(6)
        .with_tubular_segments(points.len() as u32 * 2);
    parts.add(
        &tube_mesh(&CatmullRomCurve::new(points.to_vec()), &options),
        Mat4::IDENTITY,
    );
}

/// A sun lounger facing `+Z`, two metres long: its frame and its canvas.
pub(super) fn lounger() -> (MeshData, MeshData) {
    let mut frame = Parts::new();
    let mut cloth = Parts::new();
    let bed = [
        (0.98, 0.3),
        (0.5, 0.315),
        (-0.12, 0.31),
        (-0.32, 0.36),
        (-0.62, 0.56),
        (-0.9, 0.76),
    ];
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.31;
        let rail: Vec<Vec3> = bed.iter().map(|&(z, y)| Vec3::new(x, y, z)).collect();
        pipe(&mut frame, &rail, 0.016);
        pipe(
            &mut frame,
            &[
                Vec3::new(x, 0.36, -0.3),
                Vec3::new(x * 1.04, 0.5, -0.2),
                Vec3::new(x * 1.04, 0.53, 0.02),
                Vec3::new(x * 1.04, 0.5, 0.2),
                Vec3::new(x, 0.32, 0.28),
            ],
            0.012,
        );
    }
    for (z, lean) in [(0.78, 0.07), (-0.2, -0.09)] {
        pipe(
            &mut frame,
            &[
                Vec3::new(-0.31, 0.31, z),
                Vec3::new(-0.315, 0.06, z + lean),
                Vec3::new(-0.27, 0.012, z + lean * 1.1),
                Vec3::new(0.27, 0.012, z + lean * 1.1),
                Vec3::new(0.315, 0.06, z + lean),
                Vec3::new(0.31, 0.31, z),
            ],
            0.014,
        );
    }
    for (z, y) in [(0.98, 0.3), (-0.9, 0.76)] {
        frame.rod(Vec3::new(-0.31, y, z), Vec3::new(0.31, y, z), 0.016, 6);
    }
    let sling: Vec<Vec3> = bed
        .iter()
        .map(|&(z, y)| Vec3::new(0.0, y - 0.014 - 0.03 * (1.0 - z * z).max(0.0), z))
        .collect();
    cloth.strap(&sling, Vec3::X, 0.59, 0.006);
    cloth.block(
        Vec3::new(0.46, 0.08, 0.2),
        0.035,
        Vec3::new(0.0, 0.73, -0.79),
        Quat::from_rotation_x(0.6),
    );
    (frame.mesh(), cloth.mesh())
}

/// A parasol standing at the origin: pole and ribs, and a canopy of eight panels, open by
/// `open` from `0.0` (furled) to `1.0`.
pub(super) fn parasol(open: f32) -> (MeshData, MeshData) {
    let (top, reach) = (2.42, 0.14 + 1.2 * open);
    let eave = top - 0.5 * open - 1.15 * (1.0 - open);
    let mut pole = Parts::new();
    pole.rod(Vec3::ZERO, Vec3::Y * (top + 0.06), 0.02, 8)
        .turned(
            &[
                (0.0, 0.0),
                (0.27, 0.0),
                (0.27, 0.05),
                (0.24, 0.085),
                (0.05, 0.1),
                (0.045, 0.3),
                (0.0, 0.3),
            ],
            16,
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .cone(
            Vec3::Y * (top + 0.04),
            Vec3::Y * (top + 0.14),
            0.035,
            0.006,
            8,
        );
    let mut canopy = MeshData::new(Vec::new(), Vec::new());
    const ROWS: u16 = 8;
    const ACROSS: u16 = 6;
    for k in 0..8_u16 {
        let a0 = f32::from(k) * TAU / 8.0;
        let rim = Vec3::new(a0.cos() * reach, eave, a0.sin() * reach);
        pole.rod(Vec3::Y * (top - 0.02), rim, 0.006, 4);
        pole.rod(
            Vec3::Y * (eave - 0.12 * open),
            rim.lerp(Vec3::Y * top, 0.5),
            0.005,
            4,
        );
        let base = canopy.vertices.len() as u16;
        for row in 0..=ROWS + 1 {
            // The last row hangs from the rim as a valance.
            let v = f32::from(row.min(ROWS)) / f32::from(ROWS);
            let hang = if row > ROWS { 0.13 } else { 0.0 };
            for i in 0..=ACROSS {
                let s = f32::from(i) / f32::from(ACROSS);
                // Between two ribs the cloth is pulled straight and sags a little.
                let (a, b) = (a0, a0 + TAU / 8.0);
                let flat =
                    Vec3::new(a.cos(), 0.0, a.sin()).lerp(Vec3::new(b.cos(), 0.0, b.sin()), s);
                let belly = (s * PI).sin();
                let scallop = if row > ROWS {
                    0.03 * (s * TAU * 2.0).cos()
                } else {
                    0.0
                };
                let p = flat * (reach * v)
                    + Vec3::Y
                        * (top + (eave - top) * v.powf(1.12) - 0.035 * belly * v * open - hang
                            + scallop);
                let n = (flat * 0.45 + Vec3::Y * if row > ROWS { 0.1 } else { 1.0 })
                    .normalize_or(Vec3::Y);
                canopy.vertices.push(Vertex::new(
                    p.to_array(),
                    n.to_array(),
                    [(f32::from(k) + 0.04 + 0.92 * s) * 0.5, v * 1.3],
                ));
            }
        }
        for row in 0..=ROWS {
            for i in 0..ACROSS {
                let a = base + row * (ACROSS + 1) + i;
                let c = a + ACROSS + 1;
                canopy.indices.extend([a, a + 1, c, a + 1, c + 1, c]);
            }
        }
    }
    (pole.mesh(), canopy)
}
