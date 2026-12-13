//! The brick tram depot. This is a placeholder room; the depot agent replaces this file.

use crate::zone::{BuildCtx, BuildResult, Zone};

use super::stub::{StubLook, room};

/// Builds the depot.
pub(super) fn build(_ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    Ok(room(&StubLook {
        wall: 0xb8826a,
        floor: 0x8c867e,
        light: 0xfff0dd,
        slide: 0xd9b44a,
    }))
}
