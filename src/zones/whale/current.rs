//! The air of this hall is as thick as water, and everything light in it shows which way it goes:
//! the whale pulls it along, the mixer stirs it up, and a shout from the hooter runs through it.

use relic::prelude::*;

use super::body::{self, FLIPPER};
use super::hooter::HOOTER;
use super::kit::smooth;
use super::mixer;
use super::swim::{FLIPPERS, Pose};

/// How many round things stand for the whale: its body, then two flippers.
pub const ROUNDS: usize = 8 + 6;
/// The body, as balls along its length: `(place along it, radius as drawn)`.
const BODY: [(f32, f32); 8] = [
    (0.05, 0.30),
    (0.13, 0.60),
    (0.23, 0.84),
    (0.34, 0.98),
    (0.46, 0.94),
    (0.58, 0.74),
    (0.71, 0.52),
    (0.85, 0.34),
];
/// How far out the mixer is felt, and how high up.
const REACH: f32 = 3.6;
const HIGH: f32 = 4.6;
/// How fast a shout runs through the hall, and when the hooter gives one: three, and three again.
const SHOUT: f32 = 7.5;
const BLASTS: [f32; 6] = [0.0, 0.48, 0.96, 2.40, 2.88, 3.36];

/// The balls the whale is made of for whatever it bumps into, at `pose`: the first eight its body.
pub fn rounds(pose: &Pose) -> [(Vec3, f32); ROUNDS] {
    std::array::from_fn(|k| match BODY.get(k) {
        Some((s, r)) => {
            let (at, r) = (pose.frame(*s), r * body::GROWN);
            // It is deeper below its axis than above.
            (at.position - at.rotation * Vec3::Y * (r * 0.18), r)
        }
        None => {
            let (side, link) = ((k - BODY.len()) / 3, (k - BODY.len()) % 3);
            let bone = |n: usize| pose.bones[FLIPPERS + side * 3 + n].position;
            let (elbow, wrist) = (bone(1), bone(2));
            let on = (wrist - elbow).normalize_or(Vec3::X);
            let out = [0.02, 0.34, 0.62][link] * FLIPPER;
            (elbow + on * (out - 0.02), [0.42, 0.34, 0.24][link])
        }
    })
}

/// The way the whale drags the air at `p` along, whose rounds were at `before` and are at `now`,
/// `h` seconds later: how fast, and how hard it pulls, `0.0..=1.0`.
pub fn wake(p: Vec3, before: &[(Vec3, f32)], now: &[(Vec3, f32)], h: f32) -> (Vec3, f32) {
    before
        .iter()
        .zip(now)
        .map(|(was, is)| {
            let gap = (p - is.0).length() - is.1;
            ((is.0 - was.0) / h, smooth(1.9, 0.2, gap))
        })
        .fold(
            (Vec3::ZERO, 0.0),
            |most, next| {
                if next.1 > most.1 { next } else { most }
            },
        )
}

/// What the mixer makes of the air at `p` while it turns `strong`ly: in over the floor, round and
/// up in the middle, out under the lamp and down again. How fast, and how hard it pulls.
pub fn whirl(p: Vec3, strong: f32) -> (Vec3, f32) {
    let foot = mixer::centre().with_y(0.0);
    let off = (p - foot).with_y(0.0);
    let r = off.length().max(0.05);
    let out = off / r;
    let hold = strong * smooth(REACH, REACH * 0.55, r) * smooth(HIGH, HIGH * 0.8, p.y);
    let core = smooth(1.75, 0.85, r);
    // The drum itself is in the way.
    let drum = smooth(0.85, 0.50, r) * smooth(1.7, 1.2, p.y);
    let across = -1.3 * smooth(1.9, 0.4, p.y) + 1.0 * smooth(2.6, 4.0, p.y) + 2.6 * drum;
    let up = 2.5 * core - 0.6 * (1.0 - core) * smooth(0.3, 1.2, p.y);
    let round = out.cross(Vec3::Y) * (1.5 + 1.5 * core);
    (round + out * across + Vec3::Y * up, hold)
}

/// What a shout does to something at `p` between `from` and `to` seconds after the hooter was set
/// off: a push, if one of its blasts passes there in that time.
pub fn shout(p: Vec3, from: f32, to: f32) -> Option<Vec3> {
    let off = p - HOOTER;
    let far = off.length();
    let passes = |blast: &f32| ((from - blast) * SHOUT..(to - blast) * SHOUT).contains(&far);
    BLASTS
        .iter()
        .any(passes)
        .then(|| off / far.max(0.1) * (0.55 + 0.45 * smooth(14.0, 3.0, far)))
}

#[cfg(test)]
mod check {
    use super::*;

    /// The mixer draws in what lies about it, lifts it, and lets go of what is far off.
    #[test]
    fn the_whirl_lifts_what_is_near() {
        let foot = mixer::centre().with_y(0.0);
        let (low, hold) = whirl(foot + Vec3::new(1.4, 0.05, 0.0), 1.0);
        assert!(hold > 0.9 && low.x < 0.0 && low.y > 0.0, "{low} {hold}");
        assert!(whirl(foot + Vec3::new(1.0, 1.0, 0.0), 1.0).0.y > 1.5);
        assert_eq!(whirl(foot + Vec3::X * 4.0, 1.0).1, 0.0);
        assert_eq!(whirl(foot + Vec3::new(1.0, 1.0, 0.0), 0.0).1, 0.0);
    }

    /// Every shout passes everything in the hall, and once.
    #[test]
    fn each_shout_passes_once() {
        for p in [Vec3::new(2.0, 0.0, -9.0), Vec3::new(-8.0, 5.0, 9.0)] {
            let h = 1.0 / 60.0;
            let hits = (0..600).filter(|k| shout(p, *k as f32 * h, (k + 1) as f32 * h).is_some());
            assert_eq!(hits.count(), BLASTS.len());
        }
    }
}
