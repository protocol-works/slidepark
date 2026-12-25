//! The scripted walk of each of the four visits.

use relic::prelude::*;

use super::plan::{self, HIGH, THROUGH, arch};
use super::stair;
use super::state::{BALL, LENT, POT, RING, SLABS};
use crate::script::Step;
use crate::zone::{Shot, Visit};

/// The eye of somebody who stands at `at`.
fn eye(at: Vec3) -> Vec3 {
    at + Vec3::Y * 1.62
}

/// The first visit: the rope, the diamond, the ring and the swim.
pub fn first() -> Vec<Step> {
    let mouth = arch(0) + Vec3::Y * HIGH;
    let hook = plan::hook();
    // Beside the chain, from where one sees both ends of it.
    let aside = hook - THROUGH[0] * 3.4 + THROUGH[0].cross(Vec3::Y) * 1.2 + Vec3::Y * 0.9;
    vec![
        // As somebody sees it who gets off the tram.
        Step::WalkTo(Vec3::new(-7.0, 0.0, 3.6)),
        Step::WalkTo(Vec3::new(-4.4, 0.0, 5.0)),
        Step::LookAt(Vec3::new(-24.0, 5.0, 4.2)),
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
        Step::Wait(7.0),
        Step::Shot("water"),
        Step::LookAt(Vec3::new(-20.0, 23.0, 1.0)),
        Step::Shot("surface"),
        Step::SwimTo(plan::BUOY + Vec3::new(2.3, 1.5, 1.4)),
        Step::LookAt(plan::BUOY + Vec3::new(0.0, 1.75, 0.35)),
        Step::Wait(0.5),
        Step::Shot("lifebuoy"),
        // The fish go by close to the middle.
        Step::SwimTo(plan::MIDDLE + Vec3::new(-3.4, 1.6, 1.6)),
        Step::LookAt(plan::MIDDLE + Vec3::new(-6.2, 4.0, -3.4)),
        Step::Wait(2.0),
        Step::Shot("shoal"),
        Step::SwimTo(Vec3::new(-10.6, 1.8, 3.4)),
        Step::WalkToItem(RING),
        Step::LookAtItem(RING),
        Step::Interact,
        Step::Wait(0.6),
        Step::SwimTo(hook - THROUGH[0] * 1.5),
        Step::LookAt(hook),
        Step::Wait(0.5),
        Step::Shot("hook"),
        Step::Interact,
        Step::SwimTo(aside),
        Step::LookAt(hook + Vec3::Y * 2.2),
        Step::Shot("lifts"),
        Step::Wait(1.6),
        Step::SwimTo(mouth - THROUGH[0] * 6.4 - Vec3::Y * 1.2),
        Step::LookAt(mouth),
        Step::Wait(1.0),
        Step::Shot("way-out"),
        Step::SwimTo(mouth - THROUGH[0] * 1.2),
        Step::SwimTo(mouth),
    ]
}

/// The later ones.
pub fn again(visit: &Visit) -> Vec<Step> {
    match visit.lit.unwrap_or(0) {
        0 => first(),
        1 => second(),
        2 => third(),
        _ => last(),
    }
}

/// Before the stair, `x` along it.
fn on(x: f32) -> Vec3 {
    Vec3::new(x, 0.0, plan::stair(0).0.z)
}

/// Stops time while the stair is whole: out of its reach until it lies still, and then in time with it.
pub(super) fn stops(shot: Option<Step>) -> Vec<Step> {
    let gap = plan::stair(LENT[0]).0;
    let mut steps = vec![
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.8)),
        Step::WalkTo(on(-10.0)),
        Step::LookAt(gap),
        Step::Wait(stair::PERIOD + 0.6),
        Step::WalkTo(on(-13.0)),
        Step::LookAt(gap),
    ];
    steps.extend(shot);
    steps.extend([Step::Wait(1.35), Step::Goggles, Step::Wait(1.2)]);
    steps
}

/// Hangs what is in one's hands into gap `n` of the stair.
pub(super) fn hangs(n: usize) -> [Step; 5] {
    let k = LENT[n];
    [
        Step::WalkTo(on(-16.5)),
        Step::WalkTo(plan::stair(k - 1).0),
        Step::LookAt(plan::stair(k).0),
        Step::Drop,
        Step::Wait(1.0),
    ]
}

/// The second: time is stopped while the steps are up, and the two lent ones are hung between them. One is
/// fetched while it stands still, and the other before.
fn second() -> Vec<Step> {
    let gap = LENT.map(|k| plan::stair(k).0);
    let [doorstep, footstool] = SLABS;
    let mut steps = vec![
        Step::Wait(8.4),
        Step::Shot("arrival"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 9.0),
        Step::Wait(4.2),
        Step::Shot("hall"),
        Step::LookAt(plan::MIDDLE + Vec3::new(1.0, 60.0, 2.0)),
        Step::Shot("overhead"),
        Step::LookAt(plan::stair(3).0),
        Step::Shot("pieces"),
        Step::WalkTo(Vec3::new(-9.4, 0.0, 8.2)),
        Step::LookAt(Vec3::new(-19.0, 1.9, 8.0)),
        Step::Shot("company"),
    ];
    steps.extend(stops(Some(Step::Shot("leaps"))));
    steps.extend([
        // Among what hangs in the air.
        Step::WalkTo(Vec3::new(-10.2, 0.0, 7.9)),
        Step::LookAt(Vec3::new(-19.0, 1.9, 7.7)),
        Step::Shot("stopped"),
        Step::WalkTo(Vec3::new(-14.6, 0.0, 8.0)),
        Step::LookAt(Vec3::new(-16.6, 1.7, 5.4)),
        Step::Shot("oranges"),
        Step::WalkTo(Vec3::new(-10.6, 0.0, 8.0)),
        Step::WalkTo(Vec3::new(-10.1, 0.0, 4.6)),
        Step::LookAt(super::stills::LICKS + Vec3::Y * 0.9),
        Step::Shot("scoop"),
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.8)),
        Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6)),
        Step::WalkTo(Vec3::new(-3.2, 0.0, 4.6)),
        Step::WalkToItem(doorstep),
        Step::LookAtItem(doorstep),
        Step::Shot("doorstep"),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6)),
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.8)),
    ]);
    steps.extend(hangs(0));
    steps.extend([
        Step::WalkTo(on(-16.5)),
        Step::WalkTo(gap[0].with_y(0.0) + Vec3::new(1.7, 0.0, 2.3)),
        Step::LookAt(gap[0]),
        Step::Shot("hangs"),
        Step::WalkTo(on(-16.5)),
        Step::Goggles,
        Step::Wait(1.2),
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.0)),
        Step::WalkTo(Vec3::new(-6.4, 0.0, 6.6)),
        Step::WalkToItem(footstool),
        Step::LookAtItem(footstool),
        Step::Interact,
        Step::Wait(1.2),
        Step::WalkTo(Vec3::new(-6.6, 0.0, 6.2)),
        Step::LookAt(plan::SHELTER + Vec3::new(0.27, 0.9, 1.0)),
        Step::Wait(1.0),
        Step::Shot("footstool"),
    ]);
    steps.extend(stops(None));
    steps.extend([
        // It has to be let go of and taken again: now nothing is down for it.
        Step::Drop,
        Step::Wait(1.0),
        Step::LookAtItem(footstool),
        Step::Interact,
        Step::Wait(0.5),
    ]);
    steps.extend(hangs(1));
    let mouth = plan::exits()[1];
    steps.extend([
        // Down again, to see it from the setts.
        Step::WalkTo(on(-16.0)),
        Step::WalkTo(Vec3::new(-15.0, 0.0, 11.2)),
        Step::LookAt(plan::stair(5).0 + Vec3::Y * 0.6),
        Step::Shot("whole"),
        Step::WalkTo(on(-16.2)),
        Step::WalkTo(plan::stair(3).0),
        Step::LookAt(mouth.mouth),
        Step::Shot("way-out"),
        Step::WalkTo(plan::stair(5).0),
        Step::WalkTo(plan::stair(8).0 + Vec3::X * 0.4),
        Step::WalkTo(mouth.trigger_center),
    ]);
    steps
}

/// The third: up the front of the tower, on foot.
fn third() -> Vec<Step> {
    let tower = plan::TOWER;
    let on = |x: f32, y: f32| tower + Vec3::new(x, y, 0.0);
    let pot = super::props::pot().position;
    let palm = super::people::PALMS[0];
    let holder = super::third::holder(0.0);
    vec![
        Step::Wait(2.4),
        Step::LookAt(tower + Vec3::Y * 5.0),
        Step::Wait(1.0),
        Step::Shot("tower-rises"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 12.0),
        Step::Wait(7.0),
        Step::Shot("hall"),
        Step::LookAt(tower + Vec3::Y * 8.0),
        Step::Shot("tower"),
        Step::WalkTo(palm.with_y(0.0) + Vec3::new(0.0, 0.0, -1.3)),
        Step::LookAt(palm),
        Step::Wait(1.0),
        Step::Shot("palm"),
        Step::Interact,
        Step::Wait(0.8),
        Step::Shot("clapped"),
        // Down is over there now.
        Step::WalkTo(Vec3::new(-9.8, 0.0, 9.4)),
        Step::LookAt(tower + Vec3::new(1.0, 3.4, 0.0)),
        Step::Goggles,
        Step::Wait(5.0),
        Step::Shot("that-way-down"),
        Step::Goggles,
        Step::Wait(1.0),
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
        Step::WalkTo(on(-0.2, 4.4)),
        Step::LookAt(on(0.15, 6.3)),
        Step::Shot("window"),
        Step::WalkTo(on(-0.5, 7.7)),
        Step::LookAt(pot),
        Step::Shot("plant"),
        Step::WalkTo(on(-0.35, 8.3)),
        Step::LookAtItem(POT),
        Step::Interact,
        Step::Wait(0.6),
        Step::LookAt(holder),
        Step::Shot("holder"),
        Step::WalkTo(on(1.15, 8.6)),
        Step::LookAt(holder),
        Step::Interact,
        Step::Wait(1.2),
        Step::LookAt(on(0.0, plan::HATCH + 0.2)),
        Step::Shot("opens"),
        Step::Wait(1.6),
        Step::WalkTo(on(-0.2, 7.9)),
        Step::LookAt(on(0.0, plan::HATCH)),
        Step::Shot("hatch"),
        Step::WalkTo(on(0.0, plan::HATCH)),
    ]
}

/// The last: the bell, the board and the hand, and what the clock says to each.
fn last() -> Vec<Step> {
    let clock = plan::CLOCK + Vec3::Y * super::clock::HEART;
    let palm = super::people::PALMS[1];
    let board = super::shelter::BOARD;
    vec![
        Step::Wait(3.8),
        Step::Shot("arrival"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 13.0),
        Step::Wait(1.6),
        Step::Shot("grows"),
        Step::Wait(8.0),
        Step::LookAt(clock),
        Step::Wait(1.4),
        Step::Shot("clock-rises"),
        Step::LookAt(plan::MIDDLE + Vec3::Y * 13.0),
        Step::Wait(2.4),
        Step::Shot("hall"),
        Step::WalkTo(Vec3::new(-3.2, 0.0, 3.4)),
        Step::LookAt(arch(1) + Vec3::Y * 8.0),
        Step::Shot("from-the-tram"),
        Step::LookAt(clock + Vec3::Y * 0.4),
        Step::Shot("clock-from-the-tram"),
        // The first night, as somebody saw it who got off the tram.
        Step::LookAt(Vec3::new(-24.0, 5.0, 3.4)),
        Step::Goggles,
        Step::Wait(3.0),
        Step::Shot("first-night"),
        Step::Goggles,
        Step::Wait(1.2),
        Step::WalkTo(Vec3::new(-2.0, 0.0, 4.6)),
        Step::LookAt(plan::CORD),
        Step::Shot("cord"),
        Step::Interact,
        Step::Wait(1.4),
        Step::WalkTo(Vec3::new(-10.2, 0.0, 4.6)),
        Step::LookAt(clock),
        Step::Wait(2.0),
        Step::Shot("first-third"),
        // The ball, and something to throw it at.
        Step::WalkTo(Vec3::new(-10.6, 0.0, 7.0)),
        Step::WalkToItem(BALL),
        Step::LookAtItem(BALL),
        Step::Interact,
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(-9.4, 0.0, 9.0)),
        Step::WalkTo(Vec3::new(-7.4, 0.0, 3.8)),
        Step::LookAt(board + Vec3::Y * 0.30),
        Step::Shot("board"),
        Step::Throw,
        Step::Wait(1.0),
        Step::Shot("raves"),
        Step::WalkTo(Vec3::new(-11.0, 0.0, 2.6)),
        Step::LookAt(clock),
        Step::Wait(3.0),
        Step::Shot("clock"),
        Step::WalkTo(Vec3::new(-14.0, 0.0, 9.0)),
        Step::LookAt(plan::MIDDLE + Vec3::new(-0.3, 30.0, -2.6)),
        Step::Shot("overhead"),
        Step::WalkTo(palm.with_y(0.0) + Vec3::new(0.5, 0.0, -1.3)),
        Step::LookAt(palm),
        Step::Wait(0.6),
        Step::Shot("palm"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(-14.5, 0.0, 12.2)),
        Step::WalkTo(Vec3::new(-12.6, 0.0, 9.0)),
        Step::LookAt(clock),
        Step::Shot("last-third"),
        Step::Wait(1.0),
        Step::WalkTo(Vec3::new(-13.0, 0.0, 3.0)),
        Step::LookAt(clock),
        Step::Wait(0.6),
        Step::Shot("way-out"),
        Step::WalkTo(plan::CLOCK + Vec3::Z * 1.6),
        Step::WalkTo(plan::exits()[3].trigger_center),
    ]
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
