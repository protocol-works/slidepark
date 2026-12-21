//! The Miniature: a dusty loft with the model of the park on a table, and in 1936 the full-size set
//! of the model outside its window.

use relic::prelude::*;

use super::stand_in;
use crate::zone::{BuildCtx, BuildResult, Zone};

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut zone = stand_in::room(ctx, Vec3::new(12.0, 6.0, 12.0))?;
    zone.gameplay.display_name = "The Miniature";
    Ok(zone)
}
