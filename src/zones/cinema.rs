//! The small Art Deco cinema. This is a placeholder room; the cinema agent replaces this file.

use crate::zone::{BuildCtx, BuildResult, Zone};

use super::stub::{StubLook, room};

/// Builds the cinema.
pub(super) fn build(_ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    Ok(room(&StubLook {
        wall: 0xb06a62,
        floor: 0x8a7468,
        light: 0xffd9a0,
        slide: 0x3aa99c,
    }))
}
