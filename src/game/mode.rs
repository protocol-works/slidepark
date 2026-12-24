//! What the player is doing, what happens, and which scene that puts on screen.

use relic::prelude::*;

use super::eye::Eye;
use crate::links::Rider;

/// What the player is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Walking around a zone.
    Walk {
        /// Registry index of the zone.
        zone: usize,
    },
    /// Getting into the zone's slide, or stepping up to the tram's door: the camera is on
    /// rails, still in the zone.
    Enter {
        /// Registry index of the zone being left.
        zone: usize,
        /// Which of the zone's ways out.
        exit: usize,
        /// Registry index of the link it leads to.
        link: usize,
        /// Seconds since the entry began.
        t: f32,
        /// The player's point of view when the entry began.
        from: Eye,
        /// The player's velocity when the entry began.
        velocity: Vec3,
    },
    /// Walking from the tram's door to the seat, in the link.
    Settle {
        /// Registry index of the link.
        link: usize,
        /// Seconds since the door began to open.
        t: f32,
    },
    /// Riding a link. A slide's rail runs from the mouth in one room to the lip in the next,
    /// so the ride begins and ends in the zones' own scenes.
    Ride {
        /// Registry index of the link.
        link: usize,
        /// Which of the ways out of the zone it leaves was taken.
        exit: usize,
        /// The ride's state.
        rider: Rider,
    },
    /// Walking from the tram's seat back to its door, in the link.
    Rise {
        /// Registry index of the link.
        link: usize,
        /// The ride's state, at the end of the rail.
        rider: Rider,
        /// Seconds since the passenger got up.
        t: f32,
    },
    /// Coming out of a slide and standing up, or stepping in through the tram's door: the
    /// camera is on rails, already in the zone.
    Alight {
        /// Registry index of the zone arrived in.
        zone: usize,
        /// Registry index of the link that led here.
        link: usize,
        /// Seconds since the ride ended.
        t: f32,
        /// The point of view when the ride ended.
        from: Eye,
        /// The rider's velocity when the ride ended.
        velocity: Vec3,
    },
}

/// Something that happened during a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The player entered the slide of this zone and the ride on this link began.
    RideStarted(usize),
    /// A ride ended and the player now stands in this zone.
    Arrived(usize),
    /// The player entered the slide mouth but the link is not loaded (`--zone`): the walk
    /// through the zone is complete.
    ZoneCompleted(usize),
    /// The last picture has closed, and the title is up again.
    Ended,
}

/// Which scene is on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// A zone, by registry index.
    Zone(usize),
    /// A link, by registry index.
    Link(usize),
}

impl Mode {
    /// The ride the player is getting on, riding or getting off.
    pub(super) fn link(self) -> Option<usize> {
        match self {
            Self::Walk { .. } => None,
            Self::Enter { link, .. }
            | Self::Settle { link, .. }
            | Self::Ride { link, .. }
            | Self::Rise { link, .. }
            | Self::Alight { link, .. } => Some(link),
        }
    }
}

/// What a hand does with the switch of the goggles where it means something to hold that down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum OnSwitch {
    /// Nothing.
    #[default]
    Free,
    /// Holds it down, for so many seconds so far.
    Down(f32),
    /// Has let go of it, and the goggles have not followed yet.
    Pressed,
}
