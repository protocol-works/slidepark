//! What is the same of every end of a ride, however it is made.

use super::super::join::{Approach, Placement};
use super::{End, TubeEnd};

/// Where along its rail a ride goes over from one scene into the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    /// From where to where either of the two may be on screen, or its look.
    pub span: (f32, f32),
    /// Where the scenes are exchanged.
    pub swap: f32,
}

impl End {
    /// Where the scenes are exchanged at this end, if that is on the rail.
    pub fn change(&self) -> Option<Change> {
        let (span, swap) = match self {
            Self::Tube(end) => (end.span, end.swap),
            Self::Gap(end) => (end.span, end.swap),
            Self::Open | Self::Door(_) => return None,
        };
        Some(Change { span, swap })
    }

    /// Hill space into the zone, at its way out `exit`, or `0` where the ride arrives.
    pub fn place(&self, exit: usize) -> Option<Placement> {
        match self {
            Self::Tube(end) => Some(end.mouths.get(exit)?.place),
            Self::Gap(end) => (end.places.iter())
                .find(|(way, _)| *way == exit)
                .map(|(_, place)| *place),
            Self::Open | Self::Door(_) => None,
        }
    }

    /// Whether the ride goes through an opening here.
    pub fn is_gap(&self) -> bool {
        matches!(self, Self::Gap(_))
    }
}

/// A link's own side of its joins, laid by [`super::lay`]: what [`super::join_laid`] completes in the rooms.
pub enum Laid {
    /// A slide, with what was laid at each end whose room's gates were known.
    Slide {
        /// The end in the zone the ride leaves.
        out: Option<Box<LaidEnd>>,
        /// The end in the zone the ride arrives in.
        into: Option<Box<LaidEnd>>,
        /// The ends in the open, out and into. There is nothing to be built at them.
        gaps: [Option<Box<End>>; 2],
    },
    /// The tram: its doors are hung when it is joined.
    Tram,
}

/// One end of a slide as laid into its link: the approach at every mouth it serves, and the
/// tube end without the zone's side of it.
pub struct LaidEnd {
    pub(super) ways: Vec<(usize, Approach)>,
    pub(super) end: TubeEnd,
    /// The end complete with the zone's side, when [`super::join_into`] built it ahead of the game.
    pub(super) done: Option<End>,
}
