//! The ironwork: cast-iron columns, the trussed arch ribs of the vault with their ring
//! ornaments, the arcade along each column row, purlins, rafters, posts and the glazing bars.
//! It is merged into a few large meshes lit by the irradiance volume and the sun.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use crate::zone::BuildResult;

use super::geo::{Builder, arc};
use super::shell::columns;
use super::slides::{EXIT_PORTAL_HALF, EXIT_PORTAL_TOP, roof_hole};
use super::{
    AISLE_TOP_Y, BAY, BAYS, COL_X, EAVE_Y, Gh, HALF_L, HALF_W, PANE, SPRING_Y, VAULT_R, WALL_H,
};

/// Height of the transom rail in the side walls and gables.
pub(super) const TRANSOM_Y: f32 = 2.85;
/// Bottom of the glazing, on top of the stone sill.
pub(super) const SILL_Y: f32 = WALL_H + 0.08;

/// Height of the roof line of a gable at `x`: the aisle roofs outside the columns, the
/// springing of the vault between them.
pub(super) fn gable_top(x: f32) -> f32 {
    if x.abs() > COL_X {
        EAVE_Y + (HALF_W - x.abs()) / (HALF_W - COL_X) * (AISLE_TOP_Y - EAVE_Y)
    } else {
        SPRING_Y
    }
}

/// The point on the vault at angle `theta` (0 at the `+X` springing, `PI` at `-X`).
pub(super) fn vault_point(theta: f32, radius: f32, z: f32) -> Vec3 {
    Vec3::new(theta.cos() * radius, SPRING_Y + theta.sin() * radius, z)
}

fn column(b: &mut Builder, base: Vec3) {
    // Square cast-iron base plate bolted onto the stone plinth at y = 0.6.
    b.cube(base + Vec3::Y * 0.615, Vec3::new(0.38, 0.03, 0.38));
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        // Washer flange + hex bolt head anchoring the column base to the stone plinth.
        b.cube(
            base + Vec3::new(sx * 0.145, 0.633, sz * 0.145),
            Vec3::new(0.044, 0.008, 0.044),
        );
        b.cube(
            base + Vec3::new(sx * 0.145, 0.646, sz * 0.145),
            Vec3::new(0.026, 0.02, 0.026),
        );
    }
    // Four cast-iron corner gusset ribs stiffening the column pedestal foot.
    for (dx, dz) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        b.beam(
            base + Vec3::new(dx * 0.165, 0.63, dz * 0.165),
            base + Vec3::new(dx * 0.105, 0.85, dz * 0.105),
            0.022,
            0.028,
            Vec3::new(dx, 0.0, dz),
        );
    }
    b.lathe(
        base,
        &[
            (0.17, 0.62),
            (0.17, 0.68),
            (0.13, 0.72),
            (0.135, 0.8),
            (0.1, 0.86),
            (0.085, 0.9),
        ],
        12,
    );
    // Both its ends are inside the mouldings.
    b.pipe(&[base + Vec3::Y * 0.9, base + Vec3::Y * 4.5], 0.082, 12, false);
    for y in [1.7, 3.1] {
        b.lathe(
            base,
            &[
                (0.082, y - 0.05),
                (0.1, y - 0.02),
                (0.1, y + 0.02),
                (0.082, y + 0.05),
            ],
            12,
        );
    }
    // Double necking astragal collar below the capital bell.
    b.lathe(
        base,
        &[
            (0.082, 4.38),
            (0.104, 4.405),
            (0.088, 4.43),
            (0.108, 4.455),
            (0.086, 4.48),
        ],
        12,
    );
    b.lathe(
        base,
        &[
            (0.082, 4.48),
            (0.105, 4.52),
            (0.095, 4.58),
            (0.125, 4.73),
            (0.172, 4.82),
            (0.184, 4.87),
        ],
        12,
    );
    // Four scrolled corner corbel brackets under the square abacus.
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        b.beam(
            base + Vec3::new(sx * 0.085, 4.62, sz * 0.085),
            base + Vec3::new(sx * 0.165, 4.86, sz * 0.165),
            0.024,
            0.028,
            Vec3::new(sx, 0.0, sz).normalize(),
        );
    }
    b.cube(base + Vec3::Y * 4.9, Vec3::new(0.39, 0.07, 0.39));
    b.cube(
        base + Vec3::Y * (4.93 + (SPRING_Y + 0.12 - 4.93) * 0.5),
        Vec3::new(0.18, SPRING_Y + 0.12 - 4.93, 0.18),
    );
}

/// The arcade between two neighbouring columns of a row: quadrant brackets up to the plate
/// with a ring in each spandrel.
fn arcade_bay(b: &mut Builder, x: f32, z0: f32) {
    let (spring, crown, reach) = (3.95, SPRING_Y - 0.1, 1.2);
    for (col, s) in [(z0, 1.0), (z0 + BAY, -1.0)] {
        let center = Vec3::new(x, spring, col + s * reach);
        let path = arc(
            center,
            Vec3::new(0.0, 0.0, -s),
            Vec3::Y,
            1.0,
            0.0,
            FRAC_PI_2,
            8,
        )
        .into_iter()
        .map(|p| {
            // Stretch the unit quadrant to the bracket's width and rise.
            Vec3::new(
                x,
                spring + (p.y - spring) * (crown - spring),
                center.z + (p.z - center.z) * reach,
            )
        })
        .collect::<Vec<_>>();
        for pair in path.windows(2) {
            let mid = (pair[0] + pair[1]) * 0.5;
            let radial = (mid - Vec3::new(x, spring, center.z)).normalize_or(Vec3::Y);
            b.link(pair[0], pair[1], 0.05, 0.07, radial);
        }
        let main_hub = Vec3::new(x, crown - 0.36, col + s * 0.38);
        b.wire(main_hub, Vec3::X, 0.27, 0.02, 16);
        // Victorian cast-iron rosette boss & quatrefoil spokes inside the arcade spandrel ring.
        b.wire(main_hub, Vec3::X, 0.068, 0.014, 10);
        for dir in [Vec3::Y, Vec3::Z] {
            b.link(
                main_hub - dir * 0.255,
                main_hub + dir * 0.255,
                0.016,
                0.016,
                Vec3::X,
            );
        }
        b.ring(
            Vec3::new(x, crown - 0.13, col + s * 0.82),
            Vec3::X,
            0.1,
            0.016,
            10,
        );
    }
    // A flat tie between the two brackets under the plate.
    b.beam(
        Vec3::new(x, crown, z0 + reach),
        Vec3::new(x, crown, z0 + BAY - reach),
        0.05,
        0.07,
        Vec3::Y,
    );
}

/// One trussed arch frame of the vault at `z`: two concentric ribs joined by radial struts,
/// with rings between the struts.
fn arch_frame(b: &mut Builder, z: f32, ornate: bool) {
    const SEGMENTS: u32 = 40;
    let inner_r = VAULT_R - 0.5;
    for (radius, width, depth) in [(VAULT_R, 0.09, 0.16), (inner_r, 0.06, 0.08)] {
        let path = arc(
            Vec3::new(0.0, SPRING_Y, z),
            Vec3::X,
            Vec3::Y,
            radius,
            0.0,
            PI,
            SEGMENTS,
        );
        for pair in path.windows(2) {
            let radial = ((pair[0] + pair[1]) * 0.5 - Vec3::new(0.0, SPRING_Y, z)).normalize();
            b.link(pair[0], pair[1], width, depth, radial);
        }
    }
    let struts = 20;
    for i in 0..=struts {
        let theta = i as f32 / struts as f32 * PI;
        b.link(
            vault_point(theta, inner_r, z),
            vault_point(theta, VAULT_R - 0.06, z),
            0.04,
            0.04,
            Vec3::Z,
        );
        if ornate && i < struts {
            let mid = theta + PI / struts as f32 * 0.5;
            let ring_c = vault_point(mid, VAULT_R - 0.27, z);
            b.wire(ring_c, Vec3::Z, 0.175, 0.016, 12);
            // Ornate rosette boss & crossed scrollwork spokes in alternating arch truss bays.
            if i % 2 == 0 {
                b.wire(ring_c, Vec3::Z, 0.044, 0.012, 8);
                let radial = Vec3::new(mid.cos(), mid.sin(), 0.0);
                let tangent = Vec3::new(-mid.sin(), mid.cos(), 0.0);
                for d in [
                    (radial + tangent).normalize(),
                    (radial - tangent).normalize(),
                ] {
                    b.link(ring_c - d * 0.165, ring_c + d * 0.165, 0.014, 0.014, Vec3::Z);
                }
            }
        }
    }
    // Knee braces from the inner rib down to the columns, with Victorian spandrel rings.
    for s in [-1.0, 1.0] {
        b.beam(
            Vec3::new(s * inner_r, SPRING_Y, z),
            Vec3::new(s * (COL_X - 0.08), SPRING_Y - 0.95, z),
            0.05,
            0.06,
            Vec3::Z,
        );
        if ornate {
            let upper = Vec3::new(s * (COL_X - 0.24), SPRING_Y - 0.34, z);
            b.wire(upper, Vec3::Z, 0.15, 0.016, 12);
            b.wire(upper, Vec3::Z, 0.042, 0.012, 8);
            b.wire(
                Vec3::new(s * (COL_X - 0.18), SPRING_Y - 0.64, z),
                Vec3::Z,
                0.072,
                0.013,
                10,
            );
        }
    }
}

/// Builds the iron frame.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let iron = gh
        .material("iron", 0.68)?
        .with_color_hex(0xd4dad0)
        .with_metallic(0.28)
        .with_normal_scale(1.0);
    let mut heavy = Builder::new();
    let mut bars = Builder::new();
    let (hole, hole_r) = roof_hole();

    for base in columns() {
        column(&mut heavy, base);
    }
    for side in [-1.0_f32, 1.0] {
        let x = side * COL_X;
        // Plate along the column tops, with the gutter of the aisle roof on its outer face.
        heavy.beam(
            Vec3::new(x, SPRING_Y + 0.02, -HALF_L),
            Vec3::new(x, SPRING_Y + 0.02, HALF_L),
            0.2,
            0.24,
            Vec3::Y,
        );
        heavy.beam(
            Vec3::new(x + side * 0.16, AISLE_TOP_Y + 0.02, -HALF_L),
            Vec3::new(x + side * 0.16, AISLE_TOP_Y + 0.02, HALF_L),
            0.14,
            0.1,
            Vec3::Y,
        );
        for k in 0..BAYS {
            arcade_bay(&mut heavy, x, -HALF_L + k as f32 * BAY);
        }
    }
    for k in 0..=BAYS {
        arch_frame(&mut heavy, -HALF_L + k as f32 * BAY, k != 0 && k != BAYS);
    }

    // Purlins, bay by bay so the one the slide broke through can be left out.
    for i in 1..12 {
        let theta = i as f32 * PI / 12.0;
        let radial = Vec3::new(theta.cos(), theta.sin(), 0.0);
        for k in 0..BAYS {
            let (z0, z1) = (-HALF_L + k as f32 * BAY, -HALF_L + (k + 1) as f32 * BAY);
            let mid = vault_point(theta, VAULT_R, (z0 + z1) * 0.5);
            if (mid - hole).length() < hole_r + 0.9 {
                continue;
            }
            let (w, d) = if i == 6 { (0.1, 0.14) } else { (0.06, 0.1) };
            // One ends where the next begins, inside the arch.
            heavy.link(
                vault_point(theta, VAULT_R + 0.03, z0),
                vault_point(theta, VAULT_R + 0.03, z1),
                w,
                d,
                radial,
            );
        }
    }

    // Glazing bars over the vault.
    let lines = (2.0 * HALF_L / PANE).round() as i32;
    for i in 1..lines {
        if i % 5 == 0 {
            continue;
        }
        let z = -HALF_L + i as f32 * PANE;
        let path = arc(
            Vec3::new(0.0, SPRING_Y, z),
            Vec3::X,
            Vec3::Y,
            VAULT_R + 0.06,
            0.0,
            PI,
            30,
        );
        for pair in path.windows(2) {
            let mid = (pair[0] + pair[1]) * 0.5;
            if (mid - hole).length() < hole_r {
                continue;
            }
            let radial = (mid - Vec3::new(0.0, SPRING_Y, z)).normalize();
            // Where the slide broke through, the last ones end in the air.
            if (mid - hole).length() < hole_r + 1.2 {
                bars.beam(pair[0], pair[1], 0.036, 0.05, radial);
            } else {
                bars.link(pair[0], pair[1], 0.036, 0.05, radial);
            }
        }
    }

    // Side aisles: rafters, a purlin, eaves beam, wall posts, rails and mullions.
    for side in [-1.0_f32, 1.0] {
        let top = Vec3::new(side * (COL_X + 0.1), AISLE_TOP_Y, 0.0);
        let eave = Vec3::new(side * (HALF_W + 0.04), EAVE_Y, 0.0);
        let normal = Vec3::new(side * (AISLE_TOP_Y - EAVE_Y), HALF_W - COL_X, 0.0).normalize();
        for i in 0..=lines {
            let z = Vec3::Z * (-HALF_L + i as f32 * PANE);
            if i % 5 == 0 {
                heavy.beam(top + z, eave + z, 0.07, 0.14, normal);
                heavy.beam(
                    Vec3::new(eave.x, SILL_Y, z.z),
                    Vec3::new(eave.x, EAVE_Y, z.z),
                    0.1,
                    0.1,
                    Vec3::X,
                );
                // A small quadrant bracket with a Victorian spandrel ring under each eaves rafter.
                let c = Vec3::new(eave.x - side * 0.5, EAVE_Y - 0.5, z.z);
                let quadrant = arc(c, Vec3::X * side, Vec3::Y, 0.5, 0.0, FRAC_PI_2, 5);
                for pair in quadrant.windows(2) {
                    heavy.link(pair[0], pair[1], 0.04, 0.04, Vec3::Z);
                }
                heavy.wire(
                    Vec3::new(eave.x - side * 0.2, EAVE_Y - 0.22, z.z),
                    Vec3::Z,
                    0.12,
                    0.014,
                    10,
                );
            } else {
                bars.beam(
                    top + z + normal * 0.07,
                    eave + z + normal * 0.07,
                    0.036,
                    0.05,
                    normal,
                );
                bars.beam(
                    Vec3::new(eave.x, SILL_Y, z.z),
                    Vec3::new(eave.x, EAVE_Y, z.z),
                    0.036,
                    0.05,
                    Vec3::X,
                );
            }
        }
        let along = |b: &mut Builder, p: Vec3, w: f32, d: f32, up: Vec3| {
            b.beam(p - Vec3::Z * HALF_L, p + Vec3::Z * HALF_L, w, d, up);
        };
        along(
            &mut heavy,
            (top + eave) * 0.5 + normal * 0.02,
            0.06,
            0.08,
            normal,
        );
        along(&mut heavy, eave + Vec3::Y * 0.03, 0.16, 0.18, Vec3::Y);
        along(
            &mut heavy,
            Vec3::new(eave.x, TRANSOM_Y, 0.0),
            0.06,
            0.07,
            Vec3::Y,
        );
        along(
            &mut heavy,
            Vec3::new(eave.x, SILL_Y + 0.03, 0.0),
            0.09,
            0.06,
            Vec3::Y,
        );
    }

    // Gables.
    for g in [-1.0_f32, 1.0] {
        let z = g * (HALF_L + 0.04);
        let far = g < 0.0;
        let count = (2.0 * HALF_W / 0.64).round() as i32;
        for i in 0..=count {
            let x = -HALF_W + i as f32 * (2.0 * HALF_W / count as f32);
            if (x.abs() - COL_X).abs() < 0.2 {
                continue;
            }
            let bottom = if far && x.abs() < EXIT_PORTAL_HALF {
                EXIT_PORTAL_TOP
            } else {
                SILL_Y
            };
            let heavy_post = i == 0 || i == count;
            let (w, d) = if heavy_post { (0.1, 0.1) } else { (0.04, 0.06) };
            let target = if heavy_post { &mut heavy } else { &mut bars };
            target.beam(
                Vec3::new(x, bottom, z),
                Vec3::new(x, gable_top(x), z),
                w,
                d,
                Vec3::Z,
            );
        }
        // Rails: sill, transom and the beam at the springing; raking beams over the aisles.
        for (y, w, d, x_max) in [
            (SILL_Y + 0.03, 0.09, 0.06, HALF_W),
            (TRANSOM_Y, 0.06, 0.07, HALF_W),
            (SPRING_Y, 0.16, 0.2, COL_X),
        ] {
            if far && y < EXIT_PORTAL_TOP {
                for s in [-1.0, 1.0] {
                    heavy.beam(
                        Vec3::new(s * EXIT_PORTAL_HALF, y, z),
                        Vec3::new(s * x_max, y, z),
                        d,
                        w,
                        Vec3::Z,
                    );
                }
            } else {
                heavy.beam(
                    Vec3::new(-x_max, y, z),
                    Vec3::new(x_max, y, z),
                    d,
                    w,
                    Vec3::Z,
                );
            }
        }
        for s in [-1.0, 1.0] {
            heavy.beam(
                Vec3::new(s * COL_X, AISLE_TOP_Y, z),
                Vec3::new(s * HALF_W, EAVE_Y, z),
                0.1,
                0.12,
                Vec3::Z,
            );
        }
        // The lunette: a fan of bars and two concentric arcs.
        let center = Vec3::new(0.0, SPRING_Y, z);
        for i in 1..15 {
            let theta = i as f32 * PI / 15.0;
            let dir = Vec3::new(theta.cos(), theta.sin(), 0.0);
            bars.beam(
                center + dir * 1.3,
                center + dir * (VAULT_R - 0.05),
                0.04,
                0.06,
                Vec3::Z,
            );
        }
        for (radius, target) in [(1.3, &mut heavy), (3.2, &mut bars)] {
            let path = arc(center, Vec3::X, Vec3::Y, radius, 0.0, PI, 30);
            for pair in path.windows(2) {
                target.link(pair[0], pair[1], 0.05, 0.06, Vec3::Z);
            }
        }
    }

    gh.add_probe_lit("iron-frame", heavy.finish(), iron, true);
    gh.add_probe_lit("glazing-bars", bars.finish(), iron, true);
    Ok(())
}
