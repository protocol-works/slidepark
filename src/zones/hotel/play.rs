//! The puzzle of the hotel as data, and the way through it for the script.

use relic::prelude::*;

use super::fall::End;
use super::fittings::windfall;
use super::plan::{
    self, BACK, BELL, CEILING, CORD, DISH, EDGE, FLOORS, FRONT, GALLERY, HOLLOW, HOOK, PERCH,
    TRUNK, WIDE,
};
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
    pub flower: Vec<NodeId>,
    /// The third lever.
    pub last: NodeId,
}

/// Puts the puzzle together.
pub fn gameplay(kit: Kit, hotel: &Shared<Hotel>) -> Gameplay {
    // Near things are in colour too, but not from far: what has colour of its own is to be told from
    // what is only close to some.
    let mut things = vec![Thing::today(1.3), Thing::prop(0.95), Thing::prop(0.95)];
    things.extend([Thing::today(1.05).waiting(); 3]);
    things.extend([Thing::prop(1.0).waiting(); 3]);
    things.push(Thing::today(1.25));
    things.push(Thing::prop(1.9));
    let film = FilmSet {
        things,
        cradles: cradles(),
        spots: vec![
            Spot {
                name: "sugar",
                focus: super::fittings::sugar(),
                radius: 0.3,
                glow: 1.7,
                step: None,
                parts: kit.sugar,
            },
            Spot {
                name: "flower",
                focus: plan::FLOWER - Vec3::Y * 0.22,
                radius: 0.36,
                glow: 1.0,
                step: None,
                parts: kit.flower,
            },
        ],
        barriers: vec![
            super::palm::gap(),
            super::safe::shut(),
            super::safe::pile(),
            super::garden::body(),
        ],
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
        fixtures: vec![
            Fixture {
                name: "reel",
                verb: "Take",
                focus: REEL,
                radius: 0.34,
                step: state::STEP_REEL,
                hold: 0.0,
                wheel: None,
                parts: kit.reel,
            },
            Fixture {
                name: "lever 3",
                verb: "Pull",
                focus: plan::knob(state::STAGE),
                radius: 0.2,
                step: state::STEP_PIANO,
                hold: 0.0,
                wheel: None,
                parts: vec![kit.last],
            },
        ],
        bearers: vec![Carrier {
            item: state::PIANO,
            calls: Vec::new(),
            passing: "It floats as long as it has no colour",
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

/// The pot, and the three hollows of the dish on the rail, which are for others to throw into.
fn cradles() -> Vec<Cradle> {
    let mut all = vec![Cradle {
        name: "pot",
        verb: "Plant in",
        year: Year::Film,
        accepts: vec![1, 2, 3, 4, 5],
        wrong: "It is for a coconut palm",
        rest: Pose3::new(HOLLOW, Quat::IDENTITY),
        focus: HOLLOW,
        radius: 0.42,
    }];
    all.extend([-1.0_f32, 0.0, 1.0].map(|side| {
        let at = DISH + Vec3::X * (side * plan::LIES);
        Cradle {
            name: "tray",
            verb: "Lay on",
            year: Year::Film,
            // It takes nothing: the only thing on this list is not to be carried.
            accepts: vec![state::PIANO],
            wrong: "For what the house throws back. Nothing is missing here",
            rest: Pose3::new(at, Quat::IDENTITY),
            focus: at - Vec3::Y * 0.06,
            radius: 0.15,
        }
    }));
    all
}

fn puzzle() -> PuzzleDef {
    let before = |step: usize| 1_u8 << step;
    PuzzleDef {
        steps: vec![
            StepDef::new("The stairs are only painted on. A palm has been forgotten here.")
                .plainly("Today a red bucket hangs on a post. In 1936 it colours a coconut, and that goes into the pot.")
                .within(state::PLAIN_AFTER),
            StepDef::new("Ninety years are a long time for a palm.")
                .plainly("Go back to today and walk up the trunk to the gallery.")
                .after(before(state::STEP_PLANT), "There is no way up yet"),
            StepDef::new("There is a piano in the air, and a safe a long way under it.")
                .plainly("Today the palm has coconuts, up by the gallery. Throw one over the rail in 1936.")
                .after(before(state::STEP_CLIMB), "Only from up there"),
            StepDef::new("The piano has to come down on the safe. The house has other ideas.")
                .plainly("1 open, 2 shut. Then give the piano a coconut's colour.")
                .after(before(state::STEP_DROP), "Let something fall first"),
            StepDef::new("Nearly. The safe is right under the band.")
                .plainly("Lever 3 opens the stage under the piano.")
                .after(before(state::STEP_PATH), "The conductor stands on that door"),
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

/// Where one stands to pull a lever with the house behind it in view, and what one looks at then.
fn at_lever(index: usize) -> [Step; 2] {
    let lever = plan::knob(index);
    [
        Step::WalkTo(Vec3::new(lever.x, GALLERY, EDGE + 1.3)),
        Step::LookAt(lever),
    ]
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
        Step::WalkTo(floor(1.2, 2.3)),
        Step::LookAt(HOOK),
        Step::Wait(0.3),
        Step::Shot("bucket"),
        Step::Interact,
        Step::Goggles,
        Step::Wait(1.0),
        // Beside the post something wakes up as soon as there is colour near it.
        Step::WalkTo(floor(1.7, 2.35)),
        Step::LookAt(plan::FLOWER - Vec3::Y * 0.15),
        Step::Wait(1.6),
        Step::Shot("flower"),
        Step::WalkTo(floor(-0.4, 1.6)),
        Step::WalkTo(floor(-1.55, -1.6)),
        Step::LookAtItem(state::BAR_NUTS[0]),
        Step::Wait(0.6),
        Step::LookAtItem(state::BAR_NUTS[0]),
        Step::Shot("nut-in-reach"),
        // Colour goes across, the bucket is put down, and the coconut is picked up.
        Step::Interact,
        Step::Wait(0.7),
        Step::LookAt(floor(0.2, -1.9) + Vec3::Y),
        Step::Drop,
        Step::Wait(0.7),
        Step::WalkTo(floor(-2.2, -2.05)),
        Step::LookAtItem(state::BAR_NUTS[0]),
        Step::Wait(0.4),
        Step::Interact,
        Step::Wait(0.5),
        Step::WalkTo(floor(-0.8, 1.6)),
        Step::WalkTo(floor(-2.0, 1.9)),
        Step::LookAt(HOLLOW),
        Step::Wait(0.3),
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
        Step::LookAt(plan::CROWN + Vec3::new(-0.35, 0.42, 0.0)),
        Step::Wait(0.4),
        Step::Shot("crown"),
        Step::LookAt(windfall(1)),
        Step::Wait(0.3),
        Step::Interact,
        Step::Wait(0.4),
        Step::WalkTo(at_rail(3.4)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(at_rail(1.9)),
        Step::LookAt(Vec3::new(-0.5, 5.6, FRONT)),
        Step::Shot("gallery"),
        // The piano has come over to have a look. With colour near it, it hangs in its rope.
        Step::WalkTo(at_rail(-1.2)),
        Step::WalkTo(at_rail(-1.75)),
        Step::LookAt(PERCH),
        Step::Wait(1.8),
        Step::LookAtItem(state::PIANO),
        Step::Shot("piano"),
        // Door 1 is a bed.
        Step::Film {
            name: "bed",
            frames: 12,
            every: 0.45,
        },
        Step::Interact,
    ]);
    steps.extend(follow(End::Bed));
    steps.extend([
        Step::LookAt(Vec3::new(-3.4, 8.8, FRONT)),
        Step::Wait(0.8),
        Step::Shot("sleeper"),
        Step::Wait(3.4),
        Step::LookAtItem(state::PIANO),
        Step::Wait(1.6),
        Step::Shot("rope"),
    ]);
    // 1 open, and the rope lets go: it leaves by the roof.
    steps.extend(at_lever(0));
    steps.extend([
        Step::Shot("levers"),
        Step::Interact,
        Step::Film {
            name: "cloud",
            frames: 16,
            every: 0.5,
        },
    ]);
    steps.extend(slips(End::Cloud));
    steps.extend([
        Step::LookAt(Vec3::new(2.0, 11.6, -5.0)),
        Step::Wait(1.0),
        Step::Shot("harp"),
        // The coconut is grey now. Today it has its colour back, and goes the same way.
        Step::WalkTo(at_rail(1.9)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::Goggles,
        Step::Wait(6.0),
        Step::LookAt(Vec3::new(0.4, 5.6, FRONT)),
        Step::Film {
            name: "nut",
            frames: 20,
            every: 0.45,
        },
        Step::Throw,
        Step::Wait(3.2),
        Step::LookAt(super::fall::caught(End::Cloud) - Vec3::Y * 2.4),
        Step::Wait(6.0),
        Step::LookAt(DISH),
        Step::Wait(1.8),
        Step::Shot("dish"),
    ]);
    // 2 shut: the band has it.
    steps.extend(at_lever(1));
    steps.extend([
        Step::Film {
            name: "band",
            frames: 26,
            every: 0.5,
        },
        Step::Interact,
    ]);
    steps.extend(slips(End::Band));
    steps.extend([
        Step::LookAt(Vec3::new(0.0, 5.7, FRONT)),
        Step::Wait(2.6),
        Step::Shot("waltz"),
    ]);
    // The conductor is off his door for as long as there is something to dance to.
    steps.extend(at_lever(2));
    steps.extend([
        Step::Interact,
        Step::Film {
            name: "fall",
            frames: 36,
            every: 0.36,
        },
        // Up to the rail: there is something to be seen down there.
        Step::WalkTo(at_rail(0.55)),
    ]);
    steps.extend(follow(End::Safe));
    steps.extend([
        Step::LookAt(Vec3::new(0.0, 2.3, -5.2)),
        Step::Wait(0.45),
        Step::Shot("hit"),
        Step::Wait(2.4),
        Step::Shot("landed"),
        Step::WalkTo(at_rail(3.3)),
        Step::Goggles,
        Step::Wait(0.6),
        // One more coconut, for the others.
        Step::WalkTo(Vec3::new(5.0, GALLERY, 5.45)),
        Step::LookAt(windfall(0)),
        Step::Wait(0.3),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(5.0, GALLERY, 5.0)),
    ]);
    steps.extend(down);
    steps.extend([
        Step::WalkTo(floor(0.0, 0.5)),
        Step::WalkTo(floor(-0.95, -3.25)),
        Step::LookAt(Vec3::new(-0.2, 1.7, -6.0)),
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
        // Along the wall, where one sees who sits on it.
        Step::WalkTo(floor(5.3, 2.75)),
        Step::LookAt(sugar),
        Step::Film {
            name: "blob",
            frames: 11,
            every: 0.5,
        },
        Step::Wait(3.0),
        Step::Shot("sugar"),
        Step::Interact,
        Step::Wait(2.5),
        Step::Shot("tea"),
        Step::Goggles,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(0.4),
        // The bath: down come the ducks, and up again goes the one with a colour.
        Step::WalkTo(floor(3.7, 2.3)),
        Step::LookAt(plan::BATH - Vec3::Y * 0.5),
        Step::Wait(0.4),
        Step::Shot("bath"),
        Step::WalkTo(floor(2.35, 5.6)),
        Step::LookAt(CORD),
        Step::Interact,
        Step::Wait(5.2),
        Step::WalkTo(floor(3.0, 4.95)),
        Step::LookAtItem(state::DUCKS[0]),
        Step::Shot("ducks"),
        // A coconut's colour, and it falls: back up into its bath.
        Step::Film {
            name: "splash",
            frames: 8,
            every: 0.2,
        },
        Step::Interact,
        Step::Wait(0.1),
        Step::LookAt(plan::BATH - Vec3::Y * 1.0),
        Step::Wait(0.75),
        Step::Shot("splash"),
        Step::Wait(1.4),
        Step::WalkTo(floor(1.2, 4.7)),
        Step::WalkTo(start),
    ]);
    steps
}

/// Waits at the levers until the rope lets go, and follows the piano to `end`.
fn slips(end: End) -> Vec<Step> {
    let mut steps = Vec::new();
    for _ in 0..3 {
        steps.extend([Step::LookAtItem(state::PIANO), Step::Wait(0.4)]);
    }
    steps.extend(follow(end));
    steps
}

/// Looks after the piano all the way to `end`.
fn follow(end: End) -> Vec<Step> {
    let path = super::fall::Path::new(end);
    let mut steps = Vec::new();
    let mut t = 0.1;
    while t < path.seconds() {
        // Eyes are ahead of it, and heads take their time.
        let at = path.at((t + 0.25).min(path.seconds())).at;
        // What is near is looked at, and of what is far the whole house is to be seen.
        // But where it comes down on the safe there is nothing else to look at.
        let last = end == End::Safe && at.y < 4.4 && t > 3.0;
        let share = 0.35 * ((-at.z - 1.0) / 4.0).clamp(0.0, 1.0);
        let share = if last { 0.0 } else { share };
        let to = if last {
            Vec3::new(0.0, at.y.max(2.3), -5.2)
        } else {
            at.lerp(Vec3::new(-0.2, 5.4, FRONT), share)
        };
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
