//! The observatory's puzzle: the slide's water valve has lost its handwheel. Find the wheel
//! by the chart crate, fit it on the valve beside the slide mouth and turn it: the water
//! runs and the barrier lifts.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::{MOUTH_HEIGHT, Mats, SLIDE_ANGLE, dir, wall_point};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Pose3, Socket, TitleSpot, Trigger,
};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::{Collider, Pose};

/// Radius of the handwheel's rim.
const WHEEL: f32 = 0.15;

/// The handwheel, modelled about its axis (`Z`).
fn handwheel() -> Parts {
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, WHEEL, 0.017);
    for k in 0..4 {
        let a = k as f32 / 4.0 * TAU + 0.4;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        wheel.rod(out * 0.03, out * WHEEL, 0.011, 8);
    }
    wheel.rod(Vec3::Z * -0.028, Vec3::Z * 0.028, 0.034, 12);
    wheel
}

/// The plan for the observatory's interactive things, built once its light is baked.
/// `telescope` is the pivot of the telescope, `spawn` and `spawn_look` where the game starts.
pub fn plan(mats: Mats, telescope: Vec3, spawn: Pose, spawn_look: Vec3) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| build(scene, mats, telescope, spawn, spawn_look))
}

fn build(
    scene: &mut Scene,
    mats: Mats,
    telescope: Vec3,
    spawn: Pose,
    spawn_look: Vec3,
) -> Gameplay {
    let outward = dir(SLIDE_ANGLE);
    let inward = -outward;
    let tangent = dir(SLIDE_ANGLE + FRAC_PI_2);
    let mouth = wall_point(SLIDE_ANGLE, 4.42, MOUTH_HEIGHT);
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let wheel_red = mats
        .rust
        .with_color_hex(0xb84634)
        .with_roughness(0.68)
        .with_metallic(0.2);
    let red = mats
        .rust
        .with_color_hex(0x8c3c2e)
        .with_roughness(0.76)
        .with_metallic(0.15);
    let cream = mats
        .rust
        .with_color_hex(0xa09684)
        .with_roughness(0.84)
        .with_metallic(0.05);

    // --- The valve: a riser from the floor into the wall, right of the slide mouth. --------
    let foot = outward * 4.3 + tangent * 1.85;
    let body = foot + Vec3::Y * 0.98;
    let mut pipe = Parts::new();
    pipe.rod(foot, body + Vec3::Y * 0.02, 0.045, 14)
        .rod(body, body + outward * 0.75, 0.045, 14)
        .rod(foot, foot + Vec3::Y * 0.03, 0.085, 14)
        .rod(body + outward * 0.1, body + outward * 0.13, 0.08, 14);
    pipe.spawn(scene, mats.rust, "valve-pipe", origin);
    let mut valve = Parts::new();
    valve
        .cuboid(
            Vec3::new(0.15, 0.17, 0.15),
            body,
            Quat::from_rotation_arc(Vec3::Z, inward),
        )
        .rod(body, body + inward * 0.13, 0.05, 12)
        .rod(body + Vec3::Y * 0.08, body + Vec3::Y * 0.13, 0.04, 10);
    valve.spawn(scene, mats.iron, "valve-body", origin);
    let mut spindle = Parts::new();
    spindle.rod(body, body + inward * 0.24, 0.016, 8);
    spindle.spawn(scene, mats.steel, "valve-spindle", origin);

    // --- The handwheel, lying on the flags by the chart crate. ---------------------------
    let seat = Pose3::new(
        body + inward * 0.2,
        Quat::from_rotation_arc(Vec3::Z, inward),
    );
    let home = Pose3::new(
        Vec3::new(1.25, 0.031, 2.95),
        Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-FRAC_PI_2),
    );
    let wheel = handwheel().spawn(scene, wheel_red, "handwheel", home);

    // --- The barrier across the mouth: a counterweighted boom on a yoke post. --------------
    let post = outward * 3.95 - tangent * 1.25;
    let pivot = post + Vec3::Y * 1.02;
    let mut stand = Parts::new();
    stand
        .rod(post, pivot + Vec3::Y * 0.08, 0.04, 12)
        .rod(post, post + Vec3::Y * 0.02, 0.11, 12)
        .rod(pivot - outward * 0.07, pivot + outward * 0.07, 0.03, 10)
        // U-yoke cheeks framing the boom pivot.
        .cuboid(
            Vec3::new(0.02, 0.14, 0.1),
            pivot + outward * 0.042,
            Quat::from_rotation_y(-SLIDE_ANGLE),
        )
        .cuboid(
            Vec3::new(0.02, 0.14, 0.1),
            pivot - outward * 0.042,
            Quat::from_rotation_y(-SLIDE_ANGLE),
        );
    let rest = outward * 3.95 + tangent * 1.3;
    stand
        .rod(rest, rest + Vec3::Y * 0.96, 0.03, 10)
        .rod(rest, rest + Vec3::Y * 0.02, 0.09, 12)
        // U-cradle fork that catches the far end of the boom when lowered.
        .cuboid(
            Vec3::new(0.11, 0.022, 0.07),
            rest + Vec3::Y * 0.97,
            Quat::from_rotation_y(-SLIDE_ANGLE),
        )
        .cuboid(
            Vec3::new(0.02, 0.09, 0.07),
            rest + Vec3::Y * 1.02 + outward * 0.045,
            Quat::from_rotation_y(-SLIDE_ANGLE),
        )
        .cuboid(
            Vec3::new(0.02, 0.09, 0.07),
            rest + Vec3::Y * 1.02 - outward * 0.045,
            Quat::from_rotation_y(-SLIDE_ANGLE),
        );
    stand.spawn(scene, mats.iron, "barrier-post", origin);
    let along = Quat::from_rotation_arc(Vec3::X, tangent);
    let boom_pose = Pose3::new(pivot, along);
    let (mut stripes, mut gaps, mut weight) = (Parts::new(), Parts::new(), Parts::new());
    const BOOM: f32 = 2.6;
    const BANDS: usize = 8;
    for k in 0..BANDS {
        let length = BOOM / BANDS as f32;
        let centre = Vec3::X * (length * (k as f32 + 0.5) - 0.05);
        let target = if k % 2 == 0 { &mut stripes } else { &mut gaps };
        target.cuboid(Vec3::new(length, 0.07, 0.05), centre, Quat::IDENTITY);
    }
    // Cast-iron counterweight tail behind the pivot so the boom balances physically.
    weight
        .cuboid(Vec3::new(0.42, 0.072, 0.054), Vec3::X * -0.22, Quat::IDENTITY)
        .rod(Vec3::new(-0.46, 0.0, 0.0), Vec3::new(-0.34, 0.0, 0.0), 0.072, 12);
    let boom = [
        stripes.spawn(scene, red, "barrier-boom", boom_pose),
        gaps.spawn(scene, cream, "barrier-boom", boom_pose),
        weight.spawn(scene, mats.iron, "barrier-weight", boom_pose),
    ];

    let mut effects = vec![Effect::new(
        Trigger::Holding(0),
        0.0,
        EffectKind::TurnItem {
            item: 0,
            axis: inward,
            angle: -2.25 * TAU,
        },
    )];
    for node in boom {
        // About the slide's axis, the far end of the boom goes up.
        effects.push(
            Effect::new(
                Trigger::Solved,
                1.6,
                EffectKind::Turn {
                    node,
                    base: along,
                    axis: outward,
                    angle: -1.36,
                },
            )
            .after(0.5),
        );
    }
    // The zone's own water in the tube and over its lip: dry until the valve is open, then
    // the water film surges out and the trickle drops over the lip.
    for node in kit::find(scene, "tube-water") {
        effects.push(Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node)).after(0.2));
        effects.push(
            Effect::new(
                Trigger::Solved,
                0.65,
                EffectKind::Scale {
                    node,
                    from: Vec3::new(1.0, 0.05, 1.0),
                    to: Vec3::ONE,
                },
            )
            .after(0.2),
        );
    }
    for node in kit::find(scene, "trickle") {
        effects.push(Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node)).after(0.55));
        effects.push(
            Effect::new(
                Trigger::Solved,
                0.45,
                EffectKind::Scale {
                    node,
                    from: Vec3::new(1.0, 0.05, 1.0),
                    to: Vec3::ONE,
                },
            )
            .after(0.55),
        );
    }

    // --- A few loose things to carry about for the fun of it. -----------------------------
    let mut items = vec![Item {
        name: "handwheel",
        parts: vec![wheel],
        half: Vec3::new(WHEEL + 0.017, WHEEL + 0.017, 0.029),
        home,
        mass: 2.5,
        hold: Quat::from_rotation_x(-0.3),
    }];
    let book_home = Pose3::new(Vec3::new(2.05, 0.031, 2.45), Quat::from_rotation_y(-0.5));
    let mut book = Parts::new();
    book.cuboid(Vec3::new(0.2, 0.06, 0.27), Vec3::ZERO, Quat::IDENTITY);
    items.push(Item {
        name: "star atlas",
        parts: vec![book.spawn(scene, kit::plain(0x3b4a5c, 0.7, 0.0), "atlas", book_home)],
        half: Vec3::new(0.1, 0.03, 0.135),
        home: book_home,
        mass: 0.9,
        hold: Quat::from_rotation_x(0.9),
    });
    let mug_home = Pose3::new(Vec3::new(-0.75, 0.056, -2.6), Quat::IDENTITY);
    let mut mug = Parts::new();
    mug.rod(Vec3::Y * -0.055, Vec3::Y * 0.055, 0.045, 14).ring(
        Vec3::new(0.06, 0.0, 0.0),
        Vec3::Z,
        0.03,
        0.007,
    );
    items.push(Item {
        name: "tin mug",
        parts: vec![mug.spawn(scene, kit::plain(0x8f9aa0, 0.45, 0.8), "mug", mug_home)],
        half: Vec3::new(0.06, 0.055, 0.05),
        home: mug_home,
        mass: 0.25,
        hold: Quat::IDENTITY,
    });

    // --- The scripted solution: fetch the wheel, fit it, turn it, come back. --------------
    let eye = Vec3::Y * 1.62;
    let by_desk = Vec3::new(1.9, 0.0, 1.9);
    let corner = Vec3::new(2.4, 0.0, -1.9);
    let side = Vec3::new(-1.3, 0.0, -3.4);
    let at_valve = foot - outward * 1.25 - tangent * 0.35;
    let solve = vec![
        Step::WalkTo(corner),
        Step::WalkTo(by_desk),
        Step::LookAt(home.position),
        Step::Shot("puzzle-wheel"),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(corner),
        Step::WalkTo(spawn.position),
        Step::WalkTo(side),
        Step::WalkTo(at_valve),
        Step::LookAt(mouth - Vec3::Y * 0.4 + tangent * 0.3),
        Step::Wait(0.4),
        Step::Shot("puzzle-carry"),
        Step::LookAt(seat.position),
        Step::Interact,
        Step::Wait(0.5),
        Step::Hold(1.9),
        Step::LookAt(mouth - Vec3::Y * 0.4 + tangent * 0.3),
        Step::Wait(2.2),
        Step::Shot("puzzle-solved"),
        Step::WalkTo(side),
        Step::WalkTo(spawn.position),
        Step::LookAt(spawn_look + eye),
    ];

    Gameplay {
        display_name: "Observatory",
        exit_name: "slide",
        items,
        sockets: vec![Socket {
            name: "valve",
            verb: "Fit handwheel on",
            accepts: &[0],
            rest: seat,
            focus: seat.position,
            radius: 0.26,
            step: 0,
            missing: "The valve has no handwheel",
            solid: None,
        }],
        fixtures: vec![Fixture {
            name: "valve",
            verb: "Turn",
            focus: seat.position,
            radius: 0.26,
            step: 1,
            hold: 1.6,
            parts: vec![wheel],
        }],
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The slide is dry. Find the handwheel for its water valve.")
                    .with_toast("Handwheel fitted"),
                StepDef::new("Turn the valve to start the water.")
                    .after(0b1, "The valve has no handwheel"),
            ],
            locked: "The slide is dry",
            solved_objective: "Ride the slide down to the greenhouse.",
            solved_toast: "Water is running: the slide is open",
        },
        colliders: vec![
            Collider::cylinder(foot, 0.1, 1.15),
            Collider::cylinder(post, 0.06, 1.1),
        ],
        gate: vec![Collider::cuboid_yaw(
            pivot + tangent * (BOOM * 0.5),
            Vec3::new(BOOM, 2.0, 0.16),
            (-tangent.z).atan2(tangent.x),
        )],
        solve,
        title: Some(TitleSpot {
            logo: telescope.with_y(4.25),
            facing: spawn.position.with_y(0.0).normalize_or(Vec3::NEG_Z),
            distance: 4.1,
            eye_height: 3.05,
        }),
    }
}
