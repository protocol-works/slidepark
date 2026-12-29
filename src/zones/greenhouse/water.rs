//! The flood: one sheet of still water over the whole floor, which reflects the house and
//! shows the quarry tiles and the pool's mosaic through a green, silty body, and a film of
//! algae and duckweed a few millimetres above it outside the pool.

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::geo::Builder;
use super::shell::POOL;
use super::{Gh, HALF_L, HALF_W, WATER_Y};

/// Still water under glass: no wind, only a faint shiver crossing it, so the ironwork's
/// reflection stays whole and only wavers. The flood is a hand deep and green with silt: the
/// tiles show through it tinted, and the deep colour only takes over at a distance. The nave
/// is the hero shot, so it reflects the house itself.
fn surface() -> WaterSurface {
    WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(1.0, 0.3), 3.2, 0.05).with_strength(0.22),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.4, 1.0), 1.1, 0.03).with_strength(0.14),
        )
        .with_distortion(0.28)
        .with_colors_hex(0x7ea07e, 0x0e1812)
        .with_clarity(0.25)
        .with_shore_softness(0.03)
        .with_reflectivity(0.26)
        .with_roughness(0.035)
        .with_planar_reflection(true)
        .with_resolution_scale(0.5)
        .with_max_draw_distance(32.0)
        .with_cache_motion_threshold(0.015, 0.008)
        .with_redraw_interval(2)
        .with_caustics(0.14)
        .with_shoreline_foam(0.04)
        .with_ripples_sim(true)
        .with_ripple_damping(0.986)
}

/// Builds the water.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    gh.scene.add_water(
        Water::new(2.0 * HALF_W, 2.0 * HALF_L)
            .with_name("water")
            .with_position(Vec3::new(0.0, WATER_Y, 0.0))
            .with_surface(surface()),
    );
    gh.scene.set_caustics(Some(
        CausticConfig::new()
            .with_extent(28.0)
            .with_intensity(0.65)
            .with_dispersion(0.85)
            .with_water_wave_amplitude(0.75)
            .with_absorption_depth_scale(0.35),
    ));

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
    // The flood is green with silt and algae: a film on the water that takes the sun and
    // the shadow of the ironwork, with rafts of duckweed. In four strips around the pool.
    let mut silt = Builder::new();
    let s = 1.0 / 16.0;
    sheet(&mut silt, -HALF_W, -HALF_L, HALF_W, POOL.min.y, s);
    sheet(&mut silt, -HALF_W, POOL.max.y, HALF_W, HALF_L, s);
    sheet(&mut silt, -HALF_W, POOL.min.y, POOL.min.x, POOL.max.y, s);
    sheet(&mut silt, POOL.max.x, POOL.min.y, HALF_W, POOL.max.y, s);

    let murk_map = gh.ctx.texture(&mut gh.scene, "murk.png", TexKind::Color)?;
    let murk = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(murk_map)
        .with_roughness(0.5)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    for mesh in silt.finish() {
        gh.scene.add(
            Mesh::new(Geometry::custom(mesh), murk)
                .with_name("water-silt")
                .with_cast_shadow(false)
                .with_reflect_in_mirrors(false),
        );
    }

    Ok(())
}
