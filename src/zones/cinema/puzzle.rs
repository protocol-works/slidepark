//! The cinema's puzzle: the side exit's shutter is interlocked with the projector, and the
//! projector has no film. Find the reel, carry it to the film hoist at the back of the stalls,
//! send it up to the booth: the picture comes on and the shutter rolls up.

use relic::prelude::*;

use super::shell::DOOR;
use super::{DOOR_Z, HW, RISE, STAGE_Y, Z_BACK, floor_y};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Fixture, Gameplay, Item, Pose3, Socket, Trigger};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::Collider;

/// What the puzzle takes from the zone: two of its materials and the projector's parts.
#[derive(Clone, Copy)]
pub struct Projector {
    /// The zone's rusty iron.
    pub rust: StandardMaterial,
    /// The zone's brass.
    pub brass: StandardMaterial,
    /// The picture on the screen.
    pub image: NodeId,
    /// The glowing lens in the booth.
    pub lens: NodeId,
    /// Index of the beam among the scene's spot lights.
    pub spot: usize,
}

/// The plan for the cinema's interactive things.
pub fn plan(projector: Projector) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| build(scene, projector))
}

fn build(scene: &mut Scene, projector: Projector) -> Gameplay {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let Projector {
        rust,
        brass,
        image,
        lens,
        spot,
    } = projector;
    let red = kit::plain(0xa3382a, 0.5, 0.2);
    let tin = kit::plain(0x9a958a, 0.4, 0.8);
    let label = kit::plain(0xd8c9a0, 0.8, 0.0);

    // --- The film hoist against the back wall, under the booth. ----------------------------
    let foot = Vec3::new(1.2, RISE, Z_BACK - 0.34);
    let top = 4.0 - RISE;
    let mut shaft = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let rail = foot + Vec3::X * (side * 0.3);
        shaft.rod(rail, rail + Vec3::Y * top, 0.022, 8);
        shaft.rod(
            rail + Vec3::Z * 0.3,
            rail + Vec3::new(0.0, top, 0.3),
            0.022,
            8,
        );
    }
    for y in [0.04, 1.6, top - 0.04] {
        shaft.cuboid(
            Vec3::new(0.66, 0.04, 0.04),
            foot + Vec3::Y * y,
            Quat::IDENTITY,
        );
    }
    // The control box on the right-hand rail.
    let hinge = foot + Vec3::new(0.46, 1.25, 0.0);
    shaft.cuboid(
        Vec3::new(0.2, 0.3, 0.14),
        hinge + Vec3::Z * 0.05,
        Quat::IDENTITY,
    );
    shaft.spawn(scene, rust, "hoist-shaft", origin);
    // The cradle: a tray the can lies in, with its two cables.
    let cradle_at = foot + Vec3::new(0.0, 0.95, 0.05);
    let mut cradle = Parts::new();
    cradle
        .cuboid(Vec3::new(0.52, 0.02, 0.44), Vec3::ZERO, Quat::IDENTITY)
        .cuboid(
            Vec3::new(0.52, 0.07, 0.02),
            Vec3::new(0.0, 0.035, -0.21),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.02, 0.07, 0.44),
            Vec3::new(-0.25, 0.035, 0.0),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.02, 0.07, 0.44),
            Vec3::new(0.25, 0.035, 0.0),
            Quat::IDENTITY,
        );
    for side in [-1.0_f32, 1.0] {
        cradle.rod(
            Vec3::X * (side * 0.24),
            Vec3::new(side * 0.24, 3.2, 0.0),
            0.006,
            6,
        );
    }
    let cradle = cradle.spawn(
        scene,
        brass,
        "hoist-cradle",
        Pose3::new(cradle_at, Quat::IDENTITY),
    );
    let mut handle = Parts::new();
    handle
        .rod(Vec3::ZERO, Vec3::Y * 0.3, 0.014, 8)
        .rod(Vec3::Y * 0.27, Vec3::Y * 0.37, 0.026, 10);
    let up = Quat::from_rotation_x(-0.55);
    let lever = handle.spawn(
        scene,
        red,
        "hoist-lever",
        Pose3::new(hinge - Vec3::Z * 0.03, up),
    );

    // --- The reel in its can, left on the stage under the screen. ---------------------------
    const CAN: f32 = 0.19;
    let mut can = Parts::new();
    can.rod(Vec3::Y * -0.028, Vec3::Y * 0.028, CAN, 28).rod(
        Vec3::Y * 0.012,
        Vec3::Y * 0.034,
        CAN + 0.006,
        28,
    );
    let mut sticker = Parts::new();
    sticker.rod(Vec3::Y * 0.03, Vec3::Y * 0.036, 0.085, 20);
    let rest = Pose3::new(cradle_at + Vec3::Y * 0.04, Quat::IDENTITY);
    let home = Pose3::new(
        Vec3::new(0.5, STAGE_Y + 0.031, -8.75),
        Quat::from_rotation_y(0.4),
    );
    let reel = vec![
        can.spawn(scene, tin, "film-can", home),
        sticker.spawn(scene, label, "film-can-label", home),
    ];
    let lifted = Vec3::Y * (top - 1.05);
    let mut effects = vec![Effect::new(
        Trigger::Step(1),
        0.5,
        EffectKind::Turn {
            node: lever,
            base: up,
            axis: Vec3::X,
            angle: 1.1,
        },
    )];
    effects.push(
        Effect::new(
            Trigger::Solved,
            2.4,
            EffectKind::Move {
                node: cradle,
                from: cradle_at,
                to: cradle_at + lifted,
            },
        )
        .after(0.4),
    );
    effects.push(
        Effect::new(
            Trigger::Solved,
            2.4,
            EffectKind::ShiftItem {
                item: 0,
                by: lifted,
            },
        )
        .after(0.4),
    );

    // --- The projector: dark until the film is up there. ------------------------------------
    let lit = 3.2;
    effects.extend([
        Effect::new(Trigger::Solved, 0.0, EffectKind::Show(image)).after(lit),
        Effect::new(
            Trigger::Solved,
            0.5,
            EffectKind::GlowScale {
                node: lens,
                from: 0.0,
                to: 1.0,
            },
        )
        .after(lit),
        Effect::new(
            Trigger::Solved,
            0.5,
            EffectKind::SpotScale {
                index: spot,
                from: 0.0,
                to: 1.0,
            },
        )
        .after(lit),
    ]);

    // --- The shutter across the side exit: slats hung from a roll at the head of the door. ---
    let (z0, z1) = (DOOR_Z - DOOR.0, DOOR_Z + DOOR.0);
    let head = Vec3::new(-HW - 0.12, DOOR.1 - 0.06, DOOR_Z);
    let mut slats = Parts::new();
    let rows = 17;
    let pitch = (DOOR.1 - 0.06) / rows as f32;
    for row in 0..rows {
        let y = -(row as f32 + 0.5) * pitch;
        slats
            .cuboid(
                Vec3::new(0.016, pitch - 0.012, z1 - z0),
                Vec3::Y * y,
                Quat::IDENTITY,
            )
            .rod(
                Vec3::new(0.012, y + pitch * 0.5, z0 - DOOR_Z),
                Vec3::new(0.012, y + pitch * 0.5, z1 - DOOR_Z),
                0.012,
                6,
            );
    }
    slats.cuboid(
        Vec3::new(0.05, 0.05, z1 - z0),
        Vec3::Y * -(DOOR.1 - 0.085),
        Quat::IDENTITY,
    );
    let shutter = slats.spawn(
        scene,
        rust,
        "exit-shutter",
        Pose3::new(head, Quat::IDENTITY),
    );
    let mut roll = Parts::new();
    roll.rod(head.with_z(z0), head.with_z(z1), 0.07, 14);
    roll.spawn(scene, rust, "exit-shutter-roll", origin);
    effects.push(
        Effect::new(
            Trigger::Solved,
            2.6,
            EffectKind::Scale {
                node: shutter,
                from: Vec3::ONE,
                to: Vec3::new(1.0, 0.05, 1.0),
            },
        )
        .after(lit + 0.6),
    );

    // --- Things to carry about. -----------------------------------------------------------
    let mut items = vec![Item {
        name: "film reel",
        parts: reel,
        half: Vec3::new(CAN, 0.03, CAN),
        home,
        mass: 2.0,
        hold: Quat::from_rotation_x(0.9),
    }];
    let card = kit::plain(0xb8413a, 0.8, 0.0);
    for at in [
        Vec3::new(0.5, floor_y(-1.0), -1.0),
        Vec3::new(-0.5, floor_y(6.0), 6.2),
    ] {
        let mut tub = Parts::new();
        tub.cone(Vec3::Y * -0.09, Vec3::Y * 0.09, 0.055, 0.075, 12);
        let home = Pose3::new(at + Vec3::Y * 0.1, Quat::IDENTITY);
        items.push(Item {
            name: "popcorn tub",
            parts: vec![tub.spawn(scene, card, "popcorn-tub", home)],
            half: Vec3::new(0.07, 0.09, 0.07),
            home,
            mass: 0.2,
            hold: Quat::IDENTITY,
        });
    }

    // --- The scripted solution: stage, aisle, hoist, and back to the stage. -----------------
    let aisle = |z: f32| Vec3::new(0.0, floor_y(z), z);
    let down = [
        Vec3::new(-1.6, STAGE_Y, -7.3),
        Vec3::new(-4.1, STAGE_Y, -6.75),
        Vec3::new(-4.2, 0.0, -4.85),
        Vec3::new(0.0, 0.0, -4.8),
    ];
    let at_hoist = Vec3::new(1.0, RISE, Z_BACK - 1.7);
    let mut solve = vec![
        Step::WalkTo(Vec3::new(1.3, STAGE_Y, -8.1)),
        Step::LookAt(home.position),
        Step::Shot("puzzle-reel"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(down[0]),
        Step::WalkTo(down[1]),
        Step::WalkTo(down[2]),
        Step::LookAt(Vec3::new(-HW, 1.2, DOOR_Z)),
        Step::Wait(0.3),
        Step::Shot("puzzle-carry"),
        Step::WalkTo(down[3]),
        Step::SprintTo(aisle(-1.6)),
        Step::SprintTo(aisle(8.6)),
        Step::WalkTo(at_hoist),
        Step::LookAt(rest.position),
        Step::Wait(0.3),
        Step::Shot("puzzle-hoist"),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(hinge + Vec3::Y * 0.2),
        Step::Interact,
        Step::Wait(1.2),
        Step::WalkTo(aisle(8.6)),
        Step::LookAt(Vec3::new(0.0, 3.6, -10.0)),
        Step::Wait(4.0),
        Step::Shot("puzzle-solved"),
        Step::SprintTo(aisle(-1.6)),
    ];
    solve.extend(down.iter().rev().map(|p| Step::SprintTo(*p)));
    solve.push(Step::WalkTo(Vec3::new(2.1, STAGE_Y, -8.45)));

    Gameplay {
        display_name: "Cinema",
        exit_name: "slide",
        items,
        sockets: vec![Socket {
            name: "film hoist",
            verb: "Load",
            accepts: &[0],
            rest,
            focus: rest.position,
            radius: 0.34,
            step: 0,
            missing: "The hoist is empty: it takes a reel of film",
            solid: None,
        }],
        fixtures: vec![Fixture {
            name: "hoist",
            verb: "Send up",
            focus: hinge + Vec3::new(0.0, 0.2, -0.06),
            radius: 0.26,
            step: 1,
            hold: 0.0,
            parts: vec![lever],
        }],
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new(
                    "The exit is shut while no film is showing. Find a reel for the projector.",
                )
                .with_toast("Reel loaded"),
                StepDef::new("The reel is in the hoist. Send it up to the booth.")
                    .after(0b1, "There is nothing in the hoist to send up"),
            ],
            locked: "The shutter is down: no film is showing",
            solved_objective: "The show is on. Leave by the side exit.",
            solved_toast: "The projector is running: the exit is open",
        },
        colliders: vec![Collider::aabb(
            foot + Vec3::new(-0.36, 0.0, -0.06),
            foot + Vec3::new(0.58, 0.9, 0.34),
        )],
        gate: vec![Collider::aabb(
            Vec3::new(-HW - 0.2, 0.0, z0),
            Vec3::new(-HW - 0.04, DOOR.1, z1),
        )],
        solve,
        title: None,
    }
}
