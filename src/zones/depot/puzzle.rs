//! The depot's puzzle: the tram has no power. The main fuse is missing from the switchboard on
//! the wall behind the car; it is on the foreman's desk. Fit it, throw the knife switch: the
//! tram's lamps come on and the gate across its platform folds back.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::{HALF_W, TRACKS, TRAM_Z, tram};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Fixture, Gameplay, Item, Pose3, Socket, Trigger};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::Collider;

/// What the puzzle takes from the zone: some of its materials and the working tram's lamps.
#[derive(Clone)]
pub struct Power {
    /// The zone's iron.
    pub iron: StandardMaterial,
    /// The zone's brass.
    pub brass: StandardMaterial,
    /// The zone's porcelain.
    pub porcelain: StandardMaterial,
    /// The zone's signal red.
    pub red: StandardMaterial,
    /// The zone's enamel teal for the switchboard header plaque.
    pub enamel: StandardMaterial,
    /// The glowing bulbs of the working tram.
    pub lamps: Vec<NodeId>,
}

/// Where the board hangs along the east wall: beside the zone's fuse cupboard, behind the car.
const BOARD_Z: f32 = -7.75;

/// The plan for the depot's interactive things.
pub fn plan(power: Power) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| build(scene, power))
}

fn build(scene: &mut Scene, power: Power) -> Gameplay {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let Power {
        iron,
        brass,
        porcelain,
        red,
        enamel,
        lamps,
    } = power;
    let slate = kit::plain(0x282b2e, 0.48, 0.05);
    let copper = kit::plain(0xb5673a, 0.35, 1.0);
    let dark_needle = kit::plain(0x161412, 0.6, 0.0);

    // --- The switchboard: a slate panel on the east wall, behind the tram. ------------------
    let face = HALF_W - 0.1;
    let board = Vec3::new(face, 1.27, BOARD_Z);
    let mut panel = Parts::new();
    panel.cuboid(
        Vec3::new(0.05, 1.15, 1.0),
        board + Vec3::X * 0.045,
        Quat::IDENTITY,
    );
    panel.spawn(scene, slate, "switchboard", origin);
    let mut frame = Parts::new();
    for dz in [-0.52, 0.52] {
        frame.cuboid(
            Vec3::new(0.09, 1.22, 0.04),
            board + Vec3::new(0.04, 0.0, dz),
            Quat::IDENTITY,
        );
    }
    for dy in [-0.59, 0.59] {
        frame.cuboid(
            Vec3::new(0.09, 0.04, 1.08),
            board + Vec3::new(0.04, dy, 0.0),
            Quat::IDENTITY,
        );
    }
    // The feed, up the wall (clamped to the brickwork) and away towards the overhead line.
    frame
        .rod(
            board + Vec3::new(0.03, 0.6, 0.3),
            board + Vec3::new(0.03, 3.6, 0.3),
            0.03,
            8,
        )
        .rod(
            board + Vec3::new(0.03, 3.6, 0.3),
            Vec3::new(TRACKS[1], 5.1, BOARD_Z + 0.3),
            0.022,
            8,
        );
    for dy in [1.15_f32, 2.15, 3.15] {
        frame.cuboid(
            Vec3::new(0.1, 0.055, 0.11),
            board + Vec3::new(0.055, dy, 0.3),
            Quat::IDENTITY,
        );
    }
    frame.spawn(scene, iron, "switchboard-frame", origin);

    // The fuse clips, on the left half of the panel.
    let fuse_at = board + Vec3::new(-0.06, 0.02, 0.24);
    let mut clips = Parts::new();
    for dy in [-0.15, 0.15] {
        clips.cuboid(
            Vec3::new(0.07, 0.035, 0.1),
            fuse_at + Vec3::new(0.03, dy, 0.0),
            Quat::IDENTITY,
        );
    }
    // Inner brass bezel trim and corner mounting studs around the slate face.
    for dz in [-0.46, 0.46] {
        clips.cuboid(
            Vec3::new(0.022, 1.06, 0.018),
            board + Vec3::new(0.014, 0.0, dz),
            Quat::IDENTITY,
        );
    }
    for dy in [-0.53, 0.53] {
        clips.cuboid(
            Vec3::new(0.022, 0.018, 0.94),
            board + Vec3::new(0.014, dy, 0.0),
            Quat::IDENTITY,
        );
    }
    for dy in [-0.48, 0.48] {
        for dz in [-0.41, 0.41] {
            clips.rod(
                board + Vec3::new(0.02, dy, dz),
                board + Vec3::new(-0.008, dy, dz),
                0.014,
                8,
            );
        }
    }
    // Brass bezel ring for the round voltmeter dial at upper-left, and pilot lamp collar.
    let dial_at = board + Vec3::new(0.01, 0.34, 0.24);
    clips.rod(dial_at, dial_at - Vec3::X * 0.048, 0.108, 20);
    let pilot_at = board + Vec3::new(-0.02, 0.42, -0.22);
    clips.rod(pilot_at + Vec3::X * 0.03, pilot_at + Vec3::X * 0.002, 0.052, 16);
    // The knife switch's jaws and hinge, on the right half.
    let hinge = board + Vec3::new(-0.03, -0.22, -0.22);
    clips
        .cuboid(
            Vec3::new(0.06, 0.05, 0.07),
            hinge + Vec3::X * 0.02,
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.06, 0.06, 0.07),
            hinge + Vec3::new(0.02, 0.42, 0.0),
            Quat::IDENTITY,
        );
    clips.spawn(scene, brass, "switchboard-brass", origin);
    // Cream porcelain dial face + ceramic insulator bushing at top feed conduit.
    let mut dial_face = Parts::new();
    dial_face.rod(
        dial_at - Vec3::X * 0.042,
        dial_at - Vec3::X * 0.052,
        0.09,
        20,
    );
    dial_face.rod(
        board + Vec3::new(0.03, 0.59, 0.3),
        board + Vec3::new(0.03, 0.72, 0.3),
        0.052,
        12,
    );
    // Porcelain drop insulator where the overhead traction feed meets the catenary wire.
    dial_face.rod(
        Vec3::new(TRACKS[1], 5.05, BOARD_Z + 0.3),
        Vec3::new(TRACKS[1], 5.2, BOARD_Z + 0.3),
        0.055,
        12,
    );
    dial_face.spawn(
        scene,
        porcelain.with_color_hex(0xe8e0cf),
        "switchboard-dial",
        origin,
    );
    // Voltmeter needle and scale ticks.
    let mut needle = Parts::new();
    needle.cuboid(
        Vec3::new(0.008, 0.072, 0.009),
        dial_at + Vec3::new(-0.056, 0.015, 0.014),
        Quat::from_rotation_x(0.45),
    );
    needle.rod(
        dial_at - Vec3::X * 0.052,
        dial_at - Vec3::X * 0.062,
        0.014,
        10,
    );
    needle.spawn(scene, dark_needle, "switchboard-needle", origin);
    // Enamel header plaque centered at the top of the board.
    let mut plaque = Parts::new();
    plaque.cuboid(
        Vec3::new(0.016, 0.11, 0.34),
        board + Vec3::new(0.012, 0.43, 0.0),
        Quat::IDENTITY,
    );
    plaque.spawn(scene, enamel, "switchboard-plaque", origin);
    // Exposed copper busbars tying the fuse clips to the knife switch jaws.
    let mut busbars = Parts::new();
    busbars
        .cuboid(
            Vec3::new(0.014, 0.026, 0.44),
            board + Vec3::new(0.008, 0.17, 0.01),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.014, 0.026, 0.44),
            board + Vec3::new(0.008, -0.18, 0.01),
            Quat::IDENTITY,
        );
    busbars.spawn(scene, copper, "switchboard-busbars", origin);
    let mut blade = Parts::new();
    blade
        .cuboid(Vec3::new(0.012, 0.46, 0.03), Vec3::Y * 0.23, Quat::IDENTITY)
        .rod(
            Vec3::new(0.0, 0.44, 0.0),
            Vec3::new(-0.13, 0.44, 0.0),
            0.012,
            8,
        );
    let open = Quat::from_rotation_z(1.15);
    let blade = blade.spawn(scene, copper, "knife-switch", Pose3::new(hinge, open));
    let mut grip = Parts::new();
    grip.rod(
        Vec3::new(-0.11, 0.44, 0.0),
        Vec3::new(-0.23, 0.44, 0.0),
        0.022,
        10,
    );
    let grip = grip.spawn(scene, red, "knife-switch-grip", Pose3::new(hinge, open));
    // A pilot lamp at the top-right of the panel.
    let mut pilot = Parts::new();
    pilot.rod(pilot_at, pilot_at - Vec3::X * 0.035, 0.035, 12);
    let pilot = pilot.mesh();
    let pilot = scene.add(
        Mesh::new(
            Geometry::custom(pilot),
            StandardMaterial::emissive_hex(0xffb347, 0.0),
        )
        .with_name("pilot-lamp")
        .with_cast_shadow(false),
    );

    // --- The fuse: porcelain, as long as a forearm, on the foreman's desk. ------------------
    const LEN: f32 = 0.34;
    let mut body = Parts::new();
    body.rod(
        Vec3::X * -(LEN * 0.5 - 0.035),
        Vec3::X * (LEN * 0.5 - 0.035),
        0.045,
        16,
    );
    let mut caps = Parts::new();
    for end in [-1.0_f32, 1.0] {
        caps.rod(
            Vec3::X * (end * LEN * 0.5),
            Vec3::X * (end * (LEN * 0.5 - 0.06)),
            0.05,
            16,
        );
    }
    let home = Pose3::new(
        Vec3::new(6.2, 0.8 + 0.052, 16.0),
        Quat::from_rotation_y(0.5),
    );
    let rest = Pose3::new(fuse_at, Quat::from_rotation_z(FRAC_PI_2));
    let fuse = vec![
        body.spawn(scene, porcelain.with_color_hex(0xe6dfcf), "fuse", home),
        caps.spawn(scene, brass, "fuse-caps", home),
    ];

    // --- The gate across the platform doorway: a lattice that folds back to one jamb. -------
    let (z0, z1) = (TRAM_Z + tram::DOORWAY.0, TRAM_Z + tram::DOORWAY.1);
    let gate_x = TRACKS[1] - tram::HALF_WID - 0.03;
    let floor = tram::FLOOR + 0.012;
    let width = z1 - z0;
    let mut lattice = Parts::new();
    let bars = 6;
    for k in 0..=bars {
        let z = width * k as f32 / bars as f32;
        lattice.rod(Vec3::new(0.0, 0.05, z), Vec3::new(0.0, 1.25, z), 0.012, 6);
    }
    for k in 0..bars {
        let (a, b) = (
            width * k as f32 / bars as f32,
            width * (k + 1) as f32 / bars as f32,
        );
        for (ya, yb) in [(0.15, 0.6), (0.6, 0.15), (0.7, 1.15), (1.15, 0.7)] {
            lattice.rod(Vec3::new(0.0, ya, a), Vec3::new(0.0, yb, b), 0.008, 5);
        }
    }
    let gate_at = Vec3::new(gate_x, floor, z0);
    let gate = lattice.spawn(
        scene,
        iron,
        "tram-gate",
        Pose3::new(gate_at, Quat::IDENTITY),
    );

    // --- What the power does. ---------------------------------------------------------------
    let mut effects = Vec::new();
    for node in [blade, grip] {
        effects.push(Effect::new(
            Trigger::Step(1),
            0.3,
            EffectKind::Turn {
                node,
                base: open,
                axis: Vec3::Z,
                angle: -1.15,
            },
        ));
    }
    effects.push(
        Effect::new(
            Trigger::Solved,
            0.2,
            EffectKind::Glow {
                node: pilot,
                from: 0.0,
                to: 14.0,
            },
        )
        .after(0.3),
    );
    for node in lamps {
        let full = scene.material_mut(node).map_or(9.0, |m| m.emissive);
        effects.push(
            Effect::new(
                Trigger::Solved,
                0.9,
                EffectKind::Glow {
                    node,
                    from: 0.0,
                    to: full,
                },
            )
            .after(0.5),
        );
    }
    for k in 0..3 {
        let z = TRAM_Z - 3.0 + k as f32 * 3.0;
        let index = scene.add_point_light(PointLight::new(
            Vec3::new(TRACKS[1], 2.45, z),
            0xffc37a,
            0.0,
            6.0,
        ));
        effects.push(
            Effect::new(
                Trigger::Solved,
                0.9,
                EffectKind::PointLight {
                    index,
                    from: 0.0,
                    to: 2.2,
                },
            )
            .after(0.5),
        );
    }
    effects.push(
        Effect::new(
            Trigger::Solved,
            1.4,
            EffectKind::Scale {
                node: gate,
                from: Vec3::ONE,
                to: Vec3::new(1.0, 1.0, 0.1),
            },
        )
        .after(1.3),
    );

    // --- Things to carry about. -----------------------------------------------------------
    let mut items = vec![Item {
        name: "fuse",
        parts: fuse,
        half: Vec3::new(LEN * 0.5, 0.05, 0.05),
        home,
        mass: 1.5,
        hold: Quat::from_rotation_y(0.5),
    }];
    let tin = kit::plain(0x6f7f86, 0.5, 0.6);
    for (at, yaw) in [
        (Vec3::new(1.9, 0.0, 9.4), 0.3_f32),
        (Vec3::new(5.4, 0.0, -3.4), 1.2),
    ] {
        let mut can = Parts::new();
        can.cone(Vec3::Y * -0.1, Vec3::Y * 0.06, 0.09, 0.075, 14)
            .cone(Vec3::Y * 0.06, Vec3::new(0.16, 0.14, 0.0), 0.018, 0.008, 8)
            .rod(
                Vec3::new(-0.09, 0.02, 0.0),
                Vec3::new(-0.13, -0.04, 0.0),
                0.012,
                6,
            );
        let home = Pose3::new(at + Vec3::Y * 0.102, Quat::from_rotation_y(yaw));
        items.push(Item {
            name: "oil can",
            parts: vec![can.spawn(scene, tin, "oil-can", home)],
            half: Vec3::new(0.1, 0.1, 0.09),
            home,
            mass: 0.6,
            hold: Quat::IDENTITY,
        });
    }

    // --- The scripted solution: office, switchboard, and back to where the car came in. -----
    let arrival = Vec3::new(-0.3, 0.0, 10.9);
    let door = [Vec3::new(4.72, 0.0, 12.5), Vec3::new(4.72, 0.0, 14.1)];
    let at_desk = Vec3::new(5.45, 0.0, 15.7);
    let aisle = [Vec3::new(0.8, 0.0, 8.6), Vec3::new(1.2, 0.0, -3.0)];
    // Round the end of the car, between it and the inspection pit.
    let round = [Vec3::new(1.2, 0.0, -5.6), Vec3::new(5.6, 0.0, -5.6)];
    let at_board = Vec3::new(face - 1.15, 0.0, BOARD_Z);
    let solve = vec![
        Step::WalkTo(door[0]),
        Step::WalkTo(door[1]),
        Step::WalkTo(at_desk),
        Step::LookAt(home.position),
        Step::Wait(0.3),
        Step::Shot("puzzle-fuse"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(door[1]),
        Step::WalkTo(door[0]),
        Step::SprintTo(aisle[0]),
        Step::SprintTo(aisle[1]),
        Step::LookAt(Vec3::new(gate_x, 1.6, (z0 + z1) * 0.5)),
        Step::Wait(0.3),
        Step::Shot("puzzle-carry"),
        Step::WalkTo(round[0]),
        Step::WalkTo(round[1]),
        Step::WalkTo(at_board),
        Step::LookAt(fuse_at),
        Step::Wait(0.3),
        Step::Shot("puzzle-board"),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(hinge + Vec3::new(-0.22, 0.24, 0.0)),
        Step::Interact,
        Step::Wait(0.8),
        Step::LookAt(board),
        Step::Shot("puzzle-switch"),
        Step::WalkTo(round[1]),
        Step::WalkTo(round[0]),
        Step::WalkTo(Vec3::new(0.2, 0.0, -6.2)),
        Step::LookAt(Vec3::new(gate_x, 1.7, (z0 + z1) * 0.5)),
        Step::Wait(1.6),
        Step::Shot("puzzle-solved"),
        Step::SprintTo(aisle[1]),
        Step::SprintTo(aisle[0]),
        Step::SprintTo(arrival),
    ];

    Gameplay {
        display_name: "Tram depot",
        exit_name: "tram",
        items,
        sockets: vec![Socket {
            name: "switchboard",
            verb: "Fit fuse in",
            accepts: &[0],
            rest,
            focus: fuse_at,
            radius: 0.26,
            step: 0,
            missing: "The main fuse is missing",
            solid: None,
        }],
        fixtures: vec![Fixture {
            name: "knife switch",
            verb: "Throw",
            focus: hinge + Vec3::new(-0.22, 0.24, 0.0),
            radius: 0.26,
            step: 1,
            hold: 0.0,
            parts: vec![blade, grip],
        }],
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new(
                    "The tram is dead: the main fuse is gone from the switchboard. Find it.",
                )
                .with_toast("Fuse fitted"),
                StepDef::new("The fuse is in. Throw the knife switch.")
                    .after(0b1, "Nothing happens: there is no fuse in the board"),
            ],
            locked: "The tram has no power",
            solved_objective: "The line is live. Board the tram.",
            solved_toast: "Power is on: the tram is ready",
        },
        colliders: Vec::new(),
        gate: vec![Collider::aabb(
            Vec3::new(gate_x - 0.06, floor, z0 - 0.03),
            Vec3::new(gate_x + 0.08, floor + 2.0, z1 + 0.03),
        )],
        solve,
        title: None,
    }
}
