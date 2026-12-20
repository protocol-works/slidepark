//! How a length goes into its gap: handed up low and askew, its weight goes into the slings that
//! hang there, it is lifted, swings in between the flanges and hangs there a little out of line.
//! From there the player draws it home: see [`super::draw`]. What lifts it and what holds it then
//! is in [`super::rig`].

use relic::prelude::*;

use super::super::kit::smooth;
use crate::interact::spec::{Effect, EffectKind, Trigger};

/// Where it is held at first, off its place, and how far it is turned there about the run and
/// about the upright.
const LOW: Vec3 = Vec3::new(0.0, -0.27, 0.50);
const ROLLED: f32 = -1.15;
const ASKEW: f32 = 0.15;
/// How it hangs in the gap until it is drawn home: how far off its place, and how far turned about
/// the run and about the upright.
const SAGS: Vec3 = Vec3::new(-0.008, -0.037, 0.022);
const TIPS: f32 = 0.085;
const SKEW: f32 = 0.030;
/// When it is in the slings, and when it hangs between the flanges, in seconds.
pub const THERE: f32 = 0.22;
pub const HOME: f32 = 1.25;

/// The shifts it goes through: when each begins, how long it takes, and by how much. Together they
/// come to [`SAGS`].
const SHIFTS: [(f32, f32, Vec3); 7] = [
    // Out of the hands.
    (0.0, THERE, LOW),
    // The slings take the weight, and give.
    (THERE, 0.11, Vec3::new(0.0, -0.055, 0.035)),
    // Up, and in past its place.
    (
        0.36,
        0.66,
        Vec3::new(SAGS.x, 0.339 + SAGS.y, -0.558 + SAGS.z),
    ),
    // Back on the swing, and down on to the bolts' height.
    (1.00, 0.17, Vec3::new(0.0, -0.006, 0.036)),
    (1.14, HOME - 1.14, Vec3::new(0.0, -0.008, -0.013)),
    // Against the bolts' ends, and back.
    (HOME, 0.05, Vec3::new(0.0, 0.008, -0.006)),
    (HOME + 0.05, 0.11, Vec3::new(0.0, -0.008, 0.006)),
];
/// The turns, which are not eased: when, how long, about what, by how much.
const TURNS: [(f32, f32, Vec3, f32); 5] = [
    (0.0, THERE, Vec3::X, ROLLED),
    (0.42, 0.62, Vec3::X, TIPS - ROLLED),
    (0.0, THERE, Vec3::Y, ASKEW),
    // Straight before it goes in between the flanges.
    (0.34, 0.15, Vec3::Y, -0.7 * ASKEW),
    (0.49, 0.17, Vec3::Y, SKEW - 0.3 * ASKEW),
];

/// What moves length `item` into its gap when step `step` of the puzzle is done.
pub fn swung(effects: &mut Vec<Effect>, step: usize, item: usize) {
    let mut push = |kind, seconds, delay| {
        effects.push(Effect::new(Trigger::Step(step), seconds, kind).after(delay));
    };
    for (from, takes, by) in SHIFTS {
        push(EffectKind::ShiftItem { item, by }, takes, from);
    }
    for (from, takes, axis, angle) in TURNS {
        push(EffectKind::TurnItem { item, axis, angle }, takes, from);
    }
}

/// What draws length `item` home as the player turns the wheel of `fixture`.
pub fn drawn(effects: &mut Vec<Effect>, fixture: usize, item: usize) {
    for kind in [
        EffectKind::ShiftItem { item, by: -SAGS },
        // The other way round than it was turned, so that nothing is left of it.
        EffectKind::TurnItem {
            item,
            axis: Vec3::Y,
            angle: -SKEW,
        },
        EffectKind::TurnItem {
            item,
            axis: Vec3::X,
            angle: -TIPS,
        },
    ] {
        effects.push(Effect::new(Trigger::Holding(fixture), 0.0, kind));
    }
}

/// How far that has brought it from where it hung, with the wheel `hand` round.
pub fn sag(hand: f32) -> Vec3 {
    -SAGS * smooth(0.0, 1.0, hand)
}

/// Where it is `t` seconds after it was let go, off its place. Until [`THERE`] it is still on its
/// way out of the hands as well.
pub fn off(t: f32) -> Vec3 {
    let parts = SHIFTS.iter();
    parts
        .map(|(from, takes, by)| *by * smooth(*from, from + takes, t))
        .sum()
}

/// How far it is turned then about the upright, in radians. The slings turn with it.
pub fn askew(t: f32) -> f32 {
    about(Vec3::Y, t)
}

/// All of how it is turned then, about its middle.
pub fn turned(t: f32) -> Quat {
    Quat::from_rotation_y(askew(t)) * Quat::from_rotation_x(about(Vec3::X, t))
}

/// What the hand has taken of that.
pub fn straightened(hand: f32) -> Quat {
    Quat::from_rotation_x(-TIPS * hand) * Quat::from_rotation_y(-SKEW * hand)
}

fn about(axis: Vec3, t: f32) -> f32 {
    let turns = TURNS.iter().filter(|turn| turn.2 == axis);
    turns
        .map(|(from, takes, _, by)| by * ((t - from) / takes).clamp(0.0, 1.0))
        .sum()
}

#[cfg(test)]
mod check {
    use super::super::HALF;
    use super::*;

    /// Whatever was shifted and turned on the way in is straight and in its place at the end.
    #[test]
    fn a_length_ends_where_it_belongs() {
        let mut effects = Vec::new();
        swung(&mut effects, 1, 1);
        drawn(&mut effects, 1, 1);
        let (mut shift, mut turn) = (Vec3::ZERO, Quat::IDENTITY);
        for e in &effects {
            match e.kind {
                EffectKind::ShiftItem { by, .. } => shift += by,
                EffectKind::TurnItem { axis, angle, .. } => {
                    turn = Quat::from_axis_angle(axis, angle) * turn;
                }
                _ => panic!("something else moves"),
            }
            assert!(e.delay + e.seconds < HOME + 0.2);
        }
        assert!(
            shift.length() < 1e-6 && turn.angle_between(Quat::IDENTITY) < 1e-3,
            "{shift}, {turn}"
        );
        assert!((off(2.0) + sag(1.0)).length() < 1e-6);
    }

    /// It is straight by the time its flanges pass those on either side.
    #[test]
    fn it_clears_the_flanges() {
        // Before that it is on its way out of the hands.
        for step in 0..=103 {
            let t = THERE + step as f32 * 0.01;
            let askew = askew(t);
            let reach = (HALF - 0.010) * askew.cos() + 0.185 * askew.sin().abs();
            let past = off(t).length() > 2.0 * 0.186;
            assert!(past || reach < HALF + 0.002, "{t}: {reach}");
        }
    }
}
