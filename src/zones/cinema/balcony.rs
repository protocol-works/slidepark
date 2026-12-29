//! The balcony front and the projection booth behind it.

use super::meshkit::Kit;
use super::{BALCONY, CEIL, HW, OPEN, Set, Z_BACK, Z_BOOTH, plain};
use relic::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub(super) fn build(set: &mut Set) {
    let (zf, soffit) = BALCONY;
    let mut plaster = Kit::new();
    let mut gilt = Kit::new();
    let mut wood = Kit::new();
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);

    // Soffit, parapet with stepped bands, fins and a central plaque.
    plaster.quad(
        [
            c(-HW, soffit, zf),
            c(HW, soffit, zf),
            c(HW, soffit, Z_BACK),
            c(-HW, soffit, Z_BACK),
        ],
        Vec3::NEG_Y,
    );
    plaster.span(c(-HW, soffit, zf), c(HW, 5.3, zf + 0.24));
    plaster.span(c(-HW, soffit - 0.02, zf - 0.09), c(HW, soffit + 0.16, zf));
    plaster.span(c(-HW, soffit + 0.16, zf - 0.045), c(HW, soffit + 0.3, zf));
    plaster.span(c(-HW, 5.02, zf - 0.05), c(HW, 5.3, zf));
    gilt.span(c(-HW, 4.5, zf - 0.025), c(HW, 4.9, zf));
    wood.span(c(-HW, 5.3, zf - 0.08), c(HW, 5.38, zf + 0.3));
    for i in 0..9 {
        let x = -HW + 0.875 + i as f32 * 1.53;
        plaster.span(c(x - 0.07, soffit + 0.3, zf - 0.07), c(x + 0.07, 5.02, zf));
    }
    for (half, proj, y0, y1) in [
        (1.1, 0.1, 4.3, 5.2),
        (0.8, 0.15, 4.4, 5.1),
        (0.5, 0.2, 4.5, 5.0),
    ] {
        plaster.span(c(-half, y0, zf - proj), c(half, y1, zf));
    }
    // Art Deco gilded ribs on the central balcony plaque and slender brass rail stanchions.
    for dx in [-0.28_f32, -0.14, 0.0, 0.14, 0.28] {
        let h = 0.22 - dx.abs() * 0.35;
        gilt.span(
            c(dx - 0.025, 4.75 - h, zf - 0.235),
            c(dx + 0.025, 4.75 + h, zf - 0.195),
        );
    }
    gilt.span(c(-HW, 5.44, zf - 0.03), c(HW, 5.48, zf + 0.01));
    for i in 0..9 {
        let x = -HW + 0.875 + i as f32 * 1.53;
        gilt.span(c(x - 0.018, 5.38, zf - 0.025), c(x + 0.018, 5.46, zf + 0.005));
    }
    // Beams under the soffit and the stepped balcony floor.
    for x in [-4.67_f32, -2.33, 0.0, 2.33, 4.67] {
        plaster.span(
            c(x - 0.14, soffit - 0.22, zf + 0.05),
            c(x + 0.14, soffit, Z_BACK),
        );
    }
    plaster.span(c(-HW, soffit, zf + 0.24), c(HW, 4.5, 8.0));
    plaster.span(c(-HW, soffit, 8.0), c(HW, 4.9, Z_BOOTH));

    // Booth wall, built around its four ports.
    let (p0, p1) = (6.33, 6.67);
    plaster.span(c(-HW, 4.9, Z_BOOTH), c(HW, p0, Z_BOOTH + 0.25));
    plaster.span(c(-HW, p1, Z_BOOTH), c(HW, CEIL, Z_BOOTH + 0.25));
    for (x0, x1) in [
        (-HW, -1.37),
        (-1.03, -0.56),
        (-0.34, 0.34),
        (0.56, 1.03),
        (1.37, HW),
    ] {
        plaster.span(c(x0, p0, Z_BOOTH), c(x1, p1, Z_BOOTH + 0.25));
    }
    plaster.span(c(-2.2, 6.9, Z_BOOTH - 0.05), c(2.2, 7.0, Z_BOOTH));
    plaster.span(c(-2.2, 6.0, Z_BOOTH - 0.05), c(2.2, 6.1, Z_BOOTH));
    // Art Deco gilded cornice trim and stepped brass bezel around the active projector port.
    gilt.span(c(-2.24, 6.98, Z_BOOTH - 0.068), c(2.24, 7.03, Z_BOOTH - 0.04));
    gilt.span(c(-2.24, 5.97, Z_BOOTH - 0.068), c(2.24, 6.02, Z_BOOTH - 0.04));
    for (px, half) in [(1.2_f32, 0.17_f32), (0.45, 0.11)] {
        for (a, b) in [
            (c(px - half - 0.065, p0 - 0.065, Z_BOOTH - 0.052), c(px + half + 0.065, p0 - 0.032, Z_BOOTH - 0.02)),
            (c(px - half - 0.065, p1 + 0.032, Z_BOOTH - 0.052), c(px + half + 0.065, p1 + 0.065, Z_BOOTH - 0.02)),
            (c(px - half - 0.065, p0 - 0.032, Z_BOOTH - 0.052), c(px - half - 0.032, p1 + 0.032, Z_BOOTH - 0.02)),
            (c(px + half + 0.032, p0 - 0.032, Z_BOOTH - 0.052), c(px + half + 0.065, p1 + 0.032, Z_BOOTH - 0.02)),
        ] {
            gilt.span(a, b);
        }
    }

    plaster.add(&mut set.scene, set.mats.plaster, "balcony");
    gilt.add(&mut set.scene, set.mats.gilt, "balcony-gilt");
    wood.add(&mut set.scene, set.mats.wood, "balcony-rail");

    // Steel port frames and fire shutters; the dark booth behind.
    let mut steel = Kit::new();
    for (x, half) in [
        (-1.2_f32, 0.17_f32),
        (-0.45, 0.11),
        (0.45, 0.11),
        (1.2, 0.17),
    ] {
        for (a, b) in [
            (
                c(x - half - 0.04, p0 - 0.04, 0.0),
                c(x + half + 0.04, p0, 0.0),
            ),
            (
                c(x - half - 0.04, p1, 0.0),
                c(x + half + 0.04, p1 + 0.04, 0.0),
            ),
            (c(x - half - 0.04, p0, 0.0), c(x - half, p1, 0.0)),
            (c(x + half, p0, 0.0), c(x + half + 0.04, p1, 0.0)),
        ] {
            steel.span(c(a.x, a.y, Z_BOOTH - 0.03), c(b.x, b.y, Z_BOOTH + 0.02));
        }
    }
    // One shutter dropped half way, hanging askew.
    steel.cuboid_rot(
        c(-1.22, p1 - 0.02, Z_BOOTH - 0.035),
        Vec3::new(0.46, 0.4, 0.012),
        Quat::from_rotation_z(0.16),
    );
    steel.cuboid(
        c(0.45, p1 + 0.26, Z_BOOTH - 0.03),
        Vec3::new(0.34, 0.4, 0.012),
    );
    steel.add(&mut set.scene, set.mats.rust, "booth-steel");

    let dark = plain(0x0a0a0a, 1.0);
    let mut booth = Kit::new();
    booth.quad(
        [
            c(-HW, 4.9, Z_BOOTH + 0.9),
            c(HW, 4.9, Z_BOOTH + 0.9),
            c(HW, CEIL, Z_BOOTH + 0.9),
            c(-HW, CEIL, Z_BOOTH + 0.9),
        ],
        Vec3::NEG_Z,
    );
    for node in booth.add(&mut set.scene, dark, "booth-dark") {
        set.probe_lit.push(node);
    }
    let _ = (OPEN, FRAC_PI_2);
}
