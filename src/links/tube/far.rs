//! A slide as seen from the hillside: the same tube, flanges and colours as the one the rider
//! is in, merged into a few meshes and without the parts only visible from inside.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, tint};
use super::super::rail::Rail;
use super::parts::{Ring, band, shell};
use super::{Form, Section, TubeStyle, sections};
use crate::zone::{BuildCtx, BuildResult};

/// Adds a tube along `rail` for viewing from outside.
pub(in super::super) fn add_far_tube(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    plan: &dyn Fn(usize, f32) -> Section,
) -> BuildResult<()> {
    let (count, step) = sections(rail, style);
    let length = rail.length();
    let plastic = ctx
        .material(scene, "plastic_grime", 1.0)?
        .with_uv_scale(1.0 / 1.78, 3.0);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);
    let mut walls: Vec<(u32, Batch)> = Vec::new();
    let mut flanges = Batch::new();
    let mut sleeves = Batch::new();
    for i in 0..count {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let mid = (from + to) * 0.5;
        let mut section = plan(i, mid);
        if mid < style.sleeve || mid > length - style.sleeve {
            section.form = Form::Sleeve;
        }
        let half_arc = if section.form == Form::Open {
            super::OPEN_HALF_ARC
        } else {
            std::f32::consts::PI
        };
        let ring = Ring {
            radius: style.radius,
            half_arc,
            segments: 16,
        };
        let mesh = shell(rail, from, to, &ring, false);
        if section.form == Form::Sleeve {
            sleeves.append(&mesh, Mat4::IDENTITY);
        } else {
            let slot = match walls.iter().position(|(c, _)| *c == section.color) {
                Some(slot) => slot,
                None => {
                    walls.push((section.color, Batch::new()));
                    walls.len() - 1
                }
            };
            walls[slot].1.append(&mesh, Mat4::IDENTITY);
        }
        let (center, (tangent, right, up)) = (rail.position(from), rail.frame(from));
        band(
            &mut flanges,
            center,
            tangent,
            right,
            up,
            (style.radius, style.radius + 0.1),
            0.05,
            half_arc,
            14,
        );
    }
    for (color, batch) in walls {
        let mut material = plastic.with_double_sided(true).with_roughness(0.6);
        material.color = tint(color, 0.9);
        add_batch(scene, batch, material, "far-tube", true);
    }
    add_batch(scene, sleeves, steel, "far-tube-sleeve", true);
    add_batch(scene, flanges, steel, "far-tube-flanges", true);
    Ok(())
}
