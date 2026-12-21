//! The lane with three marks: their depths, read through the goggles, set the valves; the wheel of
//! the sluice hangs in a room that only 1988 has a door to; the sluice, wound open by hand, lets the
//! long pool out and bares the slide at its bottom.

use std::sync::Arc;

use crate::shared::Shared;

use relic::prelude::*;

use super::answers::{Answers, Progress};
use super::brim::{self, Brim};
use super::drift::Afloat;
use super::keeper::Keeper;
use super::leak::Leak;
use super::life::{Bather, Loose, Watched};
use super::mosaic::Flock;
use super::pools::{LONG, PLUNGE, PLUNGE_Y, SPLASH, SPLASH_Y};
use super::whirl::{EMPTY_Y, SECONDS, Whirl};
use super::{
    MOUTH, Mats, POOL_X, POOL_Y, POOL_Z, SLOPE_Z, TREAD_Y, WATER_Y, aged, august, door, dress,
    flotsam, gates, leak, left, loose, marks, play, plumbing, script, slide, strays, targets, then,
    valves, wrong,
};
use crate::interact::PuzzleBuilder;
use crate::interact::current::Current;
use crate::interact::kit::{self, find};
use crate::interact::spec::{Code, Effect, EffectKind, Gameplay, Tread, Trigger, Water};
use crate::interact::things::Stuff;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::zone::Collider;

/// The states the valves must have: 1.2, 2.1 and 1.8 metres.
pub(super) const ANSWER: [u8; 3] = [2, 5, 4];

/// The steps: the valves are right, the sluice has its wheel, the sluice is open.
const SET: usize = 0;
pub(super) const FITTED: usize = 1;
pub(super) const OPENED: usize = 2;

/// The long pool among the waters.
const LONG_POOL: usize = 0;

/// Things too small or too close to what they are on for their shadow to be missed.
const NO_SHADOW: [&str; 73] = [
    "towel-then",
    "bag",
    "pegs",
    "radio",
    "duck-beak",
    "duck-eyes",
    "polo-seams",
    "buoy-rope",
    "locker-metal",
    "locker-numbers",
    "plates",
    "dials",
    "pipe-bolts",
    "tap-clips",
    "lamp-case",
    "lamp-lens",
    "valve-hand",
    "bunting-cord",
    "padlock",
    "boat-ring",
    "bill",
    "depth-then",
    "sandals-then",
    "sandals",
    "lane-rope",
    "lane-float",
    "names",
    "clock-face",
    "chair-feet",
    "tub-earth",
    "lane",
    "lanes",
    "nosings",
    "kerb-trim",
    "cove",
    "plunge-cove",
    "far-mouldings",
    "far-floor",
    "locker-edge",
    "tube-lip",
    "tube-ring",
    "tap",
    "tap-handle",
    "tap-pipe",
    "shelf-iron",
    "boat-core",
    "boat-rope",
    "trough-inside",
    "trough-rim",
    "plant-door-tiles",
    "plant-door-blocks",
    "plant-door-sill",
    "plant-door-frame",
    "dive-ring",
    "dive-ring-old",
    "dive-stick",
    "dive-stick-old",
    "lounger-webbing",
    "swan-seats",
    "slot-hoops",
    "far-dado",
    "locker-step",
    "treads",
    "label-old",
    "depth-sealed",
    "valve-wheel",
    "locker-door-metal",
    "parasol-foot",
    "lamp-cast",
    "trough",
    "slot",
    "sump",
    "grate",
];

/// Says how the interactive things are added once the baths are baked.
pub(super) fn plan(
    mats: Mats,
    stuff: Stuff,
    afloat: Vec<Afloat>,
    swan: Vec<MeshData>,
    watched: Shared<Watched>,
) -> PuzzleBuilder {
    Box::new(move |scene| {
        strays::rub_down(scene, swan);
        wrong::joint(scene);
        slide::collars(scene, &mats);
        let Built {
            mut game,
            leak,
            bathers,
            answers,
            brim,
            rings,
            flock,
        } = build(scene, &mats, &stuff, ANSWER);
        let (thrown_in, effects) = flotsam::thrown_in(scene, &mats);
        game.effects.extend(effects);
        let floats: Vec<Afloat> = afloat.iter().cloned().chain(thrown_in).collect();
        let whirl = Arc::new(Whirl::new(&floats));
        let running = Arc::clone(&whirl);
        game.currents.push(Current {
            water: LONG_POOL,
            flow: Arc::new(move |at, wide, tide| running.runs(at, wide, tide)),
        });
        let keeper = Keeper::build(scene, &game.items);
        let wound = Progress::new(scene, &mut game, 0);
        if let Some(mut watched) = watched.try_borrow_mut() {
            watched.keeper = Some(keeper);
            watched.flock = Some(flock);
            watched.wound = Some(wound);
            watched.dated = ["mosaic", "bell-cup", "bell-clapper"]
                .iter()
                .flat_map(|name| find(scene, name))
                .collect();
            watched.leak = Some(leak);
            watched.answers = answers;
            watched.brim = brim;
            watched.whirl = Some(whirl);
            watched.bathers = bathers;
            watched.rings = Some(rings);
            watched.items = game
                .items
                .iter()
                .filter_map(|item| {
                    Some(Loose {
                        node: *item.parts.first()?,
                        before: item.home.position,
                        outline: loose::outline(item),
                    })
                })
                .collect();
        }
        game
    })
}

/// Everything interactive, and what the animation has to know of.
pub(super) struct Built {
    pub(super) game: Gameplay,
    leak: Leak,
    bathers: Vec<Bather>,
    answers: Option<Answers>,
    brim: Option<Brim>,
    rings: NodeId,
    flock: Flock,
}

/// Builds it for the valve states in `answer`.
pub(super) fn build(scene: &mut Scene, mats: &Mats, stuff: &Stuff, answer: [u8; 3]) -> Built {
    let mut game = Gameplay {
        display_name: "The Deep End",
        exit_name: "slide",
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The way out is under water")
                    .plainly("Follow the lane and set the valves to the depths of its three marks")
                    .with_toast("The sluice is free"),
                StepDef::new("The sluice has no wheel")
                    .plainly("The wheel is in the plant room. Its door is at the start of the lane")
                    .with_toast("The wheel fits"),
                StepDef::new("Pull the plug")
                    .plainly("Wind the sluice open, all the way")
                    .after(0b11, "The valves are not set to the depths of the marks"),
            ],
            locked: "The slide is under two metres of water",
            solved_objective: "Follow the water down",
            solved_toast: "The plug is out",
        },
        ..Gameplay::default()
    };

    // The level of the long pool comes first: the water below follows it by its index.
    for node in kit::find(scene, "long-water") {
        let z = (POOL_Z.0 + POOL_Z.1) * 0.5;
        game.effects.push(Effect::new(
            Trigger::Step(OPENED),
            SECONDS,
            EffectKind::Move {
                node,
                from: Vec3::new(0.0, WATER_Y, z),
                to: Vec3::new(0.0, EMPTY_Y, z),
            },
        ));
    }
    let body = |x: (f32, f32), z: (f32, f32), floor: f32, follows| Water {
        min: Vec3::new(x.0, floor, z.0),
        max: Vec3::new(x.1, WATER_Y, z.1),
        flipped: false,
        follows,
    };
    let trough = plumbing::trough_box();
    game.waters = vec![
        body(LONG.x, LONG.z, POOL_Y.1 - 0.5, Some(0)),
        body(SPLASH.x, SPLASH.z, SPLASH_Y, None),
        body(PLUNGE.x, PLUNGE.z, PLUNGE_Y, None),
        Water {
            min: trough.0,
            max: trough.1,
            flipped: false,
            follows: None,
        },
    ];

    valves::build(scene, mats, stuff, &mut game);
    game.codes.push(Code {
        dials: answer.into_iter().enumerate().collect(),
        step: SET,
    });
    play::tap(scene, mats, &mut game);
    play::lockers(scene, mats, stuff, &mut game);
    let answers = targets::targets(scene, mats, stuff, &mut game);
    let brim = brim::build(scene, mats, &game);
    game.items = loose::build(scene, mats, stuff);
    valves::sluice(scene, stuff, &mut game);
    game.effects
        .extend(aged::dress(scene, mats, &mut game.items));
    game.effects.extend(marks::build(scene, mats, answer));
    door::years(scene, mats, &mut game);
    let leak = leak::build(scene);
    let (effects, rings) = then::build(scene, mats, stuff);
    game.effects.extend(effects);
    game.effects.extend(left::build(scene, mats, stuff));
    let bathers = august::afloat(scene, stuff);
    game.effects.extend(august::build(scene, stuff, &bathers));
    game.effects.extend(dress::years(scene, mats, stuff));
    game.effects.extend(gates::leaves(scene, mats.steel));
    let more = [&dress::NO_SHADOW[..], &left::NO_SHADOW, &august::NO_SHADOW];
    for name in NO_SHADOW.iter().chain(more.into_iter().flatten()) {
        for node in kit::find(scene, name) {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.cast_shadow = false;
            }
        }
    }

    // While the pool is full the visitor treads water over the deep end, and cannot get into
    // the slide.
    let shore = SLOPE_Z.0 - (SLOPE_Z.0 - SLOPE_Z.1) * (TREAD_Y - POOL_Y.0) / (POOL_Y.1 - POOL_Y.0);
    game.treads = vec![Tread {
        floor: Collider::aabb(
            Vec3::new(-POOL_X, TREAD_Y - 0.3, POOL_Z.0),
            Vec3::new(POOL_X, TREAD_Y, shore),
        ),
        water: LONG_POOL,
    }];
    game.gate = vec![Collider::aabb(
        MOUTH + Vec3::new(-1.0, -1.0, -0.2),
        MOUTH + Vec3::new(1.0, 1.0, 0.12),
    )];
    game.opens = gates::OPEN;
    let flock = Flock::build(scene, &mut game);
    game.solve = script::solve(&game);
    Built {
        game,
        leak,
        bathers,
        answers,
        brim,
        rings,
        flock,
    }
}
