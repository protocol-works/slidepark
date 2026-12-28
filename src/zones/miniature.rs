//! The Miniature: a loft over a film stage, with the whole water park as a model on its table, and
//! outside its window the same park as the set of a film, twenty times as big. Whatever happens on
//! the table happens out there at the same instant: both are drawn from one state
//! (`miniature/state.rs`) at two sizes (`miniature/scale.rs`).

mod audience;
mod board;
mod booth;
mod buildings;
mod cast;
mod conductor;
mod crew;
mod drips;
mod fittings;
pub(super) mod ground;
mod hand;
mod joinery;
mod lessons;
mod loft;
mod loose;
mod movers;
mod myself;
mod old;
mod paints;
pub(super) mod park;
mod pour;
mod projector;
mod reel;
mod remarks;
mod roll;
mod scale;
mod script;
mod sides;
mod small;
mod state;
mod table;
#[cfg(test)]
mod tests;
mod tin;
mod tram;
mod tubes;
mod turnings;
mod window;

use std::f32::consts::{FRAC_PI_4, PI};

use relic::prelude::*;

use crate::interact::film::{Cradle, FilmSet, Swap, Year, run_by};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Item, Pose3, Toy, Trigger};
use crate::interact::wheel::Wheel;
use crate::look;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Chute, Collider, Exit, Gate, Pose, Zone, blank_scene,
};

use cast::{Cast, Lofts};
use loft::BORE;
use paints::Paints;
use scale::{LOFT_BACK, LOFT_FRONT, LOFT_X, TABLE_MAX, TABLE_MIN, TABLE_TOP, outside};
use state::{MOUTH, STEP_COLOUR, STEP_REEL, STEP_TREE, Stage, WHEEL_AT};
use window::HATCH;

/// How bright a lamp is in the film, and how bright today.
struct Light {
    film: f32,
    today: f32,
}

/// The lamps, in the order of the scene's spot lights: the one over the table, the giant one over
/// the set, and the big light behind the set.
const LIGHTS: [Light; 3] = [
    Light {
        film: 5.6,
        today: 5.0,
    },
    Light {
        film: 1050.0,
        today: 0.0,
    },
    Light {
        film: 1500.0,
        today: 1100.0,
    },
];

/// What the giant lamp shines on.
fn on_the_set() -> Vec3 {
    outside(Vec3::new(-0.2, 0.8, -0.2))
}

/// The lamps of 1936 for a headset (see [`BakeSpec::film_lamps`]): all of them while the picture runs
/// on the wall, all without what it throws back, and the one that is left when somebody has pulled the
/// cord. The picture does not burn evenly: it is baked as bright as it gets, and never burns with less
/// than half of that.
const BAKED: &[fn(&mut Scene) -> f32] = &[
    |scene| only(scene, &[0, 1, 2], 2.27),
    |scene| only(scene, &[0, 1, 2], 0.0),
    |scene| only(scene, &[2], 0.0),
];

/// Leaves only the spot lights number `which` in `scene`, as they are in the film, and so much of what
/// the running picture throws back.
fn only(scene: &mut Scene, which: &[usize], picture: f32) -> f32 {
    for (at, lamp) in scene.spot_lights_mut().iter_mut().enumerate() {
        let film = LIGHTS.get(at).filter(|_| which.contains(&at));
        lamp.intensity = film.map_or(0.0, |light| light.film);
    }
    for lamp in scene.point_lights_mut() {
        let glows = lamp.position == projector::GLOWS;
        lamp.intensity = if glows { picture } else { 0.0 };
    }
    scene.add(slab());
    1.0
}

/// What stands for the table where its shadow is baked: the table itself is made after the light.
fn slab() -> Mesh {
    const THICK: f32 = 0.1;
    let (size, middle) = (TABLE_MAX - TABLE_MIN, (TABLE_MAX + TABLE_MIN) * 0.5);
    let look = StandardMaterial::from_hex(0x808080);
    Mesh::new(BoxGeometry::new(size.x, THICK, size.y), look).with_position(Vec3::new(
        middle.x,
        TABLE_TOP - THICK * 0.5,
        middle.y,
    ))
}

/// Where one gets to one's feet, and what one looks at: from this corner the cinema and the dome are
/// to be seen on the table and, over them, by the window.
const ARRIVES: (Vec3, Vec3) = (Vec3::new(2.1, 0.0, 1.6), Vec3::new(-1.0, 0.0, -1.35));

/// The bulb on the empty stage.
const GHOST_LIGHT: f32 = 70.0;

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x05060a);
    let paints = Paints::new(ctx, &mut scene)?;
    let shell = loft::build();
    let mut colliders = shell.colliders.clone();
    colliders.push(projector::solid());
    let lofts = cast::raise(&mut scene, &paints, shell);

    let lamp = fittings::LAMP + Vec3::Y * 0.02;
    scene.add_spot_light(
        SpotLight::new(lamp, Vec3::NEG_Y, 0xfff0d8, LIGHTS[0].film, 7.0, 1.12)
            .with_cast_shadow(true),
    );
    scene.add_spot_light(
        SpotLight::look_at(
            Vec3::new(6.0, 30.0, 4.0),
            on_the_set(),
            0xfff4e4,
            LIGHTS[1].film,
            140.0,
            0.72,
        )
        .with_cast_shadow(true),
    );
    scene.add_spot_light(SpotLight::look_at(
        Vec3::new(-18.0, 34.0, -66.0),
        Vec3::new(-2.0, 0.0, -40.0),
        0xe8f0ff,
        LIGHTS[2].film,
        120.0,
        0.46,
    ));
    scene.add_point_light(PointLight::new(old::GHOST, 0xffcf94, 0.0, 45.0));
    // What the running picture throws back into the room.
    scene.add_point_light(PointLight::new(projector::GLOWS, 0xfff2dc, 0.0, 5.5));
    // Whoever only walks past the mouth, along the wall, does not leave: that takes a step into it.
    let exit = Exit {
        trigger_center: Vec3::new(MOUTH.x + 0.12, 1.0, MOUTH.z),
        trigger_half: Vec3::new(0.32, 1.2, 0.75),
        interact_radius: 1.4,
        ..Exit::new(MOUTH, Vec3::X, 0.0)
    };
    let arrival = Pose::facing(ARRIVES.0, ARRIVES.1);
    let mut zone = Zone::new(scene, arrival, exit);
    zone.colliders = colliders;
    zone.ways_out = vec![Gate::Chute(Chute::new(tubes::way_out()).with_radius(BORE))];
    zone.way_in = Some(Gate::Chute(Chute::new(tubes::way_in()).with_radius(BORE)));
    zone.baked.rects.push(
        // What comes in by the window.
        RectAreaLight::new(
            Vec3::new(0.0, 2.2, LOFT_FRONT - 0.5),
            0xdfe8f4,
            3.4,
            6.0,
            2.6,
        )
        .with_rotation(Quat::from_rotation_y(PI)),
    );
    zone.baked.points.push(PointLight::new(
        Vec3::new(1.5, 2.4, 2.4),
        0xffd9a8,
        1.6,
        9.0,
    ));
    zone.bake = BakeSpec::default().with_texels_per_unit(10.0).with_volume(
        Vec3::new(-LOFT_X + 0.5, 0.3, LOFT_FRONT + 0.3),
        Vec3::new(LOFT_X - 0.5, 3.6, LOFT_BACK - 0.3),
    );
    zone.bake.film_lamps = BAKED;
    zone.bake.film_beyond = Some(on_the_set());
    zone.bake.film_model = Some(board::model);
    zone.post = look::with_shafts(look::base().with_exposure(1.1), 0.10, 0.002);
    // A loft full of daylight: hard film.
    zone.film_contrast = 1.5;
    zone.shots = script::shots();
    zone.script = script::script(exit.trigger_center);

    let stage = Shared::new(Stage::default());
    let show: Shared<Option<Cast>> = Shared::new(None);
    let (played, drawn) = (stage.clone(), show.clone());
    zone.animate = Some(Box::new(move |scene, _| {
        if let Some(cast) = &mut *drawn.borrow_mut() {
            cast.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, cast) = furnish(scene, &paints, &lofts, &stage);
        show.replace(Some(cast));
        gameplay
    }));
    Ok(zone)
}

fn furnish(
    scene: &mut Scene,
    paints: &Paints,
    lofts: &Lofts,
    stage: &Shared<Stage>,
) -> (Gameplay, Cast) {
    cast::glaze(scene, paints);
    let (mut cast, items) = Cast::new(scene, paints, lofts, &stage.borrow());
    let show = |on: Trigger| move |node: &NodeId| Effect::new(on, 0.0, EffectKind::Show(*node));
    let mut effects: Vec<Effect> = (cast.film.iter().map(show(Trigger::Film)))
        .chain(cast.today.iter().map(show(Trigger::Unfilmed)))
        .collect();
    let lean = Quat::from_rotation_x(fittings::LEAN);
    for effect in cast::renew(scene, paints) {
        if let (Trigger::Unfilmed, EffectKind::Show(node)) = (effect.trigger, effect.kind) {
            cast.today.push(node);
        }
        effects.push(effect);
    }
    effects.push(Effect::new(
        Trigger::Used(state::TOY_WHEEL),
        0.0,
        EffectKind::Dial {
            toy: state::TOY_WHEEL,
            node: cast.wheel,
            base: lean,
            axis: lean * Vec3::Z,
            angle: FRAC_PI_4,
        },
    ));
    // They stay where they are; an effect that says so keeps the ride from clearing them away.
    effects.extend(
        (cast.picture.screens().chain(cast.gloom.screens())).map(|(node, at)| {
            let kind = EffectKind::Move {
                node,
                from: at,
                to: at,
            };
            Effect::new(Trigger::Film, 0.0, kind)
        }),
    );
    (gameplay(items, effects, &cast, stage), cast)
}

fn gameplay(
    items: Vec<Item>,
    effects: Vec<Effect>,
    cast: &Cast,
    stage: &Shared<Stage>,
) -> Gameplay {
    let toy = |name, verb, focus, radius, part, states| Toy {
        name,
        verb,
        focus,
        radius,
        parts: vec![part],
        states,
        start: 0,
        wheel: None,
    };
    let ride = stage.borrow().landing();
    let set = FilmSet {
        things: loose::things(),
        cradles: vec![
            Cradle {
                name: "park",
                verb: "Pour over",
                year: Year::Film,
                accepts: vec![loose::CAN, loose::JUG],
                wrong: "",
                rest: pour::tipped(),
                // Anywhere over the table will do.
                focus: Vec3::new(-0.02, 1.02, -0.1),
                radius: 0.95,
            },
            Cradle {
                name: "projector",
                verb: "Put the reel on",
                year: Year::Film,
                accepts: vec![loose::REEL],
                // What it wants is said by the room itself, for as long as it wants it.
                wrong: "",
                rest: projector::on_spindle(),
                focus: projector::SPINDLE - Vec3::Y * 0.12,
                radius: 0.42,
            },
            Cradle {
                name: "park",
                verb: "Pour over",
                year: Year::Film,
                accepts: vec![loose::CAN, loose::JUG],
                wrong: "",
                rest: pour::tipped(),
                focus: fittings::HOOK_AT,
                radius: 0.16,
            },
            Cradle {
                name: "stand",
                verb: "Put on",
                year: Year::Film,
                accepts: vec![usize::MAX],
                wrong: "Here a ball only lies about. On the park on the table it does something",
                rest: Pose3::new(loose::RINGS[0], Quat::IDENTITY),
                focus: loose::RINGS[0],
                radius: 0.17,
            },
        ],
        swaps: vec![Swap {
            name: "tiny reel",
            wants: "It wants something larger that looks just like it",
            alike: vec![loose::WHEEL],
            gives: loose::REEL,
            centre: booth::reel_at(),
            radius: 0.10,
            size: booth::REEL_R,
            reach: 2.6,
            step: Some(STEP_REEL),
        }],
        barriers: vec![
            Collider::cuboid(ride - Vec3::Y * 0.06, Vec3::new(1.7, 0.12, 1.1)),
            Collider::aabb(
                Vec3::new(MOUTH.x - 0.02, 0.0, MOUTH.z - BORE),
                Vec3::new(MOUTH.x + 0.3, MOUTH.y + BORE, MOUTH.z + BORE),
            ),
        ],
        machine: Some(run_by(stage)),
        ..FilmSet::default()
    };
    Gameplay {
        display_name: "The Miniature",
        exit_name: "slide",
        items,
        toys: vec![
            Toy {
                wheel: Some(Wheel {
                    travel: FRAC_PI_4,
                    teeth: 16,
                }),
                ..toy(
                    "handwheel",
                    "Turn",
                    WHEEL_AT,
                    0.24,
                    cast.wheel,
                    state::CYCLE as u8,
                )
            },
            toy("lamp cord", "Pull", fittings::CORD, 0.14, cast.cord, 2),
            toy(
                "tiny roof",
                "Tap",
                scale::inside(sides::SKYLIGHT),
                0.12,
                cast.roof,
                1,
            ),
        ],
        effects,
        film: Some(set),
        bearers: vec![loose::wedged()],
        puzzle: puzzle(),
        solve: script::solve(),
        ..Gameplay::default()
    }
}

fn puzzle() -> PuzzleDef {
    PuzzleDef {
        steps: vec![
            StepDef::new("There is a park on the table and the same one outside, and nothing moves in either.")
                .plainly("Take a ball from the stands, let go of it over the park on the table, and look out of the window.")
                .within(25)
                .with_toast("What lies on the table lies outside too, as big as a house"),
            StepDef::new("The tram outside rings and cannot pass: a little tree lies across its track on the table.")
                .plainly("Roll a ball against the little tree. The brass handwheel tilts the table.")
                .within(30),
            StepDef::new("The projector has no reel, and the conductor has only brought a wheel.")
                .plainly("On the table there is a tiny reel, on the roof of the cinema. Hold the cartwheel up to it.")
                .within(25)
                .after(1 << STEP_TREE, "The tram is still stuck")
                .with_toast("It is as big as it looks"),
            StepDef::new("The way out is only a picture, and it stands still.")
                .plainly("Put the reel on the projector.")
                .within(25)
                .after(1 << STEP_REEL, "The projector has no reel")
                .with_toast("The picture runs: it is a film of a way out"),
            StepDef::new("The film runs, as grey as the park on the table. The conductor has brought a can.")
                .plainly("There is colour in the conductor's can. Pour it over the park on the table.")
                .within(25)
                .after(1 << STEP_TREE, "The tram is still stuck")
                .with_toast("The colour runs over the hills"),
        ],
        locked: "It is only a picture.",
        solved_objective: "The slide is real.",
        solved_toast: "",
    }
}

const _: () = assert!(STEP_COLOUR == 4 && HATCH.0.x < HATCH.1.x);
