//! The picture house of the third lap: the cinema again, on an evening it has waited ninety years
//! for. The way out is behind a fire shutter once more, and in 1936 there is only a door painted
//! on the wall behind that.
//!
//! The shell is the cinema's own. What is new is in `rig.rs` (the rope with the sandbags, the
//! shutter, the painted door), `props.rs` (the hoist, the programme, the door off the screen),
//! `corn.rs` (the popcorn), `cast.rs` (the audience), and `state.rs` and `visits.rs` (what
//! happens).

mod cast;
mod corn;
mod dress;
mod forest;
mod props;
mod rig;
mod state;
mod visits;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::interact::film::{Cradle, FilmSet, Spot, Swap, Thing, Year, run_by};
use crate::interact::kit;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Collider, Shot, Visit, Zone};
use crate::zones::guests::Crowd;

use super::cinema;
use state::House;

/// What of the cinema is only there today.
const TODAY: [&str; 7] = [
    "exit-door",
    "exit-door-brass",
    "breach-bricks",
    "screen",
    "screen-timber",
    "screen-flaps",
    "projected-image",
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
    let boards = ctx
        .material(&mut zone.scene, "boards", 2.0)?
        .with_color_hex(0x8a6a4c)
        .with_rim(0.0)
        .with_double_sided(true);
    let print = ctx.material(&mut zone.scene, "reel", 1.0)?.with_rim(0.0);
    let plaster = ctx
        .material(&mut zone.scene, "plaster", 3.2)?
        .with_color_hex(0xb4c6dc)
        .with_rim(0.0);
    let brick = ctx
        .material(&mut zone.scene, "brick", 1.5)?
        .with_color_hex(0x8a8078)
        .with_rim(0.0);
    let black = ctx.texture(&mut zone.scene, "black.png", TexKind::Color)?;
    let stuff = Stuff::new(&mut ctx, &mut zone.scene);
    ctx.dir = "house";
    let film = ctx.texture(&mut zone.scene, "reel.jpg", TexKind::Color)?;
    let sun = ctx.texture(&mut zone.scene, "sun_door.jpg", TexKind::Color)?;
    let programme = ctx.texture(&mut zone.scene, "programme.jpg", TexKind::Color)?;
    let props = props::Looks {
        rust,
        brass: stuff.metal(0xc79a4b, 0.28),
        print,
        sun: props::printed(sun, 0.32),
        programme: props::printed(programme, 0.8),
        plaster,
        brick,
    };
    let looks = Looks {
        props,
        forest: forest::Looks::load(&mut ctx, &mut zone.scene)?,
        sack: ctx.material(&mut zone.scene, "sack", 0.22)?.with_rim(0.0),
        boards,
        rust,
        film: (film, black),
    };
    // Whoever comes with a reel is to see from the front where that goes.
    let lamp = zone.scene.add_spot_light(
        SpotLight::look_at(props::LAMP, visits::TRAY, 0xffd9a0, 0.0, 6.0, 0.7)
            .with_angles(0.35, 0.7),
    );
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
        dress::light(scene, played.borrow().year);
        if let Some(lamp) = scene.spot_lights_mut().get_mut(lamp) {
            lamp.intensity = played.borrow().hoist_light();
        }
        if let Some(cast) = &*drawn.borrow() {
            cast.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, cast) = furnish(scene, &stuff, &looks, &house);
        show.replace(Some(cast));
        gameplay
    }));
    // A house with its lights on, for an audience.
    zone.then_gain = 1.45;
    zone.shots = shots();
    zone.revisit = Some(revisit);
    zone.script = script(
        zone.exits
            .first()
            .map_or(rig::DOOR, |exit| exit.trigger_center),
    );
    Ok(zone)
}

/// What the new things are made of.
struct Looks {
    props: props::Looks,
    forest: forest::Looks,
    sack: StandardMaterial,
    boards: StandardMaterial,
    rust: StandardMaterial,
    /// The scenes of the film, and black.
    film: (TextureId, TextureId),
}

/// Everything that moves.
struct Cast {
    meadow: forest::Meadow,
    reel: dress::Reel,
    rig: rig::Rig,
    corn: NodeId,
    props: props::Props,
    guests: Crowd,
}

impl Cast {
    fn draw(&self, scene: &mut Scene, house: &House) {
        self.rig.draw(scene, house);
        house.corn.draw(scene, self.corn);
        self.props.draw(scene, house);
        (self.reel).draw(scene, house.time, house.loaded, house.still());
        self.meadow.draw(scene, house.time, |at| house.bloom(at));
        self.guests.draw(scene, |who| {
            house
                .guests
                .get(who)
                .copied()
                .filter(|_| house.is_here(who))
        });
    }
}

fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    looks: &Looks,
    house: &Shared<House>,
) -> (Gameplay, Cast) {
    let rig = rig::build(scene, stuff, looks.rust, looks.sack);
    let meadow = forest::Meadow::build(scene, &looks.forest);
    let mut set = forest::trees(scene, &looks.forest);
    set.extend(dress::build(scene, looks.boards, &cast::TAKEN));
    set.extend(&meadow.nodes);
    let reel = dress::Reel::build(scene, looks.film.0, looks.film.1);
    set.push(reel.node);
    let (corn, cart) = corn::build(scene, stuff);
    let everybody: Vec<_> = (cast::everybody().into_iter().enumerate())
        .map(|(index, manner)| (cast::dress(index), manner))
        .collect();
    let guests = Crowd::new(scene, stuff, &everybody);
    let made = props::build(scene, stuff, &looks.props);

    let film = |node: NodeId| Effect::new(Trigger::Film, 0.0, EffectKind::Show(node));
    let mut effects: Vec<Effect> = (rig.film.iter().copied())
        .chain(cart)
        .chain(set)
        .chain([corn])
        .chain(guests.nodes())
        .chain(made.film)
        .map(film)
        .collect();
    effects.extend(
        (made.today.iter())
            .map(|node| Effect::new(Trigger::Unfilmed, 0.0, EffectKind::Show(*node))),
    );
    for name in cinema::RUIN
        .iter()
        .chain(&TODAY)
        .chain(&cinema::seats::WORN)
    {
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
    let [reel_item, programme, doorlet] = made.items;
    let film_set = FilmSet {
        things: vec![
            Thing::today(2.0),
            Thing::today(1.3).waiting(),
            Thing::prop(1.0).waiting(),
            Thing::prop(1.0).waiting(),
        ],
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
        cradles: vec![
            Cradle {
                name: "dish",
                verb: "Lay in",
                year: Year::Film,
                accepts: Vec::new(),
                rest: Pose3::new(rig::DISH, Quat::IDENTITY),
                focus: rig::DISH - Vec3::Y * 0.08,
                radius: 0.3,
            },
            Cradle {
                name: "film hoist",
                verb: "Put on",
                year: Year::Film,
                accepts: vec![state::REEL],
                rest: Pose3::new(visits::TRAY, Quat::IDENTITY),
                focus: visits::TRAY,
                radius: 0.4,
            },
            Cradle {
                name: "wall",
                verb: "Hang on",
                year: Year::Film,
                accepts: vec![state::DOORLET],
                rest: Pose3::new(
                    props::HOOK,
                    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                ),
                focus: props::HOOK,
                radius: 0.8,
            },
        ],
        // The door in the desert, on the screen.
        swaps: vec![Swap {
            name: "door in the film",
            alike: vec![state::PROGRAMME],
            gives: state::DOORLET,
            centre: DOOR_IN_FILM,
            radius: 0.9,
            reach: 16.0,
            step: None,
        }],
        barriers: vec![
            Collider::aabb(
                Vec3::new(-7.2, 0.0, rig::DOOR.z - rig::OPENING.0),
                Vec3::new(-7.0, rig::OPENING.1, rig::DOOR.z + rig::OPENING.0),
            ),
            Collider::aabb(visits::CROWD.0, visits::CROWD.1),
            // The popcorn machine is long gone today.
            Collider::cuboid_yaw(corn::AT + Vec3::Y * 0.85, Vec3::new(0.8, 1.7, 0.6), -0.5),
        ],
        machine: Some(run_by(house)),
        ..FilmSet::default()
    };
    let gameplay = Gameplay {
        display_name: "Picture House",
        exit_name: "slide",
        items: vec![ball, reel_item, programme, doorlet],
        effects,
        film: Some(film_set),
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
                StepDef::new("The reel you brought belongs up in the booth.")
                    .plainly("There is a hoist at the back of the house, in 1936. Put the reel on it.")
                    .with_toast("There is more of the picture now"),
                StepDef::new("There is a door, but only in the film.")
                    .plainly("The door on the programme looks just like the one on the screen. Swap them, and hang it on the wall."),
                StepDef::new("Another reel for the booth.")
                    .plainly("The hoist at the back of the house takes it up.")
                    .with_toast("There is more of the picture now"),
                StepDef::new("There is an audience in front of the door.")
                    .plainly("They pass things along. Throw them something with colour in it."),
            ],
            locked: "The fire shutter is down",
            solved_objective: "The door is open.",
            solved_toast: "",
        },
        colliders: vec![
            Collider::cuboid(rig::DISH.with_y(0.37), Vec3::new(0.34, 0.74, 0.34)),
        ],
        solve: solve(),
        ..Gameplay::default()
    };
    (
        gameplay,
        Cast {
            meadow,
            reel,
            rig,
            corn,
            props: made.props,
            guests,
        },
    )
}

/// Down from the stage.
const DOWN: [Vec3; 3] = [
    Vec3::new(-1.6, 1.1, -7.3),
    Vec3::new(-4.1, 1.1, -6.75),
    Vec3::new(-4.2, 0.0, -4.85),
];
/// Where the door is on the screen.
const DOOR_IN_FILM: Vec3 = Vec3::new(-0.6, 3.35, -10.25);

/// From the arrival to the open door and back to the stage.
fn solve() -> Vec<Step> {
    let down = DOWN;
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
        // The popcorn first: it is nearer, and it is popcorn.
        Step::WalkTo(Vec3::new(1.9, 0.0, -4.75)),
        Step::LookAt(corn::FOCUS),
        Step::Shot("popcorn"),
        Step::Film {
            name: "corn",
            frames: 8,
            every: 0.12,
        },
        // The ball in the hand is near enough: it all comes down.
        Step::WalkTo(Vec3::new(3.7, 0.0, -4.75)),
        Step::LookAt(corn::FOCUS),
        Step::Wait(1.6),
        Step::Shot("popcorn-down"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
        Step::WalkTo(Vec3::new(0.35, 0.0, -2.3)),
        Step::LookAt(Vec3::new(2.2, 0.4, -2.35)),
        Step::Wait(1.2),
        Step::Shot("meadow"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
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

/// The later visits.
fn revisit(visit: &Visit) -> Vec<Step> {
    match visit.reels {
        1 => fetch_the_door(),
        2 => throw_to_them(),
        _ => Vec::new(),
    }
}

/// From the arrival with a reel to the hoist at the back, with a look around on the way.
fn feed_the_hoist() -> Vec<Step> {
    vec![
        Step::Wait(2.6),
        Step::LookAtItem(state::REEL),
        Step::Shot("reel-out"),
        Step::WalkToItem(state::REEL),
        Step::LookAtItem(state::REEL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(DOWN[0]),
        Step::WalkTo(DOWN[1]),
        Step::WalkTo(DOWN[2]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
        Step::WalkTo(Vec3::new(1.1, 1.5, 9.6)),
        Step::LookAt(visits::TRAY),
        Step::Shot("hoist"),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("hoist-up"),
        Step::Wait(1.8),
        Step::WalkTo(Vec3::new(0.0, 1.5, 9.4)),
        Step::LookAt(Vec3::new(0.0, 2.9, -10.0)),
        Step::Wait(0.6),
        Step::Shot("house"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.4)),
    ]
}

/// The second visit: the door that is only in the film.
fn fetch_the_door() -> Vec<Step> {
    let mut steps = feed_the_hoist();
    steps.extend([
        Step::WalkTo(Vec3::new(-1.9, 0.0, -4.95)),
        Step::LookAtItem(state::PROGRAMME),
        Step::Shot("programme"),
        Step::Interact,
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(-0.4, 0.0, -4.6)),
        Step::LookAt(DOOR_IN_FILM),
        Step::Wait(0.4),
        Step::Shot("door-in-film"),
        Step::Interact,
        Step::Wait(0.9),
        Step::Shot("door-in-hand"),
        Step::WalkTo(Vec3::new(-4.9, 0.0, -5.2)),
        Step::LookAt(props::HOOK),
        Step::Wait(0.3),
        Step::Shot("bare-wall"),
        Step::Interact,
        Step::Film {
            name: "door-grows",
            frames: 8,
            every: 0.2,
        },
        Step::Wait(3.6),
        Step::Shot("door-hung"),
    ]);
    steps.extend(leave());
    steps
}

/// The third visit: an audience in front of the door.
fn throw_to_them() -> Vec<Step> {
    let mut steps = feed_the_hoist();
    steps.extend([
        Step::WalkTo(Vec3::new(-2.2, 0.0, -4.8)),
        Step::LookAt(rig::DOOR + Vec3::Y * 0.6),
        Step::Shot("audience"),
        // The ball lies about in today.
        Step::Goggles,
        Step::Wait(0.8),
        Step::WalkToItem(state::BALL),
        Step::LookAtItem(state::BALL),
        Step::Interact,
        Step::Wait(0.4),
        Step::Goggles,
        Step::Wait(0.8),
        Step::WalkTo(Vec3::new(-2.6, 0.0, -4.85)),
        Step::LookAt(Vec3::new(-5.2, 2.5, -5.1)),
        Step::Throw,
        Step::Film {
            name: "passed-along",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.9),
        Step::Shot("passed-along"),
        Step::Wait(4.4),
        Step::LookAt(rig::DOOR),
        Step::Shot("made-room"),
        Step::Wait(1.6),
        Step::Shot("door-real"),
    ]);
    steps.extend(leave());
    steps
}

/// Through the open door.
fn leave() -> [Step; 2] {
    [
        Step::WalkTo(Vec3::new(-5.4, 0.0, -5.2)),
        Step::WalkTo(Vec3::new(-8.4, 0.0, rig::DOOR.z)),
    ]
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
