//! What can be taken, used and thrown at Terminus, and what stands in the way.

use relic::prelude::*;

use super::plan::{self, BUOY, CORD, KNOT, SLAB};
use super::rig::{self, Rig};
use super::set::Skins;
use super::state::{self, CLAPPED, ROPE, SIDES, STAIR, Terminus};
use super::{clock, stair, third, tower};
use crate::interact::film::{Cradle, Deck, FilmSet, Thing, Year, run_by};
use crate::interact::kit::Parts;
use crate::interact::spec::{
    Effect, EffectKind, Fixture, Gameplay, Item, Mark, Nature, Pose3, Toy, Trigger,
};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::Collider;

/// How far before its post the lifebuoy hangs: clear of it, on two pegs.
pub const OUT: f32 = 0.18;

/// Where the lifebuoy hangs on its post, and how it is turned there.
pub fn buoy() -> Pose3 {
    Pose3::new(
        BUOY + Vec3::new(OUT, 1.36, 0.0),
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    )
}

/// Where the two loose slabs lie: one is the step one gets off the tram by, the other is at
/// somebody's feet.
pub fn lent() -> [Pose3; 2] {
    let half = SLAB.y * 0.5;
    [
        Pose3::new(Vec3::new(-1.86, half + 0.002, 4.62), Quat::IDENTITY),
        Pose3::new(
            plan::SHELTER + Vec3::new(0.27, half + 0.002, 0.30),
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        ),
    ]
}

/// Where the beach ball lies.
pub fn ball() -> Pose3 {
    Pose3::new(Vec3::new(-12.9, 0.2, 13.4), Quat::from_rotation_z(0.4))
}

/// And where on the third visit: before whoever arrives, from where it rolls to the tower as soon as that is down.
pub fn rolls() -> Pose3 {
    Pose3::new(Vec3::new(-14.9, 0.2, 2.3), Quat::from_rotation_z(0.4))
}

/// The plant on the hatch: up is out of the wall there.
pub fn pot() -> Pose3 {
    Pose3::new(
        plan::TOWER + Vec3::new(0.25, plan::HATCH - 0.35, -0.26),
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
        // Under one's arm, the narrow end first and that well down: so it does not stand in the way.
        hold: Quat::from_rotation_x(-0.34),
        nature: Nature::PLAIN,
    }
}

/// A plant in a clay pot, half a metre high. Its middle is that of the pot.
fn plant(scene: &mut Scene, stuff: &Stuff, skins: &Skins, home: Pose3) -> Item {
    let (mut clay, mut soil, mut leaves) = (Parts::new(), Parts::new(), Parts::new());
    clay.turned(
        &[
            (0.0, -0.13),
            (0.080, -0.13),
            (0.086, -0.124),
            (0.113, 0.062),
            (0.130, 0.066),
            (0.136, 0.074),
            (0.138, 0.112),
            (0.132, 0.120),
            (0.120, 0.120),
            (0.115, 0.112),
            (0.110, 0.06),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // Heaped a little towards the middle, and never quite level.
    soil.sheet(24, 4, |u, v| {
        let a = u * std::f32::consts::TAU;
        let r = 0.114 * v;
        let lump = 0.004 * (a * 3.0 + v * 9.0).sin() * v + 0.012 * (1.0 - v);
        (
            Vec3::new(a.cos() * r, 0.088 + lump, a.sin() * r),
            [a.cos() * r, a.sin() * r],
        )
    });
    for k in 0..17 {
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
    let clay = clay.spawn(scene, skins.clay, "terminus-pot", home);
    let soil = soil.spawn(scene, skins.soil, "terminus-soil", home);
    let mut green = stuff.matt(0x4c7a3e);
    green.double_sided = true;
    let leaves = leaves.spawn(scene, green, "terminus-plant", home);
    Item {
        name: "plant",
        parts: vec![clay, leaves, soil],
        half: Vec3::new(0.13, 0.14, 0.13),
        home,
        mass: 2.4,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// Copies of what hangs somewhere, for whatever year is on show: the ring or the ball on the hook, the plant in the
/// holder, and the group of the plant as today sees it on the lid.
#[derive(Default)]
pub struct Twins {
    pub ring: Vec<NodeId>,
    pub ball: Vec<NodeId>,
    pub pot: Vec<NodeId>,
    pub stands: Option<NodeId>,
}

/// Everything. `rig` moves by itself, and `board` is the case of the flap board.
pub fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    skins: &Skins,
    rig: &Rig,
    board: NodeId,
    played: &Shared<Terminus>,
) -> (Gameplay, Twins) {
    let ring = things::lifebuoy(scene, stuff, buoy());
    let [first, second] = lent();
    let slabs = [slab(scene, skins, first), slab(scene, skins, second)];
    let stood = pot();
    let pot = plant(scene, stuff, skins, stood);
    let ball = things::beach_ball(scene, stuff, [0xd8402f, 0x2f7fb8], ball());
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
    let [ring_here, ball_here, pot_here, pot_hung] = [&ring, &ball, &pot, &pot].map(&mut twins);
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
        accepts: vec![state::RING, state::BALL],
        wrong: "",
        rest: hook,
        focus: plan::hook(),
        radius: 0.8,
    };
    // Out of the wall is up for it: it hangs beside the lid on the crane.
    let at = third::holder(0.0);
    let holder = Cradle {
        name: "holder",
        verb: "Hang in",
        year: Year::Beside,
        accepts: vec![state::POT],
        wrong: "",
        rest: Pose3::new(at, stood.rotation),
        focus: at,
        radius: 0.6,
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
                // From three metres off it is to be had, or whoever stands before it walks past. Any wider it would
                // cover the conductor, who has something to say about it.
                radius: 1.15,
                step: ROPE,
                hold: 0.9,
                wheel: None,
                parts: vec![knot],
            },
            Fixture {
                name: "hand",
                verb: "Clap",
                focus: super::people::PALMS[0],
                radius: 0.55,
                step: CLAPPED,
                hold: 0.0,
                wheel: None,
                parts: Vec::new(),
            },
            Fixture {
                name: "hand",
                verb: "Clap",
                focus: super::people::PALMS[1],
                radius: 0.55,
                step: state::SHOOK,
                hold: 0.0,
                wheel: None,
                parts: Vec::new(),
            },
        ],
        // The cord under the roof, the rope of the pole, which rings the same bell on the last visit, at its knot and
        // where it hangs lowest, and the board, which an empty hand turns as well as a ball.
        toys: [
            ("bell cord", "Pull", CORD, 0.4, cord),
            ("bell rope", "Pull", KNOT + Vec3::Y * 0.12, 0.45, knot),
            ("bell rope", "Pull", plan::SLACK, 0.32, knot),
            (
                "flap board",
                "Turn",
                super::shelter::BOARD - Vec3::Y * 0.25,
                0.95,
                board,
            ),
        ]
        .map(|(name, verb, focus, radius, part)| Toy {
            name,
            verb,
            focus,
            radius,
            parts: vec![part],
            states: 1,
            start: 0,
            wheel: None,
        })
        .to_vec(),
        // The whole of it counts, from one end to the other.
        marks: [0.0, -0.58, 0.58]
            .map(|x| Mark {
                name: "flap board",
                centre: super::shelter::BOARD + Vec3::X * x,
                radius: 0.44,
                step: None,
                parts: Vec::new(),
            })
            .to_vec(),
        effects,
        film: Some(FilmSet {
            things,
            cradles: vec![cradle, holder],
            barriers: barriers(),
            decks: decks(),
            // Only whoever walks bumps into somebody: a ball that came to lie on a shoulder would hang in the air.
            wet: super::bodies::VISITS,
            machine: Some(run_by(played)),
            apart: true,
            stays_grey: true,
            reach: Some(3.1),
            grasp: 0.2,
            bulky: 0.12,
            ..FilmSet::default()
        }),
        puzzle: puzzle(),
        pits: vec![
            (low, Vec3::new(high.x, -0.9, high.z)),
            // Nobody gets anything down from a roof.
            super::tram::roof(),
            super::shelter::over(),
        ],
        bounds: Some((low, high)),
        ..Gameplay::default()
    };
    let twins = Twins {
        ring: ring_here,
        ball: ball_here,
        pot: pot_hung,
        stands: Some(stands),
    };
    (gameplay, twins)
}

fn bounds() -> (Vec3, Vec3) {
    (Vec3::new(-30.0, -5.0, -20.0), Vec3::new(4.0, 24.0, 25.0))
}

/// What is said about each of them, in every state there is, is in [`super::tells`].
fn puzzle() -> PuzzleDef {
    let steps = vec![
        StepDef::new("The tram has caught something"),
        StepDef::new("That is rather high up for a slide"),
        StepDef::new("The stones before the middle arch leap, again and again"),
        StepDef::new("Somebody up there waters the plants"),
        StepDef::new("The clock is shut. It listens for a bell, a board and a hand to clap"),
        StepDef::new("Somebody holds up a hand"),
        StepDef::new("The clock is shut. It listens for a bell, a board and a hand to clap"),
    ];
    PuzzleDef {
        steps,
        locked: "It is shut",
        solved_objective: "The slide",
        solved_toast: "",
    }
}

/// Everybody who waits, the steps that are floors while time stands still, what lies on the two lent ones, and what is
/// before the lid of the second mouth.
fn decks() -> Vec<Deck> {
    let solid = |centre: Vec3, size: Vec3| Deck {
        solids: vec![Collider::cuboid(centre, size)],
    };
    let mut decks: Vec<Deck> = super::bodies::decks().collect();
    decks.extend(stair::LEAP.into_iter().map(|k| {
        let (top, size) = plan::stair(k);
        solid(top - Vec3::Y * size.y * 0.5, size)
    }));
    let film = SLAB.with_y(stair::FILM * 2.0);
    let over = Vec3::Y * (SLAB.y * 0.5 + stair::FILM + 0.002);
    decks.extend([solid(over, film), solid(over, film)]);
    // Whoever swims or walks up to the lid of the second mouth stays off it.
    debug_assert_eq!(decks.len(), state::SHUTS);
    let mouth = plan::exits()[1].mouth;
    decks.push(solid(
        mouth - plan::THROUGH[1] * 0.24,
        Vec3::new(0.32, 2.3, 2.3),
    ));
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
        plan::CLOCK + Vec3::new(0.0, clock::HEART, -0.02),
        Vec3::new(2.2, 2.2, 0.2),
    ));
    walls.extend(clock::solids());
    walls.extend(tower::solids());
    debug_assert_eq!(walls.len(), STAIR as usize);
    for k in 0..plan::STEPS {
        let (top, size) = plan::stair(k);
        walls.push(Collider::cuboid(top - Vec3::Y * size.y * 0.5, size));
    }
    // As far as the line lets the ring go up.
    debug_assert_eq!(walls.len(), state::LINE as usize);
    walls.push(Collider::cuboid(
        BUOY + Vec3::new(OUT, 2.32, 0.0),
        Vec3::new(1.2, 0.3, 1.2),
    ));
    walls
}
