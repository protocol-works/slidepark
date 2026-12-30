//! The cinema's puzzle: the side exit's shutter is interlocked with the projector, and the
//! projector has no film. Find the reel, carry it to the film hoist at the back of the stalls,
//! send it up to the booth: the picture comes on and the shutter rolls up.

use relic::prelude::*;

use super::exitway::fallen_leaf;
use super::loose::{Fresh, loose_things};
use super::reel;
use super::shell::DOOR;
use super::{DOOR_Z, HW, RISE, STAGE_Y, Z_BACK, floor_y};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Nature, Pose3, Socket, Trigger,
};
use crate::interact::things::{self, Stuff};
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
    /// The printed faces of the reel and of the hoist.
    pub print: StandardMaterial,
    /// Grain for the loose things.
    pub stuff: Stuff,
    /// The plaster of the house as it was.
    pub fresh: Fresh,
}

/// The plan for the cinema's interactive things.
pub fn plan(projector: Projector) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| {
        let mut gameplay = build(scene, projector);
        loose_things(scene, &projector.stuff, &projector.fresh, &mut gameplay);
        gameplay
    })
}

fn build(scene: &mut Scene, projector: Projector) -> Gameplay {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let Projector {
        rust,
        brass,
        image,
        lens,
        spot,
        ..
    } = projector;
    let red = kit::plain(0xa3382a, 0.36, 0.08);
    let slot_dark = kit::plain(0x0b0a09, 0.9, 0.0);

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
    // The Art Deco hoist control box on the right-hand side of the shaft, backed cleanly
    // against the rear wall with vertical steel conduit up to the booth and down to the floor.
    let box_x = foot.x + 0.48;
    let box_y = foot.y + 1.25;
    let wall_z = Z_BACK - 0.04;
    let front_z = wall_z - 0.14;
    let hinge = Vec3::new(box_x, box_y, front_z + 0.02);
    // Cast-iron housing, back mounting flange, stepped Art Deco crown/base, and rail brace.
    shaft
        .cuboid(
            Vec3::new(0.26, 0.4, 0.14),
            Vec3::new(box_x, box_y, wall_z - 0.07),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.32, 0.46, 0.025),
            Vec3::new(box_x, box_y, wall_z - 0.012),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.22, 0.035, 0.12),
            Vec3::new(box_x, box_y + 0.215, wall_z - 0.065),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.22, 0.035, 0.12),
            Vec3::new(box_x, box_y - 0.215, wall_z - 0.065),
            Quat::IDENTITY,
        )
        // Cross-tie bracing the control box solidly to the hoist's right-hand steel rail.
        .cuboid(
            Vec3::new(0.18, 0.04, 0.04),
            Vec3::new(foot.x + 0.36, box_y, wall_z - 0.04),
            Quat::IDENTITY,
        )
        // Vertical steel conduit from floor wainscoting through the box up into the booth soffit.
        .rod(
            Vec3::new(box_x, foot.y, wall_z - 0.035),
            Vec3::new(box_x, box_y - 0.22, wall_z - 0.035),
            0.02,
            10,
        )
        .rod(
            Vec3::new(box_x, box_y + 0.22, wall_z - 0.035),
            Vec3::new(box_x, foot.y + top, wall_z - 0.035),
            0.02,
            10,
        );
    for cy in [0.45_f32, 1.85, 2.3] {
        shaft.cuboid(
            Vec3::new(0.085, 0.032, 0.065),
            Vec3::new(box_x, foot.y + cy, wall_z - 0.032),
            Quat::IDENTITY,
        );
    }
    shaft.spawn(scene, rust, "hoist-shaft", origin);

    // Brass Art Deco faceplate, bezel frame, corner screws, slot guide rails, and lamp collar.
    let mut plate = Parts::new();
    // Outer brass bezel rails around the front face.
    for dx in [-0.108_f32, 0.108] {
        plate.cuboid(
            Vec3::new(0.018, 0.36, 0.016),
            Vec3::new(box_x + dx, box_y, front_z - 0.006),
            Quat::IDENTITY,
        );
    }
    for dy in [-0.172_f32, 0.172] {
        plate.cuboid(
            Vec3::new(0.234, 0.018, 0.016),
            Vec3::new(box_x, box_y + dy, front_z - 0.006),
            Quat::IDENTITY,
        );
    }
    // Corner brass mounting screws.
    for dx in [-0.086_f32, 0.086] {
        for dy in [-0.15_f32, 0.15] {
            plate.rod(
                Vec3::new(box_x + dx, box_y + dy, front_z + 0.002),
                Vec3::new(box_x + dx, box_y + dy, front_z - 0.016),
                0.009,
                8,
            );
        }
    }
    // Flanking brass guide rails along the vertical lever slot.
    for dx in [-0.024_f32, 0.024] {
        plate.cuboid(
            Vec3::new(0.012, 0.21, 0.022),
            Vec3::new(box_x + dx, box_y - 0.015, front_z - 0.009),
            Quat::IDENTITY,
        );
    }
    // Top & bottom slot end-stops + conduit locknuts + indicator lamp bezel.
    for dy in [-0.12_f32, 0.09] {
        plate.cuboid(
            Vec3::new(0.06, 0.014, 0.022),
            Vec3::new(box_x, box_y + dy, front_z - 0.009),
            Quat::IDENTITY,
        );
    }
    for dy in [-0.232_f32, 0.232] {
        plate.rod(
            Vec3::new(box_x, box_y + dy - 0.012, wall_z - 0.035),
            Vec3::new(box_x, box_y + dy + 0.012, wall_z - 0.035),
            0.032,
            10,
        );
    }
    let pilot_at = Vec3::new(box_x, box_y + 0.132, front_z - 0.006);
    plate.rod(
        pilot_at + Vec3::Z * 0.012,
        pilot_at - Vec3::Z * 0.012,
        0.028,
        14,
    );
    plate.spawn(scene, brass, "hoist-plate-brass", origin);

    // Recessed dark lever slot and enamel nameplate on the front face.
    let mut recess = Parts::new();
    recess.cuboid(
        Vec3::new(0.034, 0.196, 0.016),
        Vec3::new(box_x, box_y - 0.015, front_z - 0.004),
        Quat::IDENTITY,
    );
    recess.spawn(scene, slot_dark, "hoist-slot", origin);
    let mut badge = Parts::new();
    badge.card(
        Vec3::new(box_x, box_y - 0.146, front_z - 0.0056),
        Vec3::NEG_X * 0.15,
        Vec3::Y * 0.0375,
        reel::PLATE,
    );
    let badge = badge.spawn(scene, projector.print, "hoist-badge", origin);
    things::unshadowed(scene, badge);

    // Status pilot lamp at the top of the switchbox (lights warm amber when sent up).
    let mut pilot = Parts::new();
    pilot.rod(pilot_at, pilot_at - Vec3::Z * 0.022, 0.018, 12);
    let pilot = scene.add(
        Mesh::new(
            Geometry::custom(pilot.mesh()),
            StandardMaterial::emissive_hex(0xffb85c, 0.0),
        )
        .with_name("hoist-pilot")
        .with_cast_shadow(false),
    );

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
    // Mechanical lever emerging cleanly forward (-Z) out of the recessed front slot:
    // +0.62 rad tilts up-and-forward; pulling by -1.24 rad swings it down-and-forward (-0.62).
    let up = Quat::from_rotation_x(0.62);
    let lever_pose = Pose3::new(hinge + Vec3::Y * -0.015, up);
    let mut arm = Parts::new();
    arm.rod(Vec3::ZERO, Vec3::NEG_Z * 0.2, 0.011, 10).rod(
        Vec3::NEG_Z * 0.175,
        Vec3::NEG_Z * 0.205,
        0.018,
        12,
    );
    let lever_arm = arm.spawn(scene, brass, "hoist-lever-arm", lever_pose);
    let mut grip = Parts::new();
    grip.rod(
        Vec3::new(-0.055, 0.0, -0.215),
        Vec3::new(0.055, 0.0, -0.215),
        0.02,
        12,
    );
    let lever = grip.spawn(scene, red, "hoist-lever", lever_pose);

    // --- The reel, left on the stage under the screen. --------------------------------------
    let rest = Pose3::new(cradle_at + Vec3::Y * (0.01 + reel::THICK), Quat::IDENTITY);
    let home = Pose3::new(
        Vec3::new(0.5, STAGE_Y + reel::THICK + 0.002, -8.75),
        Quat::from_rotation_y(0.4),
    );
    let reel = reel::build(scene, &projector.stuff, projector.print, home);
    let lifted = Vec3::Y * (top - 1.05);
    let mut effects = vec![
        Effect::new(
            Trigger::Step(1),
            0.5,
            EffectKind::Turn {
                node: lever_arm,
                base: up,
                axis: Vec3::X,
                angle: -1.24,
            },
        ),
        Effect::new(
            Trigger::Step(1),
            0.5,
            EffectKind::Turn {
                node: lever,
                base: up,
                axis: Vec3::X,
                angle: -1.24,
            },
        ),
        Effect::new(
            Trigger::Step(1),
            0.25,
            EffectKind::Glow {
                node: pilot,
                from: 0.0,
                to: 10.0,
            },
        )
        .after(0.35),
    ];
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
    slats.spawn(
        scene,
        rust,
        "exit-shutter",
        Pose3::new(head, Quat::IDENTITY),
    );
    let mut roll = Parts::new();
    roll.rod(head.with_z(z0), head.with_z(z1), 0.07, 14);
    roll.spawn(scene, rust, "exit-shutter-roll", origin);
    // In 1988 it had its paint, and it goes up in either year.
    for name in ["exit-shutter", "exit-shutter-roll"] {
        let change = (Trigger::Now, Trigger::Then);
        effects.extend(kit::swap(scene, name, change, |own| StandardMaterial {
            normal_scale: 0.2,
            ..kit::repainted(own, 0x8b9c90, 0.45)
        }));
    }
    for node in kit::find(scene, "exit-shutter") {
        effects.push(
            Effect::new(
                Trigger::Solved,
                2.6,
                EffectKind::Scale {
                    node,
                    from: Vec3::ONE,
                    to: Vec3::new(1.0, 0.05, 1.0),
                },
            )
            .after(lit + 0.6),
        );
    }

    // --- Things to carry about. -----------------------------------------------------------
    let mut items = vec![Item {
        name: "film reel",
        parts: reel,
        half: Vec3::new(reel::RADIUS, reel::THICK, reel::RADIUS),
        home,
        mass: 2.0,
        hold: Quat::from_rotation_x(0.9),
        nature: Nature::PLAIN,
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
            nature: Nature::PLAIN,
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
        Step::LookAt(hinge + Vec3::new(0.0, 0.0, -0.14)),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("puzzle-lever"),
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
            focus: hinge + Vec3::new(0.0, 0.0, -0.14),
            radius: 0.28,
            step: 1,
            hold: 0.0,
            parts: vec![lever_arm, lever],
            wheel: None,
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
        // The leaf of the door that leans on the stage: in 1988 nothing is in the way there.
        passages: vec![fallen_leaf()],
        // The shutter is up far enough to walk under.
        opens: lit + 2.8,
        solve,
        title: None,
        ..Gameplay::default()
    }
}
