//! Damage that differs from bay to bay: water runs down the painted panels, patches where the
//! plaster has let go of its brick or lath, and the broken pieces lying on the rubble heaps.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash};
use super::shell::PILASTERS;
use super::{BALCONY, FALL, HW, RISE, Set, Z_BACK, floor_y};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// A decal `size` across, centred on `at` and facing `normal` (horizontal), `flip` mirrors it.
fn decal(kit: &mut Kit, at: Vec3, size: Vec2, normal: Vec3, flip: bool) {
    let right = Vec3::Y.cross(normal) * size.x * 0.5;
    let up = Vec3::Y * size.y * 0.5;
    let (u0, u1) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
    kit.quad_uv(
        [
            at - right - up,
            at + right - up,
            at + right + up,
            at - right + up,
        ],
        [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]],
        normal,
    );
}

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let mut stains = [Kit::new(), Kit::new(), Kit::new()];
    let mut brick = Kit::new();
    let mut lath = Kit::new();
    for sgn in [-1.0_f32, 1.0] {
        let normal = Vec3::X * -sgn;
        for (bay, pair) in PILASTERS.windows(2).enumerate() {
            if bay == 0 && sgn > 0.0 {
                continue;
            }
            let id = bay as u32 * 2 + u32::from(sgn > 0.0);
            let (z0, z1) = (pair[0] + 0.66, pair[1] - 0.66);
            let (y0, y1) = (
                if bay == 0 {
                    3.15
                } else {
                    floor_y(pair[1]) + 1.85
                },
                6.95,
            );
            // One or two runs of water from the cornice down the panel.
            for n in 0..1 + u32::from(hash(id, 210) < 0.6) {
                let w = 0.9 + hash(id + n * 9, 211) * 0.9;
                let h = (1.6 + hash(id + n * 9, 212) * 2.4).min(y1 - y0);
                let z = z0 + w * 0.5 + hash(id + n * 9, 213) * (z1 - z0 - w);
                let which = ((hash(id + n * 9, 214) * 3.0) as usize).min(2);
                decal(
                    &mut stains[which],
                    Vec3::new(sgn * (HW - 0.031 - 0.002 * n as f32), y1 - h * 0.5, z),
                    Vec2::new(w, h),
                    normal,
                    hash(id, 215) < 0.5,
                );
            }
            // In most bays a patch of plaster has dropped off the wall behind the panel.
            let pick = hash(id, 220);
            if pick < 0.78 {
                let size = 1.15 + hash(id, 221) * 0.6;
                let at = Vec3::new(
                    sgn * (HW - 0.036),
                    y0 + size * 0.5 + hash(id, 222) * (y1 - y0 - size),
                    z0 + size * 0.5 + hash(id, 223) * (z1 - z0 - size),
                );
                let kit = if pick < 0.42 { &mut brick } else { &mut lath };
                decal(kit, at, Vec2::splat(size), normal, hash(id, 224) < 0.5);
            }
        }
    }
    // The back wall under the balcony.
    let mid = (RISE + 1.4 + BALCONY.1) * 0.5;
    decal(
        &mut lath,
        Vec3::new(1.1, mid, Z_BACK - 0.012),
        Vec2::splat(1.9),
        Vec3::NEG_Z,
        false,
    );
    decal(
        &mut brick,
        Vec3::new(-1.6, mid - 0.2, Z_BACK - 0.012),
        Vec2::splat(1.6),
        Vec3::NEG_Z,
        true,
    );

    for (k, kit) in stains.into_iter().enumerate() {
        let map = ctx.texture(
            &mut set.scene,
            [
                "stain1_albedo.png",
                "stain2_albedo.png",
                "stain3_albedo.png",
            ][k],
            TexKind::Color,
        )?;
        let material = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
            .with_rim(0.0)
            .with_albedo_map(map)
            .transparent(0.85);
        for node in kit.add(&mut set.scene, material, "water-stains") {
            if let Some(mut n) = set.scene.node_mut_by_id(node) {
                n.set_cast_shadow(false);
            }
            set.probe_lit.push(node);
        }
    }
    for (kit, file, name) in [
        (brick, "patch_brick.png", "bare-brick"),
        (lath, "patch_lath.png", "bare-lath"),
    ] {
        let map = ctx.texture(&mut set.scene, file, TexKind::Color)?;
        let material = StandardMaterial::new([0.8, 0.8, 0.8], 0.0, 0.9)
            .with_rim(0.0)
            .with_albedo_map(map)
            .with_alpha_cutoff(0.5);
        for node in kit.add(&mut set.scene, material, name) {
            if let Some(mut n) = set.scene.node_mut_by_id(node) {
                n.set_cast_shadow(false);
            }
        }
    }

    pieces(set);
    Ok(())
}

/// Slabs of ceiling plaster, bricks and split laths lying on and around the rubble heaps.
fn pieces(set: &mut Set) {
    let heaps = [
        (FALL, Vec2::new(1.7, 1.5), 0.62, 70_u32),
        (Vec2::new(-6.3, 5.2), Vec2::new(0.6, 1.0), 0.25, 34),
        (Vec2::new(6.15, -4.5), Vec2::new(0.85, 1.5), 0.6, 44),
        (Vec2::new(-0.5, FALL.y + 0.5), Vec2::new(0.8, 1.1), 0.22, 22),
    ];
    let mut slabs = Kit::new();
    let mut bricks = Kit::new();
    let mut laths = Kit::new();
    for (h, (centre, radius, height, count)) in heaps.into_iter().enumerate() {
        for k in 0..count {
            let k = k + h as u32 * 100;
            let (ang, r) = (hash(k, 230) * TAU, hash(k, 231).sqrt() * 1.15);
            let (x, z) = (
                centre.x + ang.cos() * r * radius.x,
                centre.y + ang.sin() * r * radius.y,
            );
            if x.abs() > HW - 0.15 {
                continue;
            }
            let rise = height * (1.0 - (r * r).min(1.0)).powf(0.8) * 0.55;
            let tilt = Quat::from_euler(
                relic::glam::EulerRot::YXZ,
                hash(k, 232) * TAU,
                shash(k, 233) * 0.55,
                shash(k, 234) * 0.55,
            );
            let base = Vec3::new(x, floor_y(z) + rise, z);
            match k % 4 {
                0 | 1 => {
                    let s = 0.1 + 0.3 * hash(k, 235).powi(2);
                    slabs.cuboid_rot(
                        base + Vec3::Y * s * 0.22,
                        Vec3::new(
                            s * (1.0 + hash(k, 236)),
                            0.03 + s * 0.14,
                            s * (0.7 + hash(k, 237)),
                        ),
                        tilt,
                    );
                }
                2 => bricks.cuboid_rot(base + Vec3::Y * 0.05, Vec3::new(0.215, 0.065, 0.102), tilt),
                _ => laths.cuboid_rot(
                    base + Vec3::Y * 0.06,
                    Vec3::new(0.5 + hash(k, 238) * 0.9, 0.008, 0.035),
                    tilt,
                ),
            }
        }
    }
    slabs.add(
        &mut set.scene,
        set.mats.plaster.with_color_hex(0xe0dcd4),
        "fallen-slabs",
    );
    bricks.add(&mut set.scene, set.mats.brick, "fallen-bricks");
    laths.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0xb0a084),
        "fallen-laths",
    );
}
