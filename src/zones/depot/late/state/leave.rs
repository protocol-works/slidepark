//! How the late tram leaves with whoever is in it: when what happens, how far it has come, and when the ride takes
//! over from the shed. Seconds are counted from the moment it sets out, but for those before that.

use relic::prelude::*;

use super::super::super::TRAM_Z;
use super::super::queue;
use super::ease;
use crate::interact::film::Departs;
use crate::links::late::{breath, night};

/// Seconds from the gate on: how long that takes to shut, when the conductor rings, and when the car sets out.
pub const SHUTS: f32 = 1.5;
pub const RINGS: [f32; 2] = [0.7, 1.25];
pub const STARTS: f32 = 2.0;
/// How fast it sets out, in metres per second, and how much faster it gets in every second.
const SETS_OUT: f32 = 0.3;
const GAINS: f32 = 0.36;
/// When the ride takes over, and when the picture begins to go over to it.
pub const THERE: f32 = 11.4;
const GOES_OVER: f32 = 7.6;
/// How long the lamps of the car are out for that. They go out as they do where the wire of one line ends and that of
/// the next begins.
const DARK: f32 = 1.0;
/// When the shed begins to fall away, how much longer the rails stay that carry the car out of it, and how much faster
/// it falls in every second.
const FALLS: (f32, f32) = (0.5, 2.6);
const FASTER: f32 = 0.55;

/// How far it has gone after `drives` seconds, in metres.
pub fn far(drives: f32) -> f32 {
    let t = drives.max(0.0);
    t * (SETS_OUT + 0.5 * GAINS * t)
}

/// How fast it goes then, in metres per second.
pub fn speed(drives: f32) -> f32 {
    SETS_OUT + GAINS * drives.max(0.0)
}

/// How far the shed has fallen away below it by then, and the rails.
pub fn fallen(drives: f32) -> [f32; 2] {
    [FALLS.0, FALLS.0 + FALLS.1].map(|from| 0.5 * FASTER * (drives - from).max(0.0).powi(2))
}

/// How far the windows have closed round it by then, from their places round the shed to those round the car.
pub fn closes(drives: f32) -> f32 {
    ease((drives - 1.2) / (THERE - 2.6))
}

/// How bright its lamps still are, and the coloured one that wanders through it.
pub fn lamps(drives: f32) -> f32 {
    1.0 - ease((drives - THERE + DARK) / (DARK - 0.2))
}

/// How much of all the light there is then: none for a moment, when the ride takes over.
pub fn light(drives: f32) -> f32 {
    breath::light(drives - THERE)
}

/// Whether they have sat down again by then: one after the other.
pub fn sits(who: usize, drives: f32) -> bool {
    drives > 2.6 + 0.24 * who as f32
}

/// Where the middle of the car of the ride would stand on its rails, if this were that one.
pub fn middle(moved: Vec3) -> Vec3 {
    Vec3::new(queue::car(0.0).x, night::under(queue::FLOOR), TRAM_Z) + moved
}

/// What the game is told `drives` seconds after it set out, when the car is so far from where it stood.
pub fn departs(drives: f32, moved: Vec3) -> Departs {
    Departs {
        // The ride has its rail under the seat, and not under the middle of the car.
        car: middle(moved) + Vec3::X * night::SEAT,
        over: ((drives - GOES_OVER) / (THERE - GOES_OVER)).clamp(0.0, 1.0),
        ride: night::JOINS,
        gone: drives >= THERE,
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::{HALF_L, TRACKS, tram};
    use super::*;

    /// It is out of the shed when the ride begins, as fast as that, and nothing of the shed is left round it.
    #[test]
    fn it_is_out_when_the_ride_takes_over() {
        let rear = TRAM_Z + tram::HALF_LEN - far(THERE);
        assert!(rear < -HALF_L - 3.0, "its rear is at {rear}");
        let pace = (far(THERE) - far(THERE - 0.1)) / 0.1;
        assert!(
            (pace - night::pace()).abs() < 0.8,
            "{pace} m/s, and then {}",
            night::pace()
        );
        assert!((closes(THERE) - 1.0).abs() < 1e-6 && lamps(THERE) < 1e-6);
        assert!(departs(THERE, Vec3::ZERO).gone && !departs(THERE - 0.05, Vec3::ZERO).gone);
        assert!((0..queue::CAST).all(|who| sits(who, THERE - 4.0)));
        const { assert!(super::super::LIFT > 1.0) };
        // The walls are below the windows of the car before that is among them.
        let front = |t: f32| TRAM_Z - tram::HALF_LEN - far(t);
        let t = (0..200)
            .map(|k| k as f32 * 0.05)
            .find(|t| front(*t) < -HALF_L)
            .expect("it gets there");
        assert!(t > 2.0 && t < 6.0, "at the doors after {t}");
    }

    /// Whoever stands in the middle of the car still does when the ride has taken over: its car is built to the left of
    /// the rail, which is under the seat.
    #[test]
    fn the_ride_has_the_same_middle() {
        let moved = Vec3::new(0.1, 1.2, -40.0);
        let seat = departs(THERE, moved).car;
        assert!((seat.x - night::SEAT - TRACKS[1] - moved.x).abs() < 1e-5);
        assert!((seat - Vec3::X * night::SEAT).distance(middle(moved)) < 1e-5);
    }

    /// Nobody has to hold on.
    #[test]
    fn it_sets_out_gently() {
        for tick in 1..120 {
            let t = tick as f32 * 0.1;
            let pace = |t: f32| (far(t + 0.05) - far(t)) / 0.05;
            assert!((pace(t) - pace(t - 0.1)) / 0.1 < 0.5);
        }
    }
}
