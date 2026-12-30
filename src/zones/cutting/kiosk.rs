//! What hangs and stands in the kiosk: two enamel boards, one with what there is and one with what
//! happens when, and shelves of bottles.

use relic::prelude::*;

use super::mats::{Works, slab};
use super::plan::{LEDGE_AT, SEAMS};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::hash;

/// Builds it.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let front = LEDGE_AT.1.y - 0.15;
    let (left, right) = (SEAMS[0] + 0.40, LEDGE_AT.1.x - 0.40);
    let map = ctx.texture(works.scene, "boards.jpg", TexKind::Color)?;
    let enamel = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(map)
        .with_roughness(0.35)
        .with_clearcoat(0.6, 0.12)
        .with_rim(0.0);
    let mut faces = Parts::new();
    let mut backs = Parts::new();
    for (x, from) in [(left, 0.0), (right, 0.5)] {
        let at = Vec3::new(x, 1.16, front + 0.026);
        faces.card(
            at,
            Vec3::X * 0.52,
            Vec3::Y * 1.04,
            [from, 0.0, from + 0.5, 1.0],
        );
        backs.block(
            Vec3::new(0.535, 1.055, 0.022),
            0.008,
            at - Vec3::Z * 0.0125,
            Quat::IDENTITY,
        );
    }
    // Iron roller bar & wall brackets anchoring the kiosk awning above the counter.
    let (aw_l, aw_r) = (LEDGE_AT.0.x + 0.48, LEDGE_AT.1.x - 0.48);
    backs.rod(
        Vec3::new(aw_l, 2.04, front + 0.015),
        Vec3::new(aw_r, 2.04, front + 0.015),
        0.022,
        10,
    );
    for bx in [aw_l + 0.06, aw_r - 0.06] {
        backs.cuboid(
            Vec3::new(0.036, 0.14, 0.07),
            Vec3::new(bx, 2.01, front + 0.015),
            Quat::IDENTITY,
        );
    }
    works.trinket(faces, enamel, "cutting-notices");
    works.trinket(backs, works.m.iron, "cutting-notices-back");

    // Two shelves on the back wall, with syrup of all colours.
    let back = front - 1.9;
    let mut shelves = Parts::new();
    let mut bottles = [Parts::new(), Parts::new(), Parts::new()];
    for (row, y) in [1.22_f32, 1.58].into_iter().enumerate() {
        slab(
            &mut shelves,
            Vec3::new(SEAMS[0] + 0.9, y - 0.025, back),
            Vec3::new(LEDGE_AT.1.x - 1.75, y, back + 0.2),
        );
        for k in 0..11_u32 {
            let id = k + 20 * row as u32;
            if hash(id, 61) < 0.15 {
                continue;
            }
            let at = Vec3::new(
                SEAMS[0] + 1.02 + 0.145 * k as f32 + 0.03 * hash(id, 62),
                y,
                back + 0.10,
            );
            let high = 0.20 + 0.06 * hash(id, 63);
            bottles[(hash(id, 64) * 2.99) as usize].turned(
                &[
                    (0.0, 0.0),
                    (0.036, 0.0),
                    (0.038, high * 0.62),
                    (0.014, high * 0.8),
                    (0.014, high),
                    (0.0, high),
                ],
                14,
                at,
                Quat::IDENTITY,
            );
        }
    }
    works.trinket(shelves, works.m.boards, "cutting-shelves");
    for (parts, colour) in bottles.into_iter().zip([0xd8402c, 0xf0b030, 0x3c9a78]) {
        let syrup = plain(colour, 0.12, 0.0)
            .with_clearcoat(0.8, 0.05)
            .with_translucency(0.4, colour)
            .with_emissive(0.05);
        works.trinket(parts, syrup, "cutting-bottles");
    }
    Ok(())
}
