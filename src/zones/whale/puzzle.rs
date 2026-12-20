//! The puzzle: three lengths of the slide's pipe run are missing and five lie about the hall.
//! Nothing today says which goes where; through the goggles the run is finished, and every length
//! of it has its colour and its name. Then the valve, and the water runs gap by gap to the slide.

use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;

use relic::prelude::*;

use super::clutter::COLOURS;
use super::errand::Swimmer;
use super::pipes::{self, GAPS, HALF};
use super::shell::{BED, river, towards};
use super::site::Site;
use super::{
    BACK_X, FRONT_X, Mats, WALL_X, WALL_Z, air, corner, deck, ground, kit, lamps, passage, route,
    stock, then, tins, toys, water,
};
use crate::interact::bearer::{Bearer, Carrier};
use crate::interact::kit::{Parts, find};
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Nature, Pose3, Socket, Trigger,
};
use crate::interact::things::{self, Stuff};
use crate::interact::wheel::Wheel;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::zone::Collider;

/// Index into [`COLOURS`] of each loose length, in the order of the items: first the three that
/// belong to the gaps, from the valve to the slide, then two that fit nowhere.
pub const LENGTHS: [usize; 5] = [0, 2, 1, 3, 4];
/// The steps: each gap's length is drawn home, which takes that it is there, and last of all the
/// valve. The first that can be done is what the player is told, so a length that hangs in its
/// gap comes before the next one to look for.
const DRAW: [usize; 3] = [0, 1, 2];
const FIT: [usize; 3] = [3, 4, 5];
const VALVE: usize = 6;
/// Times the valve's wheel goes round.
const VALVE_TURNS: f32 = 2.0;
/// What every gap says to a length that is not its own, and the valve to somebody too early.
const NOT_YET: &str = "The run does not join up";

/// What the rest of the hall hands over to be played with.
pub struct Props {
    /// The valve's wheel and the slide's gate.
    pub wheel: NodeId,
    pub gate: NodeId,
    pub site: Site,
    /// Materials.
    pub mats: Mats,
    pub stuff: Stuff,
    /// The drawings, the signs, polystyrene, and the whale as it left the mould.
    pub plates: StandardMaterial,
    pub signs: StandardMaterial,
    /// The labels of the paint tins.
    pub tins: StandardMaterial,
    pub foam: StandardMaterial,
    /// What is stencilled and scratched on the loose lengths.
    pub words: StandardMaterial,
    /// The drawings again, as paper that has two sides.
    pub paper: StandardMaterial,
    pub green: then::Green,
    /// What moves through the air besides the whale.
    pub loose: air::Shared,
    /// What lifts the lengths and holds them, and what the valve lets run.
    pub rig: pipes::rig::Shared,
    pub flow: water::Shared,
    /// The work lamps among the spot lights, and the lamp over the slide among the point lights.
    pub floods: Vec<usize>,
    pub way: usize,
    /// The ring and the chair at the pool in the wall.
    pub odd: Vec<NodeId>,
    /// What floats down the river of 1988.
    pub afloat: then::Afloat,
    /// How the whale swims, and her bones.
    pub swimmer: Rc<RefCell<Swimmer>>,
    pub skeleton: Skeleton,
}

/// Over everybody's head, off the deck and over it: on the tie beams, the rock, the slides, the
/// hooter's shelf, and on the panels round the two tubes. What is left up there comes back by itself.
const OUT_OF_REACH: [(Vec3, Vec3); 4] = [
    (
        Vec3::new(BACK_X - 1.6, 2.0, -WALL_Z),
        Vec3::new(BACK_X + 1.6, 2.8, -WALL_Z + 0.9),
    ),
    (
        Vec3::new(FRONT_X - 1.6, 2.0, WALL_Z - 0.9),
        Vec3::new(FRONT_X + 1.6, 2.8, WALL_Z),
    ),
    (
        Vec3::new(deck::EDGE + 0.3, 2.75, -WALL_Z),
        Vec3::new(WALL_X, 12.0, WALL_Z),
    ),
    (
        Vec3::new(-WALL_X, deck::TOP + 2.0, -WALL_Z),
        Vec3::new(deck::EDGE + 0.3, 12.0, WALL_Z),
    ),
];

/// The length that the whale has on her pallet.
const CARRIED: usize = 1;

/// Where each loose length lies at first.
fn homes(swimmer: &Swimmer) -> [Pose3; 5] {
    let lie = |at: Vec3, yaw: f32| Pose3::new(at + Vec3::Y * 0.186, Quat::from_rotation_y(yaw));
    [
        lie(Vec3::new(-12.7, deck::TOP, -5.4), 1.15),
        swimmer.seat(),
        lie(Vec3::new(7.5, BED, river(7.5).0 - 0.1), -0.55),
        lie(Vec3::new(-7.5, 0.0, 7.3), 0.9),
        lie(Vec3::new(10.35, 0.0, 7.45), 0.42),
    ]
}

/// One length as an item, its `small` parts and what is written on it (`words`) apart from its shell.
fn length(
    scene: &mut Scene,
    shell: StandardMaterial,
    (small, words): (StandardMaterial, StandardMaterial),
    home: Pose3,
) -> Item {
    let [body, fittings] = pipes::length(0.0);
    let parts = [
        (body, shell, "length-pipe"),
        (fittings, small, "length-fittings"),
        (pipes::marks(), words, "length-marks"),
    ]
    .into_iter()
    .map(|(mesh, look, name)| {
        scene.add(
            Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_cast_shadow(name == "length-pipe")
                .with_position(home.position)
                .with_rotation(home.rotation),
        )
    })
    .collect();
    Item {
        name: "length of pipe",
        parts,
        half: Vec3::new(HALF - 0.014, 0.184, 0.184),
        home,
        mass: 7.0,
        // Under the arm, its far end low and ahead.
        hold: Quat::from_rotation_arc(Vec3::X, Vec3::new(-0.16, 0.12, -0.98).normalize()),
        nature: Nature::PLAIN.with_bounce(0.16).with_density(0.7),
    }
}

/// The three gaps: each has a socket for its own length and one that answers for all the others.
pub fn sockets() -> Vec<Socket> {
    const OTHERS: [&[usize]; 3] = [&[1, 2, 3, 4], &[0, 2, 3, 4], &[0, 1, 3, 4]];
    const OWN: [&[usize]; 3] = [&[0], &[1], &[2]];
    let mut sockets = Vec::new();
    for (k, x) in GAPS.into_iter().enumerate() {
        let rest = Pose3::new(pipes::on(x), Quat::IDENTITY);
        // Once it is filled this stands in front of the smaller sphere of the second socket.
        let filled = Collider::aabb(
            rest.position - Vec3::new(HALF, 0.42, 0.40),
            rest.position + Vec3::new(HALF, 0.36, 0.40),
        );
        let gap = |accepts, radius, step, solid| Socket {
            name: "gap in the run",
            verb: "Fit",
            accepts,
            rest,
            focus: rest.position,
            radius,
            step,
            missing: "A length of pipe is missing here",
            solid,
        };
        sockets.push(gap(OWN[k], 0.55, FIT[k], Some(filled)));
        sockets.push(gap(OTHERS[k], 0.30, VALVE, None));
    }
    sockets
}

/// The puzzle's steps.
pub fn steps() -> PuzzleDef {
    let gap = StepDef::new("There is no water in the slide")
        .plainly("Three lengths of the slide's pipe run are missing");
    let draw = |k: usize| {
        StepDef::new("Draw the pipe home")
            .plainly("Turn the small wheel on the flange beside it")
            .after(1 << FIT[k], "There is nothing in the gap")
            .with_toast("It bolts up")
    };
    PuzzleDef {
        steps: vec![
            draw(0),
            draw(1),
            draw(2),
            gap,
            gap,
            gap,
            StepDef::new("Turn the water on")
                .plainly("Open the valve at the end of the run")
                .after(0b111, NOT_YET)
                .with_toast("Water"),
        ],
        locked: "The slide is dry",
        solved_objective: "Ride the slide",
        solved_toast: "",
    }
}

/// Takes out of the shadow passes what throws none to be seen: the skin of the walls and the floor,
/// which stand before a shell that throws theirs, whatever lies flat on them, and tools as small as
/// a hand. Runs after the bake, which had all of it.
fn unburden(scene: &mut Scene) {
    const FLAT: [&str; 3] = ["wall-block", "floor", "tube-panel"];
    const SMALL: [&str; 9] = [
        "brush-band",
        "brush-hair",
        "brush-handle",
        "plane-iron",
        "trowel-blade",
        "level-body",
        "hammer-shaft",
        "offcut",
        "hooter-plate",
    ];
    let mut idle: Vec<NodeId> = FLAT
        .iter()
        .chain(&SMALL)
        .flat_map(|name| find(scene, name))
        .collect();
    let site = find(scene, "today");
    let flat = |m: &&MeshEntry| {
        let Geometry::Custom(mesh) = &m.geometry else {
            return false;
        };
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for v in &mesh.vertices {
            low = low.min(v.pos.into());
            high = high.max(v.pos.into());
        }
        (high - low).min_element() < 0.13 && site.contains(&m.node)
    };
    idle.extend(scene.meshes().iter().filter(flat).map(|m| m.node));
    for node in idle {
        things::unshadowed(scene, node);
    }
}

/// Builds everything that is played with. Runs after the bake.
pub fn build(scene: &mut Scene, props: &Props) -> Gameplay {
    unburden(scene);
    ground::run_out(scene);
    tins::smooth(scene, &props.mats);
    corner::press(scene, &props.mats);
    stock::drape(scene, &props.mats);
    passage::hang_the_board(scene);
    let Props {
        wheel,
        gate,
        site,
        mats,
        stuff,
        ..
    } = props;
    lamps::turn_down(scene);
    let looks = (pipes::fittings(scene), props.words);
    let mut items: Vec<Item> = homes(&props.swimmer.borrow())
        .into_iter()
        .zip(LENGTHS)
        .map(|(home, colour)| {
            let shell = mats
                .fibre
                .with_color_hex(COLOURS[colour])
                .with_clearcoat(0.55, 0.20);
            length(scene, shell, looks, home)
        })
        .collect();
    items.extend(toys::items(scene, props));
    let mut effects = Vec::new();
    lamps::way_on(scene, props.way, &mut effects);

    for (k, step) in FIT.into_iter().enumerate() {
        pipes::fit::swung(&mut effects, step, k);
        pipes::fit::drawn(&mut effects, k, k);
    }
    *props.rig.borrow_mut() = Some(pipes::rig::build(scene, &mut effects, looks.0, FIT));
    let upright =
        |scene: &Scene, node: NodeId| scene.world_matrix(node).to_scale_rotation_translation().1;
    effects.push(Effect::new(
        Trigger::Holding(OPENS),
        0.0,
        EffectKind::Turn {
            node: *wheel,
            base: upright(scene, *wheel),
            axis: Vec3::Z,
            angle: VALVE_TURNS * TAU,
        },
    ));
    *props.flow.borrow_mut() = Some(water::build(
        scene,
        &mut effects,
        stuff.plastic(0xe9f5f5).with_roughness(0.12),
    ));
    effects.push(
        Effect::new(
            Trigger::Solved,
            1.7,
            EffectKind::Turn {
                node: *gate,
                base: Quat::IDENTITY,
                axis: Vec3::Y,
                angle: 1.92,
            },
        )
        .after(water::ARRIVES - 0.9),
    );
    let (mut playthings, marks, more) = toys::toys(scene, site, &props.loose);
    effects.extend(more);
    air::build(scene, stuff, props.paper, &items, &props.loose);
    effects.extend(then::build(scene, props, &mut items, &mut playthings));

    Gameplay {
        display_name: "Phase Two",
        exit_name: "slide",
        items,
        then_names: then::CALLED,
        sockets: sockets(),
        fixtures: fixtures(*wheel),
        toys: playthings,
        marks,
        effects,
        puzzle: steps(),
        gate: vec![passage::gate()],
        opens: water::ARRIVES + 0.8,
        pits: OUT_OF_REACH.to_vec(),
        bearers: vec![Carrier {
            item: CARRIED,
            calls: toys::CALLS.to_vec(),
            passing: "She does not stop for you",
            by: props.swimmer.clone(),
        }],
        solve: route::solve(),
        ..Gameplay::default()
    }
}

/// The fixture that is the valve, after the clamps of the three gaps.
const OPENS: usize = GAPS.len();

/// What is turned by hand: the clamps' wheels and the valve's, which is `wheel`.
fn fixtures(wheel: NodeId) -> Vec<Fixture> {
    let clamp = |k: usize| {
        let (wheel, hold) = pipes::draw::wheel(k);
        Fixture {
            name: "pipe",
            verb: "Draw home",
            focus: pipes::draw::hub(GAPS[k]),
            radius: 0.20,
            step: DRAW[k],
            hold,
            parts: Vec::new(),
            wheel: Some(wheel),
        }
    };
    let mut all: Vec<Fixture> = (0..GAPS.len()).map(clamp).collect();
    all.push(Fixture {
        name: "valve",
        verb: "Open",
        focus: pipes::WHEEL,
        radius: 0.30,
        step: VALVE,
        hold: 3.6,
        parts: vec![wheel],
        wheel: Some(Wheel {
            travel: VALVE_TURNS * TAU,
            teeth: 0,
        }),
    });
    all
}

/// Where a sign on the back wall hangs: in front of the blocks by `out`.
pub fn on_wall(x: f32, y: f32, out: f32) -> Vec3 {
    Vec3::new(x, y, -WALL_Z + out)
}

/// The names of the lengths as they were: a plate over every gap, [`Trigger::Then`] only.
pub fn plate(k: usize, x: f32) -> (Parts, MeshData) {
    let at = on_wall(x, pipes::plate_y(), 0.012);
    let mut back = Parts::new();
    back.block(Vec3::new(0.50, 0.235, 0.010), 0.003, at, Quat::IDENTITY);
    let y = 520.0 + 160.0 * k as f32;
    let face = |u: f32, v: f32| {
        let p = at + Vec3::new((u - 0.5) * 0.494, (0.5 - v) * 0.2245, 0.0058);
        (
            p,
            [
                (1697.0 + 328.0 * u) / 2048.0,
                (y + 1.0 + 148.0 * v) / 1024.0,
            ],
        )
    };
    (back, towards(kit::sheet(1, 1, face), Vec3::Z))
}
