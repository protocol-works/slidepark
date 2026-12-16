//! The greenhouse's puzzle: the timber flume that feeds the teal slide has lost two of its
//! three sections. Find them among the beds, lay them back on the trestles beside the slide
//! mouth and pull the sluice lever: water runs down the flume into the tube and the chain
//! across the mouth drops.

use relic::core::plane_mesh;
use relic::prelude::*;

use super::shell::PLATFORM_Y;
use crate::interact::PuzzleBuilder;
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Fixture, Gameplay, Item, Pose3, Socket, Trigger};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::Collider;

/// Number of sections in the flume; the first is still in place.
const SECTIONS: usize = 3;
/// Half the inner width of the flume.
const HALF_WIDTH: f32 = 0.12;

/// One section of flume, `length` long along `X`: planked bottom and sides with top rail lips,
/// plus two weathered iron binding straps around the outside.
fn section(length: f32) -> (Parts, Parts) {
    let mut boards = Parts::new();
    boards
        .cuboid(
            Vec3::new(length, 0.024, 2.0 * HALF_WIDTH + 0.04),
            Vec3::Y * -0.045,
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length, 0.11, 0.02),
            Vec3::new(0.0, 0.0, HALF_WIDTH + 0.01),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length, 0.11, 0.02),
            Vec3::new(0.0, 0.0, -HALF_WIDTH - 0.01),
            Quat::IDENTITY,
        )
        // Top rim battens along both sides.
        .cuboid(
            Vec3::new(length + 0.004, 0.018, 0.03),
            Vec3::new(0.0, 0.056, HALF_WIDTH + 0.012),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(length + 0.004, 0.018, 0.03),
            Vec3::new(0.0, 0.056, -HALF_WIDTH - 0.012),
            Quat::IDENTITY,
        );
    let mut straps = Parts::new();
    for x in [-length * 0.32, length * 0.32] {
        straps
            .cuboid(
                Vec3::new(0.028, 0.012, 2.0 * HALF_WIDTH + 0.056),
                Vec3::new(x, -0.058, 0.0),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.028, 0.125, 0.01),
                Vec3::new(x, 0.0, HALF_WIDTH + 0.024),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.028, 0.125, 0.01),
                Vec3::new(x, 0.0, -HALF_WIDTH - 0.024),
                Quat::IDENTITY,
            );
    }
    (boards, straps)
}

/// A flat strip of water `length` long along `X` and `width` across, facing up.
fn strip(length: f32, width: f32) -> MeshData {
    let mut mesh = plane_mesh(length, width);
    for v in &mut mesh.vertices {
        v.uv = [v.uv[0] * length, v.uv[1] * width];
    }
    mesh
}

/// The zone materials reused by the puzzle props.
#[derive(Clone, Copy)]
pub struct Mats {
    pub rust: StandardMaterial,
    pub iron: StandardMaterial,
    pub timber: StandardMaterial,
    pub clay: StandardMaterial,
}

/// The plan for the greenhouse's interactive things. `mats` are the zone's own materials;
/// `stones` are the stepping stones, in walking order towards the exit.
pub fn plan(mats: Mats, mouth: Vec3, stones: Vec<Vec3>) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| build(scene, mats, mouth, &stones))
}

fn build(scene: &mut Scene, mats: Mats, mouth: Vec3, stones: &[Vec3]) -> Gameplay {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let Mats {
        rust,
        iron,
        timber,
        clay,
    } = mats;
    let red = rust
        .with_color_hex(0x963a2c)
        .with_roughness(0.68)
        .with_metallic(0.2);

    // --- The flume: from a standpipe on the platform down into the left of the tube mouth. --
    let head = Vec3::new(-2.3, PLATFORM_Y + 1.02, -13.42);
    let tail = Vec3::new(-0.42, mouth.y - 0.2, mouth.z - 0.06);
    let run = tail - head;
    let length = run.length();
    let along = run / length;
    let across = along.cross(Vec3::Y).normalize();
    let up = across.cross(along);
    let tilt = Quat::from_mat3(&relic::glam::Mat3::from_cols(along, up, across));
    let piece = length / SECTIONS as f32;
    let seat = |k: usize| Pose3::new(head + along * (piece * (k as f32 + 0.5)), tilt);

    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let offset = across * (side * (HALF_WIDTH - 0.02)) - up * 0.075;
        frame.rod(
            head + offset - along * 0.05,
            tail + offset + along * 0.02,
            0.016,
            8,
        );
    }
    for k in 0..=SECTIONS {
        // A trestle at every joint, short of the tube at the last one.
        let at =
            head + along * (piece * k as f32 - if k == SECTIONS { 0.3 } else { 0.0 }) - up * 0.09;
        for side in [-1.0_f32, 1.0] {
            let top = at + across * (side * (HALF_WIDTH - 0.02));
            let foot = (at + across * (side * 0.3)).with_y(PLATFORM_Y);
            frame.rod(foot, top, 0.014, 8);
        }
        frame.rod(
            at + across * (HALF_WIDTH + 0.03),
            at - across * (HALF_WIDTH + 0.03),
            0.014,
            8,
        );
    }
    frame.spawn(scene, rust, "flume-frame", origin);
    let (fixed_boards, fixed_straps) = section(piece - 0.012);
    fixed_boards.spawn(scene, timber, "flume-fixed", seat(0));
    fixed_straps.spawn(scene, rust, "flume-fixed-straps", seat(0));

    // The standpipe with its spout over the head of the flume, and the sluice lever on it.
    let pipe_at = Vec3::new(head.x - 0.2, PLATFORM_Y, head.z + 0.03);
    let spout = pipe_at.with_y(head.y + 0.34);
    let mut pipe = Parts::new();
    pipe.rod(pipe_at, spout + Vec3::Y * 0.02, 0.05, 14)
        .rod(pipe_at, pipe_at + Vec3::Y * 0.03, 0.1, 14)
        .rod(spout, spout + Vec3::X * 0.26, 0.045, 12)
        .rod(
            spout + Vec3::X * 0.24,
            spout + Vec3::new(0.24, -0.14, 0.0),
            0.045,
            12,
        )
        // Flanged spout nozzle collar.
        .rod(
            spout + Vec3::new(0.24, -0.155, 0.0),
            spout + Vec3::new(0.24, -0.13, 0.0),
            0.058,
            12,
        );
    let hinge = pipe_at.with_y(PLATFORM_Y + 1.02) + Vec3::Z * 0.07;
    pipe.cuboid(
        Vec3::new(0.12, 0.14, 0.1),
        hinge - Vec3::Z * 0.02,
        Quat::IDENTITY,
    )
    // Quadrant guide plate behind the sluice lever.
    .cuboid(
        Vec3::new(0.016, 0.22, 0.18),
        hinge + Vec3::new(0.045, 0.07, 0.03),
        Quat::IDENTITY,
    );
    pipe.spawn(scene, iron, "flume-standpipe", origin);
    let mut handle = Parts::new();
    handle
        .rod(Vec3::ZERO, Vec3::Y * 0.44, 0.016, 8)
        .rod(Vec3::Y * 0.4, Vec3::Y * 0.52, 0.028, 10);
    let shut = Quat::from_rotation_x(-0.5);
    let lever = handle.spawn(scene, red, "flume-lever", Pose3::new(hinge, shut));

    // --- The two loose sections: one on a bed by the stepping stones, one far up the nave. --
    let homes = [
        Pose3::new(
            Vec3::new(2.48, 0.6 + 0.058, -8.3),
            Quat::from_rotation_y(1.45),
        ),
        Pose3::new(
            Vec3::new(5.72, 0.62 + 0.058, 10.5),
            Quat::from_rotation_y(1.7),
        ),
    ];
    let mut items: Vec<Item> = homes
        .iter()
        .map(|home| {
            let (boards, straps) = section(piece - 0.012);
            Item {
                name: "flume section",
                parts: vec![
                    boards.spawn(scene, timber, "flume-section", *home),
                    straps.spawn(scene, rust, "flume-section-straps", *home),
                ],
                half: Vec3::new(piece * 0.5, 0.056, HALF_WIDTH + 0.02),
                home: *home,
                mass: 3.0,
                hold: Quat::from_rotation_y(0.9) * Quat::from_rotation_z(0.15),
            }
        })
        .collect();

    // --- Water: in the flume, off its end, and along the floor of the tube. -------------
    let ripples = scene.add_texture(Texture2D::normal_wave(128, 3.0, 0.25));
    let water = StandardMaterial::from_hex(0x8fc7bc)
        .with_roughness(0.08)
        .with_rim(0.0)
        .with_normal_map(ripples)
        .with_uv_scale(1.6, 1.6)
        .with_double_sided(true)
        .transparent(0.42);
    let mid = head + along * (length * 0.5) - up * 0.012;
    let stream = scene.add(
        Mesh::new(
            Geometry::custom(strip(length, 2.0 * HALF_WIDTH - 0.01)),
            water,
        )
        .with_name("flume-water")
        .with_position(mid)
        .with_rotation(tilt)
        .with_cast_shadow(false),
    );
    // The fall from the end of the flume to the floor of the tube, and the film beyond it.
    let floor = mouth.y - 0.72 + 0.03;
    let drop = tail.y - floor;
    let fall = scene.add(
        Mesh::new(Geometry::custom(strip(drop, 0.14)), water)
            .with_name("flume-water")
            .with_position(tail + along.with_y(0.0) * 0.05 - Vec3::Y * (drop * 0.5))
            .with_rotation(
                Quat::from_rotation_y(-1.2) * Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2),
            )
            .with_cast_shadow(false),
    );
    let film = scene.add(
        Mesh::new(Geometry::custom(strip(3.4, 0.46)), water)
            .with_name("flume-water")
            .with_position(Vec3::new(0.0, floor, mouth.z - 1.6))
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
            .with_cast_shadow(false),
    );

    // --- The chain across the mouth, with its disc: it drops from the left hook. ------------
    let hook = Vec3::new(0.86, mouth.y + 0.12, mouth.z + 0.22);
    const CHAIN: f32 = 1.72;
    let mut posts = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let foot = Vec3::new(side * 0.86, PLATFORM_Y, hook.z);
        posts.rod(foot, foot.with_y(hook.y + 0.06), 0.03, 10).rod(
            foot,
            foot + Vec3::Y * 0.02,
            0.08,
            12,
        );
    }
    posts.spawn(scene, iron, "chain-posts", origin);
    let mut chain = Parts::new();
    chain.rod(Vec3::ZERO, Vec3::NEG_X * CHAIN, 0.013, 8);
    let mut disc = Parts::new();
    disc.rod(
        Vec3::new(-CHAIN * 0.5, -0.17, -0.012),
        Vec3::new(-CHAIN * 0.5, -0.17, 0.012),
        0.15,
        24,
    )
    .rod(
        Vec3::new(-CHAIN * 0.5, 0.0, 0.0),
        Vec3::new(-CHAIN * 0.5, -0.05, 0.0),
        0.008,
        6,
    );
    let hung = Pose3::new(hook, Quat::IDENTITY);
    let barrier = [
        chain.spawn(scene, iron, "chain", hung),
        disc.spawn(scene, red, "chain-disc", hung),
    ];

    let mut effects = vec![Effect::new(
        Trigger::Step(SECTIONS - 1),
        0.7,
        EffectKind::Turn {
            node: lever,
            base: shut,
            axis: Vec3::X,
            angle: 1.25,
        },
    )];
    for (node, delay, rate) in [
        (stream, 0.6, [-0.9, 0.0]),
        (fall, 1.4, [-2.2, 0.0]),
        (film, 1.7, [-0.7, 0.0]),
    ] {
        effects.push(Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node)).after(delay));
        effects.push(
            Effect::new(Trigger::Solved, 0.0, EffectKind::Scroll { node, rate }).after(delay),
        );
    }
    for node in barrier {
        effects.push(
            Effect::new(
                Trigger::Solved,
                1.1,
                EffectKind::Turn {
                    node,
                    base: Quat::IDENTITY,
                    axis: Vec3::Z,
                    angle: 1.5,
                },
            )
            .after(1.8),
        );
    }

    // --- Loose pots to carry about. -----------------------------------------------------------
    for (at, size) in [
        (Vec3::new(-2.2, PLATFORM_Y, -12.75), 0.12_f32),
        (Vec3::new(2.75, 0.6, -7.2), 0.1),
    ] {
        let mut pot = Parts::new();
        pot.cone(Vec3::Y * -size, Vec3::Y * size, size * 0.72, size, 14)
            .rod(Vec3::Y * (size - 0.03), Vec3::Y * size, size * 1.08, 14);
        let home = Pose3::new(at + Vec3::Y * (size + 0.002), Quat::IDENTITY);
        items.push(Item {
            name: "flowerpot",
            parts: vec![pot.spawn(scene, clay, "loose-pot", home)],
            half: Vec3::new(size, size, size),
            home,
            mass: 0.8,
            hold: Quat::IDENTITY,
        });
    }

    // --- The scripted solution. The far section first, then the near one, then the lever. --
    let on_deck = Vec3::new(-1.25, PLATFORM_Y, -12.7);
    let steps_foot = Vec3::new(0.0, 0.0, -11.2);
    let steps_top = Vec3::new(0.0, PLATFORM_Y, -12.6);
    let pool_side = [
        Vec3::new(1.4, 0.0, -1.6),
        Vec3::new(0.4, 0.0, -2.9),
        Vec3::new(0.2, 0.0, -4.4),
    ];
    let mut solve = vec![
        Step::SprintTo(Vec3::new(1.75, 0.0, 1.9)),
        Step::SprintTo(Vec3::new(1.7, 0.0, 9.6)),
        Step::WalkTo(Vec3::new(4.0, 0.0, 9.8)),
        Step::LookAt(homes[1].position),
        Step::Shot("puzzle-section"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(1.9, 0.0, 9.4)),
        Step::SprintTo(Vec3::new(1.9, 0.0, 3.2)),
    ];
    let to_deck = |solve: &mut Vec<Step>, from_stone: usize| {
        solve.extend(stones[from_stone..].iter().map(|s| Step::WalkTo(*s)));
        solve.extend([
            Step::WalkTo(steps_foot),
            Step::WalkTo(steps_top),
            Step::WalkTo(on_deck),
        ]);
    };
    solve.extend(pool_side.map(Step::WalkTo));
    to_deck(&mut solve, 0);
    solve.extend([
        Step::LookAt(seat(1).position),
        Step::Wait(0.3),
        Step::Shot("puzzle-carry"),
        Step::Interact,
        Step::Wait(0.4),
        // Back down the steps for the section on the bed.
        Step::WalkTo(steps_top),
        Step::WalkTo(steps_foot),
    ]);
    solve.extend(stones[3..].iter().rev().map(|s| Step::WalkTo(*s)));
    solve.extend([
        Step::WalkTo(Vec3::new(1.5, 0.0, -7.9)),
        Step::LookAt(homes[0].position),
        Step::Interact,
        Step::Wait(0.4),
    ]);
    to_deck(&mut solve, 3);
    solve.extend([
        Step::LookAt(seat(2).position),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(hinge + Vec3::Y * 0.3),
        Step::Interact,
        Step::LookAt(mouth - Vec3::new(0.25, 0.25, 0.0)),
        Step::Wait(3.4),
        Step::Shot("puzzle-solved"),
        // Down the side of the steps: the middle of the deck is the way into the slide now.
        Step::WalkTo(Vec3::new(-1.0, PLATFORM_Y, -12.2)),
        Step::WalkTo(steps_foot),
    ]);
    solve.extend(stones.iter().rev().map(|s| Step::SprintTo(*s)));
    solve.extend(pool_side.iter().rev().map(|p| Step::SprintTo(*p)));
    solve.push(Step::SprintTo(Vec3::new(1.75, 0.0, 1.9)));

    let socket = |k: usize| Socket {
        name: "flume",
        verb: "Lay section on",
        accepts: &[0, 1],
        rest: seat(k),
        focus: seat(k).position,
        radius: 0.3,
        step: k - 1,
        missing: "A section of the flume is missing",
        solid: None,
    };
    Gameplay {
        display_name: "Greenhouse",
        exit_name: "slide",
        items,
        sockets: vec![socket(1), socket(2)],
        fixtures: vec![Fixture {
            name: "sluice lever",
            verb: "Pull",
            focus: hinge + Vec3::new(0.0, 0.3, 0.1),
            radius: 0.3,
            step: SECTIONS - 1,
            hold: 0.0,
            parts: vec![lever],
        }],
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The flume to the slide has lost two sections. Find them.")
                    .with_toast("Section laid"),
                StepDef::new("One more section of the flume is missing.")
                    .with_toast("Section laid"),
                StepDef::new("The flume is whole. Pull the sluice lever.").after(
                    0b11,
                    "The flume is not whole: the water would run out on the floor",
                ),
            ],
            locked: "The slide is dry",
            solved_objective: "Ride the slide down to the cinema.",
            solved_toast: "Water is running: the slide is open",
        },
        colliders: vec![
            Collider::cylinder(pipe_at, 0.1, 1.5),
            // Under the flume, so nobody walks through it; it stops short of the boards so
            // the reticle still reaches them.
            Collider::aabb(
                Vec3::new(head.x - 0.1, PLATFORM_Y, tail.z - 0.1),
                Vec3::new(-0.8, tail.y - 0.3, head.z + 0.12),
            ),
        ],
        gate: vec![Collider::aabb(
            // From the flume's block to the right-hand post; it leaves the reticle's way to
            // the last seat of the flume clear.
            Vec3::new(-0.25, PLATFORM_Y, hook.z - 0.08),
            Vec3::new(0.9, PLATFORM_Y + 2.0, hook.z + 0.08),
        )],
        solve,
        title: None,
    }
}
