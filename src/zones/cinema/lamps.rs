//! Practical lights: the wall sconces, the aisle-end lamps, the proscenium cove and the
//! lamps under the balcony.

use super::meshkit::{Kit, hash};
use super::{HW, RISE, Set, Z_BACK, Z_PROS, floor_y, material, plain};
use crate::zone::{BuildCtx, BuildResult};
use relic::prelude::*;

/// A stepped Art Deco sconce on a wall at `at`, facing `normal`.
fn sconce(glass: &mut Kit, brass: &mut Kit, at: Vec3, normal: Vec3, skew: f32) {
    let rot = Quat::from_rotation_arc(Vec3::Z, normal) * Quat::from_rotation_z(skew);
    let put = |kit: &mut Kit, c: Vec3, size: Vec3| kit.cuboid_rot(at + rot * c, size, rot);
    // Three reeded glass drums stepping up the wall, each on a brass collar.
    let out = at + normal * 0.03;
    for (y, r, h) in [
        (-0.36_f32, 0.15_f32, 0.25_f32),
        (-0.09, 0.112, 0.22),
        (0.15, 0.076, 0.2),
    ] {
        glass.drum(out + rot * Vec3::Y * y, r, r, h, 24);
        brass.drum(
            out + rot * Vec3::Y * (y - 0.025),
            r + 0.014,
            r + 0.014,
            0.03,
            24,
        );
    }
    brass.drum(out + rot * Vec3::Y * 0.35, 0.085, 0.02, 0.07, 20);
    brass.drum(out + rot * Vec3::Y * -0.47, 0.06, 0.165, 0.09, 24);
    put(
        brass,
        Vec3::new(0.0, -0.05, 0.012),
        Vec3::new(0.54, 0.82, 0.024),
    );
    put(
        brass,
        Vec3::new(0.0, -0.39, 0.065),
        Vec3::new(0.46, 0.05, 0.13),
    );
    put(
        brass,
        Vec3::new(0.0, -0.45, 0.05),
        Vec3::new(0.3, 0.07, 0.1),
    );
    put(
        brass,
        Vec3::new(0.0, 0.33, 0.06),
        Vec3::new(0.13, 0.04, 0.12),
    );
}

pub(super) fn sconces(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let glass = material(ctx, &mut set.scene, "glass", 0.3)?;
    let side = |sgn: f32, z: f32| {
        (
            Vec3::new(sgn * (HW - 0.2), floor_y(z) + 3.15, z),
            Vec3::new(-sgn, 0.0, 0.0),
        )
    };
    // (place, facing, alight, hanging askew)
    let all = [
        (side(-1.0, -3.4), true, 0.0),
        (side(1.0, -0.2), true, 0.0),
        (side(-1.0, 3.0), true, 0.03),
        (side(1.0, -3.4), false, 0.5),
        (side(-1.0, -0.2), false, 0.0),
        (side(1.0, 3.0), false, -0.06),
        ((Vec3::new(-6.35, 4.3, Z_PROS), Vec3::Z), true, 0.0),
        ((Vec3::new(6.35, 4.3, Z_PROS), Vec3::Z), false, 0.0),
        (
            (Vec3::new(0.0, RISE + 2.25, Z_BACK), Vec3::NEG_Z),
            true,
            0.0,
        ),
    ];
    let (mut lit, mut dead, mut brass) = (Kit::new(), Kit::new(), Kit::new());
    for ((at, normal), alight, skew) in all {
        sconce(
            if alight { &mut lit } else { &mut dead },
            &mut brass,
            at,
            normal,
            skew,
        );
        if alight {
            set.baked.points.push(PointLight::new(
                at + normal * 0.45 + Vec3::Y * 0.1,
                0xffc07a,
                1.5,
                7.5,
            ));
        }
    }
    let glow = glass
        .albedo_map
        .map_or(glass, |map| glass.with_emissive_map(map));
    let nodes = lit.add(&mut set.scene, glow.with_color_hex(0xffc27a), "sconce-lit");
    set.glow(nodes.iter().copied(), 3.2);
    set.probe_lit.extend(nodes);
    let nodes = dead.add(
        &mut set.scene,
        glass.with_color_hex(0x7a7268),
        "sconce-dead",
    );
    set.probe_lit.extend(nodes);
    let nodes = brass.add(&mut set.scene, set.mats.brass, "sconce-brass");
    set.probe_lit.extend(nodes);
    Ok(())
}

/// Small hooded lamps low on the aisle-end standards (a few still work) and the concealed
/// cove lamps behind the proscenium's top step.
pub(super) fn aisle_lights(set: &mut Set) {
    let (mut lit, mut dead, mut hoods) = (Kit::new(), Kit::new(), Kit::new());
    for r in 0..13_u32 {
        let z = -3.3 + r as f32 * 0.92;
        for (s, x) in [(-1.0_f32, -0.8_f32), (1.0, 0.8), (-1.0, 5.6), (1.0, -5.6)] {
            let id = r * 4 + (x.abs() as u32) + u32::from(s > 0.0) * 2;
            if r % 2 == 1 && x.abs() > 1.0 {
                continue;
            }
            let at = Vec3::new(x - s * 0.01, floor_y(z) + 0.3, z + 0.02);
            let alight = hash(id, 130) < 0.3;
            let kit = if alight { &mut lit } else { &mut dead };
            kit.cuboid(at - Vec3::X * s * 0.012, Vec3::new(0.02, 0.05, 0.09));
            hoods.cuboid(
                at + Vec3::new(-s * 0.02, 0.04, 0.0),
                Vec3::new(0.05, 0.02, 0.12),
            );
            if alight {
                set.baked.points.push(PointLight::new(
                    at + Vec3::new(-s * 0.22, 0.02, 0.0),
                    0xffb060,
                    0.16,
                    2.6,
                ));
            }
        }
    }
    let nodes = lit.add(
        &mut set.scene,
        StandardMaterial::emissive_hex(0xffb868, 0.0).with_rim(0.0),
        "aisle-lit",
    );
    set.glow(nodes.iter().copied(), 5.0);
    set.probe_lit.extend(nodes);
    let nodes = dead.add(&mut set.scene, plain(0x4a4238, 0.5), "aisle-dead");
    set.probe_lit.extend(nodes);
    let nodes = hoods.add(&mut set.scene, plain(0x1c1a18, 0.6), "aisle-hoods");
    set.probe_lit.extend(nodes);

    // Cove lamps: a warm wash up the gilded steps and over the sunburst.
    let y = super::OPEN.1 + 1.05;
    for (x, w) in [(-2.6_f32, 1.6_f32), (0.2, 2.2), (3.1, 0.9)] {
        set.baked.rects.push(RectAreaLight::look_at(
            Vec3::new(x, y - 0.05, Z_PROS + 0.2),
            Vec3::new(x, y + 2.0, Z_PROS + 0.25),
            0xffb46a,
            2.6,
            w,
            0.3,
        ));
    }

    // Two of the lamps let into the balcony soffit still burn over the back rows.
    let mut bowls = Kit::new();
    let mut rings = Kit::new();
    for (i, x) in [-4.67_f32, -2.33, 2.33, 4.67].into_iter().enumerate() {
        let at = Vec3::new(x + 1.16, super::BALCONY.1, 8.3);
        rings.drum(at - Vec3::Y * 0.03, 0.2, 0.2, 0.03, 20);
        if i == 0 || i == 2 {
            bowls.drum(at - Vec3::Y * 0.05, 0.12, 0.16, 0.03, 20);
            set.baked
                .points
                .push(PointLight::new(at - Vec3::Y * 0.35, 0xffb468, 1.1, 7.0));
        }
    }
    let nodes = bowls.add(
        &mut set.scene,
        StandardMaterial::emissive_hex(0xffc890, 0.0).with_rim(0.0),
        "soffit-lit",
    );
    set.glow(nodes.iter().copied(), 6.0);
    set.probe_lit.extend(nodes);
    let nodes = rings.add(&mut set.scene, set.mats.brass, "soffit-rings");
    set.probe_lit.extend(nodes);
}
