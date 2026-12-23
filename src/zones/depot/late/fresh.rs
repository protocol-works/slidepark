//! The shed as it was in August 1988: a working one. Its walls are clean, its floor is swept, and both cars
//! are freshly painted. The first lap repaints what it has; the last lap shows the summer itself, in pictures
//! of its own.

use relic::prelude::*;

use super::super::{BOARDS, BRICK, FLOOR, Mats};
use crate::assets::TexKind;
use crate::interact::kit::{repainted, scrubbed};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult};

/// What everything is made of then: the material somebody finds in the summer of the first lap, or today
/// if that is the same, and what it is instead.
pub struct Coats(Vec<(StandardMaterial, StandardMaterial)>);

/// `own` in a new coat of enamel, without what is under the old one.
fn enamel(own: StandardMaterial, hex: u32, roughness: f32) -> StandardMaterial {
    let mut new = repainted(own, hex, roughness);
    new.normal_map = None;
    new.roughness_map = None;
    new
}

impl Coats {
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene, mats: &Mats) -> BuildResult<Self> {
        let brick = StandardMaterial {
            albedo_map: Some(ctx.texture(scene, "brick88_albedo.jpg", TexKind::Color)?),
            ..ctx.material_with(scene, "brick", 4.0, BRICK)?.with_rim(0.0)
        };
        let painted = StandardMaterial {
            albedo_map: Some(ctx.texture(scene, "brickw88_albedo.jpg", TexKind::Color)?),
            ..brick.with_roughness(0.55)
        };
        let varnished = |m: StandardMaterial| m.with_rim(0.0).with_clearcoat(0.85, 0.09);
        let side = varnished(ctx.material(scene, "liveryrun88", 1.0)?);
        let end = varnished(ctx.material(scene, "liveryrunend88", 1.0)?);
        let green = varnished(ctx.material(scene, "liverywreck88", 1.0)?);
        let boards = ctx
            .material_with(scene, "boards88", 2.0, BOARDS)?
            .with_roughness(0.62)
            .with_rim(0.0);
        let mut plaster = floor(ctx, scene)?.with_uv_scale(0.4, 0.4).with_wetness(0.0);
        // The same grain, distempered.
        plaster.color = [2.75, 2.5, 2.0];
        let damp = ctx
            .material(scene, "puddles88", 1.0)?
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_rim(0.0)
            .with_roughness(0.30);
        Ok(Self(vec![
            (scrubbed(mats.brick, 1.5), brick),
            (scrubbed(mats.brickw, 1.5), painted),
            (repainted(mats.floor, 0x9c968a, 0.75), floor(ctx, scene)?),
            (scrubbed(mats.boards, 1.5), boards),
            (repainted(mats.plaster, 0xdcd2ba, 0.8), plaster),
            (repainted(mats.livery_wreck, 0x6f9a86, 0.35), green),
            (mats.livery_run, side),
            (mats.livery_run_end, end),
            (
                repainted(mats.rust, 0x55685c, 0.5),
                enamel(mats.rust, 0x4d6156, 0.42),
            ),
            (mats.rust_plain, enamel(mats.rust_plain, 0x35403a, 0.45)),
            (mats.iron, enamel(mats.iron, 0x2f3b38, 0.42)),
            (mats.gear, enamel(mats.gear, 0x24221f, 0.40)),
            (
                scrubbed(mats.joinery, 1.4),
                repainted(mats.joinery, 0x5b7362, 0.42),
            ),
            (mats.tram_glass_dead, mats.tram_glass),
            (mats.pane_dirty, mats.pane_dirty.with_opacity(0.10)),
            (mats.puddles, damp),
        ]))
    }
}

/// The floor of the shed, swept.
pub fn floor(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    Ok(ctx
        .material_with(scene, "floor88", 8.0, FLOOR)?
        .with_wetness(0.10)
        .with_rim(0.0))
}

/// Every mesh that is of something else then: which, what it is made of, and what it was.
pub struct Fresh {
    coats: Vec<(NodeId, StandardMaterial, StandardMaterial)>,
    on: Shared<bool>,
}

impl Fresh {
    /// Finds them among what stands in the `scene`.
    pub fn new(scene: &Scene, coats: &Coats) -> Self {
        let like = |a: &StandardMaterial, b: &StandardMaterial| {
            a.albedo_map == b.albedo_map && a.normal_map == b.normal_map && a.color == b.color
        };
        let coats = (scene.meshes().iter())
            .filter_map(|mesh| {
                let (_, new) = coats.0.iter().find(|(old, _)| like(old, &mesh.material))?;
                Some((mesh.node, mesh.material, *new))
            })
            .collect();
        Self {
            coats,
            on: Shared::new(false),
        }
    }

    /// Shows the shed in its new coat, or in its old one.
    pub fn wear(&self, scene: &mut Scene, on: bool) {
        if self.on.replace(on) == on {
            return;
        }
        for (node, old, new) in &self.coats {
            if let Some(material) = scene.material_mut(*node) {
                *material = if on { *new } else { *old };
            }
        }
    }
}
