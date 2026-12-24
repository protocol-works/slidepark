//! The pieces of the sheet that a bathrobe is cut from, and what it is of.

use relic::prelude::*;

pub(in crate::zones::guests) use super::cloth::Piece;
use super::cloth::{self, Wardrobe};

pub(in crate::zones::guests) const OUTSIDE: Piece = cloth::COAT;
pub(in crate::zones::guests) const INSIDE: Piece = cloth::LINING;
/// The inside of the body, for coordinates that begin [`HOLLOW_FROM`] over the floor.
pub(in crate::zones::guests) const HOLLOW: Piece = cloth::HOLLOW;
pub(in crate::zones::guests) const HOLLOW_FROM: f32 = cloth::HOLLOW_FROM;
pub(in crate::zones::guests) const EDGE: Piece = cloth::LAPEL;
pub(in crate::zones::guests) const UPPER: Piece = cloth::SLEEVE;
pub(in crate::zones::guests) const LOWER: Piece = cloth::FORE;
pub(in crate::zones::guests) const KNOB: Piece = cloth::KNOB;

/// Metres of towelling to one repeat of its loops.
const LOOPS: f32 = 0.15;

/// The wool of the coats with `loops` in place of its weave, and softer.
pub(in crate::zones::guests) fn cloth(scene: &mut Scene, loops: TextureId) -> StandardMaterial {
    let wool = Wardrobe::open(scene).wool;
    let detail = DetailMap::new(loops)
        .with_uv_scale(cloth::SHEET / LOOPS, cloth::SHEET / LOOPS)
        .with_albedo_strength(0.85)
        .with_normal_strength(0.9);
    wool.with_roughness(0.96)
        .with_detail_map(detail)
        .with_sheen(0.35, 0.6, 0xffffff)
        .with_rim(0.06)
}
