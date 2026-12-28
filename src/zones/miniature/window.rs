//! The gable of the loft with its wide window: the frame, the panes, the light that opens for the
//! tram and the casement that stands open for the curtain.

use relic::prelude::*;

use super::loft::{SILL, Shell, WALL, WINDOW, roof};
use super::scale::{KNEE, LOFT_FRONT, LOFT_X, RIDGE};
use super::small::Small;
use crate::assets::uv;
use crate::zone::Collider;

const LEVEL: Quat = Quat::IDENTITY;

/// The panes that stand open, where the tram comes in reach.
pub const HATCH: (Vec2, Vec2) = (Vec2::new(-0.45, SILL), Vec2::new(1.15, 1.85));
/// The casement that stands open for the curtain.
pub const CASEMENT: (Vec2, Vec2) = (Vec2::new(-3.05, SILL), Vec2::new(-1.75, 1.85));
/// The uprights of the window.
const BARS: [f32; 6] = [-3.05, -1.75, -0.45, 1.15, 2.1, 3.05];

/// The gable with the window.
pub fn gable(shell: &mut Shell) {
    let z = LOFT_FRONT - WALL * 0.5;
    let wall = |shell: &mut Shell, x0: f32, x1: f32, y0: f32, y1: f32| {
        shell.plaster.cuboid(
            Vec3::new(x1 - x0, y1 - y0, WALL),
            Vec3::new((x0 + x1) * 0.5, (y0 + y1) * 0.5, z),
            LEVEL,
        );
    };
    wall(shell, -LOFT_X, LOFT_X, 0.0, SILL);
    // Beside the window up to the slope, and the strip over its slanting head.
    for side in [-1.0_f32, 1.0] {
        let end = WINDOW.1;
        for (facing, z) in [(1.0, LOFT_FRONT), (-1.0, LOFT_FRONT - WALL)] {
            shell.plaster.sheet(1, 1, |u, v| {
                let u = if facing > 0.0 { u } else { 1.0 - u };
                let (a, b) = if side > 0.0 {
                    (end, LOFT_X)
                } else {
                    (-LOFT_X, -end)
                };
                let x = a + (b - a) * u;
                let y = SILL + (roof(x) - SILL) * v;
                (Vec3::new(x, y, z), [x, y])
            });
        }
    }
    shell.colliders.push(Collider::cuboid(
        Vec3::new(0.0, SILL * 0.5, z),
        Vec3::new(LOFT_X * 2.0, SILL, WALL),
    ));
    // The panes keep everything in but where they stand open.
    let pane = |x0: f32, x1: f32, y0: f32, y1: f32| {
        Collider::aabb(
            Vec3::new(x0, y0, LOFT_FRONT - 0.06),
            Vec3::new(x1, y1, LOFT_FRONT),
        )
    };
    let (low, high) = HATCH;
    let (near, far) = CASEMENT;
    shell.colliders.extend([
        pane(-LOFT_X, near.x, SILL, RIDGE),
        pane(near.x, far.x, far.y, RIDGE),
        pane(far.x, low.x, SILL, RIDGE),
        pane(high.x, LOFT_X, SILL, RIDGE),
        pane(low.x, high.x, high.y, RIDGE),
    ]);
    // The frame: a deep sill, uprights, two transoms, and the slanting head.
    let depth = 0.09;
    let front = LOFT_FRONT - WALL * 0.5;
    shell.frame.block(
        Vec3::new(WINDOW.1 - WINDOW.0 + 0.16, 0.05, 0.30),
        0.01,
        Vec3::new(0.0, SILL - 0.02, front + 0.03),
        LEVEL,
    );
    for x in BARS {
        let top = roof(x) - 0.05;
        let end = x.abs() > 3.0;
        shell.frame.block(
            Vec3::new(if end { 0.11 } else { 0.06 }, top - SILL, depth),
            0.008,
            Vec3::new(x, (top + SILL) * 0.5, front),
            LEVEL,
        );
    }
    for y in [1.85, 2.75] {
        let end = (LOFT_X * (1.0 - (y - KNEE) / (RIDGE - KNEE))).min(WINDOW.1);
        shell.frame.block(
            Vec3::new(end * 2.0, 0.05, depth * 0.9),
            0.008,
            Vec3::new(0.0, y, front),
            LEVEL,
        );
    }
    // Two finer bars in every light but the open ones.
    for pair in BARS.windows(2) {
        let x = (pair[0] + pair[1]) * 0.5;
        let open = [HATCH, CASEMENT].iter().any(|(a, b)| x > a.x && x < b.x);
        let low = if open { 1.85 } else { SILL };
        let top = roof(x) - 0.05;
        shell.frame.block(
            Vec3::new(0.026, top - low, 0.04),
            0.005,
            Vec3::new(x, (top + low) * 0.5, front),
            LEVEL,
        );
    }
    // The casement, on its hinges at the left, swung out as far as it goes.
    let (low, high) = CASEMENT;
    let turn = Quat::from_rotation_y(1.88);
    let hinge = Vec3::new(low.x + 0.05, 0.0, front - 0.05);
    let size = Vec2::new(high.x - low.x - 0.09, high.y - low.y - 0.06);
    let mid = (low.y + high.y) * 0.5;
    let mut bar = |x: f32, y: f32, wide: f32, high: f32| {
        let at = hinge + turn * Vec3::new(x, 0.0, 0.0) + Vec3::Y * (mid + y);
        (shell.frame).block(Vec3::new(wide, high, 0.045), 0.006, at, turn);
    };
    for x in [0.03, size.x - 0.03] {
        bar(x, 0.0, 0.055, size.y);
    }
    bar(size.x * 0.5, 0.0, 0.026, size.y);
    for y in [-1.0, 1.0] {
        bar(size.x * 0.5, y * (size.y * 0.5 - 0.027), size.x, 0.055);
    }
}

/// The panes of the window, a little back in the frame, with the open ones left out.
pub fn panes() -> MeshData {
    let mut parts = Small::new();
    let z = LOFT_FRONT - WALL * 0.5;
    for pair in BARS.windows(2) {
        let (x0, x1) = (pair[0], pair[1]);
        let open = ([HATCH, CASEMENT].iter()).any(|(a, b)| x0 >= a.x - 0.01 && x1 <= b.x + 0.01);
        let low = if open { HATCH.1.y } else { SILL };
        parts.sheet(4, 1, |u, v| {
            let x = x0 + (x1 - x0) * u;
            let y = low + (roof(x) - 0.05 - low) * v;
            (Vec3::new(x, y, z), [x, y])
        });
    }
    let mut mesh = parts.mesh();
    uv::box_project(&mut mesh, Vec3::ONE);
    mesh
}
