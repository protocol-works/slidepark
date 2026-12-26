//! The key of the chain, as one sees it before one has it: in the hand of whoever will throw it, and all along its way
//! down.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::splash::HIDDEN;
use super::super::tower;
use super::shown;
use crate::interact::spec::Pose3;

/// Pictures of the key on its way down, and how large they are, for whoever stands at the wheel.
pub const PICTURES: usize = 9;
const LARGE: f32 = 2.1;
/// How large it is in the hand, eleven metres from the wheel and against the sky, and how long before it leaves the hand
/// it is as large as it really is.
const HELD_UP: f32 = 5.4;
const SHRINKS: f32 = 0.7;
/// The amber of the mark on the dial at which it is thrown, and what it glints in: no paler, or it is gone before the
/// sky.
const AMBER: Vec3 = Vec3::new(0.62, 0.13, 0.006);
const GLEAM: Vec3 = Vec3::new(3.0, 1.25, 0.05);
/// Seconds from one glint to the next.
const GLINTS: f32 = 2.6;

/// How far along the way of the key picture `slot` of it is.
pub fn share(slot: usize) -> f32 {
    slot as f32 / (PICTURES - 1) as f32
}

/// Picture `slot` of the key on its way down and how large it is, when it is `t` in its take and the room has come
/// `past` so far with its pictures; none once somebody `had` it.
pub fn falling(slot: usize, t: f32, past: f32, had: bool) -> Option<(Pose3, f32)> {
    if had || slot >= PICTURES {
        return None;
    }
    let falls = tower::falls();
    let then = falls.0 + (falls.1 - falls.0) * share(slot);
    let pose = tower::key(then)?;
    // None of them where the key itself can be had: nobody shall reach for the wrong one.
    let real = tower::key(tower::REACHED)?.position;
    if pose.position.distance(real) < 1.0 {
        return None;
    }
    let turn = Quat::from_rotation_y(TAU * share(slot)) * pose.rotation;
    let size = LARGE * shown(slot, PICTURES, then, t, past);
    Some((Pose3::new(pose.position, turn), size))
}

/// How brightly the key in the hand glints at `time`, `0.0..=1.0`: a short gleam every few seconds.
fn glint(time: f32) -> f32 {
    (0.5 + 0.5 * (TAU * time / GLINTS).cos()).powi(6)
}

/// The key in the hand of whoever will throw it, whose `palm` is there if they still have it, at `t` in its take and
/// at `time`, and the colour that it has then.
pub fn in_the_hand(palm: Option<Vec3>, t: f32, time: f32) -> (Mat4, [f32; 3]) {
    let at = palm.filter(|_| tower::in_hand(t)).map_or(HIDDEN, |palm| {
        let stays = tower::stays(t, SHRINKS);
        let size = 1.0 + (HELD_UP - 1.0 + 0.5 * glint(time)) * stays;
        // By its lower end, so that all of it is over the hand and its bow over the railing.
        let at = tower::held(t, palm) + Vec3::Y * (0.070 * size * stays);
        let turn = Quat::from_rotation_y(0.5 * (0.7 * time).sin());
        Mat4::from_scale_rotation_translation(Vec3::splat(size), turn, at)
    });
    (at, AMBER.lerp(GLEAM, glint(time)).to_array())
}

#[cfg(test)]
mod tests {
    use super::super::super::take;
    use super::*;

    #[test]
    fn nothing_looks_like_the_key_once_somebody_has_it() {
        let pictures = |t: f32, had: bool| {
            let own = (0..=PICTURES).filter_map(|slot| falling(slot, t, 1.0, had));
            own.filter(|(_, size)| *size > 0.5).count()
        };
        assert!(
            pictures(take::LONG, false) >= 4,
            "its way down is there to be seen"
        );
        for t in [0.0, tower::WATER, 14.5, take::LONG] {
            assert_eq!(pictures(t, true), 0, "{t}");
        }
    }

    #[test]
    fn the_key_glints_from_the_start_and_never_quickly() {
        assert!(tower::in_hand(tower::WATER));
        // In the lock and once it is in the air it is the key itself that one sees.
        assert!(!tower::in_hand(tower::MOMENTS[1]) && !tower::in_hand(tower::REACHED));
        let bright = (0..600).filter(|k| {
            let at = *k as f32 / 60.0;
            glint(at) >= 0.5 && glint(at - 1.0 / 60.0) < 0.5
        });
        assert!((2..=5).contains(&bright.count()), "in ten seconds");
    }
}
