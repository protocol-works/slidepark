//! The walk through the loft for the scripted playthrough, and its still cameras.

use relic::prelude::*;

use super::booth::reel_at;
use super::fittings::{CORD, HOOK_AT};
use super::loose::{CAN, GLOBE, JUG, WHEEL, homes};
use super::projector::SPINDLE;
use super::scale::inside;
use super::sides::SKYLIGHT;
use super::state::{MOUTH, POURS_AT, WHEEL_AT};
use crate::script::Step;
use crate::zone::Shot;

/// Where to stand to reach over the model and see the set behind it.
const FRONT: Vec3 = Vec3::new(-0.05, 0.0, 1.14);
/// Round the table to the window.
const ROUND: [Vec3; 3] = [
    Vec3::new(-2.25, 0.0, 1.0),
    Vec3::new(-2.25, 0.0, -1.5),
    Vec3::new(-0.6, 0.0, -1.95),
];

/// Where the window has nothing before it but the set.
const AT_WINDOW: Vec3 = Vec3::new(0.0, 0.0, -2.3);

/// From the arrival to the open mouth, and back to where one arrives.
pub fn solve() -> Vec<Step> {
    let homes = homes();
    let ball = homes[super::loose::BALL].position;
    // Beside the wheel, so that one looks past it at what the table does.
    let at_wheel = Vec3::new(WHEEL_AT.x + 0.34, 0.0, 1.66);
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
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.2)),
        Step::WalkTo(Vec3::new(-2.0, 0.0, 2.35)),
        Step::LookAt(ball),
        Step::Interact,
        Step::Wait(0.5),
        Step::Goggles,
    ];
    // At the window one sees who else has a ball.
    steps.extend(ROUND.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(AT_WINDOW),
        Step::LookAt(Vec3::new(-0.7, 2.3, -8.0)),
        Step::Wait(0.9),
        Step::Shot("somebody"),
        Step::WalkTo(ROUND[2]),
        Step::WalkTo(ROUND[1]),
        Step::WalkTo(ROUND[0]),
        Step::WalkTo(FRONT + Vec3::Z * 0.45),
        Step::WalkTo(FRONT),
        Step::LookAt(Vec3::new(-0.45, 1.15, -2.5)),
        Step::Wait(0.6),
        Step::Shot("ball-over"),
        Step::Film {
            name: "drop",
            frames: 10,
            every: 0.2,
        },
        Step::Drop,
        Step::Wait(2.4),
        Step::Shot("ball-outside"),
        Step::WalkTo(FRONT + Vec3::Z * 0.45),
        Step::WalkTo(at_wheel + Vec3::Z * 0.35),
        Step::WalkTo(at_wheel),
        Step::LookAt(WHEEL_AT.lerp(Vec3::new(1.0, 0.8, 0.2), 0.45)),
        Step::Wait(0.3),
        Step::Shot("handwheel"),
        Step::LookAt(WHEEL_AT),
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
    ]);
    steps.extend(ROUND.map(Step::WalkTo));
    steps.extend([
        Step::LookAt(Vec3::new(3.5, 1.4, -5.0)),
        Step::Film {
            name: "tram",
            frames: 8,
            every: 0.9,
        },
        Step::Wait(0.35),
        Step::Shot("tram-comes"),
        Step::Wait(9.0),
        Step::LookAt(homes[CAN].position.lerp(homes[WHEEL].position, 0.5)),
        Step::Wait(0.6),
        Step::Shot("tram-there"),
        Step::LookAt(homes[WHEEL].position),
        Step::Interact,
        Step::Wait(0.6),
        // Round to the front: the reel on the tiny cinema to the left, the wheel in the hand to the
        // right, and the one turns with the other.
        Step::WalkTo(Vec3::new(2.45, 0.0, -1.7)),
        Step::WalkTo(Vec3::new(2.45, 0.0, 1.5)),
        // Within the light of the projector, which does not lie across what one sees.
        Step::LookAt(Vec3::new(1.85, 0.45, -0.7)),
        Step::Wait(0.5),
        Step::Shot("in-the-light"),
        Step::WalkTo(FRONT + Vec3::new(-0.05, 0.0, 0.12)),
        Step::LookAt(reel_at() + Vec3::new(0.16, -0.04, 0.0)),
        Step::Wait(1.6),
        Step::Shot("wheel-like-reel"),
        Step::LookAt(reel_at()),
        Step::Wait(0.3),
        Step::Interact,
        Step::Film {
            name: "reel-covered",
            frames: 9,
            every: 0.13,
        },
        Step::Wait(1.2),
        Step::LookAt(Vec3::new(-0.75, 1.35, -2.5)),
        Step::Wait(0.8),
        Step::Shot("reel-in-hand"),
        // The picture of a way out stands still until its projector has the reel.
        Step::WalkTo(Vec3::new(-0.6, 0.0, 2.3)),
        Step::LookAt(Vec3::new(2.7, 1.1, 1.0)),
        Step::Wait(0.5),
        Step::Shot("projector"),
        Step::WalkTo(Vec3::new(0.9, 0.0, 2.35)),
        Step::LookAt(SPINDLE - Vec3::Y * 0.08),
        Step::Wait(0.3),
        Step::Film {
            name: "thread",
            frames: 12,
            every: 0.45,
        },
        Step::Interact,
        // The film begins with numbers, on the wall.
        Step::Wait(0.5),
        Step::LookAt(Vec3::new(2.75, 1.15, 0.6)),
        Step::Wait(0.7),
        Step::Shot("film-begins"),
        Step::Wait(3.2),
        Step::Shot("picture-runs"),
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.1)),
        Step::WalkTo(Vec3::new(2.45, 0.0, 1.5)),
        Step::WalkTo(Vec3::new(2.45, 0.0, -1.7)),
        Step::WalkTo(Vec3::new(0.35, 0.0, -2.1)),
        Step::LookAt(homes[CAN].position),
        Step::Interact,
        Step::Wait(0.5),
        Step::Shot("can"),
        Step::WalkTo(Vec3::new(-0.1, 0.0, -1.7)),
        // A drop falls off the rim, and a flower opens where it fell.
        Step::WalkTo(Vec3::new(-0.45, 0.0, -1.75)),
        Step::LookAt(Vec3::new(-0.60, 1.50, -0.7)),
        Step::Wait(1.6),
        Step::LookAt(Vec3::new(-0.30, 1.46, -0.7)),
        Step::Wait(2.7),
        Step::Shot("drops"),
        Step::WalkTo(Vec3::new(-0.1, 0.0, -1.7)),
        Step::LookAt(POURS_AT + Vec3::Y * 0.35),
        Step::Wait(0.3),
        Step::Film {
            name: "pour",
            frames: 12,
            every: 0.6,
        },
        Step::Interact,
        Step::Wait(1.3),
        Step::Shot("pour"),
        Step::LookAt(Vec3::new(-7.0, 5.6, -13.0)),
        Step::Wait(0.7),
        Step::Shot("pour-outside"),
        Step::WalkTo(Vec3::new(-0.8, 0.0, -2.1)),
        Step::LookAt(Vec3::new(-8.0, 1.5, -24.0)),
        Step::Wait(1.4),
        Step::Shot("bloom"),
        Step::LookAt(Vec3::new(-3.6, 2.7, -4.0)),
        Step::Wait(3.0),
        Step::Shot("curtain-clouds"),
        Step::WalkTo(ROUND[1]),
        Step::WalkTo(ROUND[0]),
        Step::WalkTo(Vec3::new(-1.5, 0.0, 2.3)),
        Step::LookAt(Vec3::new(1.2, 0.9, -0.9)),
        Step::Wait(0.6),
        Step::Shot("all-in-colour"),
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.1)),
        Step::WalkTo(Vec3::new(2.6, 0.0, 1.0)),
        Step::LookAt(Vec3::new(1.9, 0.4, -0.7)),
        Step::Wait(0.4),
        Step::Shot("hill-of-boards"),
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.1)),
    ]);
    steps.extend(play());
    steps.extend([
        Step::WalkTo(Vec3::new(1.2, 0.0, 2.2)),
        Step::WalkTo(Vec3::new(2.1, 0.0, 1.6)),
        Step::LookAt(Vec3::new(-1.0, 1.4, -1.35)),
    ]);
    steps
}

/// The side scenes.
fn play() -> Vec<Step> {
    let pours = Vec3::new(-0.45, 0.0, 1.35);
    let hook = HOOK_AT + Vec3::new(-0.1, -0.3, 0.05);
    let bench = Vec3::new(2.35, 0.0, 2.45);
    let mut steps = vec![
        // The tiny roof: tap it, and something taps on ours.
        Step::WalkTo(Vec3::new(0.65, 0.0, 2.1)),
        Step::WalkTo(Vec3::new(0.62, 0.0, 1.6)),
        Step::LookAt(inside(Vec3::new(1.0, 2.2, 1.0))),
        Step::Wait(0.3),
        Step::Shot("tiny-loft"),
        Step::LookAt(inside(SKYLIGHT)),
        Step::Interact,
        Step::WalkTo(Vec3::new(-0.1, 0.0, 2.6)),
        Step::LookAt(Vec3::new(0.4, 0.7, 0.2)),
        Step::Wait(0.5),
        Step::Shot("hand-shadow"),
        Step::Wait(2.8),
        Step::WalkTo(Vec3::new(0.62, 0.0, 1.6)),
        Step::LookAt(inside(SKYLIGHT)),
        Step::Interact,
        Step::LookAt(SKYLIGHT + Vec3::Y * 0.3),
        Step::Film {
            name: "tap",
            frames: 9,
            every: 0.32,
        },
        Step::Wait(1.7),
        Step::Shot("tap"),
        Step::Wait(2.6),
        // One cord, two lamps.
        Step::WalkTo(pours),
        Step::LookAt(CORD),
        Step::Interact,
        Step::Wait(1.0),
        Step::LookAt(Vec3::new(-0.3, 1.2, -2.0)),
        Step::Shot("lamps-out"),
        Step::LookAt(CORD),
        Step::Interact,
        Step::Wait(0.8),
        // The jug.
        Step::WalkTo(Vec3::new(0.4, 0.0, 2.3)),
        Step::WalkTo(bench),
        Step::LookAtItem(JUG),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(0.4, 0.0, 2.3)),
        Step::WalkTo(pours),
        Step::LookAt(hook),
        Step::Interact,
        Step::Wait(6.0),
        Step::LookAt(Vec3::new(0.35, 1.0, 0.0)),
        Step::Wait(0.4),
        Step::Shot("flood"),
        Step::Film {
            name: "boats",
            frames: 8,
            every: 0.7,
        },
        Step::Wait(4.0),
        Step::LookAt(HOOK_AT),
        Step::Interact,
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(0.4, 0.0, 2.3)),
        Step::Drop,
        // The snow globe.
        Step::WalkTo(bench),
        Step::LookAtItem(GLOBE),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(0.4, 0.0, 2.3)),
        Step::WalkTo(Vec3::new(-1.0, 0.0, 1.35)),
    ];
    for k in 0..8 {
        let side = if k % 2 == 0 { 0.7 } else { -0.7 };
        steps.push(Step::LookAt(Vec3::new(-1.2 + side, 1.3, -0.5)));
    }
    steps.extend([
        Step::LookAt(Vec3::new(-1.1, 1.05, -0.9)),
        Step::Wait(2.5),
        Step::Shot("snow"),
        Step::Drop,
        Step::Wait(0.5),
    ]);
    steps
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
            "stage",
            Vec3::new(1.5, 1.62, -1.95),
            Vec3::new(6.0, 0.2, -16.0),
        )
        .with_fov(70.0),
        Shot::new(
            "skies",
            Vec3::new(2.95, 1.65, -1.9),
            Vec3::new(1.75, 0.45, -0.1),
        )
        .with_fov(64.0),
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
