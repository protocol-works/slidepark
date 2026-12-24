//! What Terminus sounds like by itself: hardly anything, and a little more with every visit. What answers somebody is
//! said where it happens.

use relic::prelude::*;

use super::plan;
use super::state::{Terminus, ease};
use crate::interact::film::Acts;

/// How loud the current is that is still in the walls, and how much louder with every constellation.
const CURRENT: (f32, f32) = (0.04, 0.03);
/// How much of the air is gone while time stands, how loud the tone is that stands with it, how high, and how much higher
/// the other one beside it, so that the two of them breathe.
const HUSH: f32 = 0.88;
const STANDS: (f32, f32, f32) = (0.10, 0.75, 1.0015);
/// When each of the other stations comes by overhead on the last visit, from how high, and when the arches of the one that
/// stays come down: the first of them, and how many seconds later each of the others.
const STATIONS: [f32; 2] = [0.8, 5.3];
const HIGH: f32 = 40.0;
const ARCHES: (f32, f32) = (10.7, 0.7);
const DOWN: [f32; 5] = [1.5, 1.26, 1.125, 0.945, 0.75];

/// What there was a tick ago.
#[derive(Clone, Copy, Debug)]
pub struct Was {
    wall: bool,
    here: f32,
}

impl From<&Terminus> for Was {
    fn from(terminus: &Terminus) -> Self {
        Self {
            wall: terminus.wall,
            here: terminus.here,
        }
    }
}

/// Says what is heard of the place, which was as `was` a tick ago.
pub fn heard(terminus: &Terminus, was: Was, dt: f32, acts: &mut Acts) {
    let eye = terminus.eye;
    // The first night there is hardly any, whichever visit it comes back in.
    let lit = if terminus.alone() {
        0
    } else {
        terminus.lit.min(4)
    };
    acts.keep(
        "late-current",
        eye,
        CURRENT.0 + CURRENT.1 * f32::from(lit),
        0.5,
    );
    let switched = terminus.since == 0.0 && terminus.here > dt * 1.5;
    match terminus.lit {
        // The air is the sea.
        0 if switched => {
            let name = if terminus.beside {
                "late-under"
            } else {
                "late-out"
            };
            acts.note(name, eye, 0.3, 1.0);
        }
        1 => stands(terminus, switched, acts),
        // The world tips over, and back.
        2 if terminus.wall != was.wall => {
            let rate = if terminus.wall { 1.0 } else { 0.667 };
            acts.note("terminus-tips", eye, 1.0, rate);
        }
        // Not on a first night that comes back.
        3 if !terminus.alone() => meets(terminus.here, was.here, acts),
        _ => {}
    }
}

/// Time stands still, and all of its sounds with it.
fn stands(terminus: &Terminus, switched: bool, acts: &mut Acts) {
    if terminus.stopped() {
        let k = ease(terminus.since / 0.2);
        let (gain, rate, beside) = STANDS;
        acts.keep("late-hush", terminus.eye, HUSH * k, 1.0);
        acts.keep("late-tone", terminus.eye, gain * k, rate);
        acts.keep("late-tone-2", terminus.eye, gain * k, rate * beside);
        if switched && terminus.stair.missed().is_none() {
            acts.note("late-chord", plan::stair(4).0, 0.35, 1.0);
        }
    } else if switched {
        acts.note("late-breath", terminus.eye, 0.25, 1.0);
    }
}

/// The other stations come down out of the night, one after the other.
fn meets(here: f32, was: f32, acts: &mut Acts) {
    let passes = |at: f32| was < at && at <= here;
    for at in STATIONS {
        if passes(at) {
            acts.note("late-far", plan::MIDDLE + Vec3::Y * HIGH, 0.5, 1.0);
        }
    }
    for (k, rate) in DOWN.into_iter().enumerate() {
        if passes(ARCHES.0 + ARCHES.1 * k as f32) {
            let at = plan::MIDDLE + Vec3::Y * (26.0 - 5.0 * k as f32);
            acts.note("late-arch", at, 0.3, rate);
        }
    }
    if passes(ARCHES.0 + 0.1) {
        acts.note("late-chord", plan::MIDDLE + Vec3::Y * 8.0, 0.4, 1.0);
    }
    // The great clock stands.
    if passes(super::show::up(3)) {
        acts.note(
            "late-toll",
            plan::CLOCK + Vec3::Y * super::clock::HEART,
            0.7,
            1.5,
        );
    }
}
