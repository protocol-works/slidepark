//! The walk through the loft for the scripted playthrough, and its still cameras.

use relic::prelude::*;

use super::buildings::reel_at;
use super::fittings::CORD;
use super::loose::{CAN, JUG, WHEEL, homes};
use super::scale::inside;
use super::sides::SKYLIGHT;
use super::state::{MOUTH, POURS_AT, WHEEL_AT};
use crate::script::Step;
use crate::zone::Shot;

/// Where to stand to reach over the left half of the model.
const LEFT: Vec3 = Vec3::new(-1.12, 0.0, 1.12);
/// Round the table to the window.
const ROUND: [Vec3; 3] = [
    Vec3::new(-2.25, 0.0, 1.0),
    Vec3::new(-2.25, 0.0, -1.5),
    Vec3::new(-0.6, 0.0, -1.95),
];

/// From the arrival to the open mouth, and back to where one arrives.
pub fn solve() -> Vec<Step> {
    let homes = homes();
    let ball = homes[super::loose::BALL].position;
    let at_wheel = Vec3::new(WHEEL_AT.x, 0.0, 1.72);
    let set = Vec3::new(-0.6, 2.4, -12.0);
    let mut steps = vec![
        Step::Wait(0.4),
        Step::Shot("today"),
        Step::Goggles,
        Step::Wait(1.2),
        Step::Shot("film-arrival"),
        Step::Goggles,
        Step::Wait(0.6),
        // The ball comes along into the film, and brings its weight.
        Step::WalkTo(Vec3::new(-2.0, 0.0, 2.35)),
        Step::LookAt(ball),
        Step::Interact,
        Step::Wait(0.5),
        Step::Goggles,
        Step::WalkTo(LEFT + Vec3::new(-0.45, 0.0, 0.35)),
        Step::WalkTo(LEFT),
        Step::LookAt(Vec3::new(-0.55, 1.05, 0.1)),
        Step::Wait(0.6),
        Step::Shot("ball-over"),
        Step::Film {
            name: "drop",
            frames: 8,
            every: 0.22,
        },
        Step::Drop,
        Step::Wait(1.9),
        Step::LookAt(set),
        Step::Shot("ball-outside"),
        Step::WalkTo(at_wheel + Vec3::Z * 0.35),
        Step::WalkTo(at_wheel),
        Step::LookAt(WHEEL_AT),
        Step::Wait(0.3),
        Step::Shot("handwheel"),
        Step::Film {
            name: "tilt",
            frames: 12,
            every: 0.5,
        },
        // Half a turn has the right end down.
        Step::Wind {
            turns: 0.5,
            seconds: 1.6,
        },
        Step::Wait(3.8),
        Step::Shot("tree-rolls"),
        Step::LookAt(set),
        Step::Wait(1.2),
        Step::Shot("tram-climbs"),
        Step::Film {
            name: "tram",
            frames: 8,
            every: 0.9,
        },
    ];
    steps.extend(ROUND.map(Step::WalkTo));
    steps.extend([
        Step::LookAt(Vec3::new(3.5, 1.4, -5.0)),
        Step::Wait(3.5),
        Step::Shot("tram-comes"),
        Step::Wait(6.0),
        Step::LookAt(homes[CAN].position.lerp(homes[WHEEL].position, 0.5)),
        Step::Wait(0.6),
        Step::Shot("tram-there"),
        Step::LookAt(Vec3::new(0.2, 1.36, -2.9)),
        Step::Interact,
        Step::Wait(0.6),
        Step::LookAt(reel_at()),
        Step::Wait(0.4),
        Step::Shot("wheel-like-reel"),
        Step::Interact,
        Step::Wait(0.8),
        Step::Shot("reel-in-hand"),
        Step::Drop,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(0.35, 0.0, -2.1)),
        Step::LookAt(homes[CAN].position),
        Step::Interact,
        Step::Wait(0.5),
        Step::Shot("can"),
        Step::WalkTo(Vec3::new(-0.1, 0.0, -1.7)),
        Step::LookAt(POURS_AT + Vec3::Y * 0.35),
        Step::Wait(0.3),
        Step::Film {
            name: "pour",
            frames: 12,
            every: 0.6,
        },
        Step::Interact,
        Step::Wait(2.0),
        Step::Shot("pour"),
        Step::WalkTo(Vec3::new(-0.8, 0.0, -2.1)),
        Step::LookAt(Vec3::new(-8.0, 1.5, -24.0)),
        Step::Wait(1.4),
        Step::Shot("bloom"),
        Step::WalkTo(ROUND[1]),
        Step::WalkTo(ROUND[0]),
        Step::WalkTo(Vec3::new(-1.5, 0.0, 2.3)),
        Step::LookAt(Vec3::new(1.2, 0.9, -0.9)),
        Step::Wait(0.6),
        Step::Shot("all-in-colour"),
    ]);
    steps.extend(play());
    steps.extend([
        Step::WalkTo(Vec3::new(-1.5, 0.0, 2.35)),
        Step::LookAt(Vec3::new(-0.2, 1.4, -1.0)),
    ]);
    steps
}

/// The side scenes.
fn play() -> Vec<Step> {
    let homes = homes();
    let roof = inside(SKYLIGHT);
    vec![
        Step::WalkTo(Vec3::new(1.0, 0.0, 2.1)),
        Step::WalkTo(Vec3::new(0.95, 0.0, 1.55)),
        Step::LookAt(roof),
        Step::Interact,
        Step::Wait(0.35),
        Step::LookAt(SKYLIGHT + Vec3::Y * 0.3),
        Step::Shot("tap"),
        Step::Wait(1.6),
        Step::LookAt(CORD),
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(2.5, 0.0, 1.65)),
        Step::LookAt(homes[JUG].position),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(1.2, 0.0, 1.3)),
    ]
}

/// The way out.
pub fn script(exit: Vec3) -> Vec<Step> {
    vec![
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.1)),
        Step::WalkTo(Vec3::new(2.35, 0.0, 1.1)),
        Step::WalkTo(Vec3::new(2.4, 0.0, MOUTH.z)),
        Step::WalkTo(exit),
    ]
}

/// The still cameras.
pub fn shots() -> Vec<Shot> {
    vec![
        Shot::new(
            "room",
            Vec3::new(-1.9, 1.7, 2.9),
            Vec3::new(0.0, 1.35, -2.0),
        )
        .with_fov(70.0),
        Shot::new(
            "model",
            Vec3::new(-0.7, 1.6, 1.2),
            Vec3::new(-0.1, 0.8, -0.3),
        )
        .with_fov(66.0),
        Shot::new(
            "window",
            Vec3::new(-0.6, 1.62, -1.95),
            Vec3::new(-5.0, 1.2, -20.0),
        )
        .with_fov(70.0),
        Shot::new(
            "set",
            Vec3::new(3.0, 14.0, 6.0),
            Vec3::new(-8.0, 0.0, -20.0),
        )
        .with_fov(60.0),
        Shot::new(
            "tiny-loft",
            Vec3::new(0.35, 1.35, 1.65),
            Vec3::new(0.33, 0.93, 0.92),
        )
        .with_fov(40.0),
        Shot::new(
            "way-out",
            Vec3::new(-0.2, 1.65, 1.6),
            Vec3::new(2.9, 0.8, -0.3),
        )
        .with_fov(66.0),
    ]
}
