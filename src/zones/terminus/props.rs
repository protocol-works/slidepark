//! What can be taken, used and thrown at Terminus, and what stands in the way.

use relic::prelude::*;

use super::plan::{self, BUOY, CORD, KNOT, SLAB};
use super::rig::{self, Rig};
use super::set::Skins;
use super::state::{self, CLAPPED, ROPE, SIDES, STAIR, Terminus};
use super::{hall, stair, tower};
use crate::interact::film::{Cradle, Deck, FilmSet, Thing, Year, run_by};
use crate::interact::kit::Parts;
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Mark, Nature, Pose3, Toy, Trigger,
};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::Collider;

/// Where the lifebuoy hangs on its post, and how it is turned there.
pub fn buoy() -> Pose3 {
    Pose3::new(
        BUOY + Vec3::new(0.10, 1.36, 0.0),
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    )
}

/// Where the two loose slabs lie: one is the step one gets off the tram by, the other is under
/// somebody's feet.
pub fn lent() -> [Pose3; 2] {
    let half = SLAB.y * 0.5;
    [
        Pose3::new(Vec3::new(-1.86, half + 0.002, 4.62), Quat::IDENTITY),
        Pose3::new(
            plan::SHELTER + Vec3::new(-0.35, half + 0.002, 0.55),
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        ),
    ]
}

/// The plant on the hatch: up is out of the wall there.
pub fn pot() -> Pose3 {
    Pose3::new(
        plan::TOWER + Vec3::new(0.12, plan::HATCH + 0.1, -0.24),
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
    )
}

/// How the ring hangs on the hook.
fn hooked() -> Pose3 {
    Pose3::new(
        plan::hook() - Vec3::Y * 0.36,
        Quat::from_rotation_arc(Vec3::Y, plan::THROUGH[0]),
    )
}

fn slab(scene: &mut Scene, skins: &Skins, home: Pose3) -> Item {
    let node = rig::slab(SLAB.x).spawn(scene, skins.stone, "terminus-lent", home);
    Item {
        name: "step",
        parts: vec![node],
        half: SLAB * 0.5,
        home,
        mass: 24.0,
        hold: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        nature: Nature::PLAIN,
    }
}

/// A plant in a clay pot, half a metre high. Its middle is that of the pot.
fn plant(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let (mut clay, mut leaves) = (Parts::new(), Parts::new());
    clay.turned(
        &[
            (0.0, -0.13),
            (0.085, -0.13),
            (0.115, 0.07),
            (0.135, 0.07),
            (0.135, 0.12),
            (0.115, 0.12),
            (0.105, 0.09),
            (0.0, 0.09),
        ],
        24,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..11 {
        let turn = Quat::from_rotation_y(k as f32 * 2.4);
        let tall = 0.26 + 0.12 * ((k * 5 % 7) as f32 / 6.0);
        let out = 0.10 + 0.13 * ((k * 3 % 5) as f32 / 4.0);
        // A long leaf that bends over.
        leaves.sheet(2, 7, |u, v| {
            let wide = 0.034 * (v * std::f32::consts::PI * 0.92 + 0.2).sin().max(0.0);
            let along = Vec3::new(
                out * v * v + 0.02,
                0.09 + tall * (v - 0.35 * v * v * v),
                0.0,
            );
            let across = Vec3::Z * ((u - 0.5) * 2.0 * wide);
            let fold = Vec3::Y * ((u - 0.5).abs() * 0.02);
            (turn * (along + across + fold), [u, v])
        });
    }
    let clay = clay.spawn(scene, stuff.matt(0xa85a3a), "terminus-pot", home);
    let mut green = stuff.matt(0x4c7a3e);
    green.double_sided = true;
    let leaves = leaves.spawn(scene, green, "terminus-plant", home);
    Item {
        name: "plant",
        parts: vec![clay, leaves],
        half: Vec3::new(0.13, 0.14, 0.13),
        home,
        mass: 2.4,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// Everything. `rig` moves by itself.
pub fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    skins: &Skins,
    rig: &Rig,
    played: &Shared<Terminus>,
) -> (Gameplay, (Vec<NodeId>, NodeId)) {
    let ring = things::lifebuoy(scene, stuff, buoy());
    let [first, second] = lent();
    let slabs = [slab(scene, skins, first), slab(scene, skins, second)];
    let pot = plant(scene, stuff, pot());
    let ball = things::beach_ball(
        scene,
        stuff,
        [0xd8402f, 0x2f7fb8],
        Pose3::new(Vec3::new(-11.4, 0.2, 13.2), Quat::from_rotation_z(0.4)),
    );
    // Today the plant is there for as long as nobody has taken it, and not before there is a tower.
    // The group comes before what it holds.
    let stands = scene.add_group("terminus-pot-here", Transform::default());
    // The ring that lifts the basket, and the plant as today sees it on its wall.
    let mut twins = |item: &Item| -> Vec<NodeId> {
        (item.parts.iter())
            .filter_map(|part| {
                let skin = scene.meshes().iter().find(|m| m.node == *part)?.material;
                crate::interact::kit::twin(scene, *part, skin)
            })
            .collect()
    };
    let [ring_here, pot_here] = [twins(&ring), twins(&pot)];
    for node in &pot_here {
        scene.graph_mut().set_parent(*node, Some(stands));
    }
    let (knot, cord) = rig.handles();
    let [one, two] = slabs;
    let items = vec![ring, one, two, pot, ball];

    let hook = hooked();
    let cradle = Cradle {
        name: "hook",
        verb: "Hang on",
        year: Year::Beside,
        accepts: vec![state::RING],
        wrong: "",
        rest: hook,
        focus: plan::hook(),
        radius: 0.55,
    };
    let effects = pot_here
        .iter()
        .map(|node| Effect::new(Trigger::Here, 0.0, EffectKind::Show(*node)))
        .collect();
    let mut things = vec![Thing::of(Year::Today); state::THINGS];
    things[state::POT] = Thing::of(Year::Beside);
    let (low, high) = bounds();
    let gameplay = Gameplay {
        display_name: "Terminus",
        exit_name: "slide",
        items,
        fixtures: vec![
            Fixture {
                name: "rope",
                verb: "Pull",
                focus: KNOT + Vec3::Y * 0.12,
                radius: 0.34,
                step: ROPE,
                hold: 0.9,
                wheel: None,
                parts: vec![knot],
            },
            Fixture {
                name: "hand",
                verb: "Clap",
                focus: super::cast::PALM,
                radius: 0.30,
                step: CLAPPED,
                hold: 0.0,
                wheel: None,
                parts: Vec::new(),
            },
        ],
        toys: vec![Toy {
            name: "bell cord",
            verb: "Pull",
            focus: CORD,
            radius: 0.26,
            parts: vec![cord],
            states: 1,
            start: 0,
            wheel: None,
        }],
        marks: vec![Mark {
            name: "flap board",
            centre: super::shelter::BOARD,
            radius: 0.62,
            step: None,
            parts: Vec::new(),
        }],
        effects,
        film: Some(FilmSet {
            things,
            cradles: vec![cradle],
            barriers: barriers(),
            decks: decks(),
            machine: Some(run_by(played)),
            apart: true,
            stays_grey: true,
            ..FilmSet::default()
        }),
        puzzle: puzzle(),
        pits: vec![(low, Vec3::new(high.x, -0.9, high.z))],
        bounds: Some((low, high)),
        ..Gameplay::default()
    };
    (gameplay, (ring_here, stands))
}

fn bounds() -> (Vec3, Vec3) {
    (Vec3::new(-30.0, -5.0, -20.0), Vec3::new(4.0, 24.0, 25.0))
}

fn puzzle() -> PuzzleDef {
    let steps = vec![
        StepDef::new("The tram has caught something")
            .plainly("A rope hangs from the pole at the back of the tram"),
        StepDef::new("That is rather high up for a slide")
            .plainly("Something that floats could lift the basket off the slide"),
        StepDef::new("For a moment that was a stair").plainly(
            "Put the diamond on while the steps are up, and hang the missing ones between them",
        ),
        StepDef::new("Somebody up there waters the plants")
            .plainly("Whoever waters the plants put the diamond on at the foot of the tower"),
        StepDef::new("Everybody is here. The clock is shut")
            .plainly("A tram goes when its bell is rung. So might a clock"),
        StepDef::new("Somebody holds up a hand").plainly("It is a hand to be clapped"),
    ];
    PuzzleDef {
        steps,
        locked: "It is shut",
        solved_objective: "The slide",
        solved_toast: "",
    }
}

/// The steps that are floors while time stands still, and what lies on the two lent ones.
fn decks() -> Vec<Deck> {
    let solid = |centre: Vec3, size: Vec3| Deck {
        solids: vec![Collider::cuboid(centre, size)],
    };
    let mut decks: Vec<Deck> = (stair::LEAP.into_iter())
        .map(|k| {
            let (top, size) = plan::stair(k);
            solid(top - Vec3::Y * size.y * 0.5, size)
        })
        .collect();
    let film = SLAB.with_y(stair::FILM * 2.0);
    let over = Vec3::Y * (SLAB.y * 0.5 + stair::FILM + 0.002);
    decks.extend([solid(over, film), solid(over, film)]);
    decks
}

/// The walls that come and go, in the order [`state`] counts them in.
fn barriers() -> Vec<Collider> {
    let mut walls = Vec::new();
    let out = plan::THROUGH[0];
    let yaw = crate::zone::yaw_towards(Vec3::ZERO, out);
    walls.push(Collider::cuboid_yaw(
        plan::arch(0) + Vec3::Y * plan::HIGH - out * 0.6,
        Vec3::new(2.2, 2.2, 1.1),
        yaw,
    ));
    walls.push(Collider::cuboid(
        plan::TOWER + Vec3::new(0.0, plan::HATCH, -0.02),
        Vec3::new(2.1, 2.1, 0.16),
    ));
    // Beside and over the front of the tower, for whoever walks on it.
    let high = plan::CORNICE;
    for side in [-1.0, 1.0] {
        walls.push(Collider::cuboid(
            plan::TOWER + Vec3::new(side * (plan::TOWER_HALF + 0.1), high * 0.5, -1.7),
            Vec3::new(0.2, high + 2.0, 3.6),
        ));
    }
    walls.push(Collider::cuboid(
        plan::TOWER + Vec3::new(0.0, high + 0.1, -1.7),
        Vec3::new(5.0, 0.2, 3.6),
    ));
    debug_assert_eq!(walls.len(), SIDES as usize + 3);
    walls.push(Collider::cuboid(
        plan::CLOCK + Vec3::new(0.0, hall::HEART, -0.02),
        Vec3::new(2.2, 2.2, 0.2),
    ));
    walls.extend(hall::solids());
    walls.extend(tower::solids());
    debug_assert_eq!(walls.len(), STAIR as usize);
    for k in 0..plan::STEPS {
        let (top, size) = plan::stair(k);
        walls.push(Collider::cuboid(top - Vec3::Y * size.y * 0.5, size));
    }
    walls
}
