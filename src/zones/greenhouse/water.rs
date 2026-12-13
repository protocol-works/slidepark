//! The flood: one planar reflector at the water line, and thin translucent sheets a few
//! millimetres above it that give the water its body (silted quarry tiles outside the pool,
//! turquoise mosaic inside it). The reflector shows only the mirror image, so without the
//! sheets the water would be black wherever it reflects little.

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::geo::Builder;
use super::shell::POOL;
use super::{Gh, HALF_L, HALF_W, WATER_Y};

/// Builds the water.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    gh.scene.add_reflector(
        Reflector::new(2.0 * HALF_W, 2.0 * HALF_L)
            .with_name("water")
            .with_position(Vec3::new(0.0, WATER_Y, 0.0))
            .with_color_hex(0xdfe8d4)
            .with_reflectivity(0.3)
            .with_resolution_scale(0.75),
    );

    let y = WATER_Y + 0.006;
    let sheet = |b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32, scale: f32| {
        let corners = [
            Vec3::new(x0, y, z0),
            Vec3::new(x1, y, z0),
            Vec3::new(x1, y, z1),
            Vec3::new(x0, y, z1),
        ];
        b.quad(
            corners,
            corners.map(|p| Vec2::new(p.x, p.z) * scale),
            Vec3::Y,
        );
    };
    // The flood is green with silt and algae: a film over the mirror that takes the sun and
    // the shadow of the ironwork, with rafts of duckweed. In four strips around the pool.
    let mut silt = Builder::new();
    let s = 1.0 / 16.0;
    sheet(&mut silt, -HALF_W, -HALF_L, HALF_W, POOL.min.y, s);
    sheet(&mut silt, -HALF_W, POOL.max.y, HALF_W, HALF_L, s);
    sheet(&mut silt, -HALF_W, POOL.min.y, POOL.min.x, POOL.max.y, s);
    sheet(&mut silt, POOL.max.x, POOL.min.y, HALF_W, POOL.max.y, s);
    let mut pool = Builder::new();
    sheet(
        &mut pool, POOL.min.x, POOL.min.y, POOL.max.x, POOL.max.y, 1.0,
    );

    let murk_map = gh.ctx.texture(&mut gh.scene, "murk.png", TexKind::Color)?;
    let murk = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(murk_map)
        .with_roughness(0.5)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    // The pool holds clearer water: a faint green veil over its mosaic.
    let tiles = StandardMaterial::from_hex(0x4f8f78)
        .with_roughness(1.0)
        .transparent(0.24);
    for (name, builder, material) in [("water-silt", silt, murk), ("water-pool", pool, tiles)] {
        for mesh in builder.finish() {
            gh.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }

    Ok(())
}
