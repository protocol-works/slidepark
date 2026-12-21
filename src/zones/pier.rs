//! The Pier: a derelict studio hall with a dry tank, and in 1936 a sea painted on plywood under a
//! papier-mâché moon.

use relic::prelude::*;

use super::stand_in;
use crate::zone::{BuildCtx, BuildResult, Zone};

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut zone = stand_in::room(ctx, Vec3::new(18.0, 11.0, 34.0))?;
    zone.gameplay.display_name = "The Pier";
    Ok(zone)
}
