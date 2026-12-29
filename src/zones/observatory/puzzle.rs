//! The observatory's puzzle: the slide's water valve has lost its handwheel. Find the wheel
//! by the chart crate, fit it on the valve beside the slide mouth and turn it: the water
//! runs and the barrier lifts.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::shell::{Rect, STAIR};
use super::{MOUTH_HEIGHT, Mats, ROOM_RADIUS, SLIDE_ANGLE, SPAWN_EYE, dir, wall_point};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Found, Gameplay, Item, Nature, Pose3, Socket, TitleSpot, Trigger,
};
use crate::interact::things::{self, Stuff};
use crate::interact::viewer;
use crate::interact::wheel::Wheel;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::{Collider, Pose, Visit};
use crate::zones::last_door::Shut;

/// Times the handwheel goes round until the valve is open, clockwise as one stands before it.
const VALVE_TURNS: f32 = 2.25;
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
/// `extras` is what the second lap and the loose things need.
pub fn plan(
    mats: Mats,
    telescope: Vec3,
    spawn: Pose,
    spawn_look: Vec3,
    extras: Extras,
) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| {
        let mut gameplay = build(scene, mats, telescope, spawn, spawn_look);
        loose_things(scene, &extras, &mut gameplay);
        gameplay
    })
}

/// What the zone hands over for the loose things and the second lap.
#[derive(Clone, Copy)]
pub struct Extras {
    /// Grain for the loose things.
    pub stuff: Stuff,
    /// A clear spot on the desk top and the turn that faces the room.
    pub desk: (Vec3, Quat),
    /// The signs on the wall when their paint was new.
    pub signs: TextureId,
    /// Worn fibreglass without a colour of its own.
    pub grime: StandardMaterial,
    /// The door that somebody comes through at the end of the last lap.
    pub way_back: Shut,
}

/// The name of the ball that hangs in the sky once somebody has seen the end of the film.
pub const SKY_BALL: &str = "sky-ball";

/// Hangs that up, for the slit of the dome as it is seen from the title, and hides it.
fn in_the_sky(scene: &mut Scene, stuff: &Stuff) {
    let at = Pose3::new(
        Vec3::new(-17.0, 12.6, 7.2),
        Quat::from_euler(relic::glam::EulerRot::ZXY, 0.5, 0.45, 0.3),
    );
    let ball = things::beach_ball(scene, stuff, [0xc4341f, 0xd8a530], at);
    for node in ball.parts {
        if let Some(mut node) = scene.node_mut_by_id(node) {
            node.set_scale(Vec3::splat(13.0));
            node.set_cast_shadow(false);
            node.set_name(SKY_BALL);
        }
        // The evening is bright out there, and this side of it is not in the sun.
        if let Some(look) = scene.material_mut(node) {
            look.emissive = 0.5;
        }
        scene.set_visible(node, false);
    }
}

/// The name of all parts of the door that is on the wall for whoever has come through it.
pub const WAY_BACK: &str = "way-back";

/// Hangs that on the wall behind where one begins, and hides it.
fn on_the_wall(scene: &mut Scene, door: &Shut) {
    let out = SPAWN_EYE.with_y(0.0).normalize_or(Vec3::X);
    let turn = Quat::from_rotation_arc(Vec3::Z, -out);
    let at = Pose3::new(out * (ROOM_RADIUS - 0.06), turn);
    for part in door.hang(scene, at) {
        if let Some(mut node) = scene.node_mut_by_id(part) {
            node.set_name(WAY_BACK);
        }
        scene.set_visible(part, false);
    }
}

/// What lies about to be played with, what the goggles show, and the goggles themselves.
fn loose_things(scene: &mut Scene, extras: &Extras, gameplay: &mut Gameplay) {
    let stuff = &extras.stuff;
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    // Nobody is meant to explain the ball. It hangs over the puddle by the slide, in reach.
    let mut ball = things::beach_ball(
        scene,
        stuff,
        [0xb8402f, 0x2f6c88],
        at(-3.0, 1.75, -0.05, 0.6),
    );
    ball.nature.gravity = Nature::HOVERS.gravity;
    in_the_sky(scene, stuff);
    on_the_wall(scene, &extras.way_back);
    gameplay.items.extend([
        ball,
        things::bucket(scene, stuff, at(-3.65, 0.13, -0.3, 0.9)),
        things::duck(scene, stuff, 1.5, at(2.75, 0.0675, -0.75, 2.4)),
        things::bottle(scene, at(-1.75, 0.12, 3.45, 0.2)),
    ]);
    // A ship's bell by the stairs that answers to anything thrown at it.
    let toll = dir(2.62);
    let (bell, swings) = things::bell(
        scene,
        stuff,
        toll * 4.72 + Vec3::Y * 2.25,
        -toll,
        gameplay.marks.len(),
    );
    gameplay.marks.push(bell);
    gameplay.effects.extend(swings);

    let pose = Pose3::new(
        extras.desk.0 + Vec3::Y * viewer::REST,
        Quat::from_rotation_y(0.28) * extras.desk.1,
    );
    gameplay.goggles = Some(Found {
        objective: "Somebody left something on the desk.",
        locked: "The slide is shut again",
        ..viewer::spawn(scene, pose)
    });
    // What goes down the stairs comes back by itself: there is no way down after it.
    let Rect(x0, z0, x1, z1) = STAIR;
    let (foot, rim) = (Vec3::new(x0, -3.0, z0), Vec3::new(x1, -0.05, z1));
    gameplay.pits.push((foot, rim));

    // The summer the park was full: flags across the dome, and nothing has grown in yet.
    let strings = [(0.15_f32, 2.5_f32), (1.6, 4.0), (3.1, 5.6), (4.7, 7.0)].map(|(a, b)| {
        let end = |angle: f32| dir(angle) * 4.8 + Vec3::Y * 3.55;
        (end(a), end(b), 0.55)
    });
    let shown = |node| Effect::new(Trigger::Then, 0.0, EffectKind::Show(node));
    gameplay.effects.extend(
        things::buntings(scene, stuff, &strings)
            .into_iter()
            .map(shown),
    );
    for name in [
        "leaf-litter",
        "ivy",
        "ivy-stems",
        "floor-dirt",
        "store-tarp",
        "floor-papers",
    ] {
        let effects = kit::only(scene, name, Trigger::Now);
        gameplay.effects.extend(effects);
    }

    for (name, hex) in [
        ("ring-girder", 0x5d7a6c_u32),
        ("stair-rim", 0x5d7a6c),
        ("railing", 0xe4ddca),
        ("wall-pipes", 0xd8d0ba),
        ("scope-iron", 0xe4ddca),
    ] {
        let effects = kit::swap(scene, name, (Trigger::Now, Trigger::Then), |own| {
            kit::repainted(own, hex, 0.4)
        });
        gameplay.effects.extend(effects);
    }
    for (name, by) in [
        ("floor", 1.35),
        ("floorwet", 1.35),
        ("floordrip", 1.35),
        ("wall", 1.35),
        ("desk", 1.4),
    ] {
        let effects = kit::swap(scene, name, (Trigger::Now, Trigger::Then), |own| {
            kit::scrubbed(own, by)
        });
        gameplay.effects.extend(effects);
    }

    // The dome had a coat of paint, and the signs all of their letters.
    for (name, hex) in [("dome", 0x9fae9f_u32), ("dome-frame", 0x5d7a6c)] {
        let effects = kit::swap(scene, name, (Trigger::Now, Trigger::Then), |own| {
            kit::repainted(own, hex, 0.55)
        });
        gameplay.effects.extend(effects);
    }
    let signs = extras.signs;
    let effects = kit::swap(scene, "wayfinding", (Trigger::Now, Trigger::Then), |own| {
        own.with_albedo_map(signs).with_color_hex(0xd8d2c6)
    });
    gameplay.effects.extend(effects);
    super::sky::clear_of_the_pier(scene);

    // The slide that leads nowhere on the map is the wrong colour from its lip to its far end.
    let grime = extras.grime;
    for (name, colour) in [("tube", 0xc9a83e_u32), ("tube-ride", 0xd2ab3a)] {
        let effects = kit::swap(scene, name, (Trigger::Park, Trigger::Astray), |own| {
            let mut wrong = own;
            if name == "tube" {
                return wrong.with_color_hex(colour);
            }
            // Drawn unlit, like the teal it stands in for, and as bright.
            let bright = own.color.iter().sum::<f32>() / 3.0;
            let tint = StandardMaterial::from_hex(colour).color;
            wrong.color = tint.map(|c| c * bright * 1.25);
            wrong.albedo_map = grime.albedo_map;
            wrong
        });
        gameplay.effects.extend(effects);
    }
}

/// The walk of the second lap: to the desk, the goggles, and the slide that is the wrong colour.
pub fn second_lap(_visit: &Visit) -> Vec<Step> {
    // Where `desk.rs` leaves its clear spot.
    let desk = dir(0.535);
    let spot = desk * 4.36 + Vec3::Y * 0.84;
    let mouth = wall_point(SLIDE_ANGLE, 4.42, MOUTH_HEIGHT);
    let side = dir(SLIDE_ANGLE + FRAC_PI_2);
    let slide = mouth - Vec3::Y * 0.3;
    vec![
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(2.4, 0.0, -1.9)),
        Step::LookAt(slide),
        Step::Shot("shut-again"),
        Step::WalkTo(desk * 3.45),
        Step::LookAt(spot),
        Step::Wait(0.3),
        Step::Shot("goggles"),
        Step::Film {
            name: "switch-on",
            frames: 10,
            every: 0.07,
        },
        Step::Interact,
        Step::Wait(1.4),
        Step::LookAt(Vec3::new(-2.0, 3.0, -0.5)),
        Step::Shot("then"),
        Step::Film {
            name: "switch-off",
            frames: 6,
            every: 0.05,
        },
        Step::Goggles,
        Step::Wait(0.6),
        Step::Shot("now"),
        Step::WalkTo(Vec3::new(2.2, 0.0, -1.4)),
        Step::WalkTo(dir(SLIDE_ANGLE) * 1.6 + side * 0.9),
        Step::LookAt(mouth + dir(SLIDE_ANGLE) * 1.5 - Vec3::Y * 0.3),
        Step::Shot("wrong-colour"),
        Step::WalkTo(Vec3::new(mouth.x, 0.0, mouth.z) - dir(SLIDE_ANGLE) * 0.7),
    ]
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
        .with_color_hex(0xd85842)
        .with_roughness(0.64)
        .with_metallic(0.15);
    let cream = mats
        .rust
        .with_color_hex(0xe4d6be)
        .with_roughness(0.72)
        .with_metallic(0.05);

    // --- The valve: a riser from the floor into the wall, right of the slide mouth. --------
    let foot = outward * 4.3 + tangent * 1.85;
    let body = foot + Vec3::Y * 0.98;
    let mut pipe = Parts::new();
    pipe.rod(foot, body + Vec3::Y * 0.02, 0.045, 14)
        .rod(body, body + outward * 0.75, 0.045, 14)
        .rod(foot, foot + Vec3::Y * 0.03, 0.085, 14)
        .rod(body + outward * 0.1, body + outward * 0.13, 0.08, 14)
        .rod(body + outward * 0.32, body + outward * 0.36, 0.095, 14);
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
        .cuboid(
            Vec3::new(0.42, 0.072, 0.054),
            Vec3::X * -0.22,
            Quat::IDENTITY,
        )
        .rod(
            Vec3::new(-0.46, 0.0, 0.0),
            Vec3::new(-0.34, 0.0, 0.0),
            0.072,
            12,
        );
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
            angle: -VALVE_TURNS * TAU,
        },
    )];
    // All of it is undone while the goggles wait on the second lap, and done again for them.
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
            .after(0.5)
            .and(Trigger::Unbarred),
        );
    }
    // The zone's own water in the tube and over its lip: dry until the valve is open, then
    // the water film surges out and the trickle drops over the lip.
    for node in kit::find(scene, "tube-water") {
        effects.push(
            Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node))
                .after(0.2)
                .and(Trigger::Unbarred),
        );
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
            .after(0.2)
            .and(Trigger::Unbarred),
        );
    }
    for node in kit::find(scene, "trickle") {
        effects.push(
            Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node))
                .after(0.55)
                .and(Trigger::Unbarred),
        );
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
            .after(0.55)
            .and(Trigger::Unbarred),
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
        nature: Nature::PLAIN,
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
        nature: Nature::PLAIN,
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
        nature: Nature::PLAIN,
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
        Step::Film {
            name: "valve",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(0.3),
        Step::Wind {
            turns: -1.4,
            seconds: 1.3,
        },
        Step::Wait(0.4),
        Step::Wind {
            turns: -1.6,
            seconds: 1.5,
        },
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
            hold: 3.0,
            parts: vec![wheel],
            wheel: Some(Wheel::pawled(-VALVE_TURNS * TAU, 12)),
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
        // The boom is up.
        opens: 2.1,
        solve,
        title: Some(TitleSpot {
            logo: telescope.with_y(4.25),
            facing: spawn.position.with_y(0.0).normalize_or(Vec3::NEG_Z),
            distance: 4.1,
            eye_height: 3.05,
        }),
        ..Gameplay::default()
    }
}
