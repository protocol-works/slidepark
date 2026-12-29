//! What has moved in since the doors closed: ivy through the roof and the breach, ferns where
//! the sun reaches the floor, and cobwebs in the corners.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet};
use super::{CEIL, FALL, HOLE, HW, SUN_TARGET, Set, Z_PROS, floor_y};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// An upright card `w` wide and `h` tall whose bottom (or top, with `hang`) centre is `at`,
/// turned by `yaw` and leaning by `lean`.
fn card(kit: &mut Kit, at: Vec3, size: Vec2, turn: (f32, f32), hang: bool, flip: bool) {
    let ((w, h), (yaw, lean)) = ((size.x, size.y), turn);
    let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(lean);
    let (y0, y1) = if hang { (-h, 0.0) } else { (0.0, h) };
    let p = |sx: f32, y: f32| at + rot * Vec3::new(sx * w * 0.5, y, 0.0);
    let (u0, u1) = if flip { (1.0, 0.0) } else { (0.0, 1.0) };
    kit.quad_uv(
        [p(-1.0, y0), p(1.0, y0), p(1.0, y1), p(-1.0, y1)],
        [[u0, 1.0], [u1, 1.0], [u1, 0.0], [u0, 0.0]],
        rot * Vec3::Z,
    );
}

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let leaf = |map: TextureId, tint: u32| {
        StandardMaterial::from_hex(tint)
            .with_rim(0.0)
            .with_roughness(0.75)
            .with_albedo_map(map)
            .with_alpha_cutoff(0.45)
            .with_alpha_to_coverage(true)
            .with_translucency(0.45, 0xc4dc6a)
            .with_double_sided(true)
    };

    // Ivy hanging through the hole, and creeping in around the slide.
    let ivy_map = ctx.texture(&mut set.scene, "ivy_albedo.png", TexKind::Color)?;
    let mut ivy = Kit::new();
    for k in 0..9 {
        // Only on the rim away from the sun, so the shaft comes down clear of it.
        let a = 2.2 + k as f32 / 9.0 * 2.9 + shash(k, 150) * 0.2;
        let r = 0.72 + hash(k, 151) * 0.25;
        let at = Vec3::new(HOLE.x + a.cos() * r, CEIL + 0.25, HOLE.z + a.sin() * r);
        let h = 1.15 + hash(k, 152) * 1.45;
        let yaw = a + 1.2 + shash(k, 153);
        for (turn, flip) in [(0.0, k % 2 == 0), (TAU * 0.25, k % 2 == 1)] {
            card(
                &mut ivy,
                at,
                Vec2::new(h * 0.65, h),
                (yaw + turn, 0.0),
                true,
                flip,
            );
        }
    }
    // Leaves against the sky let some of it through.
    let nodes = ivy.add(
        &mut set.scene,
        leaf(ivy_map, 0x5c6848).with_emissive_map(ivy_map),
        "ivy",
    );
    for node in nodes.iter().copied() {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }
    set.glow(nodes.iter().copied(), 0.12);
    set.probe_lit.extend(nodes);

    // Ferns in the rubble where the sun lands, and under the breach: rosettes of arching
    // fronds, each a bent strip.
    let frond_map = ctx.texture(&mut set.scene, "frond_albedo.png", TexKind::Color)?;
    let mut ferns = Kit::new();
    let rosette = |kit: &mut Kit, at: Vec3, size: f32, seed: u32| {
        let count = 7 + (hash(seed, 160) * 4.0) as u32;
        for i in 0..count {
            let id = seed * 16 + i;
            let yaw = i as f32 / count as f32 * TAU + shash(id, 161) * 0.3;
            let len = size * (0.7 + 0.5 * hash(id, 162));
            let stand = 0.55 + 0.6 * hash(id, 163);
            let frond = sheet(2, 7, |u, v| {
                let out = len * (0.2 * v + 0.72 * v * v);
                let up = len * stand * (1.25 * v - 0.95 * v * v);
                let across = (u - 0.5) * len * 0.34;
                // The blade is a shallow gutter along its stem.
                let cup = (u - 0.5).abs() * len * 0.1;
                (Vec3::new(across, up + cup, out), [u, 1.0 - v])
            });
            kit.append(
                &frond,
                Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at),
                false,
            );
        }
    };
    for k in 0..11 {
        let (x, z) = (
            SUN_TARGET.x * 0.6 + FALL.x * 0.4 + shash(k, 162) * 1.6,
            SUN_TARGET.z * 0.6 + FALL.y * 0.4 + shash(k, 163) * 1.4,
        );
        let d = Vec2::new(x - FALL.x, z - FALL.y).length();
        let lift = (1.0 - (d / 1.6).powi(2)).max(0.0) * 0.3;
        rosette(
            &mut ferns,
            Vec3::new(x, floor_y(z) + lift, z),
            0.45 + hash(k, 164) * 0.5,
            k,
        );
    }
    for k in 0..5 {
        let z = -4.5 + shash(k, 166) * 1.2;
        rosette(
            &mut ferns,
            Vec3::new(6.1 + shash(k, 165) * 0.55, floor_y(z) + 0.2, z),
            0.4 + hash(k, 167) * 0.45,
            40 + k,
        );
    }
    let nodes = ferns.add(&mut set.scene, leaf(frond_map, 0xa4b088), "ferns");
    set.probe_lit.extend(nodes);

    // Cobwebs: in the ceiling corners, on the sconces' pilasters and across the proscenium.
    let web_map = ctx.texture(&mut set.scene, "cobweb_albedo.png", TexKind::Color)?;
    let web = StandardMaterial::new([0.8, 0.78, 0.74], 0.0, 1.0)
        .with_rim(0.0)
        .with_albedo_map(web_map)
        .with_double_sided(true)
        .transparent(0.5);
    let mut webs = Kit::new();
    for sgn in [-1.0_f32, 1.0] {
        for (k, z) in super::shell::PILASTERS.into_iter().enumerate() {
            let k = k as u32 + if sgn > 0.0 { 8 } else { 0 };
            if hash(k, 170) < 0.25 {
                continue;
            }
            let size = 1.0 + hash(k, 171) * 0.9;
            card(
                &mut webs,
                Vec3::new(sgn * (HW - 0.36), 7.8, z + shash(k, 172) * 0.3),
                Vec2::new(size, size),
                (sgn * -TAU * 0.25 + shash(k, 173) * 0.5, 0.0),
                true,
                hash(k, 174) < 0.5,
            );
        }
        card(
            &mut webs,
            Vec3::new(sgn * 4.0, super::OPEN.1, Z_PROS - 0.2),
            Vec2::new(2.2, 1.6),
            (sgn * 0.3, 0.0),
            true,
            sgn > 0.0,
        );
    }
    let nodes = webs.add(&mut set.scene, web, "cobwebs");
    for node in nodes {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
    Ok(())
}
