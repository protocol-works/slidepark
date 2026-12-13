//! The shared exterior set every link rides through: the sculpted hillside, the evening sky,
//! the forest, and the four buildings where they stand on the slope.
//!
//! Link scenes use "hill space": metres, `+Y` up, the slope falling towards `+Z`, the sun low
//! down the valley. Zone scenes have their own local coordinates and never appear here; only
//! the buildings' exteriors do.
//!
//! - `terrain.rs`: the height field, the terraces and the tram's bench.
//! - `sky.rs`: the sky dome, the light of each time of day and the valley fog.
//! - `flora.rs`: instanced trees, undergrowth and rocks.
//! - `cover.rs`: what lies on the ground that is not grass.
//! - `buildings.rs`, `greenhouse.rs`, `depot.rs`: the four exteriors, on `shapes.rs`.
//! - `glass.rs`, `weather.rs`: old dirty glass, and the stains on the walls.
//! - `lattice.rs`: the rusted towers that carry the slides.

mod buildings;
mod clear;
mod cover;
mod depot;
mod flora;
mod glass;
mod greenhouse;
mod lattice;
mod portal;
mod shapes;
mod sky;
mod terrain;
mod weather;

use relic::prelude::*;

pub(super) use clear::KeepClear;
pub(super) use glass::{OldGlass, add_glass, old_glass};
pub(super) use lattice::{add_mast, add_towers};
pub(super) use sky::{DUSK, GOLDEN, Hour};
pub(super) use terrain::{ground, track};

use crate::zone::{BuildCtx, BuildResult, blank_scene};

/// Where each building stands in hill space: the centre of its floor at terrace level.
pub(super) const OBSERVATORY: Vec3 = Vec3::new(0.0, 60.0, 0.0);
pub(super) const GREENHOUSE: Vec3 = Vec3::new(34.0, 42.0, 62.0);
pub(super) const CINEMA: Vec3 = Vec3::new(-22.0, 24.0, 124.0);
pub(super) const DEPOT: Vec3 = Vec3::new(26.0, 5.0, 192.0);

/// A scene holding the hillside at `hour`, planted everywhere except along `clear`.
pub(super) fn hillside_scene(
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    clear: &KeepClear<'_>,
) -> BuildResult<Scene> {
    let mut scene = blank_scene(hour.haze);
    sky::add_sky(&mut scene, ctx, hour)?;

    // Grass is matt: with a gloss map the whole meadow turns to a white glare towards a low sun.
    let mut grass = ctx
        .material(&mut scene, "ground_meadow", 4.5)?
        .with_color_hex(0xc4e6ae);
    grass.roughness_map = None;
    grass.color = grass.color.map(|c| c * hour.ground);
    grass.roughness = 1.0;
    let terrain = terrain::terrain_mesh();
    let litter = ctx.assets.texture(
        "links/ground_forest_albedo.jpg",
        crate::assets::TexKind::Color,
    )?;
    let cover = scene.add_texture(cover::cover_map(&litter));
    scene.add(
        Mesh::new(
            Geometry::custom(cover::cover_mesh(&terrain)),
            StandardMaterial::new([hour.ground; 3], 0.0, 1.0)
                .with_albedo_map(cover)
                .transparent(1.0),
        )
        .with_name("ground-cover")
        .with_cast_shadow(false),
    );
    scene.add(
        Mesh::new(Geometry::custom(terrain), grass)
            .with_name("terrain")
            .with_cast_shadow(false),
    );
    let canopy = ctx
        .material(&mut scene, "canopy_far", 90.0)?
        .with_color_hex(0x9aa58a);
    scene.add(
        Mesh::new(Geometry::custom(terrain::far_hills()), canopy)
            .with_name("far-hills")
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );

    buildings::add_buildings(&mut scene, ctx, hour)?;
    portal::add_portal(&mut scene, ctx)?;
    flora::add_flora(&mut scene, ctx, clear, hour)?;
    Ok(scene)
}

/// The grade every ride shares: the common look without ambient occlusion, whose depth
/// precision runs out across a valley, plus light shafts through the haze.
pub(super) fn outdoor_look(exposure: f32, shafts: f32) -> PostProcessConfig {
    let mut post =
        crate::look::with_shafts(crate::look::base().with_exposure(exposure), shafts, 0.012);
    post.ssao.enabled = false;
    post
}
