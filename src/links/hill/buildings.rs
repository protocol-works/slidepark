//! The four buildings as they look from outside: the domed stone observatory, the iron and
//! glass greenhouse, the Art Deco cinema and the brick tram depot. Each has its own file; what
//! they share is here: the materials several of them are built from, each collected into one
//! mesh, the ivy and the weather on their walls.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch};
use super::weather::Weather;
use super::{Hour, atlas};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// Geometry the buildings add to together, one mesh per material.
#[derive(Default)]
pub(super) struct Shared {
    /// Rusted steel: collars round the slides, gutters, downpipes, canopies, poles.
    pub steel: Batch,
    /// Cast stone and concrete: copings, sills, steps, cornices.
    pub stone: Batch,
    /// Red brick.
    pub brick: Batch,
    /// Pictures from the sheet in [`atlas`].
    pub details: Batch,
    /// Hanging ivy.
    pub ivy: Batch,
    /// Stains.
    pub weather: Weather,
}

/// Adds the four buildings.
pub(super) fn add_buildings(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
) -> BuildResult<()> {
    // Two lots, so that from the top of the hill the lower pair can be left undrawn, and
    // from the foot the upper.
    let mut upper = Shared::default();
    super::observatory::add(scene, ctx, hour, &mut upper, &super::portal::covers)?;
    super::greenhouse::add(scene, ctx, hour, &mut upper)?;
    upper.add(scene, ctx, hour)?;
    let mut lower = Shared::default();
    super::cinema::add(scene, ctx, &mut lower)?;
    super::depot::add(scene, ctx, hour, &mut lower)?;
    lower.add(scene, ctx, hour)
}

impl Shared {
    /// Adds what the buildings collected to the scene.
    fn add(self, scene: &mut Scene, ctx: &mut BuildCtx<'_>, hour: &Hour) -> BuildResult<()> {
        let shared = self;
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.5);
    let stone = ctx.material(scene, "concrete", 2.0)?;
    let brick = ctx.material(scene, "brick", 2.0)?;
    let sheet = atlas::material(scene, ctx)?;
    add_batch(scene, shared.steel, steel, "exterior-steel", false);
    add_batch(scene, shared.stone, stone, "exterior-stone", false);
    add_batch(scene, shared.brick, brick, "exterior-brick", true);
    add_batch(scene, shared.details, sheet, "exterior-details", false);
    shared.weather.add(scene, ctx, hour)?;
    let leaves = ctx.assets.texture("links/ivy_albedo.png", TexKind::Color)?;
    let material = StandardMaterial::new([0.75, 0.8, 0.7], 0.0, 0.9)
        .with_albedo_map(register(scene, &leaves))
        .with_alpha_cutoff(0.4)
        .with_double_sided(true);
    add_batch(scene, shared.ivy, material, "ivy", true);
    Ok(())
    }
}
