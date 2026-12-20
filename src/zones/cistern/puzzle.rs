//! The cistern's puzzle. The winding gear of the way out has lost its handwheel, which lies in a
//! rowing boat on the ceiling. Set both gauges to the level the boatman used, which only August
//! 1988 still shows, and the water comes down with the boats on it, near enough to reach in.

use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;

use relic::prelude::*;

use super::fittings::Bulb;
use super::life::{Added, Signals};
use super::liquid::Clear;
use super::loose::Paint;
use super::signs::{self, LEVEL};
use super::valves::{self, BANDS, TURN, Valve};
use super::{
    BELL, DESCENT, EAST, HIGH, LOW, Mats, NORTH, NOTICE, SOUTH, SPRING, WEST, ferry, fx, glass,
    mouths, pail, penstock, play, splash, streams, then, toll, winch,
};
use crate::interact::PuzzleBuilder;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{
    Code, Effect, EffectKind, Fixture, Gameplay, Pose3, Socket, Toy, Trigger, Water,
};
use crate::interact::things::Stuff;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::zone::Collider;

/// The bands the two gauges want, counted from the lowest: the inlet's and the outlet's.
pub(super) const RIGHT: [u8; 2] = [3, 1];
/// Where they stand when the player comes.
const FOUND: [u8; 2] = [1, 4];

/// Toys by index.
const TAP: usize = 2;
const SWITCH: usize = 3;

/// What the zone hands over.
pub(super) struct Plan {
    pub(super) mats: Mats,
    pub(super) stuff: Stuff,
    pub(super) paint: Paint,
    pub(super) enamel: StandardMaterial,
    pub(super) notice: StandardMaterial,
    /// The boatmen's tag, after forty years.
    pub(super) tag: StandardMaterial,
    pub(super) water: NodeId,
    pub(super) valves: [Valve; 2],
    /// Where the three boats lie and how far they reach.
    pub(super) boats: Vec<(Vec2, Vec2)>,
    pub(super) tap: NodeId,
    /// What stands for the bucket's stream in the baked hall.
    pub(super) pail: NodeId,
    pub(super) lever: (NodeId, Vec3),
    pub(super) signals: Signals,
    pub(super) lamps: Vec<Bulb>,
    /// The meshes of the boat that the one beyond the railings is like.
    pub(super) ferry: Vec<NodeId>,
    pub(super) inbox: Rc<RefCell<Option<Added>>>,
}

/// The builder the zone stores, with the gauges wanting the bands `right`.
pub(super) fn plan(plan: Plan, right: [u8; 2]) -> PuzzleBuilder {
    Box::new(move |scene: &mut Scene| build(scene, plan, right))
}

/// The volumes the loose things float in: one in each boat, along its bottom boards, and the
/// water itself, over the platform only, so that what goes over the railings is gone and comes
/// back.
fn waters(boats: &[(Vec2, Vec2)]) -> Vec<Water> {
    let lid = SPRING + 1.9;
    boats
        .iter()
        .map(|(at, reach)| Water {
            min: Vec3::new(at.x - reach.x, HIGH - play::IN_BOAT, at.y - reach.y),
            max: Vec3::new(at.x + reach.x, lid, at.y + reach.y),
            flipped: true,
            follows: Some(0),
        })
        .chain([Water {
            min: Vec3::new(WEST - 0.25, HIGH, NORTH),
            max: Vec3::new(EAST, lid, SOUTH + 0.25),
            flipped: true,
            follows: Some(0),
        }])
        .collect()
}

fn effects(plan: &Plan, water: Vec3, right: [u8; 2]) -> Vec<Effect> {
    let toy = |toy: usize, state: u8| Trigger::Toy { toy, state };
    // First, so that the waters can follow it.
    let mut effects = vec![
        Effect::new(
            toy(0, right[0]),
            DESCENT,
            EffectKind::Move {
                node: plan.water,
                from: water,
                to: water.with_y(LOW),
            },
        )
        .and(toy(1, right[1])),
    ];
    for (toy, valve) in plan.valves.iter().enumerate() {
        effects.push(Effect::new(
            Trigger::Used(toy),
            0.0,
            EffectKind::Dial {
                toy,
                node: valve.dial,
                base: Quat::IDENTITY,
                axis: Vec3::Z,
                angle: TAU / f32::from(BANDS),
            },
        ));
    }
    effects.push(Effect::new(
        Trigger::Used(TAP),
        0.0,
        EffectKind::Dial {
            toy: TAP,
            node: plan.tap,
            base: Quat::IDENTITY,
            axis: Vec3::X,
            angle: TAU * 0.75,
        },
    ));
    let signal = |node: NodeId| EffectKind::Move {
        node,
        from: Vec3::ZERO,
        to: Vec3::X,
    };
    let signals = plan.signals;
    effects.extend([
        Effect::new(
            toy(SWITCH, 1),
            0.25,
            EffectKind::Turn {
                node: plan.lever.0,
                base: Quat::from_rotation_x(0.7),
                axis: Vec3::X,
                angle: -1.4,
            },
        ),
        Effect::new(toy(TAP, 1), 0.5, signal(signals.tap)),
        Effect::new(toy(SWITCH, 1), 6.5, signal(signals.line)),
        Effect::new(Trigger::Struck(0), 0.3, signal(signals.struck)),
        Effect::new(Trigger::Then, 0.0, signal(signals.then)),
        Effect::new(Trigger::Holding(0), 0.0, signal(signals.wound)),
        Effect::new(
            Trigger::Holding(0),
            0.0,
            EffectKind::TurnItem {
                item: 0,
                axis: Vec3::X,
                angle: winch::WHEEL.travel,
            },
        ),
    ]);
    effects
}

fn build(scene: &mut Scene, plan: Plan, right: [u8; 2]) -> Gameplay {
    let water = scene.world_position(plan.water);
    mouths::flanges(scene);
    let clear = Clear::new();
    let mut added = Added {
        splashes: splash::build(scene, &clear),
        toll: Some(toll::build(scene, &plan.lamps)),
        ferry: Some(ferry::build(scene, &plan.stuff, &plan.ferry)),
        face: (kit::find(scene, "pail-water").first()).and_then(|disc| fx::face(scene, *disc)),
        spill: Some(pail::spill::build(scene, &clear)),
        boils: kit::find(scene, "boil"),
        ..Added::default()
    };
    added.glass = Some(glass::build(scene, &plan.mats, &plan.valves));
    added.winch = Some(winch::build(scene, &plan.mats));
    streams::build(scene, &plan.valves, plan.pail, &clear, &mut added);
    let mut items = vec![play::handwheel(scene, &plan.mats, plan.boats[0].0)];
    items.extend(play::things(
        scene,
        (&plan.stuff, &plan.mats, &plan.paint),
        &mut added,
        plan.boats[0].0,
    ));
    added.things = items
        .iter()
        .filter_map(|item| {
            Some((
                *item.parts.first()?,
                item.home.position.y,
                item.nature.density >= 1.0,
                // A lifebuoy throws up more than a duck.
                (item.half.max_element() / 0.12).sqrt().clamp(0.9, 1.45),
            ))
        })
        .collect();
    plan.inbox.replace(Some(added));

    signs::hang(scene, plan.notice, NOTICE, 0.56);
    for valve in &plan.valves {
        signs::fallen(scene, plan.tag, valve.face, valve.out);
    }
    for name in ["now-sign", "now-tag", "then-sign", "sign-back"] {
        signs::gather(scene, name);
    }

    // The boatman's tags. Nobody can see today where they hung: the holes beside every band are
    // the same.
    let (face, back) = signs::plate(LEVEL, 0.3);
    for (valve, band) in plan.valves.iter().zip(right) {
        let pose = Pose3::new(valve.tag(band), Quat::from_rotation_arc(Vec3::Z, valve.out));
        for (mesh, material) in [(&face, plan.enamel), (&back, plan.mats.iron)] {
            let mut tag = Parts::new();
            tag.add(mesh, Mat4::IDENTITY);
            let node = tag.spawn(scene, material, "then-tag", pose);
            scene.set_visible(node, false);
        }
    }

    let mut effects = effects(&plan, water, right);
    let (bell, swings) = play::bell(scene, &plan.stuff, 0);
    effects.extend(swings);
    effects.extend(then::effects(scene, &plan.mats));

    let wheel = |n: usize, name: &'static str| Toy {
        name,
        verb: "Turn",
        focus: plan.valves[n].hub,
        radius: 0.26,
        parts: vec![plan.valves[n].wheel],
        states: BANDS,
        start: FOUND[n],
        wheel: Some(TURN),
    };
    let spindle = penstock::SPINDLE;
    Gameplay {
        display_name: "The Cistern",
        exit_name: "slide",
        pail: kit::find(scene, "now-pail").first().copied(),
        items,
        sockets: vec![Socket {
            name: "winding gear",
            verb: "Fit the handwheel",
            accepts: &[0],
            rest: Pose3::new(
                spindle + Vec3::X * 0.04,
                Quat::from_rotation_arc(Vec3::Z, Vec3::X),
            ),
            // Wherever the gate is in reach, so is the place for its wheel.
            focus: spindle + Vec3::X * 0.04,
            radius: 0.32,
            step: 1,
            missing: "The winding gear has lost its handwheel",
            solid: None,
        }],
        fixtures: vec![Fixture {
            name: "gate",
            verb: "Wind up",
            focus: spindle + Vec3::X * 0.04,
            radius: 0.28,
            step: 2,
            hold: 5.4,
            parts: Vec::new(),
            wheel: Some(winch::WHEEL),
        }],
        toys: vec![
            wheel(0, "inlet wheel"),
            wheel(1, "outlet wheel"),
            Toy {
                name: "tap",
                verb: "Turn",
                focus: pail::TAP,
                radius: 0.2,
                parts: vec![plan.tap],
                states: 2,
                start: 1,
                wheel: None,
            },
            Toy {
                name: "lamp switch",
                verb: "Throw",
                focus: plan.lever.1,
                radius: 0.24,
                parts: vec![plan.lever.0],
                states: 2,
                start: 0,
                wheel: None,
            },
        ],
        codes: vec![Code {
            dials: vec![(0, right[0]), (1, right[1])],
            step: 0,
        }],
        marks: vec![bell],
        waters: waters(&plan.boats),
        goggles: None,
        effects,
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The boat is out of reach")
                    .plainly("Set both gauges to the boatman's level")
                    .with_toast("The water is coming down"),
                StepDef::new("The gate has lost its wheel")
                    .plainly("Fetch the handwheel out of the boat and fit it on the winding gear"),
                StepDef::new("Wind up the gate")
                    .after(0b10, "The winding gear has lost its handwheel"),
            ],
            locked: "The gate is down",
            solved_objective: "Take the yellow slide",
            solved_toast: "The gate is up",
        },
        colliders: Vec::new(),
        gate: vec![Collider::aabb(
            Vec3::new(WEST - 0.3, 0.0, mouths::EXIT_Z - 1.1),
            Vec3::new(WEST + 0.08, 2.5, mouths::EXIT_Z + 1.1),
        )],
        solve: solve(&plan.valves, right),
        ..Gameplay::default()
    }
}

/// The scripted solution: look at the gauges through the goggles, learn from one what the wheels
/// do, set the other and then the first, take the wheel out of the boat, wind up the gate and come
/// back.
fn solve(valves: &[Valve; 2], right: [u8; 2]) -> Vec<Step> {
    let half = |n: usize, bands: i8, seconds: f32| Step::Wind {
        turns: f32::from(bands) * valves::TURN.travel / TAU,
        seconds: seconds * f32::from(bands.unsigned_abs()) + f32::from(n == 0) * 0.2,
    };
    // Up is clockwise: the inlet's goes up but for one band, the outlet's comes down.
    let up = (right[0] + BANDS - FOUND[0]) % BANDS;
    let down = (FOUND[1] + BANDS - right[1]) % BANDS;
    let aisle = Vec3::new(-4.4, 0.0, 0.2);
    let reach_in = Vec3::new(0.02, LOW - play::IN_BOAT, -0.03);
    let inlet = Vec3::new(-0.35, 0.0, 6.25);
    let mut steps = vec![
        Step::Wait(0.5),
        Step::Shot("arrive"),
        // Until the room's name has gone from the middle of the picture.
        Step::Wait(4.4),
        Step::WalkTo(inlet),
        Step::LookAt(valves[0].band(2.2)),
        Step::Shot("gauge"),
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("gauge-then"),
        Step::Goggles,
        Step::Wait(0.4),
        Step::LookAt(valves[0].hub.lerp(valves[0].band(1.0), 0.16)),
        Step::Film {
            name: "wheel",
            frames: 12,
            every: 0.15,
        },
        Step::Wait(0.1),
    ];
    if up > 1 {
        steps.push(half(0, up as i8 - 1, 0.75));
    }
    steps.extend([
        Step::Wait(0.15),
        // After the water the turn has sent up the pipe.
        Step::LookAt(
            valves[0]
                .spout()
                .lerp(valves[0].band(5.0), 0.3)
                .with_y(3.75),
        ),
        Step::Wait(0.5),
        Step::Shot("wheel"),
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(0.2, 0.0, 1.0)),
        Step::WalkTo(Vec3::new(-0.25, 0.0, -1.9)),
        Step::LookAt(valves[1].hub),
    ]);
    if down > 0 {
        steps.extend([half(1, -(down as i8), 0.8), Step::Wait(0.6)]);
    }
    steps.extend([
        Step::WalkTo(Vec3::new(0.2, 0.0, 1.0)),
        Step::WalkTo(inlet),
        Step::LookAt(valves[0].hub),
    ]);
    if up > 0 {
        steps.push(half(0, 1, 0.75));
    }
    steps.extend([
        // All of it from one place, down the hall, with its piers and a boat to measure it by.
        Step::LookAt(Vec3::new(0.1, 3.35, -3.0)),
        Step::Film {
            name: "water-down",
            frames: 12,
            every: 0.80,
        },
        Step::Wait(9.4),
        Step::Shot("water-down"),
        Step::WalkTo(Vec3::new(0.5, 0.0, 0.75)),
        Step::LookAt(reach_in),
        Step::Wait(0.2),
        Step::Shot("in-the-boat"),
        Step::Interact,
        Step::Wait(0.6),
        Step::WalkTo(aisle),
        Step::WalkTo(Vec3::new(-4.70, 0.0, -2.72)),
        Step::LookAt(penstock::SPINDLE),
        Step::Interact,
        Step::Wait(0.8),
        Step::Film {
            name: "gate",
            frames: 15,
            every: 0.44,
        },
        // Half a turn, a rest in which the pawl holds it, and on.
        Step::Wait(0.3),
        Step::Wind {
            turns: -0.62,
            seconds: 1.0,
        },
        Step::Wait(0.8),
        Step::Wind {
            turns: -1.4,
            seconds: 1.8,
        },
        Step::Wait(0.25),
        Step::Wind {
            turns: -1.6,
            seconds: 2.0,
        },
        Step::Wait(0.3),
        Step::LookAt(Vec3::new(-7.0, 1.5, -4.2)),
        Step::Wait(0.3),
        Step::Shot("gate-up"),
        Step::WalkTo(aisle),
        Step::WalkTo(Vec3::new(0.0, 0.0, 0.6)),
        Step::WalkTo(Vec3::new(0.0, 0.0, SOUTH - 1.7)),
    ]);
    steps
}

/// What is there to play with, and then the way out. Starts at the arrival with the water down.
pub(super) fn tour(valves: &[Valve; 2], lever: Vec3, exit: Vec3) -> Vec<Step> {
    let film = |name: &'static str, frames: u8, every: f32| Step::Film {
        name,
        frames,
        every,
    };
    let rack = |along: f32| Vec3::new(WEST + 0.02, 1.84, 4.55 + along);
    let open = Vec3::new(-4.5, 0.0, 0.9);
    // Beside the bay where a lantern floats, so that what is thrown is seen from the side: where
    // to throw so that it gets there, and where that is.
    let beside = Vec3::new(-4.5, 0.0, 2.5);
    let throw = Vec3::new(-4.5, 4.2, -1.4);
    let there = Vec3::new(-4.5, 4.7, 0.0);
    vec![
        Step::LookAt(Vec3::new(0.0, 2.4, 0.0)),
        Step::Goggles,
        Step::Wait(0.7),
        Step::Shot("then"),
        Step::Goggles,
        // The water goes up again.
        Step::WalkTo(Vec3::new(0.2, 0.0, 1.0)),
        Step::WalkTo(Vec3::new(-0.25, 0.0, -1.9)),
        Step::LookAt(valves[1].hub),
        Step::Interact,
        film("water-up", 10, 0.9),
        Step::WalkTo(Vec3::new(0.3, 0.0, 4.4)),
        Step::LookAt(Vec3::new(0.0, 3.4, -3.0)),
        Step::Wait(4.15),
        // The bucket, which goes over for the first time since the water came to rest: half a
        // second into the film. Far enough back to have it, what it throws and where that lands
        // in one picture.
        Step::WalkTo(Vec3::new(-0.1, 0.0, 5.75)),
        Step::LookAt(pail::PIVOT + Vec3::new(0.3, 1.0, 0.0)),
        Step::Wait(1.45),
        film("bucket", 21, 0.11),
        Step::Wait(0.85),
        Step::Shot("bucket"),
        Step::Wait(0.65),
        Step::Shot("wash"),
        Step::Wait(1.6),
        // Light and heavy.
        Step::WalkTo(Vec3::new(0.2, 0.0, 0.6)),
        Step::WalkTo(open),
        Step::WalkTo(Vec3::new(-5.75, 0.0, 3.4)),
        Step::LookAt(rack(0.1)),
        Step::Shot("rack"),
        Step::LookAt(rack(-0.79)),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(beside),
        Step::LookAt(throw),
        film("weight", 12, 0.16),
        Step::Throw,
        Step::Wait(0.2),
        Step::LookAt(there),
        Step::Wait(2.3),
        // The mug, which fills, and the belt, which does not.
        Step::WalkTo(Vec3::new(-5.75, 0.0, 3.4)),
        Step::LookAt(rack(-0.23)),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(beside),
        // It is small: close over one's head.
        Step::LookAt(Vec3::new(-4.45, 4.3, 1.25)),
        film("mug", 12, 0.22),
        Step::Throw,
        Step::Wait(0.15),
        Step::LookAt(Vec3::new(-4.4, 4.7, 1.0)),
        Step::Wait(2.3),
        Step::WalkTo(Vec3::new(-5.75, 0.0, 3.4)),
        Step::LookAt(rack(0.83)),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(beside),
        Step::LookAt(throw),
        film("buoy", 13, 0.16),
        Step::Throw,
        Step::Wait(0.2),
        Step::LookAt(there),
        Step::Wait(2.3),
        Step::Shot("ceiling"),
        // The bell.
        Step::WalkTo(Vec3::new(-5.75, 0.0, 3.4)),
        Step::LookAt(rack(0.34)),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(open),
        Step::WalkTo(Vec3::new(-0.4, 0.0, 0.9)),
        Step::LookAt(BELL + Vec3::Y * 0.1),
        film("bell", 18, 0.16),
        Step::Throw,
        Step::Wait(0.25),
        // The toll runs down the hall.
        Step::LookAt(Vec3::new(0.35, 4.7, -8.0)),
        Step::Wait(4.6),
        // A lantern sent off down the dark aisle.
        Step::WalkTo(Vec3::new(0.6, 0.0, 4.4)),
        Step::WalkTo(Vec3::new(3.6, 0.0, 4.4)),
        Step::WalkTo(Vec3::new(4.3, 0.0, 3.0)),
        Step::LookAt(Vec3::new(3.7, 1.5, 1.6)),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(Vec3::new(5.5, 1.75, -3.0)),
        film("lantern", 5, 0.13),
        Step::Throw,
        Step::Wait(2.0),
        Step::WalkTo(Vec3::new(3.6, 0.0, 4.4)),
        Step::WalkTo(Vec3::new(0.6, 0.0, 4.4)),
        // The lamps down the hall.
        Step::WalkTo(Vec3::new(0.2, 0.0, 1.0)),
        Step::WalkTo(Vec3::new(0.9, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(-0.7, 0.0, -9.4)),
        Step::LookAt(lever),
        Step::Interact,
        // Dark at first, and then one after the other.
        Step::LookAt(Vec3::new(0.0, 2.5, -24.0)),
        Step::Wait(1.2),
        film("lamps", 5, 0.85),
        Step::Wait(5.2),
        Step::Shot("lamps"),
        Step::WalkTo(Vec3::new(-4.5, 0.0, -9.0)),
        Step::WalkTo(Vec3::new(-4.3, 0.0, -4.5)),
        Step::LookAt(Vec3::new(-7.0, 1.4, -4.4)),
        Step::Shot("exit"),
        Step::WalkTo(exit),
    ]
}
