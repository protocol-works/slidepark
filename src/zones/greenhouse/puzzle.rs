//! The greenhouse's puzzle: the timber flume that feeds the teal slide has lost two of its
//! three sections. Find them on the way to it, lay them back on the trestles beside the slide
//! mouth and pull the sluice lever: water runs down the flume into the tube and the chain
//! across the mouth drops.

use relic::core::plane_mesh;
use relic::prelude::*;

use self::flume::{HALF_WIDTH, jet_from_top, section, strip_from_origin};
use super::lens::Scenery;
use super::shell::{COPING_W, COPING_Y, PLATFORM_Y, POOL};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::Parts;
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Nature, Pose3, Socket, Trigger,
};
use crate::interact::things::Stuff;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::Collider;

mod flume;

/// Number of sections in the flume; the first is still in place.
const SECTIONS: usize = 3;
/// The paint on the flume's boards.
const FLUME_BLUE: u32 = 0x5badb8;
/// The zone materials reused by the puzzle props.
#[derive(Clone, Copy)]
pub struct Mats {
    pub rust: StandardMaterial,
    pub iron: StandardMaterial,
    pub clay: StandardMaterial,
    pub foam: TextureId,
    /// Grain for the loose things.
    pub stuff: Stuff,
    /// What the last look through the goggles shows.
    pub home: super::home::Maps,
}

/// The plan for the greenhouse's interactive things. `mats` are the zone's own materials;
/// `stones` are the stepping stones, in walking order towards the exit.
pub fn plan(
    mats: Mats,
    mouth: Vec3,
    stones: Vec<Vec3>,
    show: Shared<Option<Scenery>>,
) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| {
        let mut gameplay = build(scene, mats, mouth, &stones);
        super::loose::add(scene, &mats.stuff, &mut gameplay);
        super::home::add(scene, mats.home, &mut gameplay);
        let lens = super::lens::add(scene, &mats.stuff, &mut gameplay, mouth);
        show.replace(Some(lens));
        gameplay
    })
}

fn build(scene: &mut Scene, mats: Mats, mouth: Vec3, stones: &[Vec3]) -> Gameplay {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let Mats {
        rust,
        iron,
        clay,
        foam,
        stuff,
        ..
    } = mats;
    let red = rust
        .with_color_hex(0x963a2c)
        .with_roughness(0.68)
        .with_metallic(0.2);

    // The slide's own colour, so that a loose section says where it belongs.
    let painted = stuff.timber(FLUME_BLUE);

    // --- The flume: from a standpipe on the platform, pouring cleanly into the front-left of
    // the open slide bell without piercing the fibreglass wall. ------------------------------
    let head = Vec3::new(-2.28, PLATFORM_Y + 1.02, mouth.z + 0.78);
    let tail = Vec3::new(-0.74, mouth.y - 0.14, mouth.z + 0.72);
    let run = tail - head;
    let length = run.length();
    let along = run / length;
    let across = along.cross(Vec3::Y).normalize();
    let up = across.cross(along);
    let tilt = Quat::from_mat3(&relic::glam::Mat3::from_cols(along, up, across));
    let piece = length / SECTIONS as f32;
    let seat = |k: usize| Pose3::new(head + along * (piece * (k as f32 + 0.5)), tilt);

    let mut frame = Parts::new();
    // Two longitudinal stringers seated directly under the trough bottom, stopping short of
    // the open mouth so nothing extends into the slide.
    for side in [-1.0_f32, 1.0] {
        let offset = across * (side * (HALF_WIDTH - 0.02)) - up * 0.068;
        frame.rod(
            head + offset - along * 0.04,
            tail + offset - along * 0.06,
            0.016,
            8,
        );
    }
    for k in 0..=SECTIONS {
        // A-frame trestle at every joint, with crossbeam directly under the stringers and
        // foot pads bolted to the stone platform.
        let along_d = if k == SECTIONS {
            length - 0.16
        } else {
            piece * k as f32
        };
        let at = head + along * along_d - up * 0.084;
        for side in [-1.0_f32, 1.0] {
            let top = at + across * (side * (HALF_WIDTH + 0.01));
            let foot = (at + across * (side * 0.28)).with_y(PLATFORM_Y);
            frame
                .rod(foot, top, 0.014, 8)
                .rod(foot, foot + Vec3::Y * 0.02, 0.036, 8);
        }
        frame.rod(
            at + across * (HALF_WIDTH + 0.04),
            at - across * (HALF_WIDTH + 0.04),
            0.016,
            8,
        );
    }
    frame.spawn(scene, rust, "flume-frame", origin);
    let (fixed_boards, fixed_straps) = section(piece - 0.012);
    fixed_boards.spawn(scene, painted, "flume-fixed", seat(0));
    fixed_straps.spawn(scene, rust, "flume-fixed-straps", seat(0));

    // The standpipe with its spout centred directly over the head of the flume, and a compact
    // cast-iron valve body + front-mounted sluice lever clear of the pipe and elbow.
    let pipe_at = Vec3::new(head.x - 0.22, PLATFORM_Y, head.z);
    let spout = pipe_at.with_y(head.y + 0.34);
    let mut pipe = Parts::new();
    pipe.rod(pipe_at, spout + Vec3::Y * 0.02, 0.05, 14)
        .rod(pipe_at, pipe_at + Vec3::Y * 0.03, 0.1, 14)
        .rod(spout, spout + Vec3::X * 0.24, 0.045, 12)
        .rod(
            spout + Vec3::X * 0.22,
            spout + Vec3::new(0.22, -0.14, 0.0),
            0.045,
            12,
        )
        // Flanged spout nozzle collar directly over the flume head.
        .rod(
            spout + Vec3::new(0.22, -0.155, 0.0),
            spout + Vec3::new(0.22, -0.13, 0.0),
            0.058,
            12,
        );
    pipe.spawn(scene, iron, "flume-standpipe", origin);

    let hinge = pipe_at.with_y(PLATFORM_Y + 0.96) + Vec3::Z * 0.08;
    let mut valve = Parts::new();
    valve
        // Cast-iron valve body & flanged bolted bonnet around the standpipe.
        .rod(
            pipe_at.with_y(PLATFORM_Y + 0.87),
            pipe_at.with_y(PLATFORM_Y + 1.05),
            0.072,
            14,
        )
        .rod(
            pipe_at.with_y(PLATFORM_Y + 1.04),
            pipe_at.with_y(PLATFORM_Y + 1.065),
            0.095,
            14,
        )
        .rod(
            pipe_at.with_y(PLATFORM_Y + 0.855),
            pipe_at.with_y(PLATFORM_Y + 0.88),
            0.095,
            14,
        )
        // Compact front boss & notched semicircular quadrant rack for the sluice lever.
        .cuboid(
            Vec3::new(0.08, 0.12, 0.09),
            hinge - Vec3::Z * 0.025,
            Quat::IDENTITY,
        );
    // Six hex bolts around the upper valve bonnet flange.
    for k in 0..6 {
        let a = k as f32 * std::f32::consts::TAU / 6.0;
        let bolt =
            pipe_at.with_y(PLATFORM_Y + 1.072) + Vec3::new(a.cos() * 0.08, 0.0, a.sin() * 0.08);
        valve.rod(bolt - Vec3::Y * 0.01, bolt + Vec3::Y * 0.012, 0.009, 6);
    }
    // Curved notched quadrant rack beside the lever travel arc.
    let rack_r = 0.15;
    for k in 0..6 {
        let a0 = 0.2 + k as f32 * 0.22;
        let a1 = a0 + 0.22;
        let p0 = hinge + Vec3::new(0.032, rack_r * a0.cos(), rack_r * a0.sin());
        let p1 = hinge + Vec3::new(0.032, rack_r * a1.cos(), rack_r * a1.sin());
        valve.rod(p0, p1, 0.011, 6);
        // Notch tooth on the outer rim of the quadrant rack.
        let tooth = p0 + Vec3::new(0.0, 0.014 * a0.cos(), 0.014 * a0.sin());
        valve.rod(p0, tooth, 0.006, 6);
    }
    valve.spawn(scene, rust, "flume-valve", origin);

    let mut handle = Parts::new();
    handle
        .rod(Vec3::ZERO, Vec3::Y * 0.42, 0.015, 8)
        .rod(Vec3::Y * 0.38, Vec3::Y * 0.5, 0.026, 10);
    // Tilted cleanly forward (+Z) away from the standpipe and elbow.
    let shut = Quat::from_rotation_x(0.42);
    let lever = handle.spawn(scene, red, "flume-lever", Pose3::new(hinge, shut));

    // --- The two loose sections, both where the way to the exit leads past them: one on the
    // end of the bed beside the stepping stones, one on the rim of the pool, straight ahead of
    // whoever comes up in it. -----------------------------------------------------------------
    let homes = [
        Pose3::new(
            Vec3::new(2.72, 0.6 + 0.066, -6.96),
            Quat::from_rotation_y(0.12),
        ),
        Pose3::new(
            Vec3::new(-0.85, COPING_Y + 0.066, POOL.min.y - COPING_W * 0.5),
            Quat::from_rotation_y(-0.16),
        ),
    ];
    let mut items: Vec<Item> = homes
        .iter()
        .map(|home| {
            let (boards, straps) = section(piece - 0.012);
            Item {
                name: "flume section",
                parts: vec![
                    boards.spawn(scene, painted, "flume-section", *home),
                    straps.spawn(scene, rust, "flume-section-straps", *home),
                ],
                half: Vec3::new(piece * 0.5, 0.056, HALF_WIDTH + 0.02),
                home: *home,
                mass: 3.0,
                hold: Quat::from_rotation_y(0.9) * Quat::from_rotation_z(0.15),
                nature: Nature::PLAIN,
            }
        })
        .collect();

    // --- Staged water: spout jet -> flume surge -> cascade -> bore film + splash froth. -----
    // All five start hidden (via `EffectKind::Show`) so the flume and bore stay visibly dry
    // until the player pulls the sluice lever.
    let ripples = scene.add_texture(Texture2D::normal_wave(128, 3.0, 0.25));
    let water = StandardMaterial::from_hex(0x8fc7bc)
        .with_roughness(0.08)
        .with_rim(0.0)
        .with_normal_map(ripples)
        .with_uv_scale(1.6, 1.6)
        .with_double_sided(true)
        .transparent(0.46);
    let nozzle = spout + Vec3::new(0.22, -0.15, 0.0);
    let jet_h = (nozzle.y - (head.y - 0.02)).max(0.1);
    let spout_jet = scene.add(
        Mesh::new(Geometry::custom(jet_from_top(0.034, jet_h)), water)
            .with_name("flume-jet")
            .with_position(nozzle)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    let stream = scene.add(
        Mesh::new(
            Geometry::custom(strip_from_origin(length, 2.0 * HALF_WIDTH - 0.01)),
            water,
        )
        .with_name("flume-water")
        .with_position(head - up * 0.012)
        .with_rotation(tilt)
        .with_cast_shadow(false)
        .with_reflect_in_mirrors(false),
    );
    // The arcing cascade off the flume lip into the open slide mouth.
    let floor = mouth.y - 0.72 + 0.03;
    let fall_top = tail + along.with_y(0.0) * 0.02 - Vec3::Y * 0.02;
    let fall_bot = Vec3::new(-0.34, floor, mouth.z + 0.34);
    let fall_vec = fall_bot - fall_top;
    let fall_len = fall_vec.length();
    let fall = scene.add(
        Mesh::new(Geometry::custom(strip_from_origin(fall_len, 0.14)), water)
            .with_name("flume-fall")
            .with_position(fall_top)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, fall_vec / fall_len))
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    // Water surging down the teal slide bore from the mouth inward (`-Z`).
    let film = scene.add(
        Mesh::new(Geometry::custom(strip_from_origin(3.8, 0.46)), water)
            .with_name("flume-film")
            .with_position(Vec3::new(0.0, floor, mouth.z + 0.45))
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    // Rising splash froth where the flume cascade hits the slide bore floor.
    let froth_mat = StandardMaterial::from_hex(0xe8f6f2)
        .with_albedo_map(foam)
        .with_roughness(0.55)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    let bore_froth = scene.add(
        Mesh::new(Geometry::custom(plane_mesh(0.58, 0.64)), froth_mat)
            .with_name("flume-froth")
            .with_position(Vec3::new(-0.22, floor + 0.01, mouth.z + 0.28))
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );

    // --- The chain across the mouth, strictly in front of the rolled entry bell rim. --------
    let hook = Vec3::new(0.96, mouth.y + 0.12, mouth.z + 0.58);
    const CHAIN: f32 = 1.92;
    let mut posts = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let foot = Vec3::new(side * 0.96, PLATFORM_Y, hook.z);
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
            angle: 0.95,
        },
    )];
    // Stage 1: spout jet pours into flume head (0.0..0.25 s).
    // Stage 2: water surges down flume trough from head to tail (0.15..0.85 s).
    // Stage 3: cascade spills off flume lip into teal mouth (0.75..1.15 s).
    // Stage 4: water & rising froth surge down teal bore (0.95..1.80 s).
    for (node, delay, dur, from_scale, rate) in [
        (spout_jet, 0.0, 0.25, Vec3::new(1.0, 0.01, 1.0), [0.0, -3.5]),
        (stream, 0.15, 0.70, Vec3::new(0.01, 1.0, 1.0), [-1.4, 0.0]),
        (fall, 0.75, 0.40, Vec3::new(0.01, 1.0, 1.0), [-2.6, 0.0]),
        (film, 0.95, 0.85, Vec3::new(0.01, 1.0, 1.0), [-1.2, 0.0]),
    ] {
        effects.push(
            Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node))
                .after(delay)
                .and(Trigger::Unbarred),
        );
        effects.push(
            Effect::new(
                Trigger::Solved,
                dur,
                EffectKind::Scale {
                    node,
                    from: from_scale,
                    to: Vec3::ONE,
                },
            )
            .after(delay)
            .and(Trigger::Unbarred),
        );
        effects.push(
            Effect::new(Trigger::Solved, 0.0, EffectKind::Scroll { node, rate })
                .after(delay)
                .and(Trigger::Unbarred),
        );
    }
    effects.push(
        Effect::new(Trigger::Solved, 0.0, EffectKind::Show(bore_froth))
            .after(0.95)
            .and(Trigger::Unbarred),
    );
    effects.push(
        Effect::new(
            Trigger::Solved,
            0.65,
            EffectKind::Scale {
                node: bore_froth,
                from: Vec3::new(0.05, 1.0, 0.05),
                to: Vec3::ONE,
            },
        )
        .after(0.95)
        .and(Trigger::Unbarred),
    );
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
            .after(1.8)
            .and(Trigger::Unbarred),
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
            nature: Nature::PLAIN,
        });
    }

    // --- The scripted solution. The far section first, then the near one, then the lever. --
    let on_deck = Vec3::new(-1.25, PLATFORM_Y, -12.6);
    let steps_foot = Vec3::new(0.0, 0.0, -11.2);
    let steps_top = Vec3::new(0.0, PLATFORM_Y, -12.6);
    let pool_side = [
        Vec3::new(1.4, 0.0, -1.6),
        Vec3::new(0.4, 0.0, -2.9),
        Vec3::new(0.2, 0.0, -4.4),
    ];
    let mut solve = vec![
        Step::SprintTo(Vec3::new(1.75, 0.0, 1.9)),
        Step::WalkTo(Vec3::new(0.0, 0.0, 0.9)),
        Step::LookAt(homes[1].position + Vec3::Y * 0.5),
        Step::Shot("puzzle-ahead"),
        Step::WalkTo(Vec3::new(-0.5, 0.0, -2.5)),
        Step::LookAt(homes[1].position),
        Step::Shot("puzzle-section"),
        Step::Interact,
        Step::Wait(0.4),
    ];
    let to_deck = |solve: &mut Vec<Step>, from_stone: usize| {
        solve.extend(stones[from_stone..].iter().map(|s| Step::WalkTo(*s)));
        solve.extend([
            Step::WalkTo(steps_foot),
            Step::WalkTo(steps_top),
            Step::WalkTo(on_deck),
        ]);
    };
    solve.extend(pool_side[1..].iter().map(|p| Step::WalkTo(*p)));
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
        Step::WalkTo(Vec3::new(1.6, 0.0, -6.9)),
        Step::LookAt(homes[0].position),
        Step::Shot("puzzle-second"),
        Step::Interact,
        Step::Wait(0.4),
    ]);
    to_deck(&mut solve, 3);
    solve.extend([
        Step::LookAt(seat(2).position),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(hinge + Vec3::new(0.0, 0.26, 0.18)),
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
            focus: hinge + Vec3::new(0.0, 0.26, 0.18),
            radius: 0.3,
            step: SECTIONS - 1,
            hold: 0.0,
            parts: vec![lever],
            wheel: None,
        }],
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The slide's flume has lost two blue sections. Find them.")
                    .with_toast("Section laid"),
                StepDef::new("One more blue section of the flume is missing.")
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
                Vec3::new(-0.92, tail.y - 0.3, head.z + 0.1),
            ),
        ],
        gate: vec![Collider::aabb(
            // From the flume's block to the right-hand post; it leaves the reticle's way to
            // the last seat of the flume clear.
            Vec3::new(-0.25, PLATFORM_Y, hook.z - 0.08),
            Vec3::new(0.98, PLATFORM_Y + 2.0, hook.z + 0.08),
        )],
        last_look: Some("Not yet. One last look through the goggles"),
        // The chain has dropped.
        opens: 2.9,
        solve,
        title: None,
        ..Gameplay::default()
    }
}
