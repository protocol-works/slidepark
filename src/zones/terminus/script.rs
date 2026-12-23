//! The scripted walk of each of the four visits.

use relic::prelude::*;

use super::plan::{self, HIGH, THROUGH, arch};
use super::stair;
use super::state::{LENT, POT, RING, SLABS};
use crate::script::Step;
use crate::zone::{Shot, Visit};

/// The eye of somebody who stands at `at`.
fn eye(at: Vec3) -> Vec3 {
    at + Vec3::Y * 1.62
}

/// The first visit: the rope, the diamond, the ring and the swim.
pub fn first() -> Vec<Step> {
    let mouth = arch(0) + Vec3::Y * HIGH;
    let mut steps = vec![
        Step::Wait(0.6),
        Step::Shot("off-the-tram"),
        // Round the shelter from wherever one came in.
        Step::WalkTo(Vec3::new(-7.0, 0.0, 4.4)),
        Step::LookAt(arch(1) + Vec3::Y * 5.0),
        Step::Shot("arches"),
        Step::LookAt(plan::CAUGHT),
        Step::Wait(0.6),
        Step::Shot("glint"),
        Step::WalkTo(Vec3::new(-4.6, 0.0, 4.0)),
        Step::LookAt(plan::KNOT - Vec3::Y * 0.6),
        Step::Wait(1.0),
        Step::Shot("conductor"),
        Step::WalkTo(Vec3::new(-2.0, 0.0, 5.75)),
        Step::LookAt(plan::KNOT + Vec3::Y * 0.12),
        Step::Shot("rope"),
        Step::Hold(1.4),
        Step::WalkTo(Vec3::new(-3.1, 0.0, 5.6)),
        Step::LookAt(plan::DOWN - Vec3::Y * 0.12),
        Step::Shot("diamond"),
        Step::Wait(3.4),
        Step::Shot("beside"),
        Step::WalkTo(Vec3::new(-7.6, 0.0, 5.2)),
        Step::LookAt(arch(0) + Vec3::new(1.6, 6.6, 3.0)),
        Step::Wait(9.0),
        Step::Shot("water"),
        Step::LookAt(plan::MIDDLE + Vec3::new(0.0, 7.0, 0.0)),
        Step::Shot("shoal"),
        // The ring is a thing of here: it has to be fetched from there.
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkToItem(RING),
        Step::LookAtItem(RING),
        Step::Shot("lifebuoy"),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(MIDWAY),
        Step::Goggles,
        Step::Wait(1.0),
        // It has to be let go of and taken again, to know what it is in.
        Step::Drop,
        Step::Wait(0.7),
        Step::LookAtItem(RING),
        Step::Interact,
        Step::Wait(0.6),
    ];
    let hook = plan::hook();
    let before = hook - THROUGH[0] * 1.5;
    steps.extend([
        Step::SwimTo(before),
        Step::LookAt(hook),
        Step::Wait(0.5),
        Step::Shot("hook"),
        Step::Interact,
        Step::Wait(1.4),
        Step::Shot("lifts"),
        Step::SwimTo(mouth - THROUGH[0] * 4.2 - Vec3::Y * 1.6),
        Step::LookAt(mouth),
        Step::Wait(1.6),
        Step::Shot("way-out"),
        Step::SwimTo(mouth - THROUGH[0] * 1.2),
        Step::SwimTo(mouth),
    ]);
    steps
}

/// On the way to the first arch.
const MIDWAY: Vec3 = Vec3::new(-15.5, 0.0, 4.6);

/// The later ones.
pub fn again(visit: &Visit) -> Vec<Step> {
    match visit.lit.unwrap_or(0) {
        0 => first(),
        1 => second(),
        2 => third(),
        _ => last(),
    }
}

/// The second: time is stopped while the steps are up, and the two lent ones are hung between them.
fn second() -> Vec<Step> {
    let on = |x: f32| Vec3::new(x, 0.0, plan::stair(0).0.z);
    let mut steps = vec![
        Step::Wait(0.5),
        Step::Shot("arrival"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 9.0),
        Step::Wait(9.0),
        Step::Shot("hall"),
        Step::LookAt(plan::stair(3).0),
        Step::Shot("pieces"),
    ];
    for (n, slab) in SLABS.into_iter().enumerate() {
        let (gap, below) = (plan::stair(LENT[n]).0, plan::stair(LENT[n] - 1).0);
        let (way, near) = if n == 0 {
            (Vec3::new(-5.0, 0.0, 4.6), Vec3::new(-3.2, 0.0, 4.6))
        } else {
            (Vec3::new(-9.0, 0.0, 6.0), Vec3::new(-6.4, 0.0, 6.6))
        };
        steps.extend([
            Step::WalkTo(way),
            Step::WalkTo(near),
            Step::WalkToItem(slab),
            Step::LookAtItem(slab),
            Step::Shot(if n == 0 { "doorstep" } else { "footstool" }),
            Step::Interact,
            Step::Wait(0.5),
            Step::WalkTo(Vec3::new(-9.0, 0.0, 6.0)),
            // Out of its reach until it lies still, and then in time with it.
            Step::WalkTo(on(-12.0)),
            Step::LookAt(gap),
            Step::Wait(stair::PERIOD + 0.6),
            Step::WalkTo(on(-16.5)),
            Step::LookAt(gap),
            Step::Shot(if n == 0 { "leaps" } else { "leaps-again" }),
            Step::Wait(1.35),
            Step::Goggles,
            Step::Wait(1.2),
            Step::Shot(if n == 0 { "stopped" } else { "stopped-again" }),
            // It has to be let go of and taken again: now nothing is down for it.
            Step::Drop,
            Step::Wait(1.0),
            Step::LookAtItem(slab),
            Step::Interact,
            Step::Wait(0.5),
            Step::WalkTo(below),
            Step::LookAt(gap),
            Step::Shot(if n == 0 { "gap" } else { "last-gap" }),
            Step::Drop,
            Step::Wait(1.0),
            Step::Shot(if n == 0 { "hangs" } else { "whole" }),
        ]);
        if n == 0 {
            steps.extend([Step::WalkTo(on(-16.5)), Step::Goggles, Step::Wait(1.2)]);
        }
    }
    let mouth = plan::exits()[1];
    steps.extend([
        Step::WalkTo(plan::stair(5).0),
        Step::WalkTo(plan::stair(8).0 + Vec3::X * 0.4),
        Step::Shot("way-out"),
        Step::WalkTo(mouth.trigger_center),
    ]);
    steps
}

/// The third: up the front of the tower, on foot.
fn third() -> Vec<Step> {
    let tower = plan::TOWER;
    let on = |x: f32, y: f32| tower + Vec3::new(x, y, 0.0);
    let pot = super::props::pot().position;
    vec![
        Step::Wait(0.5),
        Step::Shot("arrival"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 12.0),
        Step::Wait(9.0),
        Step::Shot("hall"),
        Step::LookAt(tower + Vec3::Y * 8.0),
        Step::Shot("tower"),
        Step::WalkTo(super::cast::PALM.with_y(0.0) + Vec3::new(0.0, 0.0, -1.3)),
        Step::LookAt(super::cast::PALM),
        Step::Wait(1.0),
        Step::Shot("palm"),
        Step::Interact,
        Step::Wait(0.8),
        Step::Shot("clapped"),
        Step::WalkTo(tower - Vec3::Z * 3.0),
        Step::LookAt(tower + Vec3::Y * 9.0),
        Step::Shot("foot-of-the-tower"),
        Step::WalkTo(tower - Vec3::Z * 1.5),
        Step::LookAt(tower + Vec3::Y * 9.0),
        Step::Goggles,
        Step::Wait(1.4),
        Step::LookAt(tower + Vec3::new(0.0, 20.0, -1.6)),
        Step::Shot("on-the-wall"),
        Step::WalkTo(on(0.0, 3.0)),
        Step::WalkTo(on(-0.4, 5.6)),
        Step::Shot("window"),
        Step::WalkTo(on(0.0, 7.9)),
        Step::LookAt(pot),
        Step::Shot("plant"),
        Step::LookAtItem(POT),
        Step::Interact,
        Step::Wait(1.8),
        Step::Shot("hatch"),
        Step::Drop,
        Step::Wait(0.3),
        Step::WalkTo(on(0.0, plan::HATCH)),
    ]
}

/// The last: the bell of the tram, three times.
fn last() -> Vec<Step> {
    let clock = plan::CLOCK + Vec3::Y * super::hall::HEART;
    let mut steps = vec![
        Step::Wait(0.8),
        Step::Shot("arrival"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 13.0),
        Step::Wait(3.0),
        Step::Shot("grows"),
        Step::Wait(9.0),
        Step::Shot("hall"),
        Step::WalkTo(Vec3::new(-3.2, 0.0, 3.4)),
        Step::LookAt(arch(1) + Vec3::Y * 8.0),
        Step::Shot("from-the-tram"),
        Step::WalkTo(Vec3::new(-14.0, 0.0, 9.0)),
        Step::LookAt(plan::MIDDLE + Vec3::new(-0.3, 30.0, -2.6)),
        Step::Shot("overhead"),
        Step::LookAt(clock + Vec3::Y * 1.5),
        Step::Wait(0.4),
        Step::Shot("clock"),
        Step::WalkTo(Vec3::new(-6.0, 0.0, 4.6)),
        Step::WalkTo(Vec3::new(-2.0, 0.0, 4.6)),
        Step::LookAt(plan::CORD),
        Step::Shot("cord"),
    ];
    for _ in 0..3 {
        steps.extend([Step::Interact, Step::Wait(1.8)]);
    }
    steps.extend([
        Step::WalkTo(Vec3::new(-11.2, 0.0, 4.0)),
        Step::LookAt(clock),
        Step::Shot("iris"),
        Step::Goggles,
        Step::Wait(1.4),
        Step::WalkTo(Vec3::new(-14.0, 0.0, 3.0)),
        Step::LookAt(clock),
        Step::Wait(1.0),
        Step::Shot("way-out"),
        Step::WalkTo(plan::CLOCK + Vec3::Z * 1.6),
        Step::WalkTo(plan::exits()[3].trigger_center),
    ]);
    steps
}

/// The named pictures, all of the first visit.
pub fn shots() -> Vec<Shot> {
    let from = |x: f32, z: f32| eye(Vec3::new(x, 0.0, z));
    vec![
        Shot::new("from-the-tram", from(-2.2, 4.6), Vec3::new(-24.0, 5.0, 7.0)),
        Shot::new("stop", from(-15.0, 2.5), Vec3::new(-3.5, 1.8, 7.6)),
        Shot::new("arches", from(-10.0, 9.5), Vec3::new(-26.0, 6.0, 6.0)),
        Shot::new("shelter", from(-9.2, 4.6), Vec3::new(-5.0, 1.9, 9.6)),
    ]
}
