//! The flood: one planar reflector at the water line, and thin translucent sheets a few
//! millimetres above it that give the water its body (silted quarry tiles outside the pool,
//! turquoise mosaic inside it). The reflector shows only the mirror image, so without the
//! sheets the water would be black wherever it reflects little.

use relic::prelude::*;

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
            .with_color_hex(0xe6efe4)
            .with_reflectivity(0.2)
            .with_resolution_scale(0.75),
    );

    let y = WATER_Y + 0.006;
    let sheet = |b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32| {
        let corners = [
            Vec3::new(x0, y, z0),
            Vec3::new(x1, y, z0),
            Vec3::new(x1, y, z1),
            Vec3::new(x0, y, z1),
        ];
        b.quad(corners, corners.map(|p| Vec2::new(p.x, p.z)), Vec3::Y);
    };
    // Silt over the floor tiles, in four strips around the pool.
    let mut silt = Builder::new();
    sheet(&mut silt, -HALF_W, -HALF_L, HALF_W, POOL.min.y);
    sheet(&mut silt, -HALF_W, POOL.max.y, HALF_W, HALF_L);
    sheet(&mut silt, -HALF_W, POOL.min.y, POOL.min.x, POOL.max.y);
    sheet(&mut silt, POOL.max.x, POOL.min.y, HALF_W, POOL.max.y);
    let mut pool = Builder::new();
    sheet(&mut pool, POOL.min.x, POOL.min.y, POOL.max.x, POOL.max.y);

    let floor = gh
        .material("floor", 2.2)?
        .with_color_hex(0x6f7a58)
        .with_roughness(1.0)
        .with_normal_scale(0.0)
        .transparent(0.26);
    let tiles = gh
        .material("pooltile", 1.0)?
        .with_color_hex(0xa8dccc)
        .with_roughness(1.0)
        .with_normal_scale(0.0)
        .transparent(0.5);
    for (name, builder, material) in [("water-silt", silt, floor), ("water-pool", pool, tiles)] {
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
