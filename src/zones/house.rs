//! The picture house of the third lap: the cinema again, on an evening it has waited ninety years
//! for. The way out is behind a fire shutter once more, and in 1936 there is only a door painted
//! on the wall behind that.
//!
//! The shell is the cinema's own. What is new is in `rig.rs` (the rope with the sandbags, the
//! painted door), `shutter.rs`, `props.rs` (the hoist, the programme, the door on the wall),
//! `toy.rs` (that door while it is small), `corn.rs` and `cart.rs` (the popcorn), `cast.rs` (the
//! audience), and `state.rs`, `visits.rs`, `roll.rs` (the first reel, which runs
//! ahead), `relay.rs` (what they hand on), `lost.rs` (what they pick up), `drain.rs` (the ball that
//! loses its colour) and `premiere.rs` (what happens). `walks.rs` has the scripted player's way
//! through all of it.

mod cart;
mod cast;
mod corn;
mod drain;
mod dress;
mod forest;
mod lights;
mod lost;
mod premiere;
mod props;
mod reel;
mod relay;
mod rig;
mod roll;
mod shutter;
mod state;
#[cfg(test)]
mod tests;
mod toy;
mod visits;
mod walks;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::interact::film::{Cradle, FilmSet, Spot, Swap, Thing, Year, run_by};
use crate::interact::kit;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Collider, Shot, Zone};
use crate::zones::guests::{Crowd, Detail};

use super::cinema;
use state::House;

/// What of the cinema is only there today.
const TODAY: [&str; 10] = [
    // They stand in for the seats when the light is baked, and show where a back is missing.
    "seat-occluders",
    "exit-door",
    "exit-door-brass",
    "breach-bricks",
    "screen",
    "screen-timber",
    "screen-flaps",
    "projected-image",
    "film-ribbon",
    "film-cans",
];

/// Builds it from the cinema's own parts.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut ctx = BuildCtx {
        assets: ctx.assets,
        dir: "cinema",
    };
    let mut zone = cinema::build(&mut ctx)?;
    settle(&mut zone.scene);
    let heaps = heaps(&mut zone.colliders);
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
    let fresh = cinema::Fresh::load(&mut ctx, &mut zone.scene)?;
    let brick = ctx
        .material(&mut zone.scene, "brick", 1.5)?
        .with_color_hex(0x8a8078)
        .with_rim(0.0);
    let black = ctx.texture(&mut zone.scene, "black.png", TexKind::Color)?;
    let stuff = Stuff::new(&mut ctx, &mut zone.scene);
    ctx.dir = "house";
    let mut load = |name: &str, tile_m: f32| -> BuildResult<StandardMaterial> {
        Ok(ctx.material(&mut zone.scene, name, tile_m)?.with_rim(0.0))
    };
    let beaten = load("brass", 0.55)?
        .with_metallic(0.4)
        .with_color_hex(0xfff0d0);
    let enamel = load("enamel", 0.85)?.with_clearcoat(0.8, 0.08);
    let plush = load("plush", 0.92)?.with_sheen(0.55, 0.42, 0xe08a78);
    let soft = |look: StandardMaterial, normal_scale: f32| StandardMaterial {
        normal_scale,
        ..look
    };
    let (beaten, enamel, plush) = (soft(beaten, 0.35), soft(enamel, 0.3), soft(plush, 0.35));
    // One picture for the whole door, inlay and all, under a coat of lacquer.
    let sun = load("sundoor", 1.0)?.with_clearcoat(0.5, 0.16);
    let sack = load("sack", 0.22)?;
    let steel = load("steel", 1.1)?
        .with_metallic(0.15)
        .with_color_hex(0x9ea49c);
    let steel = soft(steel, 0.3);
    let painted = soft(load("painted", 1.0)?, 0.55);
    let film = ctx.texture(&mut zone.scene, "reel.jpg", TexKind::Color)?;
    let stills = ctx.texture(&mut zone.scene, "stills.jpg", TexKind::Color)?;
    let programme = ctx.texture(&mut zone.scene, "programme.jpg", TexKind::Color)?;
    let sign = ctx.texture(&mut zone.scene, "popcorn.jpg", TexKind::Color)?;
    let oak = boards.with_color_hex(0xc79a6a).with_double_sided(false);
    let props = props::Looks {
        rust,
        brass: stuff.metal(0xc79a4b, 0.28),
        beaten,
        oak,
        print,
        sun,
        desert: StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
            .with_rim(0.0)
            .with_albedo_map(black)
            .with_emissive_map(stills)
            .with_emissive(0.9),
        programme: props::printed(programme, 0.8),
        plaster: fresh.plaster,
        brick,
    };
    let looks = Looks {
        props,
        forest: forest::Looks::load(&mut ctx, &mut zone.scene, beaten)?,
        rig: rig::Looks {
            sack,
            steel,
            brass: beaten,
            paint: painted,
        },
        cart: cart::Looks {
            enamel,
            brass: beaten,
            sign: props::printed(sign, 0.34).with_clearcoat(0.5, 0.15),
            wood: oak,
        },
        cloth: cinema::seats::Cloth {
            plush,
            cord: stuff.matt(0xc49a52).with_sheen(0.3, 0.5, 0xf0d8a0),
        },
        fresh,
        film: ([film, stills], black),
    };
    // Whoever comes with a reel is to see from the front where that goes.
    let lamp = zone.scene.add_spot_light(
        SpotLight::look_at(props::LAMP, visits::TRAY, 0xffd9a0, 0.0, 6.0, 0.7)
            .with_angles(0.35, 0.7),
    );
    let spot = roll::lamp(&mut zone.scene);
    let glows = lights::hang(&mut zone.scene);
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
        if let Some(lamp) = scene.spot_lights_mut().get_mut(lamp) {
            lamp.intensity = played.borrow().hoist_light();
        }
        roll::follow(scene, spot, played.borrow().followed());
        if let Some(cast) = &*drawn.borrow() {
            cast.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, cast) = furnish(scene, &stuff, &looks, &house, (glows, &heaps));
        show.replace(Some(cast));
        gameplay
    }));
    // A house with its lights on, for an audience.
    zone.then_gain = 1.45;
    zone.film_contrast = 1.24;
    zone.shots = shots();
    zone.revisit = Some(walks::revisit);
    zone.script = walks::script(
        zone.exits
            .first()
            .map_or(rig::DOOR, |exit| exit.trigger_center),
    );
    Ok(zone)
}

/// What of today lies about besides the ruins themselves. All of that is hidden in 1936, but a shadow
/// of it that is baked into the floor would stay.
const IN_THE_WAY: [&str; 2] = ["film-ribbon", "film-cans"];

/// Takes what fell or was piled up on the carpets since 1936 out of the `colliders`: it is only in the
/// way today.
fn heaps(colliders: &mut Vec<Collider>) -> Vec<Collider> {
    const PLACES: [Vec2; state::HEAP_COUNT as usize] = [
        Vec2::new(6.15, -4.5),
        Vec2::new(6.3, -0.55),
        Vec2::new(5.7, 9.75),
    ];
    let is_one = |collider: &Collider| {
        let (middle, wide) = match collider {
            Collider::Box {
                center,
                half_extents,
                ..
            } => (*center, half_extents.x),
            Collider::Mesh { mesh, position, .. } => {
                let (low, high) = (mesh.vertices.iter().map(|v| v.pos))
                    .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), at| {
                        (low.min(Vec3::from(at)), high.max(Vec3::from(at)))
                    });
                (*position + low.midpoint(high), (high.x - low.x) * 0.5)
            }
        };
        let near = |place: &Vec2| Vec2::new(middle.x, middle.z).distance(*place) < 0.35;
        wide < 1.2 && PLACES.iter().any(near)
    };
    let (gone, stay) = colliders.drain(..).partition(|collider| is_one(collider));
    *colliders = stay;
    gone
}

/// Makes the cinema ready for two years at once, before its light is baked.
fn settle(scene: &mut Scene) {
    let ruins = cinema::RUIN
        .into_iter()
        .filter(|name| *name != "coffer-hole");
    for name in ruins.chain(IN_THE_WAY) {
        for node in kit::find(scene, name) {
            things::unshadowed(scene, node);
        }
    }
    // The hood of the shutter takes the place of the exit sign, which goes up over it.
    const FROM: Vec3 = Vec3::new(-7.0, 2.36, rig::DOOR.z);
    const TO: Vec3 = Vec3::new(-7.0, 2.955, rig::DOOR.z);
    const SIZE: f32 = 0.78;
    for name in ["exit-sign", "exit-sign-box"] {
        for node in kit::find(scene, name) {
            if let Some(sign) = scene.transform_mut(node) {
                sign.position = TO - FROM * SIZE;
                sign.scale = Vec3::splat(SIZE);
            }
        }
    }
}

/// What the new things are made of.
struct Looks {
    props: props::Looks,
    forest: forest::Looks,
    rig: rig::Looks,
    cart: cart::Looks,
    cloth: cinema::seats::Cloth,
    fresh: cinema::Fresh,
    /// The scenes of the film with the ones that stay, and black.
    film: ([TextureId; 2], TextureId),
}

/// Everything that moves.
struct Cast {
    meadow: forest::Meadow,
    reel: reel::Reel,
    lights: lights::Lights,
    rig: rig::Rig,
    corn: NodeId,
    props: props::Props,
    guests: Crowd,
    drops: drain::Drops,
    show: premiere::Show,
}

impl Cast {
    fn draw(&self, scene: &mut Scene, house: &House) {
        self.rig.draw(scene, house);
        house.corn.draw(scene, self.corn);
        self.props.draw(scene, house);
        self.drops.draw(scene, &house.drain);
        (self.reel).draw(scene, house.time, house.loaded, house.showing());
        self.lights.draw(scene, house);
        self.meadow.draw(scene, house.time, |at| house.bloom(at));
        self.guests.draw(scene, |who| {
            house
                .guests
                .get(who)
                .copied()
                .filter(|_| house.is_here(who))
        });
        self.guests
            .shade(scene, house.gala.night == premiere::Night::Ahead);
        let film = house.year == Year::Film;
        self.show.draw(scene, &house.gala, film, house.time);
    }
}

fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    looks: &Looks,
    house: &Shared<House>,
    (glows, heaps): ((usize, usize), &[Collider]),
) -> (Gameplay, Cast) {
    // Once the light is baked they may throw a shadow again.
    let ruins = cinema::RUIN
        .into_iter()
        .filter(|name| *name != "coffer-hole");
    for name in ruins.chain(IN_THE_WAY) {
        for node in kit::find(scene, name) {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_cast_shadow(true);
            }
        }
    }
    let rig = rig::build(scene, stuff, &looks.rig);
    let meadow = forest::Meadow::build(scene, &looks.forest);
    let mut set = forest::trees(scene, &looks.forest, stuff);
    let seats = dress::build(scene, looks.fresh.boards, &looks.cloth, &cast::TAKEN);
    let show = premiere::Show::build(scene, stuff, &looks.forest, seats[2]);
    set.extend(seats);
    set.extend(&meadow.nodes);
    let reel = reel::Reel::build(scene, looks.film.0, looks.film.1);
    set.push(reel.node);
    let corn = corn::build(scene, stuff);
    let cart = cart::build(scene, stuff, &looks.cart);
    let everybody: Vec<_> = (cast::everybody().into_iter().enumerate())
        .map(|(index, manner)| {
            let (dress, style) = cast::dress(index);
            (dress, style, manner)
        })
        .collect();
    let guests = Crowd::styled(scene, stuff, &everybody, Detail::Fine);
    let made = props::build(scene, stuff, &looks.props);
    let bouquet = premiere::bouquet(scene, stuff);
    let film = |node: NodeId| Effect::new(Trigger::Film, 0.0, EffectKind::Show(node));
    let mut effects: Vec<Effect> = (rig.film.iter().copied())
        .chain(cart)
        .chain(set)
        .chain([corn])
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
        &looks.fresh,
        (Trigger::Unfilmed, Trigger::Film),
        // A film has no eye for dark wood: it was waxed for the evening.
        4.2,
    ));

    let ball = things::beach_ball(
        scene,
        stuff,
        [0xc4341f, 0xd8a530],
        Pose3::new(state::BALL_LIES, Quat::from_rotation_y(0.3)),
    );
    let drops = drain::Drops::build(scene, &ball.parts);
    let [reel_item, programme, doorlet, another] = made.items;
    let film_set = FilmSet {
        things: vec![
            Thing::today(2.0),
            Thing::today(1.3).waiting(),
            // Of no use once it has been in today.
            Thing::prop(1.0).waiting().unmarked(),
            Thing::prop(1.0).waiting(),
            Thing::prop(0.8).waiting(),
            Thing::prop(1.0).waiting().unmarked(),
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
                wrong: "",
                rest: Pose3::new(rig::DISH, Quat::IDENTITY),
                focus: rig::DISH - Vec3::Y * 0.08,
                radius: 0.3,
            },
            Cradle {
                name: "film hoist",
                verb: "Put on",
                year: Year::Film,
                accepts: vec![state::REEL],
                wrong: "It takes a film reel up to the booth",
                rest: Pose3::new(visits::TRAY, Quat::IDENTITY),
                focus: visits::TRAY,
                radius: 0.4,
            },
            Cradle {
                name: "wall",
                verb: "Hang on",
                year: Year::Film,
                accepts: vec![state::DOORLET],
                wrong: "",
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
            wants: "",
            alike: state::PROGRAMMES.to_vec(),
            gives: state::DOORLET,
            centre: walks::DOOR_IN_FILM,
            radius: 0.9,
            size: 1.5,
            reach: 16.0,
            step: None,
        }],
        barriers: [
            Collider::aabb(
                Vec3::new(-7.2, 0.0, rig::DOOR.z - rig::OPENING.0),
                Vec3::new(-7.0, rig::OPENING.1, rig::DOOR.z + rig::OPENING.0),
            ),
            Collider::aabb(visits::CROWD.0, visits::CROWD.1),
            // The popcorn machine is long gone today.
            Collider::cuboid_yaw(corn::AT + Vec3::Y * 0.85, Vec3::new(0.8, 1.7, 0.6), -0.5),
        ]
        .into_iter()
        .chain(heaps.iter().cloned())
        // Those who have to stand on opening night, on either side of the hoist.
        .chain(cast::LINES.map(|(from, to)| {
            Collider::aabb(Vec3::new(from, 0.0, 10.12), Vec3::new(to, 3.4, 10.7))
        }))
        .collect(),
        machine: Some(run_by(house)),
        ..FilmSet::default()
    };
    let gameplay = Gameplay {
        display_name: "Picture House",
        exit_name: "slide",
        items: vec![ball, reel_item, programme, doorlet, bouquet, another],
        effects,
        film: Some(film_set),
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("Everything here is grey. Today isn't.")
                    .plainly("Nothing here has a colour. Something in today's house has. Bring it.")
                    .within(state::SLOW)
                    .with_toast("They weigh something now"),
                StepDef::new("There is a door behind the shutter, but only a painted one.")
                    .plainly("Give colour to the painted door. Today gives the ball its own back.")
                    .within(state::SLOW)
                    .after(
                        1 << state::STEP_SHUTTER,
                        "The shutter falls as soon as you go",
                    )
                    .with_toast("It was a door all along"),
                StepDef::new("The reel you brought belongs up in the booth.")
                    .plainly("There is a hoist at the back of the house, in 1936. Put the reel on it.")
                    .with_toast("The Pier. That is your ball up there"),
                StepDef::new("There is a door, but only in the film.")
                    .plainly("The door on the programme looks just like the one on the screen. Hold it up to that, and hang what you get on the wall."),
                StepDef::new("Another reel for the booth.")
                    .plainly("The hoist at the back takes it up. Throw it to them: they pass things along.")
                    .with_toast("The Hotel. The piano is on its way down"),
                StepDef::new("There is an audience in front of the door.")
                    .plainly("They pass things along. Throw them something with colour in it."),
                StepDef::new("The last reel. The whole house is waiting for it.")
                    .plainly("Throw it to them. They hand it to the back, where the hoist is."),
            ],
            locked: "The fire shutter is down",
            solved_objective: "The door is open.",
            solved_toast: "",
        },
        colliders: vec![
            Collider::cuboid(rig::DISH.with_y(0.37), Vec3::new(0.34, 0.74, 0.34)),
        ],
        solve: walks::solve(),
        ..Gameplay::default()
    };
    (
        gameplay,
        Cast {
            meadow,
            reel,
            lights: lights::Lights::find(scene, glows),
            rig,
            corn,
            props: made.props,
            guests,
            drops,
            show,
        },
    )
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
