//! The depot on the last lap: the line has been live for a while, and the late tram is in.
//!
//! For now the player walks to it and gets in.

use relic::prelude::*;

use super::{TRACKS, TRAM_Z, tram};
use crate::script::Step;
use crate::zone::Visit;

/// From the slide to the tram's door.
pub(super) fn revisit(_visit: &Visit) -> Vec<Step> {
    let z = TRAM_Z + (tram::DOORWAY.0 + tram::DOORWAY.1) * 0.5;
    let step = TRACKS[1] - tram::HALF_WID;
    vec![
        Step::Wait(0.6),
        Step::Shot("late"),
        Step::WalkTo(Vec3::new(0.8, 0.0, 8.6)),
        Step::WalkTo(Vec3::new(1.2, 0.0, -3.0)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -6.4)),
        Step::WalkTo(Vec3::new(0.9, 0.0, z + 0.6)),
        Step::WalkTo(Vec3::new(step - 0.9, 0.0, z)),
        Step::LookAt(Vec3::new(TRACKS[1] + 0.5, 1.7, z - 2.6)),
        Step::Shot("late-tram"),
        Step::WalkTo(Vec3::new(TRACKS[1] - 0.3, 0.0, z)),
    ]
}
