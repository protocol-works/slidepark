//! The four buildings as they look from outside: the domed stone observatory, the iron and
//! glass greenhouse, the Art Deco cinema and the brick tram depot. Each has its own file; what
//! they share is here: the materials several of them are built from, each collected into one
//! mesh, the ivy and the weather on their walls.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::shapes::card;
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

/// One of the four, for whoever wants it alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Building {
    Observatory,
    Greenhouse,
    Cinema,
    Depot,
}

impl Building {
    /// Where it stands on the hill.
    pub(in super::super) const fn stands(self) -> Vec3 {
        match self {
            Self::Observatory => super::OBSERVATORY,
            Self::Greenhouse => super::GREENHOUSE,
            Self::Cinema => super::CINEMA,
            Self::Depot => super::DEPOT,
        }
    }
}

/// Adds one of them where it stands on the hill, without the hill. Returns the meshes it consists of.
pub(in super::super) fn building(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    which: Building,
) -> BuildResult<Vec<NodeId>> {
    let first = scene.meshes().len();
    let mut own = Shared::default();
    match which {
        Building::Observatory => {
            super::observatory::add(scene, ctx, hour, &mut own, &|_| false)?;
        }
        Building::Greenhouse => super::greenhouse::add(scene, ctx, hour, &mut own)?,
        Building::Cinema => super::cinema::add(scene, ctx, &mut own)?,
        Building::Depot => super::depot::add(scene, ctx, hour, &mut own)?,
    }
    own.add(scene, ctx, hour)?;
    Ok(scene.meshes()[first..].iter().map(|m| m.node).collect())
}

impl Shared {
    /// Ivy hanging down a wall from the line `a` to `b`: curtains of different lengths, long in
    /// the middle of the run and wisps at its ends, so the mass has a ragged outline.
    pub(super) fn hang_ivy(&mut self, a: Vec3, b: Vec3, normal: Vec3, seed: u32) {
        let count = ((b - a).length() / 0.8).ceil().max(2.0) as u32;
        for i in 0..count {
            let t = (i as f32 + 0.5 * hash1(i, seed)) / count as f32;
            let middle = 1.0 - (2.0 * t - 1.0).powi(2);
            let height = (0.9 + 3.4 * hash1(i, seed + 1)) * (0.4 + 0.6 * middle);
            let width = height * (0.7 + 0.5 * hash1(i, seed + 2));
            let top = a.lerp(b, t) + normal * (0.05 + 0.06 * hash1(i, seed + 3));
            card(&mut self.ivy, top - Vec3::Y * height, normal, width, height);
        }
    }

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
            .with_alpha_to_coverage(true)
            .with_translucency(0.45, super::veg::LEAF_GLOW)
            .with_double_sided(true);
        add_batch(scene, shared.ivy, material, "ivy", false);
        Ok(())
    }
}
