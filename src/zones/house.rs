//! The picture house of the third lap: the cinema again, on an evening it has waited ninety years
//! for. The way out is behind a fire shutter once more, and in 1936 there is only a door painted
//! on the wall behind that.
//!
//! The shell is the cinema's own. What is new is in `rig.rs` (the rope with the sandbags, the
//! shutter, the painted door), `corn.rs` (the popcorn) and `state.rs` (what happens).

mod corn;
mod rig;
mod state;

use relic::prelude::*;

use crate::interact::film::{Cradle, FilmSet, Spot, Swap, Thing, Year, run_by};
use crate::interact::kit;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Collider, Shot, Zone};
use crate::zones::guests::{Dress, Figure, Hat};

use super::cinema;
use state::House;

/// What of the cinema is only there today.
const TODAY: [&str; 4] = [
    "exit-door",
    "exit-door-brass",
    "breach-bricks",
    "seat-armrests",
];
/// How the three early guests are dressed.
const EARLY: [Dress; 3] = [
    Dress {
        hat: Hat::Bowler,
        coat: 0x2f3a4a,
        felt: 0x1c1b1e,
    },
    Dress {
        hat: Hat::Top,
        coat: 0x4a2f2c,
        felt: 0x17161a,
    },
    Dress {
        hat: Hat::Cloche,
        coat: 0x3a5a4c,
        felt: 0x7a3346,
    },
];

/// Builds it from the cinema's own parts.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut ctx = BuildCtx {
        assets: ctx.assets,
        dir: "cinema",
    };
    let mut zone = cinema::build(&mut ctx)?;
    let rust = ctx
        .material(&mut zone.scene, "rust", 1.0)?
        .with_metallic(0.3)
        .with_rim(0.0);
    let stuff = Stuff::new(&mut ctx, &mut zone.scene);
    let house = Shared::new(House::default());
    // The nodes are made with the puzzle, once the light is baked; the hook that moves them is
    // made here and finds them then.
    let show: Shared<Option<Cast>> = Shared::new(None);
    let (played, drawn) = (house.clone(), show.clone());
    let mut projector = zone.animate.take();
    zone.animate = Some(Box::new(move |scene, t| {
        if let Some(projector) = &mut projector {
            projector(scene, t);
        }
        if let Some(cast) = &*drawn.borrow() {
            cast.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, cast) = furnish(scene, &stuff, rust, &house);
        show.replace(Some(cast));
        gameplay
    }));
    zone.shots = shots();
    zone.script = script(
        zone.exits
            .first()
            .map_or(rig::DOOR, |exit| exit.trigger_center),
    );
    Ok(zone)
}

/// Everything that moves.
struct Cast {
    rig: rig::Rig,
    corn: NodeId,
    guests: Vec<Figure>,
}

impl Cast {
    fn draw(&self, scene: &mut Scene, house: &House) {
        self.rig.draw(scene, house);
        house.corn.draw(scene, self.corn);
        for (figure, manner) in self.guests.iter().zip(&house.guests) {
            figure.pose(scene, &manner.posture());
        }
    }
}

fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    rust: StandardMaterial,
    house: &Shared<House>,
) -> (Gameplay, Cast) {
    let rig = rig::build(scene, stuff, rust);
    let (corn, cart) = corn::build(scene, stuff);
    let start = House::default();
    let guests: Vec<Figure> = (EARLY.iter().zip(&start.guests))
        .map(|(dress, manner)| Figure::new(scene, stuff, *dress, manner))
        .collect();

    let film = |node: NodeId| Effect::new(Trigger::Film, 0.0, EffectKind::Show(node));
    let mut effects: Vec<Effect> = (rig.film.iter().copied())
        .chain(cart)
        .chain([corn])
        .chain(guests.iter().flat_map(Figure::nodes).collect::<Vec<_>>())
        .map(film)
        .collect();
    for name in cinema::RUIN.iter().chain(&TODAY) {
        effects.extend(kit::only(scene, name, Trigger::Unfilmed));
    }
    effects.extend(cinema::as_new(
        scene,
        stuff,
        (Trigger::Unfilmed, Trigger::Film),
    ));

    let ball = things::beach_ball(
        scene,
        stuff,
        [0xc4341f, 0xd8a530],
        Pose3::new(Vec3::new(-0.6, 0.2, -4.9), Quat::from_rotation_y(0.3)),
    );
    let set = FilmSet {
        things: vec![Thing::today(2.0)],
        spots: vec![
            Spot {
                name: "sandbags",
                focus: rig::BAGS,
                radius: 0.45,
                glow: 1.1,
                step: Some(state::STEP_SHUTTER),
                parts: Vec::new(),
            },
            Spot {
                name: "painted door",
                focus: rig::DOOR,
                radius: 0.8,
                glow: 1.9,
                step: Some(state::STEP_DOOR),
                parts: Vec::new(),
            },
            Spot {
                name: "popcorn",
                focus: corn::FOCUS,
                radius: 0.5,
                glow: 2.3,
                step: None,
                parts: Vec::new(),
            },
        ],
        cradles: vec![Cradle {
            name: "dish",
            verb: "Lay in",
            year: Year::Film,
            accepts: Vec::new(),
            rest: Pose3::new(rig::DISH, Quat::IDENTITY),
            focus: rig::DISH - Vec3::Y * 0.08,
            radius: 0.3,
        }],
        swaps: Vec::<Swap>::new(),
        barriers: vec![Collider::aabb(
            Vec3::new(-7.2, 0.0, rig::DOOR.z - rig::OPENING.0),
            Vec3::new(-7.0, rig::OPENING.1, rig::DOOR.z + rig::OPENING.0),
        )],
        machine: Some(run_by(house)),
        ..FilmSet::default()
    };
    let gameplay = Gameplay {
        display_name: "Picture House",
        exit_name: "slide",
        items: vec![ball],
        effects,
        film: Some(set),
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("The way out is behind the fire shutter.")
                    .plainly("The bags on the rope weigh nothing. Colour gives them their weight.")
                    .with_toast("They weigh something now"),
                StepDef::new("There is a door behind the shutter, but only a painted one.")
                    .plainly("Today gives a thing its colour back. The painted door wants some.")
                    .after(
                        1 << state::STEP_SHUTTER,
                        "The shutter falls as soon as you go",
                    )
                    .with_toast("It was a door all along"),
            ],
            locked: "The fire shutter is down",
            solved_objective: "The door is open.",
            solved_toast: "",
        },
        colliders: vec![
            Collider::cuboid(rig::DISH.with_y(0.5), Vec3::new(0.34, 1.0, 0.34)),
            Collider::cuboid_yaw(corn::AT + Vec3::Y * 0.85, Vec3::new(0.8, 1.7, 0.6), -0.5),
        ],
        solve: solve(),
        ..Gameplay::default()
    };
    (gameplay, Cast { rig, corn, guests })
}

/// From the arrival to the open door and back to the stage.
fn solve() -> Vec<Step> {
    let down = [
        Vec3::new(-1.6, 1.1, -7.3),
        Vec3::new(-4.1, 1.1, -6.75),
        Vec3::new(-4.2, 0.0, -4.85),
    ];
    let at_dish = Vec3::new(-2.4, 0.0, -4.75);
    let at_door = Vec3::new(-5.55, 0.0, -5.2);
    let hold_ball = Vec3::new(-0.6, 0.2, -4.9);
    let mut steps = vec![Step::Goggles, Step::Wait(1.2), Step::Shot("film-arrival")];
    steps.push(Step::Goggles);
    steps.extend(down.map(Step::WalkTo));
    steps.extend([
        Step::WalkTo(Vec3::new(-1.7, 0.0, -4.75)),
        Step::LookAt(hold_ball),
        Step::Interact,
        Step::Wait(0.5),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Shot("ball-in-film"),
        Step::WalkTo(at_dish),
        Step::LookAt(rig::DISH),
        Step::Interact,
        Step::Wait(1.6),
        Step::WalkTo(Vec3::new(-0.9, 0.0, -4.6)),
        Step::LookAt(rig::BAGS.lerp(rig::DOOR, 0.5)),
        Step::Shot("dish"),
        Step::WalkTo(at_dish),
        Step::LookAt(rig::DISH),
        Step::Interact,
        Step::Wait(0.5),
        Step::LookAt(rig::BAGS),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("bags-real"),
        // Today gives the ball its colour back.
        Step::Goggles,
        Step::Wait(0.8),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(at_door),
        Step::LookAt(rig::DOOR),
        Step::Wait(0.8),
        Step::Shot("door-warm"),
        Step::Interact,
        Step::Wait(2.2),
        Step::Shot("door-open"),
        Step::Drop,
        Step::WalkTo(down[2]),
        Step::WalkTo(down[1]),
        Step::WalkTo(down[0]),
        Step::WalkTo(Vec3::new(2.1, 1.1, -8.45)),
    ]);
    steps
}

fn script(exit: Vec3) -> Vec<Step> {
    vec![
        Step::WalkTo(Vec3::new(-1.6, 1.1, -7.3)),
        Step::WalkTo(Vec3::new(-4.1, 1.1, -6.75)),
        Step::WalkTo(Vec3::new(-4.2, 0.0, -4.85)),
        Step::WalkTo(Vec3::new(-5.4, 0.0, -5.2)),
        Step::WalkTo(exit),
    ]
}

fn shots() -> Vec<Shot> {
    vec![
        Shot::new(
            "front",
            Vec3::new(-0.4, 1.75, -2.6),
            Vec3::new(-3.4, 2.4, -7.0),
        )
        .with_fov(74.0),
        Shot::new(
            "guests",
            Vec3::new(-0.3, 1.6, -5.9),
            Vec3::new(-1.3, 0.9, -3.2),
        )
        .with_fov(60.0),
        Shot::new(
            "corn",
            Vec3::new(2.9, 1.65, -4.7),
            Vec3::new(5.35, 1.5, -5.35),
        )
        .with_fov(64.0),
    ]
}
