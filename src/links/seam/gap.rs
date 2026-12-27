//! The ends of a ride that begins or ends in the open ([`Gate::Open`]): nothing is built at them, neither in
//! the room nor in the ride. The rail runs straight on through the plane of the opening, and in that plane the
//! scenes are exchanged.

use super::super::join::Placement;
use super::super::rail::Rail;
use super::{End, Gates};
use crate::zone::{BuildResult, Gap, Gate};

/// How far before the plane of the opening one leaves the room, in metres: more than the ride does in one step,
/// so that the eye never gets past the picture in it.
const EARLY: f32 = 0.25;
/// Over how many metres of the ride the look of the picture goes over from the room's to its own.
const GOES_OVER: f32 = 6.0;

/// The end of a ride in the open.
#[derive(Clone, Debug, PartialEq)]
pub struct GapEnd {
    /// From where to where along the rail the look of the picture goes over from one scene to the other.
    pub span: (f32, f32),
    /// Distance along the rail at which the scenes are exchanged.
    pub swap: f32,
    /// The ways out of the zone the ride may be taken by, and what carries hill space into the zone at each;
    /// an arriving ride has one, number nought.
    pub places: Vec<(usize, Placement)>,
}

/// One end in the open, before the rail is laid through it.
pub(super) struct Begun {
    /// How much of the ride lies in the room.
    pub within: f32,
    places: Vec<(usize, Placement)>,
}

impl Begun {
    /// Where a ride along `course` leaves the zone of `gates`: by every one of its openings.
    pub fn leaving(gates: &Gates, course: &Rail) -> BuildResult<Self> {
        let (at, way) = (course.position(0.0), course.tangent(0.0));
        let gaps: Vec<(usize, Gap)> = (gates.ways_out.iter().enumerate())
            .filter_map(|(exit, gate)| match gate {
                Some(Gate::Open(gap)) => Some((exit, *gap)),
                _ => None,
            })
            .collect();
        let Some((_, first)) = gaps.first() else {
            return Err(format!(
                "zone '{}' has no opening for the ride that begins in the open",
                gates.name
            )
            .into());
        };
        // There is one rail.
        if gaps.iter().any(|(_, gap)| gap.within != first.within) {
            return Err(format!("zone '{}': its openings lie differently deep", gates.name).into());
        }
        Ok(Self {
            within: first.within.max(EARLY * 2.0),
            places: (gaps.iter())
                .map(|(exit, gap)| (*exit, Placement::align(at, way, gap.middle, gap.through)))
                .collect(),
        })
    }

    /// Where it arrives in the zone of `gates`.
    pub fn arriving(gates: &Gates, course: &Rail) -> BuildResult<Self> {
        let Gate::Open(gap) = &gates.way_in else {
            return Err(format!(
                "zone '{}' has no opening for the ride that ends in the open",
                gates.name
            )
            .into());
        };
        let length = course.length();
        let (at, way) = (course.position(length), course.tangent(length));
        Ok(Self {
            within: gap.within,
            places: vec![(0, Placement::align(at, way, gap.middle, gap.through))],
        })
    }

    /// The end of the ride in the room it leaves.
    pub fn out(self) -> End {
        let swap = self.within - EARLY;
        End::Gap(GapEnd {
            span: (0.0, swap + GOES_OVER),
            swap,
            places: self.places,
        })
    }

    /// The end of the ride in the room it arrives in, whose plane is `swap` metres along its rail.
    pub fn into_room(self, swap: f32) -> End {
        End::Gap(GapEnd {
            span: (swap - GOES_OVER, swap + self.within),
            swap,
            places: self.places,
        })
    }
}
