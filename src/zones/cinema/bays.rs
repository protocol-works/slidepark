//! The wall bays between the pilasters, each decayed in its own way.

use relic::prelude::*;

use super::meshkit::{Kit, hash};
use super::{HW, Set};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// A bay's panel slab, the side of the room it is on (`-1` left, `1` right) and its extent
/// as `(z0, z1, y0, y1)`.
pub(super) type Bay = (Kit, f32, (f32, f32, f32, f32));

/// A panel of painted plaster with pieces fallen out of it.
fn cut(file: &str, set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<StandardMaterial> {
    let map = ctx.texture(&mut set.scene, file, TexKind::Color)?;
    Ok(StandardMaterial::new([0.8, 0.8, 0.8], 0.0, 0.85)
        .with_rim(0.0)
        .with_albedo_map(map)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true)
        .with_uv_scale(1.0 / 2.7, 1.0 / 3.6))
}

/// A plain tiling surface `tile` metres across.
fn flat(
    file: &str,
    tile: f32,
    set: &mut Set,
    ctx: &mut BuildCtx<'_>,
) -> BuildResult<StandardMaterial> {
    let map = ctx.texture(&mut set.scene, file, TexKind::Color)?;
    Ok(StandardMaterial::new([0.8, 0.8, 0.8], 0.0, 0.9)
        .with_rim(0.0)
        .with_albedo_map(map)
        .with_uv_scale(1.0 / tile, 1.0 / tile))
}

/// Gives every bay its surface and adds it to the scene: paint still on, paper from an older
/// scheme showing, the plaster down to its brick or lath, or scraped bare.
pub(super) fn finish(set: &mut Set, ctx: &mut BuildCtx<'_>, panels: Vec<Bay>) -> BuildResult<()> {
    let remnants = [
        cut("remnant1_albedo.png", set, ctx)?,
        cut("remnant2_albedo.png", set, ctx)?,
    ];
    let paper = flat("wallpaper_albedo.jpg", 1.0, set, ctx)?;
    let lath = flat("lath_albedo.jpg", 1.5, set, ctx)?;
    let mut behind_brick = Kit::new();
    let mut behind_lath = Kit::new();
    for (k, (panel, sgn, rect)) in panels.into_iter().enumerate() {
        let n = k as u32;
        let shift = (hash(n, 201), hash(n, 202));
        let backing = |kit: &mut Kit| {
            let x = sgn * (HW - 0.004);
            kit.quad(
                [
                    Vec3::new(x, rect.2, if sgn > 0.0 { rect.0 } else { rect.1 }),
                    Vec3::new(x, rect.2, if sgn > 0.0 { rect.1 } else { rect.0 }),
                    Vec3::new(x, rect.3, if sgn > 0.0 { rect.1 } else { rect.0 }),
                    Vec3::new(x, rect.3, if sgn > 0.0 { rect.0 } else { rect.1 }),
                ],
                Vec3::X * -sgn,
            );
        };
        let material = match k {
            1 | 6 => {
                backing(&mut behind_brick);
                remnants[k % 2].with_uv_offset(shift.0, shift.1)
            }
            4 => {
                backing(&mut behind_lath);
                remnants[1]
                    .with_uv_offset(shift.0, shift.1)
                    .with_color_hex(0xc8c0a8)
            }
            2 | 5 => paper
                .with_uv_offset(shift.0, shift.1)
                .with_color_hex(if k == 2 { 0xc8c8c8 } else { 0xa8b0a0 }),
            0 => set.mats.concrete.with_color_hex(0xd8d0c0),
            _ => set
                .mats
                .panel
                .with_color_hex(0x9fb8b0)
                .with_uv_offset(shift.0, shift.1),
        };
        panel.add(&mut set.scene, material, "wall-panels");
    }
    // The baker takes the cut-out panel in front for solid, so these are lit by probes.
    let nodes = behind_brick.add(&mut set.scene, set.mats.brick, "bay-brick");
    set.probe_lit.extend(nodes);
    let nodes = behind_lath.add(&mut set.scene, lath, "bay-lath");
    set.probe_lit.extend(nodes);
    Ok(())
}
