//! The three valves, their pointers, and the sluice they let go, whose wheel is somewhere else.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

use relic::prelude::*;

use super::keepsakes::{self, HOOK};
use super::plumbing::{self, SLUICE, VALVE_V, VALVES, WHEEL_N};
use super::puzzle::{FITTED, OPENED};
use super::{Mats, loose};
use crate::interact::kit::Parts;
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Nature, Pose3, Socket, Toy, Trigger,
};
use crate::interact::things::Stuff;
use crate::interact::wheel::Wheel;

/// The states the valves are left in.
const LEFT_AT: [u8; 3] = [0, 3, 2];

/// Times the sluice's wheel goes round until it is open, anticlockwise as one stands before it, and
/// the radius of its rim.
const TURNS: f32 = 3.0;
const RIM: f32 = 0.185;
/// The teeth of its pawl in a whole turn.
const TEETH: u8 = 10;

/// A hand wheel of `radius` in the plane across `+Z`: rim, spokes and hub.
fn wheel(radius: f32, rim: f32, spokes: u32, grips: bool) -> Parts {
    let mut parts = Parts::new();
    parts.ring(Vec3::ZERO, Vec3::Z, radius, rim);
    // A rim with finger grips.
    for k in 0..if grips { spokes * 3 } else { 0 } {
        let a = (k as f32 + 0.5) / (spokes * 3) as f32 * TAU;
        parts.egg(
            Vec3::new(rim * 1.25, rim * 1.6, rim * 1.12),
            Vec3::new(a.cos(), a.sin(), 0.0) * radius,
            Quat::from_rotation_z(a),
        );
    }
    for k in 0..spokes {
        let a = k as f32 / spokes as f32 * TAU + FRAC_PI_2;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        parts.cone(
            d * (radius * 0.16) - Vec3::Z * 0.004,
            d * radius,
            rim * 0.95,
            rim * 0.7,
            10,
        );
    }
    parts.turned(
        &[
            (0.0, -radius * 0.14),
            (radius * 0.17, -radius * 0.14),
            (radius * 0.2, 0.0),
            (radius * 0.16, radius * 0.1),
            (0.0, radius * 0.1),
        ],
        24,
        Vec3::ZERO,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    parts
}

/// Adds the valves' wheels with their pointers, and the lamp of the sluice.
pub(super) fn build(scene: &mut Scene, mats: &Mats, stuff: &Stuff, game: &mut Gameplay) {
    let wall = plumbing::valve_wall();
    let turn = wall.rotation();
    for (u, start) in VALVES.into_iter().zip(LEFT_AT) {
        let at = Pose3::new(wall.at(u, VALVE_V, WHEEL_N), turn);
        let mut parts = vec![wheel(0.064, 0.0080, 4, false).spawn(
            scene,
            stuff.paint(0x1f4f46),
            "valve-wheel",
            at,
        )];
        // The pointer lies close over the dial, turns with the wheel and ends short of the numbers.
        let mut hand = Parts::new();
        let back = plumbing::DIAL_N - WHEEL_N + 0.013;
        hand.block(
            Vec3::new(0.012, 0.066, 0.004),
            0.0015,
            Vec3::new(0.0, 0.051, back),
            Quat::IDENTITY,
        )
        .cone(
            Vec3::new(0.0, 0.082, back),
            Vec3::new(0.0, 0.102, back),
            0.011,
            0.0008,
            12,
        )
        .rod(Vec3::new(0.0, 0.0, back - 0.02), Vec3::ZERO, 0.011, 14);
        parts.push(hand.spawn(scene, stuff.paint(0xb03326), "valve-hand", at));
        let toy = game.toys.len();
        for node in &parts {
            game.effects.push(Effect::new(
                Trigger::Used(toy),
                0.0,
                EffectKind::Dial {
                    toy,
                    node: *node,
                    base: turn,
                    axis: wall.n,
                    angle: -FRAC_PI_3,
                },
            ));
        }
        game.toys.push(Toy {
            name: "valve",
            verb: "Turn",
            focus: at.position,
            radius: 0.19,
            parts,
            states: 6,
            start,
            wheel: Some(Wheel {
                travel: -FRAC_PI_3,
                teeth: 0,
            }),
        });
    }

    let (u, v, _) = SLUICE;
    // A lamp over it, green once the valves are right.
    let lamp = wall.at(u, v + 0.34, 0.02);
    let out = turn * Quat::from_rotation_x(FRAC_PI_2);
    let mut case = Parts::new();
    case.turned(
        &[
            (0.04, -0.02),
            (0.04, 0.012),
            (0.034, 0.018),
            (0.028, 0.018),
            (0.028, 0.01),
            (0.0, 0.01),
        ],
        28,
        lamp,
        out,
    );
    case.spawn(
        scene,
        mats.steel,
        "lamp-case",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    let mut lens = Parts::new();
    lens.egg(Vec3::new(0.026, 0.013, 0.026), Vec3::ZERO, Quat::IDENTITY);
    let glass = stuff.plastic(0x1e5238);
    let lens = lens.spawn(
        scene,
        glass,
        "lamp-lens",
        Pose3::new(lamp + wall.n * 0.012, out),
    );
    game.effects.push(Effect::new(
        Trigger::Step(0),
        0.35,
        EffectKind::Glow {
            node: lens,
            from: 0.0,
            to: 9.0,
        },
    ));
}

/// Adds the wheel of the sluice, which hangs in the plant room, the spindle it goes on, and the
/// winding of it. The wheel is of beech, with an iron hub: it floats, wherever somebody throws it.
pub(super) fn sluice(scene: &mut Scene, stuff: &Stuff, game: &mut Gameplay) {
    let (u, v, n) = HOOK;
    let hook = keepsakes::hook_wall();
    let home = Pose3::new(hook.at(u, v, n), hook.rotation());
    let (u, v, n) = SLUICE;
    let wall = plumbing::valve_wall();
    let seat = Pose3::new(wall.at(u, v, n), wall.rotation());
    let wheel =
        wheel(RIM, 0.0135, 5, true).spawn(scene, stuff.paint(0xa83226), "sluice-wheel", home);
    debug_assert_eq!(game.items.len(), loose::WHEEL);
    game.items.push(Item {
        name: "wheel of the sluice",
        parts: vec![wheel],
        half: Vec3::new(RIM + 0.012, RIM + 0.012, 0.024),
        home,
        mass: 1.4,
        hold: Quat::from_rotation_x(-0.35) * Quat::from_rotation_y(0.5),
        nature: Nature::PLAIN.with_density(0.62).with_bounce(0.2),
    });
    game.sockets.push(Socket {
        name: "sluice",
        verb: "Fit the wheel on",
        accepts: &[loose::WHEEL],
        rest: seat,
        focus: seat.position,
        radius: 0.26,
        step: FITTED,
        missing: "The spindle is bare. Its wheel is missing",
        solid: None,
    });
    let fixture = game.fixtures.len();
    game.fixtures.push(Fixture {
        name: "sluice",
        verb: "Open",
        focus: seat.position,
        radius: 0.26,
        step: OPENED,
        hold: 5.0,
        parts: vec![wheel],
        wheel: Some(Wheel::pawled(TURNS * TAU, TEETH)),
    });
    game.effects.push(Effect::new(
        Trigger::Holding(fixture),
        0.0,
        EffectKind::TurnItem {
            item: loose::WHEEL,
            axis: wall.n,
            angle: TURNS * TAU,
        },
    ));
}
