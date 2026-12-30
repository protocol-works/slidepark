//! The shared exterior set every link rides through: the sculpted hillside, the evening sky,
//! the forest, and the four buildings where they stand on the slope.
//!
//! Link scenes use "hill space": metres, `+Y` up, the slope falling towards `+Z`, the sun low
//! down the valley. Zone scenes have their own local coordinates and never appear here; only
//! the buildings' exteriors do.
//!
//! - `terrain.rs`: the height field, the terraces and the tram's bench.
//! - `sky.rs`: the sky dome, the one golden hour all rides share and the valley fog.
//! - `flora.rs`: instanced trees, undergrowth and rocks.
//! - `cover.rs`: what lies on the ground that is not grass.
//! - `buildings.rs`, `greenhouse.rs`, `depot.rs`: the four exteriors, on `shapes.rs`.
//! - `glass.rs`, `weather.rs`: old dirty glass, and the stains on the walls.
//! - `lattice.rs`: the rusted towers that carry the slides.

mod atlas;
mod buildings;
mod canopy;
mod cinema;
mod cinema_front;
mod clear;
mod collar;
mod cover;
mod depot;
mod depot_roof;
mod depot_yard;
mod flora;
mod furniture;
mod glass;
mod glasshouse_iron;
mod greenhouse;
mod habit;
mod lattice;
mod meadow;
mod observatory;
mod paths;
mod portal;
mod props;
mod rocks;
mod shapes;
mod sky;
mod terrain;
mod timber;
mod tree;
mod veg;
mod weather;

use relic::prelude::*;

pub(super) use clear::KeepClear;
pub(super) use glass::{OldGlass, add_glass, old_glass};
pub(super) use lattice::{add_mast, add_towers};
pub(super) use meadow::{Sprig, Sprout, sow};
pub(super) use props::lanterns;
pub(super) use sky::{GOLDEN, Hour, add_light};
pub(super) use terrain::{ground, track};

use super::meshkit::smooth as meshkit_smooth;
use crate::assets::TexKind;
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
        .with_color_hex(0xc4e6ae)
        .with_hex_tiling(true);
    grass.roughness_map = None;
    grass.color = grass.color.map(|c| c * hour.ground);
    grass.roughness = 1.0;
    let mut terrain = terrain::terrain_mesh();
    // Where a ride passes, the ground lies in the shade of its own grass: with the sun this low
    // hardly any light reaches the soil between the blades, and bare lit ground would glare
    // white towards the sun. The normals there are turned until the sun only grazes them.
    for v in &mut terrain.vertices {
        let n = Vec3::from(v.normal);
        let facing = n.dot(hour.sun_dir);
        let shaded = 1.0 - meshkit_smooth(45.0, 95.0, clear.ride_distance(v.pos[0], v.pos[2]));
        if facing > 0.09 && shaded > 0.0 {
            let bent = (n - hour.sun_dir * (facing - 0.09) * shaded).normalize_or(n);
            v.normal = bent.to_array();
        }
    }
    let cover = scene.add_texture(cover::cover_map(ctx.assets.max_texels(TexKind::Color)));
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
    // Too far off to show a tree: only their shape against the sky, and the haze over it.
    let canopy = StandardMaterial::new(super::meshkit::tint(0x4c5a4e, 1.0), 0.0, 1.0);
    scene.add(
        Mesh::new(Geometry::custom(terrain::far_hills()), canopy)
            .with_name("far-hills")
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );

    buildings::add_buildings(&mut scene, ctx, hour)?;
    portal::add_portal(&mut scene, ctx)?;
    flora::add_flora(&mut scene, ctx, clear, hour)?;
    meadow::add_meadow(&mut scene, ctx, clear, hour)?;
    props::add_props(&mut scene, ctx, clear)?;
    Ok(scene.with_wind(
        WindConfig::new()
            .with_direction(Vec3::new(0.85, 0.0, 0.52))
            .with_strength(0.14)
            .with_gust_speed(2.8)
            .with_gust_frequency(0.22)
            .with_turbulence(0.55),
    ))
}

/// Drops temporary CPU caches retained across link builds once loading finishes.
pub(super) fn clear_build_caches() {
    veg::clear_cache();
}

/// Lets go of the pixels of the textures held across link builds that `keep` keeps a copy of.
pub(super) fn release_textures(keep: &mut dyn FnMut(&mut Texture2D) -> bool) {
    veg::release_textures(keep);
    cover::release_textures(keep);
}

/// The grade every ride shares: the common look without ambient occlusion, whose depth
/// precision runs out across a valley, and with the sunlit haze of the evening air.
///
/// `haze` scales that haze. It is the engine's light-shaft march run the length of the valley
/// at a low density, so it is the aerial perspective too: nothing over what is near, more with
/// every hundred metres, in the sun's colour, many times stronger towards the sun than away
/// from it, and with the shadows of trees and trestles drawn through it.
pub(super) fn outdoor_look(exposure: f32, haze: f32) -> PostProcessConfig {
    let mut post = crate::look::base().with_exposure(exposure);
    post.light_shafts = LightShaftConfig::new()
        .with_intensity(0.025 * haze)
        .with_density(0.002)
        .with_max_distance(500.0)
        .with_steps(24)
        .with_temporal(true)
        .with_anisotropy(0.7);
    post.ssao.enabled = false;
    post
}
