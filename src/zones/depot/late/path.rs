//! Where the rails go when they come out of the floor. They tear loose inside the shed, one before the
//! nose of the car and one in the empty track beside it, bend up through the two doorways, and wind round
//! one another out over the hill.
//!
//! All of it is a matter of where on a track one is, and of how far the tear has run along it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::{HALF_L, TRACKS, WALL_T};
use super::state::ease;

/// The top of the rails when they lie in the floor.
pub const FLAT: f32 = 0.034;
/// The outer face of the wall with the doorways.
pub const WALL: f32 = -HALF_L - WALL_T;
/// Where each track tears, along the shed: the empty one before the wreck, and the other before the nose
/// of the car.
pub const TORN: [f32; 2] = [-7.4, -5.15];
/// How long a track is that is loose, in metres.
pub const LONG: f32 = 158.0;
/// How far out over the hill the two tracks have found one another.
const JOINED: f32 = 24.0;
/// After how many metres one has gone round the other once.
const ROUND: f32 = 46.0;
/// How long the wave is that lifts them, and the one that winds them.
const WAVE: f32 = 8.5;
const WINDS: f32 = 30.0;

/// The point the picture is composed from: the aisle, a few steps from the nose.
#[cfg(test)]
pub const FROM: Vec3 = Vec3::new(-0.6, 1.62, -3.5);

/// How far along the tracks the tear has got `t` seconds after the car let go: at walking pace through the
/// shed, and faster and faster once it is out.
pub fn front(t: f32) -> f32 {
    let t = (t - 0.3).max(0.0);
    2.1 * t + 1.05 * (t - 4.5).max(0.0).powi(2)
}

/// How far the tear has run, in metres: along each track in the shed, and out over the hill. A track waits
/// for whoever stands on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tear {
    pub tracks: [f32; 2],
    pub out: f32,
}

impl Tear {
    /// As far as it ever gets.
    pub const DONE: Self = Self::all(1.0e4);

    /// The same everywhere.
    pub const fn all(front: f32) -> Self {
        Self {
            tracks: [front; 2],
            out: front,
        }
    }

    /// Each track tore for so many seconds, and the car let go `t` seconds ago.
    pub fn after(tracks: [f32; 2], t: f32) -> Self {
        let far = |t: f32| front(t).min(LONG * 2.0);
        Self {
            tracks: tracks.map(far),
            out: far(t),
        }
    }
}

/// The line both wind round, `w` metres out from the wall. It is the line of sight of somebody in the aisle
/// through the doorway of the empty track.
pub fn axis(w: f32) -> Vec3 {
    Vec3::new(TRACKS[0] - 0.157 * w, 3.2 + 0.097 * w, WALL - w)
}

/// How far from the axis they are, `w` metres out.
pub fn wide(w: f32) -> f32 {
    3.2 + 0.7 * ease(w / 30.0) - 1.5 * ease((w - 40.0) / 90.0)
}

/// How high track `track` is, `d` metres from where it tore, before it is out of the door.
fn lane(track: usize, d: f32) -> f32 {
    if track == 0 {
        // Slowly at first, and then straight up through the door.
        let soft = 2.6;
        0.225 * (d - soft + soft * (-d / soft).exp()) + 0.10 * (d * 0.95).sin() * ease(d / 4.0)
    } else {
        // The torn end stands up before the nose. Under the car the track hangs in waves.
        0.30 + 0.85 * (-(d / 1.35).powi(2)).exp()
            + 0.10 * (d * 1.15 + 0.6).sin()
            + 0.10 * ease((d - 9.0) / 6.0)
    }
}

/// A place on track `track`, `d` metres from where it tore, when the `tear` has run so far: where it
/// is, and how far it leans over to the right, in radians.
pub fn at(track: usize, d: f32, tear: Tear) -> (Vec3, f32) {
    let z = TORN[track] - d;
    let w = WALL - z;
    let side = if track == 0 { -1.0 } else { 1.0 };
    let out = w.max(0.0);
    let joins = ease(w / JOINED);
    let front = tear.tracks[track] + (tear.out - tear.tracks[track]) * joins;
    // One tore a little before the other. Outside both go by how far it is from the wall, or they would
    // not be across from one another.
    let d_joined = d + (out + WALL.abs() + TORN[0] - d) * joins;
    let up = ease((front - d_joined) / (WAVE + 0.16 * out));
    let flat = Vec3::new(TRACKS[track], FLAT, z);
    // First they rise, side by side, and then the winding runs out along them. They go round one another
    // on the way up as well, and never across: half a turn on, that would be through each other.
    let winds = ease((front - d_joined - 8.0) / WINDS);
    let turn = (w - 5.0).max(0.0) / ROUND * TAU * winds * ease(up);
    let (sin, cos) = turn.sin_cos();
    let middle = Vec3::new(0.0, FLAT, z).lerp(axis(out), up);
    let far = TRACKS[1] + (wide(out) - TRACKS[1]) * up;
    let round = middle + Vec3::new(cos, sin, 0.0) * side * far;
    let own = flat.lerp(Vec3::new(TRACKS[track], FLAT + lane(track, d), z), up);
    let bent = own.lerp(round, joins).with_z(z);
    let sways = if track == 0 {
        0.40 * ease(d / 8.0) * (1.0 - ease(w / 14.0))
    } else {
        0.10 * (d * 0.8).sin() * (1.0 - ease(w / 8.0))
    };
    let lean = sways + 0.45 * joins * winds * turn.cos() * side;
    (bent, lean * up)
}

/// The piece of track `track` from `d` to `d + long`: how it lies, stretched to reach.
pub fn piece(track: usize, (d, long): (f32, f32), tear: Tear) -> Mat4 {
    let ((a, from), (b, to)) = (at(track, d, tear), at(track, d + long, tear));
    let turn = facing(b - a, (from + to) * 0.5);
    Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, 1.0, a.distance(b) / long),
        turn,
        (a + b) * 0.5,
    )
}

/// The turn of something whose −Z looks along `way`, leaning over to the right by `lean`.
pub fn facing(way: Vec3, lean: f32) -> Quat {
    let back = -way.normalize_or(Vec3::NEG_Z);
    let right = Vec3::Y.cross(back).normalize_or(Vec3::X);
    let up = back.cross(right);
    Quat::from_mat4(&Mat4::from_cols(
        right.extend(0.0),
        up.extend(0.0),
        back.extend(0.0),
        Vec3::ZERO.extend(1.0),
    )) * Quat::from_rotation_z(-lean)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 0.75;

    fn track(track: usize, tear: Tear) -> impl Iterator<Item = Vec3> {
        (0..(LONG / STEP) as usize).map(move |s| at(track, s as f32 * STEP, tear).0)
    }

    #[test]
    fn neither_track_runs_into_the_other_or_the_ground() {
        // Together, or one of them later because somebody stood on it.
        for (tenth, late) in (0..240).flat_map(|t| [[0.0; 2], [6.0, 0.0], [0.0, 6.0], [0.0, 60.0]].map(|l| (t, l))) {
            let t = tenth as f32 * 0.1;
            let tear = Tear::after(late.map(|late| t - late), t);
            let [a, b]: [Vec<Vec3>; 2] = [0, 1].map(|k| track(k, tear).collect());
            for (i, p) in a.iter().enumerate() {
                assert!(p.y >= FLAT - 1e-3, "{i} at {tenth}: {p}");
                assert!(b[i].y >= FLAT - 1e-3, "{i} at {tenth}: {}", b[i]);
                let near = b.iter().map(|q| p.distance(*q)).fold(f32::MAX, f32::min);
                // A sleeper is two metres long.
                assert!(near > 2.1, "piece {i} at {tenth}: {near}");
            }
        }
    }

    #[test]
    fn they_go_out_by_the_doors_and_under_the_car() {
        let done = Tear::DONE;
        for (k, centre) in TRACKS.into_iter().enumerate() {
            let (at, lean) = at(k, TORN[k] - WALL - 0.3, done);
            // The ends of the sleepers, and room over them.
            let half = 1.08;
            assert!((at.x - centre).abs() + half * lean.cos() < super::super::super::DOOR_HALF);
            assert!(at.y - 0.27 - half * lean.sin().abs() > 0.0, "{at}");
            assert!(at.y < 3.6, "{at}");
        }
        for p in track(1, done).filter(|p| (-17.5..-6.9).contains(&p.z)) {
            assert!(p.y < super::super::state::LIFT - 0.3, "{p} is in the car");
        }
    }

    #[test]
    fn somebody_in_the_aisle_looks_down_the_middle() {
        for w in [10.0, 60.0, 130.0] {
            let to = (axis(w) - FROM).normalize();
            let door = (Vec3::new(TRACKS[0], 3.2, WALL) - FROM).normalize();
            assert!(to.dot(door) > 0.999, "{w}: {to} {door}");
        }
    }
}
