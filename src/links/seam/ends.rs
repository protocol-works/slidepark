//! What is the same of every end of a ride, however it is made.

use super::super::join::Placement;
use super::End;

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
