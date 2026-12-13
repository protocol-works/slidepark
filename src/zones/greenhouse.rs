//! The flooded Victorian greenhouse. This is a placeholder room; the greenhouse agent replaces this file.

use crate::zone::{BuildCtx, BuildResult, Zone};

use super::stub::{StubLook, room};

/// Builds the greenhouse.
pub(super) fn build(_ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    Ok(room(&StubLook {
        wall: 0xb9c4b2,
        floor: 0x8a9488,
        light: 0xfff2d0,
        slide: 0xe07a5f,
    }))
}
