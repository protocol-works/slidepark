//! The Pier: a film studio with a dry tank in it, and in 1936 a sea of plywood on rollers under a
//! moon of papier-mâché. Water comes from what belongs on it, and then goes where the moon goes.
//!
//! `plan.rs` says where everything is, `state.rs` what happens (with `tide.rs`, `ferry.rs`,
//! `side.rs` and `paint.rs`), `shell.rs`, `tower.rs`, `waves.rs`, `sky.rs`, `props.rs` and `water.rs` build it, and
//! `cast.rs` draws it.

mod behind;
mod cast;
mod ferry;
mod flotsam;
mod paint;
mod plan;
mod props;
mod rain;
mod rig;
mod script;
mod shell;
mod side;
mod sky;
mod state;
#[cfg(test)]
mod tests;
mod tide;
mod tower;
mod water;
mod waves;

use relic::prelude::*;

use crate::interact::film::{Cradle, Deck, FilmSet, Spot, Swap, Thing, Year, run_by};
use crate::interact::kit;
use crate::interact::spec::{
    Effect, EffectKind, Gameplay, Item, Mark, Nature, Pose3, Toy, Trigger, Water,
};
use crate::interact::things::{self, Stuff};
use crate::interact::wheel::Wheel;
use crate::look;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Chute, Collider, Exit, Gate, Pose, Zone, blank_scene,
};
use crate::zones::guests::{Dress, Figure, Hat};

use cast::Cast;
use plan::{
    BACK, BALL, BOARD, BOARDS, BOAT, BRIDGE, CLOTH, DOOR, EAVES, EDGE, FLOOR, HALL, HOOK, LANTERN,
    MOON, MOON_RADIUS, POT, RENT, REST, ROWS, SEAM, SHEET, SUNK, TOWER, WIND, landing,
};
use shell::{LIP, MOUTH, Set, Skins};
use state::Pier;

/// How the three guests are dressed.
const GUESTS: [Dress; 3] = [
    Dress {
        hat: Hat::Trilby,
        coat: 0x3b4552,
        felt: 0x2a2c31,
    },
    Dress {
        hat: Hat::Bowler,
        coat: 0x4a3a33,
        felt: 0x1d1b1c,
    },
    Dress {
        hat: Hat::Cloche,
        coat: 0x5b6a68,
        felt: 0x8a4a4a,
    },
];

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    raise(ctx).map(|(zone, _)| zone)
}

/// The room and what happens in it.
fn raise(ctx: &mut BuildCtx<'_>) -> BuildResult<(Zone, Shared<Pier>)> {
    let mut scene = blank_scene(0x000000);
    let stuff = Stuff::new(ctx, &mut scene);
    let skins = Skins::new(ctx, &mut scene, &stuff)?;
    let mut set = Set {
        scene: &mut scene,
        skins,
        colliders: Vec::new(),
        loose: Vec::new(),
    };
    shell::build(&mut set);
    tower::build(&mut set);
    waves::drapes(&mut set);
    let fallen = waves::wrecks(&mut set);
    let heavens = sky::build(&mut set, ctx, &stuff)?;
    let bulb = behind::build(&mut set, ctx, &stuff)?;
    let steel = ctx.material(set.scene, "thunder", 1.0)?.with_metallic(0.45);
    let things = props::build(&mut set, &stuff, steel.with_rim(0.0));
    let glass = rig::build(&mut set);
    let mut loose = std::mem::take(&mut set.loose);
    loose.extend(heavens.loose());
    let colliders = std::mem::take(&mut set.colliders);
    let waves = waves::Waves::build(&mut scene, &skins);
    let sea = water::build(&mut scene, ctx)?;
    let flotsam = flotsam::build(&mut scene, &skins);
    let red = paint::Red::build(&mut scene);
    let paper = sky::moon_skin(ctx, &mut scene, 0.42)?;
    lamps(&mut scene);
    // The light that is baked is today's, and what is not there today must not stand in it.
    for node in kit::find_all(&scene, |name| name.starts_with("film-")) {
        if let Some(mut node) = scene.node_mut_by_id(node) {
            node.set_visible(false);
        }
    }

    let exit = Exit::new(MOUTH, Vec3::NEG_Z, BRIDGE.y);
    let mut zone = Zone::new(
        scene,
        Pose::facing(script::ARRIVAL, Vec3::new(0.2, 0.0, 0.0)),
        exit,
    );
    zone.colliders = colliders;
    zone.ways_out = vec![Gate::Chute(Chute::new(vec![MOUTH, MOUTH - Vec3::Z * 2.0]))];
    zone.way_in = Some(Gate::Chute(Chute::new(vec![LIP + Vec3::Z * 2.0, LIP])));
    daylight(&mut zone);
    zone.bake = BakeSpec::default().with_texels_per_unit(9.0).with_volume(
        Vec3::new(-HALL + 0.5, FLOOR + 0.3, BACK + 0.4),
        Vec3::new(HALL - 0.5, EAVES + 1.2, 18.4),
    );
    zone.bake.probe_spacing = 1.6;
    zone.bake.probe_lit = loose;
    zone.post = haze(look::base());
    zone.then_gain = 1.3;
    zone.film_contrast = 1.2;

    let pier = Shared::new(Pier::default());
    // The guests and the loose things are made with the puzzle, once the light is baked; the hook
    // that moves everything is made here and finds them then.
    let show: Shared<Option<Cast>> = Shared::new(None);
    let (played, drawn, happens) = (pier.clone(), show.clone(), pier.clone());
    zone.animate = Some(Box::new(move |scene, _| {
        if let Some(cast) = &mut *drawn.borrow_mut() {
            cast.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let start = Pier::default();
        let guests: Vec<Figure> = (GUESTS.iter().zip(&start.guests))
            .map(|(dress, manner)| Figure::new(scene, &stuff, *dress, manner))
            .collect();
        let baked = (scene.meshes().iter())
            .filter_map(|mesh| Some((mesh.node, mesh.lightmap.as_ref()?.intensity)))
            .collect();
        let probes = (scene.irradiance_volume.as_ref()).map_or(1.0, |volume| volume.intensity);
        let gameplay = furnish(scene, &stuff, paper, &guests, &fallen, &pier);
        let filmed = (gameplay.items.iter().skip(state::PAPER_MOON))
            .flat_map(|item| item.parts.iter().copied())
            .collect();
        show.replace(Some(Cast {
            sky: heavens.clone(),
            waves: waves.clone(),
            props: things.clone(),
            flotsam: flotsam.clone(),
            red: red.clone(),
            sea,
            burning: [(glass, 9.0), (bulb, 14.0)],
            guests,
            baked,
            probes,
            today: kit::find_all(scene, |name| name.starts_with("today-")),
            filmed,
            lit: None,
        }));
        gameplay
    }));
    zone.shots = script::shots();
    zone.script = script::script(exit.trigger_center);
    Ok((zone, happens))
}

/// The lamps that burn while one plays: `Cast::light` says what each is for.
fn lamps(scene: &mut Scene) {
    let spot =
        |at: Vec3, to: Vec3, hue: u32, wide: f32| SpotLight::new(at, to - at, hue, 0.0, 40.0, wide);
    let mut key = spot(Vec3::new(8.0, 12.0, 0.0), Vec3::ZERO, 0xfff3dc, 0.7);
    key.cast_shadow = true;
    key.shadow_light_radius = 0.03;
    scene.add_spot_light(key);
    for (at, to, hue, wide) in [
        (
            Vec3::new(-8.6, 7.9, -12.6),
            Vec3::new(1.4, 0.4, 2.0),
            0xcfdcf0,
            0.8,
        ),
        (plan::LAMP, MOON, 0xffeccb, 0.10),
        (
            Vec3::new(-7.5, 7.6, -4.6),
            Vec3::new(-1.0, 5.2, CLOTH),
            0xc9d6ea,
            0.95,
        ),
        (
            Vec3::new(0.0, 8.3, 18.4),
            Vec3::new(0.0, 0.0, 14.2),
            0xf2e8d4,
            1.12,
        ),
    ] {
        let mut light = spot(at, to, hue, wide);
        light.cast_shadow = false;
        scene.add_spot_light(light);
    }
    for hue in [0xdfe8f5, 0xffd9a0, 0xffb469] {
        scene.add_point_light(PointLight::new(MOON, hue, 0.0, 12.0));
    }
}

/// The light of a summer's day through the hole in the roof.
fn daylight(zone: &mut Zone) {
    let (a, b) = shell::BREACH;
    let mid = Vec3::new(4.0, 10.9, (a + b) * 0.5);
    let down = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let lean = Quat::from_rotation_z(-0.29);
    zone.baked
        .rects
        .push(RectAreaLight::new(mid, 0xcfe2f2, 34.0, 7.0, b - a - 0.4).with_rotation(lean * down));
    // A door that stands open somewhere behind one, and the light under the eaves.
    for side in [-1.0_f32, 1.0] {
        zone.baked.rects.push(
            RectAreaLight::new(Vec3::new(side * 5.0, 8.3, 9.5), 0xe8e4d6, 4.0, 5.0, 9.0)
                .with_rotation(down),
        );
    }
    // The room behind the sky has a window of its own; its light falls through the holes in the rags.
    zone.baked.rects.push(
        RectAreaLight::new(Vec3::new(BRIDGE.x, 7.3, -16.9), 0xffe6c4, 15.0, 2.4, 2.4)
            .with_rotation(down),
    );
    let mut sun = SpotLight::new(
        Vec3::new(9.4, 16.5, -6.2),
        Vec3::new(-11.0, -17.5, 5.8),
        0xffd9a4,
        900.0,
        40.0,
        0.34,
    );
    sun.cast_shadow = true;
    zone.baked.spots.push(sun);
}

/// The moon as it lies in a hand.
/// The haze in the hall. It scatters the light every way alike, so that it does not glare when one
/// looks back at the lamp.
fn haze(post: PostProcessConfig) -> PostProcessConfig {
    post.with_light_shafts(
        LightShaftConfig::new()
            .with_intensity(0.5)
            .with_density(0.0012)
            .with_max_distance(30.0)
            .with_steps(24)
            .with_temporal(true)
            .with_anisotropy(0.2),
    )
}

fn paper_moon(scene: &mut Scene, skin: StandardMaterial) -> Item {
    // On the first landing, if it is ever lost.
    let home = Pose3::new(landing(0) + Vec3::Y * 1.15, Quat::from_rotation_y(-0.8));
    let part = scene.add(
        Mesh::new(Geometry::custom(sky::moon_mesh(0.2, 36)), skin)
            .with_name("moon-in-hand")
            .with_position(home.position)
            .with_rotation(home.rotation)
            .with_cast_shadow(false),
    );
    Item {
        name: "moon",
        parts: vec![part],
        half: Vec3::splat(0.2),
        home,
        mass: 0.6,
        hold: Quat::IDENTITY,
        nature: Nature::BALL.with_bounce(0.45).with_density(0.3),
    }
}

fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    paper: StandardMaterial,
    guests: &[Figure],
    fallen: &[Collider],
    pier: &Shared<Pier>,
) -> Gameplay {
    let mut effects: Vec<Effect> = guests
        .iter()
        .flat_map(Figure::nodes)
        .map(|node| Effect::new(Trigger::Film, 0.0, EffectKind::Show(node)))
        .collect();
    // What the drawing shows and hides by itself is not among these.
    let own = [
        "film-cloud",
        "film-gull",
        "film-coin",
        "film-wet",
        "film-lips",
        "film-sitting",
        "film-red-drops",
        "film-red-blot",
    ];
    for (sign, year) in [("film-", Trigger::Film), ("today-", Trigger::Unfilmed)] {
        let nodes = kit::find_all(scene, |name| name.starts_with(sign) && !own.contains(&name));
        effects.extend(
            nodes
                .into_iter()
                .map(|node| Effect::new(year, 0.0, EffectKind::Show(node))),
        );
    }
    for name in ["waves", "waves-back"] {
        effects.extend(kit::only(scene, name, Trigger::Film));
    }

    let ring = state::hung();
    let gentleman = state::GUESTS[state::GENTLEMAN].0 + Vec3::Y * 1.3;
    let mut items = vec![
        things::lifebuoy(scene, stuff, ring),
        things::beach_ball(
            scene,
            stuff,
            [0xc4341f, 0x2f6f8f],
            Pose3::new(BALL, Quat::from_rotation_y(0.4)),
        ),
        paper_moon(scene, paper),
    ];
    items.extend((0..3).map(|index| props::fish(scene, stuff, index)));

    let mut barriers: Vec<Collider> = ROWS
        .iter()
        .map(|(z, from, to)| {
            Collider::aabb(
                Vec3::new(*from, FLOOR, z - 0.42),
                Vec3::new(*to, -0.12, z + 0.42),
            )
        })
        .collect();
    barriers.push(props::wreck());
    barriers.extend(fallen.iter().cloned());
    barriers.push(props::fish_crate());
    let (out, top) = (TOWER.x - plan::STAIR.1, landing(3).y);
    barriers.push(Collider::aabb(
        Vec3::new(out, top, TOWER.z - plan::STAIR.1),
        Vec3::new(out + 0.05, top + 0.97, TOWER.z - plan::STAIR.0),
    ));

    // The floors that move are built under that of the tank, where they are in nobody's way, each with
    // the middle of its top at `SUNK`.
    let floor = |x: f32, z: f32, half: Vec2, thick: f32| {
        Collider::cuboid(
            Vec3::new(x, SUNK - thick * 0.5, z),
            Vec3::new(2.0 * half.x, thick, 2.0 * half.y),
        )
    };
    let set = FilmSet {
        things: vec![
            Thing::today(1.9),
            Thing::today(1.7),
            Thing::prop(1.3).waiting(),
            Thing::prop(0.9),
            Thing::prop(0.9),
            Thing::prop(0.9),
        ],
        spots: vec![
            Spot {
                name: "lighthouse",
                focus: LANTERN,
                radius: 0.6,
                glow: 3.3,
                step: Some(state::STEP_LIGHT),
                parts: Vec::new(),
            },
            // It only turns green, but whoever needs a grey ball can always leave the colour here.
            Spot {
                name: "painted door",
                focus: DOOR,
                radius: 0.4,
                glow: 1.3,
                step: None,
                parts: kit::find(scene, "painted-door"),
            },
        ],
        cradles: vec![
            Cradle {
                name: "lifebuoy hook",
                verb: "Hang up",
                year: Year::Film,
                accepts: vec![state::LIFEBUOY],
                wrong: "",
                rest: ring,
                focus: HOOK,
                radius: 0.3,
            },
            // He holds it up to the moon, and throws it back. The moon itself is not for him.
            Cradle {
                name: "gentleman",
                verb: "Hand to",
                year: Year::Film,
                accepts: [&[state::LIFEBUOY, state::BEACH_BALL][..], &state::FISH].concat(),
                wrong: "",
                rest: Pose3::new(gentleman + Vec3::Y * 0.4, Quat::IDENTITY),
                focus: gentleman,
                radius: 0.4,
            },
        ],
        swaps: vec![Swap {
            name: "moon",
            wants: "From here it is no bigger than a ball",
            alike: vec![state::BEACH_BALL],
            gives: state::PAPER_MOON,
            centre: MOON,
            radius: MOON_RADIUS,
            size: MOON_RADIUS,
            reach: 34.0,
            step: Some(state::STEP_MOON),
        }],
        barriers,
        decks: vec![
            Deck {
                solids: vec![floor(0.0, 0.0, BOAT, 0.25)],
            },
            Deck {
                solids: BOARDS.map(|at| floor(at.x, at.y, BOARD, 0.12)).to_vec(),
            },
            Deck {
                solids: vec![Collider::aabb(
                    Vec3::new(-HALL, SUNK - 0.4, CLOTH),
                    Vec3::new(HALL, SUNK, EDGE),
                )],
            },
            // The seam in the sky: a wall that goes away, which nothing can be thrown through.
            Deck {
                solids: vec![Collider::aabb(
                    Vec3::new(SEAM.x - RENT.x - 0.1, SEAM.y - RENT.y - 0.1, CLOTH - 0.42),
                    Vec3::new(SEAM.x + RENT.x + 0.1, SEAM.y + RENT.y + 0.1, CLOTH),
                )],
            },
        ],
        painted: vec![0],
        lens: None,
        machine: Some(run_by(pier)),
    };
    Gameplay {
        display_name: "The Pier",
        exit_name: "slide",
        items,
        effects,
        film: Some(set),
        waters: vec![Water {
            min: Vec3::new(-HALL, FLOOR, CLOTH),
            max: Vec3::new(HALL, REST, EDGE),
            flipped: false,
            follows: None,
        }],
        marks: vec![Mark {
            name: "horizon",
            centre: SEAM,
            radius: 0.9,
            step: None,
            parts: Vec::new(),
        }],
        toys: vec![
            Toy {
                name: "wind machine",
                verb: "Turn",
                focus: WIND + Vec3::X * 0.86,
                radius: 0.4,
                parts: kit::find(scene, "wind-drum"),
                states: 4,
                start: 0,
                wheel: Some(Wheel {
                    travel: -std::f32::consts::FRAC_PI_2,
                    teeth: 0,
                }),
            },
            Toy {
                name: "thunder sheet",
                verb: "Shake",
                focus: SHEET,
                radius: 0.55,
                parts: kit::find(scene, "thunder-sheet"),
                states: 1,
                start: 0,
                wheel: None,
            },
            Toy {
                name: "red paint",
                verb: "Splash",
                // Over its rim while it stands on the ground, and at it once it floats.
                focus: POT + Vec3::Y * 0.36,
                radius: 0.45,
                parts: kit::find(scene, "pot-paint"),
                states: 1,
                start: 0,
                wheel: None,
            },
        ],
        puzzle: puzzle(),
        solve: script::solve(),
        ..Gameplay::default()
    }
}

fn puzzle() -> PuzzleDef {
    let step = |index: usize| 1_u8 << index;
    PuzzleDef {
        // What there is to do depends on where the things of today are, and which of them is grey: the
        // machine says it (`state/need.rs`). These are the words of whoever has only just come in.
        steps: vec![
            StepDef::new("The way on is behind the sky, across a sea of grey paint.")
                .plainly("Today a lifebuoy hangs at the jetty. Bring it, and throw it on the sea.")
                .within(45)
                .with_toast("That is water"),
            StepDef::new("The lighthouse is grey, lamp and all. It wants a colour from today.")
                .after(step(state::STEP_WATER), "There is no sea to light yet")
                .with_toast("The whole sea has seen it"),
            StepDef::new("The light has stopped on the moon. It is round, and it is grey.")
                .after(step(state::STEP_LIGHT), "It is too dark up there to tell")
                .with_toast("You have the moon"),
            StepDef::new("The sea wants to be where the moon is.")
                .after(step(state::STEP_MOON), "The sea has no reason to")
                .with_toast("High water"),
            StepDef::new("The light lies on a seam in the sky.")
                .after(step(state::STEP_TIDE), "The sea does not come up that far"),
        ],
        locked: "The sky is in the way",
        solved_objective: "The sky is open.",
        solved_toast: "The sea goes on behind it",
    }
}
