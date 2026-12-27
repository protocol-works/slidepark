//! The take of the slide: its water runs early on, and is turned off before the chain comes off. Then
//! the key goes down to the ground through the air.
//!
//! All of it is a function of the moment `t` and of nothing else.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{TOP, WAY_OUT, ease};
use super::take::PULL;
use crate::interact::spec::Pose3;

/// The moments worth stopping at: the water runs, the key is in the lock, it has just left the hand, and
/// it is in the air where one can reach it.
pub const MOMENTS: [f32; 4] = [WATER, 10.75, THROWN + 0.2, REACHED];
pub const WATER: f32 = 5.0;
pub const REACHED: f32 = 15.95;
/// When the water comes, and when it is turned off again.
const RUNS: (f32, f32) = (1.0, 8.8);
/// When the key is in the lock, and when the chain drops.
const LOCK: (f32, f32) = (10.3, 11.2);
/// When it is thrown, from where, and who catches it where.
pub const THROWN: f32 = 13.6;
const HAND: Vec3 = Vec3::new(5.2, TOP + 1.35, -4.75);
const UP: f32 = 0.3;
const CATCHES: Vec3 = Vec3::new(5.55, 1.25, -2.25);
/// The hook on an arm off the corner of the lifeguard's chair, clear of its legs and before the hedge for whoever
/// comes from the wheels, and when it hangs there.
pub const HOOK: Vec3 = Vec3::new(5.52, 1.52, -2.40);
const HANGS: f32 = 17.4;

/// The padlock, in the middle of the chain across the mouth.
pub const PADLOCK: Vec3 = Vec3::new(WAY_OUT.x, TOP + 0.92, WAY_OUT.z + 0.32);
/// What each half of the chain hangs from, to the left and the right of [`PADLOCK`].
pub const EYE: Vec3 = Vec3::new(1.0, 0.26, 0.0);
/// How far down half the chain swings when it is let go of, in radians.
const SWINGS: f32 = 1.32;

/// How the half on `side` hangs when the chain has come down by `open`.
pub fn half(side: f32, open: f32) -> Quat {
    Quat::from_rotation_z(side * open * SWINGS)
}

/// Where the key is once it is in the lock, which goes down with the left half.
pub fn locked(open: f32) -> Pose3 {
    let eye = PADLOCK + EYE * Vec3::new(-1.0, 1.0, 1.0);
    let turn = half(-1.0, open);
    let rest = PADLOCK + Vec3::new(0.0, -0.02, 0.07);
    Pose3::new(eye + turn * (rest - eye), turn)
}

/// The valve of the water, on its pipe.
pub const VALVE: Vec3 = Vec3::new(7.35, TOP + 1.05, -7.7);

/// How much water there is, `0.0..=1.0`.
pub fn water(t: f32) -> f32 {
    ease(t, RUNS.0, RUNS.0 + 1.2) * (1.0 - ease(t, RUNS.1, RUNS.1 + 1.0))
}

/// The radius of its wheel.
pub const GRIP: f32 = 0.17;

/// How far that is turned at `t`, in radians: it is a second handle on the take.
pub fn valve(t: f32) -> f32 {
    super::state::wound_to(t, &MOMENTS) / super::state::ROUND * TAU
}

/// How far the chain has come down, `0.0..=1.0`.
pub fn chain(t: f32) -> f32 {
    ease(t, LOCK.1, LOCK.1 + 0.7)
}

/// When the key is at the height at which it is caught.
fn caught() -> f32 {
    let rise = (2.0 * UP / PULL).sqrt();
    THROWN + rise + (2.0 * (HAND.y + UP - CATCHES.y) / PULL).sqrt()
}

/// Whether whoever will throw the key has it in their hand at `t`, for all to see: from the start until it is in the
/// lock, and from there until they throw it.
pub fn in_hand(t: f32) -> bool {
    t < LOCK.0 || (LOCK.1..THROWN).contains(&t)
}

/// How far they are from giving it away at `t`, to the lock or to the air, `0.0..=1.0`: less than one only in the last
/// `within` seconds before it and in the first after it is out of the lock.
pub fn stays(t: f32, within: f32) -> f32 {
    let leaves = if t < LOCK.0 { LOCK.0 } else { THROWN };
    let had = if t < LOCK.0 {
        1.0
    } else {
        ease(t, LOCK.1, LOCK.1 + within)
    };
    had * (1.0 - ease(t, leaves - within, leaves))
}

/// Where they have it then, whose hand is at `palm`: at last it is where it leaves from.
pub fn held(t: f32, palm: Vec3) -> Vec3 {
    palm.lerp(HAND, ease(t, THROWN - 0.4, THROWN))
}

/// From when to when the key is in the air.
pub fn falls() -> (f32, f32) {
    (THROWN, caught())
}

/// The key at `t`, whenever it is not in somebody's pocket.
pub fn key(t: f32) -> Option<Pose3> {
    let down = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let caught = caught();
    if (LOCK.0..LOCK.1).contains(&t) {
        let turned = Quat::from_rotation_z(1.6 * ease(t, LOCK.0 + 0.2, LOCK.1 - 0.2));
        Some(Pose3::new(PADLOCK + Vec3::new(0.0, -0.01, 0.07), turned))
    } else if t < THROWN {
        None
    } else if t < caught {
        let s = t - THROWN;
        let rise = (2.0 * UP / PULL).sqrt();
        let y = HAND.y + UP - 0.5 * PULL * (s - rise).powi(2);
        let flat = HAND.lerp(CATCHES, s / (caught - THROWN));
        let turn = Quat::from_axis_angle(Vec3::new(0.86, 0.5, 0.0), s * 4.4);
        Some(Pose3::new(flat.with_y(y), turn * down))
    } else {
        let k = ease(t, caught + 0.3, HANGS);
        let last = Quat::from_axis_angle(Vec3::new(0.86, 0.5, 0.0), (caught - THROWN) * 4.4);
        let turn = (last * down).slerp(Quat::IDENTITY, k);
        Some(Pose3::new(CATCHES.lerp(HOOK, k), turn))
    }
}
