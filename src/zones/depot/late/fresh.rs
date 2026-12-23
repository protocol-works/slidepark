//! The shed as it was in August 1988: a working one. Its walls are clean, its floor is swept, and both cars
//! are freshly painted. The first lap repaints what it has; the last lap shows the summer itself, in pictures
//! of its own.

use relic::prelude::*;

use super::super::{BOARDS, BRICK, FLOOR, Mats, tram};
use super::Kit;
use crate::assets::TexKind;
use crate::interact::kit::{Parts, repainted, scrubbed};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult};

/// What everything is made of then: the material somebody finds in the summer of the first lap, or today
/// if that is the same, and what it is instead.
pub struct Coats {
    all: Vec<(StandardMaterial, StandardMaterial)>,
    /// The lids of the drums.
    pub lids: StandardMaterial,
}

/// The first of them are brick.
const BRICKS: usize = 2;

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
            ..(ctx.material_with(scene, "brick", 4.0, BRICK)?.with_rim(0.0)).with_normal_scale(0.45)
        };
        // Pointed anew, flush: there is no relief for the last sun to catch.
        let brick = StandardMaterial { parallax: None, ..brick };
        let painted = StandardMaterial {
            albedo_map: Some(ctx.texture(scene, "brickw88_albedo.jpg", TexKind::Color)?),
            ..brick.with_roughness(0.55)
        };
        let side = varnished(ctx.material(scene, "liveryrun88", 1.0)?);
        let end = varnished(ctx.material(scene, "liveryrunend88", 1.0)?);
        let green = green(ctx, scene)?;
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
        let all = vec![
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
                repainted(mats.joinery, 0x5b7362, 0.42).with_normal_scale(0.35),
            ),
            (mats.tram_glass_dead, polished(mats.tram_glass)),
            (mats.tram_glass, polished(mats.tram_glass)),
            (mats.pane_dirty, mats.pane_dirty.with_opacity(0.10)),
            (mats.puddles, damp),
        ];
        Ok(Self {
            all,
            lids: enamel(mats.rust, 0x4a4f4c, 0.40),
        })
    }
}

/// Coach paint: rubbed down, lined and varnished.
fn varnished(m: StandardMaterial) -> StandardMaterial {
    m.with_rim(0.0).with_clearcoat(0.85, 0.09)
}

/// A window somebody has just been over with a leather.
pub fn polished(m: StandardMaterial) -> StandardMaterial {
    m.with_opacity(0.10).with_roughness(0.08)
}

/// The green car as it left the paint shop.
pub fn green(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    Ok(varnished(ctx.material(scene, "liverywreck88", 1.0)?))
}

/// What the green car has lost since: two panels of the side to the aisle, and most of its windows.
pub fn whole(scene: &mut Scene, kit: &Kit, car: Mat4) -> [NodeId; 2] {
    let bay = tram::BULKHEAD * 2.0 / 6.0;
    let z = |i: u32, v: f32| -tram::BULKHEAD + bay * (i as f32 + v);
    let mut panels = Parts::new();
    for i in [2, 4] {
        // The livery is laid on it as on the rest of the side.
        let uv = |y: f32, z: f32| [(5.6 - z) / 11.2, (3.3 - y) / 2.8 * 0.5];
        for (x, inside) in [(tram::HALF_WID + 0.0225, false), (tram::HALF_WID - 0.045, true)] {
            panels.sheet(1, 1, |u, v| {
                let y = tram::FLOOR - 0.12 + (tram::WAIST - tram::FLOOR + 0.12) * v;
                let z = z(i, if inside { u } else { 1.0 - u });
                (Vec3::new(x, y, z), uv(y, z))
            });
        }
    }
    let mut glass = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for i in 0..6 {
            // A hair before what is left of the old ones.
            glass.sheet(1, 1, |u, v| {
                let y = tram::WAIST + 0.04 + (tram::CANT - tram::WAIST - 0.06) * v;
                let at = Vec3::new(side * (tram::HALF_WID + 0.006), y, z(i, 0.04 + 0.92 * u));
                (at, [u, 1.0 - v])
            });
        }
    }
    let mut add = |part: Parts, look: StandardMaterial, name: &str| {
        let mut mesh = part.mesh();
        for vertex in &mut mesh.vertices {
            vertex.pos = car.transform_point3(vertex.pos.into()).into();
            vertex.normal = car.transform_vector3(vertex.normal.into()).into();
        }
        scene.add(
            Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false),
        )
    };
    [add(panels, kit.green, "late-panels"), add(glass, kit.glass, "late-glass")]
}

/// The floor of the shed, swept.
pub fn floor(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    Ok(ctx
        .material_with(scene, "floor88", 8.0, FLOOR)?
        // It takes the light of a dozen lamps in the evening and must not go white.
        .with_color_hex(0xe2e0dc)
        .with_wetness(0.10)
        .with_rim(0.0))
}

/// Every mesh that is of something else then: which, what it is made of, and what it was.
pub struct Fresh {
    coats: Vec<(NodeId, StandardMaterial, StandardMaterial)>,
    /// The brick walls and the light that was baked for them, with the shade of the ivy in it that is not there yet:
    /// in 1988 they take theirs from the probes.
    walls: Shared<Vec<(NodeId, Option<Lightmap>)>>,
    on: Shared<bool>,
}

impl Fresh {
    /// Finds them among what stands in the `scene`.
    pub fn new(scene: &Scene, coats: &Coats) -> Self {
        let like = |a: &StandardMaterial, b: &StandardMaterial| {
            a.albedo_map == b.albedo_map && a.normal_map == b.normal_map && a.color == b.color
        };
        let bricks = &coats.all[..BRICKS];
        let walls = (scene.meshes().iter())
            .filter(|mesh| bricks.iter().any(|(old, _)| like(old, &mesh.material)))
            .map(|mesh| (mesh.node, None))
            .collect();
        let coats = (scene.meshes().iter())
            .filter_map(|mesh| {
                let (_, new) = coats.all.iter().find(|(old, _)| like(old, &mesh.material))?;
                Some((mesh.node, mesh.material, *new))
            })
            .collect();
        Self {
            coats,
            walls: Shared::new(walls),
            on: Shared::new(false),
        }
    }

    /// Shows the shed in its new coat, or in its old one.
    pub fn wear(&self, scene: &mut Scene, on: bool) {
        if self.on.replace(on) == on {
            return;
        }
        for (node, baked) in self.walls.borrow_mut().iter_mut() {
            if let Some(mesh) = scene.mesh_mut(*node) {
                std::mem::swap(&mut mesh.lightmap, baked);
            }
        }
        for (node, old, new) in &self.coats {
            if let Some(material) = scene.material_mut(*node) {
                *material = if on { *new } else { *old };
            }
        }
    }
}
