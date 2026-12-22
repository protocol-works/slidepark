//! The puzzle of the hotel as data, and the way through it for the script.

use relic::prelude::*;

use super::fall::End;
use super::plan::{
    self, BACK, BELL, CEILING, CORD, DISH, EDGE, FLOORS, FRONT, GALLERY, HOLLOW, HOOK,
    LEVERS, PERCH, TRUNK, WIDE,
};
use super::rooms::NUTS;
use super::safe::REEL;
use super::state::{self, Hotel};
use crate::interact::bearer::{Carrier, carried_by};
use crate::interact::film::{Cradle, FilmSet, Spot, Thing, Year, run_by};
use crate::interact::spec::{Effect, Fixture, Gameplay, Item, Pose3, Toy};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::Shot;

/// What the room hands in.
pub struct Kit {
    pub items: Vec<Item>,
    pub toys: Vec<Toy>,
    pub effects: Vec<Effect>,
    pub reel: Vec<NodeId>,
    pub sugar: Vec<NodeId>,
}

/// Puts the puzzle together.
pub fn gameplay(kit: Kit, hotel: &Shared<Hotel>) -> Gameplay {
    let mut things = vec![Thing::today(1.7), Thing::prop(1.5), Thing::prop(1.5)];
    things.extend([Thing::today(1.7).waiting(); 3]);
    things.extend([Thing::prop(1.3).waiting(); 3]);
    things.push(Thing::prop(2.6));
    let film = FilmSet {
        things,
        cradles: vec![Cradle {
            name: "pot",
            verb: "Plant in",
            year: Year::Film,
            accepts: vec![1, 2, 3, 4, 5],
            rest: Pose3::new(HOLLOW, Quat::IDENTITY),
            focus: HOLLOW,
            radius: 0.42,
        }],
        spots: vec![Spot {
            name: "sugar",
            focus: super::fittings::sugar(),
            radius: 0.16,
            glow: 1.7,
            step: None,
            parts: kit.sugar,
        }],
        barriers: vec![super::palm::gap(), super::safe::shut()],
        decks: vec![super::palm::deck()],
        machine: Some(run_by(hotel)),
        ..FilmSet::default()
    };
    Gameplay {
        display_name: "The Hotel",
        exit_name: "slide",
        items: kit.items,
        toys: kit.toys,
        effects: kit.effects,
        fixtures: vec![Fixture {
            name: "reel",
            verb: "Take",
            focus: REEL,
            radius: 0.34,
            step: state::STEP_REEL,
            hold: 0.0,
            wheel: None,
            parts: kit.reel,
        }],
        bearers: vec![Carrier {
            item: state::PIANO,
            calls: Vec::new(),
            passing: "There is no holding it, whatever it weighs",
            by: carried_by(hotel),
        }],
        // Whatever ends up in the upper rooms, on the cloud or behind the desks comes back.
        pits: vec![
            (
                Vec3::new(-WIDE, FLOORS[1], BACK),
                Vec3::new(WIDE, CEILING, FRONT + 0.05),
            ),
            (
                Vec3::new(-WIDE, 0.0, BACK),
                Vec3::new(-1.3, FLOORS[1], -5.85),
            ),
            (Vec3::new(1.3, 0.0, BACK), Vec3::new(WIDE, FLOORS[1], -5.45)),
        ],
        film: Some(film),
        puzzle: puzzle(),
        solve: solve(),
        ..Gameplay::default()
    }
}

fn puzzle() -> PuzzleDef {
    let before = |step: usize| 1_u8 << step;
    PuzzleDef {
        steps: vec![
            StepDef::new("The stairs are only painted on. Something else has to go up.").plainly(
                "In 1936, give a coconut the red bucket's colour and plant it in the pot.",
            ),
            StepDef::new("Ninety years are a long time for a palm.")
                .plainly("Go back to today and walk up the trunk to the gallery.")
                .after(before(state::STEP_PLANT), "There is no way up yet"),
            StepDef::new("There is a piano in the air. Colour gives things their weight.")
                .plainly("Take a coconut of today into 1936 and give the piano its colour.")
                .after(before(state::STEP_CLIMB), "Only from up there"),
            StepDef::new("Down is another way in every room, and three doors decide which.")
                .plainly("1 open, 2 shut, 3 open: then things land on the safe.")
                .after(before(state::STEP_DROP), "Let something fall first"),
            StepDef::new("The safe will not open for a coconut.")
                .plainly("Give the piano a coconut's colour, with the doors as they are.")
                .after(before(state::STEP_PATH), "The way has to be clear first")
                .with_toast("That did it"),
            StepDef::new("The safe is open, and the reel is in it.")
                .plainly("Go down and take the reel out of the safe.")
                .after(before(state::STEP_PIANO), "The safe is shut")
                .with_toast("The fourth reel"),
        ],
        locked: "The safe is shut",
        solved_objective: "Behind the reel there is a slide.",
        solved_toast: "",
    }
}

/// Where one stands on the gallery to reach something on the rail.
fn at_rail(x: f32) -> Vec3 {
    Vec3::new(x, GALLERY, EDGE + 0.62)
}

/// From the arrival to the reel and back.
fn solve() -> Vec<Step> {
    let floor = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let start = floor(0.0, 4.6);
    let up: Vec<Step> = TRUNK.iter().copied().map(Step::WalkTo).collect();
    let down: Vec<Step> = TRUNK.iter().rev().copied().map(Step::WalkTo).collect();
    let mut steps = vec![
        Step::LookAt(Vec3::new(0.0, 3.2, FRONT)),
        Step::Wait(0.4),
        Step::Shot("today"),
        Step::Goggles,
        Step::Wait(2.2),
        Step::Shot("film"),
        Step::LookAt(Vec3::new(0.0, 6.4, FRONT)),
        Step::Wait(0.4),
        Step::Shot("house"),
        Step::Goggles,
        Step::Wait(0.4),
        // The bucket of today, off its hook.
        Step::WalkTo(floor(1.6, 5.6)),
        Step::LookAt(HOOK),
        Step::Wait(0.2),
        Step::Interact,
        Step::WalkTo(floor(-1.2, 3.0)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(floor(-3.6, -3.4)),
        Step::WalkTo(floor(-4.05, -4.25)),
        Step::LookAt(NUTS[0]),
        Step::Wait(0.6),
        Step::Shot("nut-in-reach"),
        // Colour goes across, the bucket is put down, and the coconut is picked up.
        Step::Interact,
        Step::Wait(0.7),
        Step::LookAt(floor(-3.0, -3.0) + Vec3::Y),
        Step::Drop,
        Step::Wait(0.3),
        Step::LookAt(NUTS[0]),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(floor(-3.1, -0.85)),
        Step::LookAt(HOLLOW),
        Step::Shot("pot"),
        Step::Interact,
        Step::Wait(3.6),
        Step::WalkTo(floor(-0.4, 1.0)),
        Step::LookAt(HOLLOW + Vec3::Y * 0.6),
        Step::Shot("sprout"),
        Step::WalkTo(floor(0.2, 2.6)),
        Step::LookAt(Vec3::new(-2.5, 2.2, -2.0)),
        Step::Goggles,
        Step::Wait(1.4),
        Step::Shot("palm"),
    ];
    steps.extend(up);
    steps.extend([
        Step::WalkTo(Vec3::new(5.2, GALLERY, 5.35)),
        Step::LookAt(plan::CROWN + Vec3::new(-0.1, 0.1, 0.1)),
        Step::Wait(0.3),
        Step::Shot("crown"),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(at_rail(3.4)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(at_rail(1.9)),
        Step::LookAt(Vec3::new(-0.5, 5.6, FRONT)),
        Step::Shot("gallery"),
        // The piano has come over to have a look. It leaves by the roof.
        Step::WalkTo(at_rail(-1.2)),
        Step::WalkTo(at_rail(-1.75)),
        Step::LookAt(PERCH),
        Step::Wait(1.8),
        Step::LookAtItem(state::PIANO),
        Step::Shot("piano"),
        Step::Film {
            name: "cloud",
            frames: 14,
            every: 0.5,
        },
        Step::Interact,
        Step::Wait(0.55),
    ]);
    steps.extend(follow(End::Cloud));
    steps.extend([
        Step::LookAt(Vec3::new(2.0, 11.6, -5.0)),
        Step::Wait(1.0),
        Step::Shot("harp"),
        Step::Wait(4.0),
        Step::LookAt(Vec3::new(-1.0, 8.4, -1.0)),
        Step::Wait(1.6),
        Step::Shot("rope"),
        // The coconut is grey now. Today it has its colour back, and goes the same way.
        Step::WalkTo(at_rail(1.9)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::Goggles,
        Step::Wait(0.8),
        Step::LookAt(Vec3::new(0.4, 5.6, FRONT)),
        Step::Film {
            name: "nut",
            frames: 26,
            every: 0.45,
        },
        Step::Throw,
        Step::Wait(3.2),
        Step::LookAt(super::fall::caught(End::Cloud) - Vec3::Y * 2.4),
        Step::Wait(6.0),
        Step::LookAt(DISH),
        Step::Wait(1.8),
        Step::Shot("dish"),
        // 2 shut, and the rope lets go: the band has it.
        Step::WalkTo(at_rail(0.75)),
        Step::LookAt(LEVERS[1]),
        Step::Shot("levers"),
        Step::Film {
            name: "band",
            frames: 26,
            every: 0.5,
        },
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(Vec3::new(-1.0, 6.4, FRONT)),
        Step::Wait(2.2),
    ]);
    steps.extend(follow(End::Band));
    steps.extend([
        Step::LookAt(Vec3::new(0.0, 5.7, FRONT)),
        Step::Wait(2.0),
        Step::Shot("waltz"),
        Step::Wait(8.4),
        // 3 open.
        Step::LookAt(LEVERS[2]),
        Step::Film {
            name: "fall",
            frames: 28,
            every: 0.5,
        },
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(Vec3::new(-1.0, 6.0, FRONT)),
        Step::Wait(2.2),
    ]);
    steps.extend(follow(End::Safe));
    steps.extend([
        Step::Wait(1.2),
        Step::Shot("landed"),
        Step::Wait(0.6),
        Step::WalkTo(at_rail(3.3)),
        Step::Goggles,
        Step::Wait(0.6),
        // One more coconut, for the others.
        Step::WalkTo(Vec3::new(5.0, GALLERY, 5.45)),
        Step::LookAt(plan::CROWN + Vec3::new(-0.3, 0.1, 0.1)),
        Step::Wait(0.3),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(5.0, GALLERY, 5.0)),
    ]);
    steps.extend(down);
    steps.extend([
        Step::WalkTo(floor(0.0, 0.5)),
        Step::LookAt(REEL + Vec3::Y * 0.9),
        Step::Wait(0.3),
        Step::Shot("wreck"),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(floor(0.0, -3.6)),
        Step::LookAt(REEL),
        Step::Shot("reel"),
        Step::WalkTo(floor(0.0, -4.75)),
        Step::LookAt(REEL),
        Step::Interact,
        Step::Wait(0.6),
        // On the way back, the bell: six hats, and then he comes himself.
        Step::WalkTo(floor(3.9, -4.05)),
        Step::LookAt(BELL),
    ]);
    for _ in 0..6 {
        steps.extend([Step::Interact, Step::Wait(0.45)]);
    }
    let sugar = super::fittings::sugar();
    steps.extend([
        Step::LookAt(BELL + Vec3::new(0.3, 0.5, -0.8)),
        Step::Wait(0.4),
        Step::Shot("hats"),
        Step::LookAt(BELL),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(BELL + Vec3::new(0.0, 0.32, -0.8)),
        Step::Wait(1.4),
        Step::Shot("porter"),
        // The tea, before and after there is some colour in it.
        Step::WalkTo(floor(4.4, 0.95)),
        Step::WalkTo(floor(5.15, 1.5)),
        Step::LookAt(sugar),
        Step::Wait(0.3),
        Step::Shot("sugar"),
        Step::Interact,
        Step::Wait(3.4),
        Step::Shot("tea"),
        Step::Goggles,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(0.4),
        // The bath: down come the ducks, and up again goes the one with a colour.
        Step::WalkTo(floor(2.4, 4.4)),
        Step::LookAt(plan::BATH - Vec3::Y * 0.6),
        Step::Wait(0.4),
        Step::Shot("bath"),
        Step::WalkTo(floor(2.35, 5.6)),
        Step::LookAt(CORD),
        Step::Interact,
        Step::Wait(5.2),
        Step::WalkTo(floor(3.0, 4.95)),
        Step::LookAtItem(state::DUCKS[0]),
        Step::Shot("ducks"),
        Step::Interact,
        Step::Wait(0.4),
        Step::LookAt(floor(2.0, 4.0) + Vec3::Y),
        Step::Drop,
        Step::Wait(0.3),
        Step::LookAtItem(state::DUCKS[0]),
        Step::Interact,
        Step::Wait(0.6),
        Step::LookAt(plan::BATH - Vec3::Y * 0.9),
        Step::Film {
            name: "splash",
            frames: 6,
            every: 0.3,
        },
        Step::Drop,
        Step::Wait(2.2),
        Step::WalkTo(floor(1.2, 4.7)),
        Step::WalkTo(start),
    ]);
    steps
}

/// Looks after the piano all the way to `end`.
fn follow(end: End) -> Vec<Step> {
    let path = super::fall::Path::new(end);
    let mut steps = Vec::new();
    let mut t = 0.35;
    while t < path.seconds() {
        // Eyes are ahead of it, and heads take their time.
        let at = path.at((t + 0.25).min(path.seconds())).at;
        let to = at.lerp(Vec3::new(-0.2, 5.4, FRONT), 0.4);
        steps.push(Step::LookAt(to));
        steps.push(Step::Wait(0.2));
        t += 0.45;
    }
    steps
}

/// The walk out, once the way is open.
pub fn script(exit: Vec3) -> Vec<Step> {
    vec![Step::WalkTo(Vec3::new(0.0, 0.0, 0.0)), Step::WalkTo(exit)]
}

/// The review cameras.
pub fn shots() -> Vec<Shot> {
    let v = Vec3::new;
    vec![
        Shot::new("well", v(0.0, 1.62, 5.2), v(0.0, 6.4, FRONT)).with_fov(78.0),
        Shot::new("gallery", v(1.2, 6.5, 4.9), v(-0.4, 5.6, FRONT)).with_fov(74.0),
        Shot::new("safe", v(1.4, 1.6, -1.2), v(-0.1, 1.3, -6.4)),
        Shot::new("stairs", v(0.4, 1.62, 1.2), v(-5.6, 1.9, 2.4)),
        Shot::new("up", v(-1.2, 1.0, 2.6), v(0.6, 12.0, -5.6)).with_fov(84.0),
        Shot::new("back", v(0.6, 2.4, -3.8), v(0.6, 4.6, 7.0)).with_fov(80.0),
    ]
}
