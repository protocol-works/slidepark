//! A slide as seen from the hillside: the same tube, flanges and colours as the one the rider
//! is in, merged into a few meshes and without the parts only visible from inside.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hoop, tint};
use super::super::rail::Rail;
use super::parts::{Ring, shell, strip};
use super::{Form, Section, TubeStyle, sections};
use crate::assets::{TexKind, register};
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
    let bump = ctx
        .assets
        .normal_from_height("links/plastic_grime_height.jpg", 1.1)?;
    let bump = register(scene, &bump);
    let rough = ctx.assets.texture(
        &format!("links/tube_wall_{}_roughness.jpg", style.wear.name()),
        TexKind::Data,
    )?;
    let rough = register(scene, &rough);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);
    let mut walls: Vec<(u32, Batch)> = Vec::new();
    let mut flanges = Batch::new();
    let mut sleeves = Batch::new();
    let mut prev_form: Option<Form> = None;
    let along = 1.0 / (2.0 * step);
    for i in 0..count {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let mid = (from + to) * 0.5;
        let mut section = plan(i, mid);
        if mid < style.sleeve || mid > length - style.sleeve {
            section.form = Form::Sleeve;
        }
        let half_arc = if section.form == Form::Open {
            style.open_arc()
        } else {
            PI
        };
        let ring = Ring {
            radius: style.radius,
            half_arc,
            segments: 16,
        };
        let mut mesh = shell(rail, from, to, &ring, false);
        if section.form == Form::Sleeve {
            sleeves.append(&mesh, Mat4::IDENTITY);
        } else {
            for v in &mut mesh.vertices {
                v.uv[0] *= along;
            }
            let slot = match walls.iter().position(|(c, _)| *c == section.color) {
                Some(slot) => slot,
                None => {
                    walls.push((section.color, Batch::new()));
                    walls.len() - 1
                }
            };
            walls[slot].1.append(&mesh, Mat4::IDENTITY);
            // Side bolted seam strips on closed sections and rolled rim lips on open flumes.
            for side in [-1.0_f32, 1.0] {
                if section.form == Form::Open {
                    let phi = side * style.open_arc();
                    let edge = |s: f32| {
                        let (c, (_, r, u)) = (rail.position(s), rail.frame(s));
                        c + (-u * phi.cos() + r * phi.sin()) * (style.radius + 0.015)
                    };
                    let n = ((to - from) / 0.75).ceil().max(1.0) as u32;
                    for j in 0..n {
                        let (a, b) = (
                            from + (to - from) * j as f32 / n as f32,
                            from + (to - from) * (j + 1) as f32 / n as f32,
                        );
                        flanges.rod(edge(a), edge(b), 0.028, 6);
                    }
                } else {
                    strip(
                        &mut flanges,
                        rail,
                        from,
                        to,
                        style.radius + 0.032,
                        side * TAU * 0.25,
                        0.045,
                        false,
                    );
                }
            }
        }
        // Use a full-ring steel transition collar whenever an open section meets a closed/sleeve one.
        let transition = prev_form.is_some_and(|p| p != section.form);
        let hoop_arc = if transition || section.form != Form::Open {
            PI
        } else {
            half_arc
        };
        let (reach, half_w) = if transition || section.form == Form::Sleeve {
            (0.14, 0.065)
        } else {
            (0.10, 0.05)
        };
        let (center, (tangent, right, up)) = (rail.position(from), rail.frame(from));
        hoop(
            &mut flanges,
            center,
            tangent,
            right,
            up,
            (style.radius, style.radius + reach),
            half_w,
            hoop_arc,
            16,
        );
        prev_form = Some(section.form);
    }
    for (color, batch) in walls {
        let [r, g, _] = [16, 8, 0].map(|shift| (color >> shift) & 0xff);
        let hue = if r <= g { "teal" } else { "coral" };
        let albedo = ctx.assets.texture(
            &format!("links/tube_wall_{hue}_{}_albedo.jpg", style.wear.name()),
            TexKind::Color,
        )?;
        let albedo = register(scene, &albedo);
        let shade = if r <= g {
            [0.84, 0.92, 0.90]
        } else {
            [0.92, 0.90, 0.88]
        };
        let material = StandardMaterial::new(shade, 0.0, 0.85)
            .with_albedo_map(albedo)
            .with_roughness_map(rough)
            .with_normal_map(bump)
            .with_normal_scale(0.45)
            .with_double_sided(true);
        add_batch(scene, batch, material, "far-tube", true);
    }
    let mut sleeve_mat = steel;
    sleeve_mat.color = tint(0x88786e, 1.0);
    add_batch(scene, sleeves, sleeve_mat, "far-tube-sleeve", false);
    add_batch(scene, flanges, steel, "far-tube-flanges", false);
    Ok(())
}
