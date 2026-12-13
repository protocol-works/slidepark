//! The windows: old glass under years of dust, thick in the corners and streaked by rain (see
//! `hill/glass.rs` for how it is lit).

use relic::prelude::*;

use super::super::super::hill::{Hour, OldGlass, add_glass, old_glass};
use super::super::super::meshkit::{Batch, hash2};
use super::{BAY, BULKHEAD, END, HALF_WIDTH, HEAD, SILL};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// One pane in the plane `x = const` or `z = const`, wound to face `outward`, showing a
/// different part of the grime sheet from its neighbours.
fn pane(batch: &mut Batch, a: Vec3, b: Vec3, outward: Vec3, seed: i32) {
    let (lo, hi) = (a.min(b), a.max(b));
    let corners = if outward.x.abs() > 0.5 {
        [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(lo.x, lo.y, hi.z),
            Vec3::new(lo.x, hi.y, hi.z),
            Vec3::new(lo.x, hi.y, lo.z),
        ]
    } else {
        [
            Vec3::new(lo.x, lo.y, lo.z),
            Vec3::new(hi.x, lo.y, lo.z),
            Vec3::new(hi.x, hi.y, lo.z),
            Vec3::new(lo.x, hi.y, lo.z),
        ]
    };
    // Mirror every other pane so the same streak never sits in two windows in a row.
    let (u0, u1) = if hash2(seed, 3, 77) > 0.5 {
        (0.0, 1.0)
    } else {
        (1.0, 0.0)
    };
    batch.quad(
        corners,
        [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]],
        outward,
    );
}

/// Glazes the car.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    car: NodeId,
    hour: &Hour,
) -> BuildResult<()> {
    let mut glass = Batch::new();
    let mut seed = 0;
    for side in [-1.0_f32, 1.0] {
        let x = side * (HALF_WIDTH + 0.02);
        for k in 0..6 {
            let z = -BULKHEAD + BAY * k as f32;
            seed += 1;
            pane(
                &mut glass,
                Vec3::new(x, SILL + 0.02, z + 0.045),
                Vec3::new(x, HEAD, z + BAY - 0.045),
                Vec3::X * side,
                seed,
            );
        }
    }
    for end in [-1.0_f32, 1.0] {
        for side in [-1.0_f32, 1.0] {
            seed += 1;
            pane(
                &mut glass,
                Vec3::new(side * 0.46, SILL + 0.02, end * BULKHEAD),
                Vec3::new(side * (HALF_WIDTH - 0.02), HEAD, end * BULKHEAD),
                Vec3::Z * end,
                seed,
            );
        }
        for (x0, x1) in [(-HALF_WIDTH, -0.44), (-0.36, 0.36), (0.44, HALF_WIDTH)] {
            seed += 1;
            pane(
                &mut glass,
                Vec3::new(x0, SILL + 0.02, end * (END + 0.02)),
                Vec3::new(x1, HEAD, end * (END + 0.02)),
                Vec3::Z * end,
                seed,
            );
        }
    }

    let grime = ctx.texture(scene, "tram_glass_albedo.png", TexKind::Color)?;
    let material = old_glass(hour, grime, OldGlass::default());
    for mesh in glass.finish() {
        add_glass(scene, Some(car), mesh, &material, "tram-glass");
    }
    Ok(())
}
