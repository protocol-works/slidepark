//! The Hotel: a ruined film set round one tall stairwell, and in 1936 every room of it has its own
//! down.

use relic::prelude::*;

use super::stand_in;
use crate::zone::{BuildCtx, BuildResult, Zone};

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut zone = stand_in::room(ctx, Vec3::new(16.0, 18.0, 16.0))?;
    zone.gameplay.display_name = "The Hotel";
    Ok(zone)
}
