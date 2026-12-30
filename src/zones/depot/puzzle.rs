//! The depot's puzzle: the tram has no power. The main fuse is missing from the switchboard on
//! the wall behind the car; it is on the foreman's desk. Fit it, throw the knife switch: the
//! tram's lamps come on and the gate across its platform folds back.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::props::DESK_LAMP;
use super::{HALF_W, TRACKS, TRAM_Z, board, tram};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Nature, Pose3, Socket, Trigger,
};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::Collider;

/// What the puzzle takes from the zone: some of its materials and the working tram's lamps.
#[derive(Clone)]
pub struct Power {
    /// The zone's iron.
    pub iron: StandardMaterial,
    /// The zone's porcelain.
    pub porcelain: StandardMaterial,
    /// The printed faces of the switchboard and of the fuse.
    pub print: StandardMaterial,
    /// The glowing bulbs of the working tram.
    pub lamps: Vec<NodeId>,
    /// Grain for the loose things.
    pub stuff: Stuff,
    /// What has grown in since the depot was shut.
    pub overgrowth: Vec<NodeId>,
    /// What it was all like before.
    pub as_new: AsNew,
}

/// The shed in its last summer at work: which of its materials look different then. Its meshes
/// are merged by material, so they are told by that.
#[derive(Clone)]
pub struct AsNew {
    /// Painted: the material, its colour when new and its roughness.
    pub painted: Vec<(StandardMaterial, u32, f32)>,
    /// Cleaned: the material and how much brighter it is for it.
    pub cleaned: Vec<(StandardMaterial, f32)>,
    /// Not there yet: dirt, leaves and puddles.
    pub gone: Vec<StandardMaterial>,
}

impl AsNew {
    fn effects(&self, scene: &mut Scene) -> Vec<Effect> {
        // As new in 1936 as in 1988.
        const CHANGE: (Trigger, Trigger) = (Trigger::Present, Trigger::Past);
        let mut effects = Vec::new();
        for &(material, hex, roughness) in &self.painted {
            let nodes = kit::made_of(scene, material);
            effects.extend(kit::swap_all(scene, &nodes, CHANGE, |own| {
                kit::repainted(own, hex, roughness)
            }));
        }
        for &(material, by) in &self.cleaned {
            let nodes = kit::made_of(scene, material);
            effects.extend(kit::swap_all(scene, &nodes, CHANGE, |own| {
                kit::scrubbed(own, by)
            }));
        }
        for &material in &self.gone {
            let nodes = kit::made_of(scene, material);
            let today = |node| Effect::new(Trigger::Present, 0.0, EffectKind::Show(node));
            effects.extend(nodes.into_iter().map(today));
        }
        effects
    }
}

/// Where the board hangs along the east wall: beside the zone's fuse cupboard, behind the car.
pub(super) const BOARD_Z: f32 = -7.75;

/// The plan for the depot's interactive things.
pub fn plan(power: Power) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| {
        let (stuff, overgrowth) = (power.stuff, power.overgrowth.clone());
        // Before anything that moves is in the scene: only what stands still is repainted.
        let renewed = power.as_new.effects(scene);
        let mut gameplay = build(scene, power);
        gameplay.effects.extend(renewed);
        loose_things(scene, &stuff, &mut gameplay);
        let grown = |node| Effect::new(Trigger::Present, 0.0, EffectKind::Show(node));
        gameplay.effects.extend(overgrowth.into_iter().map(grown));
        gameplay
    })
}

/// The strings of flags of the summer: from where to where, and how far each sags.
pub(super) fn strings() -> [(Vec3, Vec3, f32); 4] {
    [-14.0_f32, -5.0, 4.0, 13.0].map(|z| {
        let end = |side: f32| Vec3::new(side * (HALF_W - 0.25), 5.4, z - side * 1.2);
        (end(-1.0), end(1.0), 0.8)
    })
}

/// What passengers left behind, bottles on the workbench, a bell, and flags for the day the
/// last tram was not yet the last.
fn loose_things(scene: &mut Scene, stuff: &Stuff, gameplay: &mut Gameplay) {
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    for k in 0..5 {
        let z = -0.55 + 0.36 * k as f32;
        gameplay
            .items
            .push(things::bottle(scene, at(-6.12, 1.037, z, z)));
    }
    gameplay.items.extend([
        things::beach_ball(scene, stuff, [0x2f6c88, 0xd9862c], at(1.7, 0.2, 7.2, 0.3)),
        things::bucket(scene, stuff, at(-1.5, 0.13, 3.1, 1.1)),
        things::swim_ring(scene, stuff, 0xb8402f, at(0.8, 0.08, -10.8, 0.4)),
        things::duck(scene, stuff, 1.6, at(1.5, 0.072, 1.9, 0.9)),
    ]);
    let wall = Vec3::new(HALF_W - 0.35, 2.4, 8.2);
    let (bell, swings) = things::bell(scene, stuff, wall, Vec3::NEG_X, gameplay.marks.len());
    gameplay.marks.push(bell);
    gameplay.effects.extend(swings);
    let shown = |node| Effect::new(Trigger::Then, 0.0, EffectKind::Show(node));
    gameplay.effects.extend(
        things::buntings(scene, stuff, &strings())
            .into_iter()
            .map(shown),
    );
}

/// Lets the lamp on the foreman's desk shine on what is under it today. The walls and the floor have
/// its light baked, but the desk, the fuse on it and the panels round it are lit by probes more than
/// a metre apart, and those miss it. With the goggles on all of that is seen twice as bright, and
/// needs no more. It ends at the partitions: hardly any of it gets into the shed.
fn under_the_lamp(scene: &mut Scene) -> Effect {
    let index = scene.add_point_light(PointLight::new(
        DESK_LAMP - Vec3::Y * 0.2,
        0xffa24a,
        0.0,
        2.3,
    ));
    let on = EffectKind::PointLight {
        index,
        from: 0.0,
        to: 0.65,
    };
    Effect::new(Trigger::Present, 0.0, on)
}

fn build(scene: &mut Scene, power: Power) -> Gameplay {
    // --- The switchboard, on the east wall behind the tram, and the fuse it is missing, on the
    // foreman's desk.
    let board = board::build(scene, &power);
    let home = Pose3::new(
        Vec3::new(6.2, 0.785 + 0.0485, 16.0),
        Quat::from_rotation_y(0.5),
    );
    let rest = Pose3::new(board.fuse, Quat::from_rotation_z(FRAC_PI_2));
    let fuse = board::fuse(scene, &power, home);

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
        power.iron,
        "tram-gate",
        Pose3::new(gate_at, Quat::IDENTITY),
    );

    // --- What the power does. ---------------------------------------------------------------
    let mut effects = board.effects;
    effects.push(under_the_lamp(scene));
    for node in power.lamps {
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
        half: Vec3::new(board::FUSE * 0.5, 0.05, 0.05),
        home,
        mass: 1.5,
        // Its label towards the eye.
        hold: Quat::from_rotation_y(0.35) * Quat::from_rotation_x(1.15),
        nature: Nature::PLAIN,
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
            nature: Nature::PLAIN,
        });
    }

    // --- The scripted solution: office, switchboard, and back to where the car came in. -----
    let arrival = Vec3::new(-0.3, 0.0, 10.9);
    let door = [Vec3::new(4.72, 0.0, 12.5), Vec3::new(4.72, 0.0, 14.1)];
    let at_desk = Vec3::new(5.45, 0.0, 15.7);
    let aisle = [Vec3::new(0.8, 0.0, 8.6), Vec3::new(1.2, 0.0, -3.0)];
    // Round the end of the car, between it and the inspection pit.
    let round = [Vec3::new(1.2, 0.0, -5.6), Vec3::new(5.6, 0.0, -5.6)];
    let at_board = Vec3::new(HALF_W - 1.25, 0.0, BOARD_Z);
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
        Step::LookAt(board.fuse),
        Step::Wait(0.3),
        Step::Shot("puzzle-board"),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(board.handle),
        Step::Interact,
        Step::Wait(0.8),
        Step::LookAt(board.middle),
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
            focus: board.fuse,
            radius: 0.26,
            step: 0,
            missing: "The main fuse is missing",
            solid: None,
        }],
        fixtures: vec![Fixture {
            name: "knife switch",
            verb: "Throw",
            focus: board.handle,
            radius: 0.26,
            step: 1,
            hold: 0.0,
            parts: board.switch,
            wheel: None,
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
        // The lattice has folded back.
        opens: 2.7,
        solve,
        title: None,
        ..Gameplay::default()
    }
}
