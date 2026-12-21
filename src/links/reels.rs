//! The rides of the third lap: pieces of film to slide through, out of the picture house to where a
//! reel was shot and back down the beam of the projector.

use super::Link;
use super::under;
use crate::zone::{BuildCtx, BuildResult};

/// The film strip, to the Pier.
pub(super) fn house_to_pier(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}

/// The beam, back from the Pier.
pub(super) fn pier_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}

/// The corridor, to the Hotel.
pub(super) fn house_to_hotel(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}

/// The beam, back from the Hotel.
pub(super) fn hotel_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}

/// The model hillside, to the Miniature.
pub(super) fn house_to_miniature(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}

/// The beam that jams, back from the Miniature.
pub(super) fn miniature_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    under::hall_to_hall(ctx)
}
