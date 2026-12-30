//! The Cutting Room, where the film is cut: the inside of a reel, and in its gate, as large as life, a
//! corner of the pool on its last afternoon. Each of its three parts has a time of its own, which goes
//! forwards and backwards with a wheel. What stands still in it bears whoever climbs it, and what is
//! taken out of it keeps its moment.
//!
//! [`plan`] says where everything is. [`take`], [`gust`] and [`tower`] are the three takes, functions of
//! their moment and of nothing else; [`state`] is what the hands on the wheels make of them. The rest
//! is what there is to be seen.

mod boat;
mod cast;
mod cone;
mod crown;
mod deck;
mod desk;
mod drum;
mod echo;
mod film;
mod fittings;
mod gust;
mod hedge;
mod kiosk;
mod lawn;
mod liquid;
mod mats;
mod outside;
mod park;
mod plan;
mod play;
mod set;
mod slide;
mod splash;
mod state;
mod take;
#[cfg(test)]
mod tests;
mod tower;
mod tunnel;

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::interact::film::{Cradle, Deck as Floor, FilmSet, Thing, Year, run_by};
use crate::interact::spec::{Gameplay, Item, Toy};
use crate::interact::things;
use crate::interact::wheel::Wheel;
use crate::look;
use crate::neon::{Neon, Turns};
use crate::shared::Shared;
use crate::vision::without_ghosts;
use crate::zone::{
    BakeSpec, BakedLights, BuildCtx, BuildResult, Chute, Collider, Exit, Gate, Pose, Shot, Zone,
    blank_scene, yaw_towards,
};

use mats::{Mats, Works};
use plan::{ARRIVAL, Bay, GATE, HIGH, HUBS, LEDGE, MIDDLE, RIM, SEAMS, TOP, WAY_OUT, WIDE, stand};
use state::{AIRBED, Cutting, KEY, PERCHES};

/// Where the sun of the last afternoon stands: 22 degrees high, behind the pool and to the left.
const SUN: Vec3 = Vec3::new(-18.0, 13.8, -29.0);

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x0a_07_05);
    let m = Mats::load(ctx, &mut scene)?;
    let stuff = things::Stuff::new(ctx, &mut scene);
    let mut works = Works {
        scene: &mut scene,
        solids: Vec::new(),
        loose: Vec::new(),
        m,
    };
    let lines = drum::build(&mut works);
    let film = film::build(&mut works, ctx)?;
    let desk = desk::build(&mut works);
    let pool = set::build(&mut works);
    let cast = cast::build(&mut works, &stuff);
    let heads = cast.heads();
    let deck = deck::build(&mut works, ctx, heads)?;
    let slide = slide::build(&mut works);
    let echo = echo::build(&mut works, deck.paper, cast.hands());
    let boat = boat::build(&mut works, deck.paper);
    let tunnel = tunnel::build(&mut works, ctx)?;
    let cone = cone::build(&mut works);
    park::build(&mut works, ctx)?;
    lawn::build(&mut works, ctx)?;
    kiosk::build(&mut works, ctx)?;
    let Works { solids, loose, .. } = works;

    let home = tower::key(f32::INFINITY).unwrap_or(mats::STILL);
    let key = fittings::key(&mut scene, m.brass, home);
    let from = gust::ball(0.0).unwrap_or(mats::STILL);
    let toy = things::beach_ball(&mut scene, &stuff, [0xf0a828, 0x2f8f9a], from);
    let mut neon = Neon::default();
    let turns = Turns {
        round: Vec3::Y,
        seconds: 1.0e9,
    };
    neon.hang(&mut scene, &lines, 0.045, Transform::default(), turns);
    let baked = light(&mut scene);

    let machine = Shared::new(Cutting::default());
    let arrival = Pose::new(ARRIVAL, yaw_towards(ARRIVAL, Vec3::new(1.0, 0.0, 0.0)));
    let mut exit = Exit::new(WAY_OUT + Vec3::Y * 1.12, Vec3::NEG_Z, TOP);
    // Only behind where the chain hangs: whoever has just opened it stays to see what comes of it.
    exit.trigger_center.z = WAY_OUT.z - 0.36;
    exit.trigger_half.z = 0.60;
    let mut zone = Zone::new(scene, arrival, exit);
    // One rides out through the slide that is there, and comes in straight along the axis of its tube, up to its
    // brass lip.
    zone.ways_out = vec![Gate::Chute(slide::way_out())];
    let lip = ARRIVAL + Vec3::new(0.0, 1.0, 1.35);
    zone.way_in = Some(Gate::Chute(Chute::new(vec![lip + Vec3::Z * 1.5, lip])));
    zone.colliders = solids;
    zone.baked = baked;
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(9.0)
        .with_volume(Vec3::new(-12.5, 0.3, -7.9), Vec3::new(14.5, 14.0, 26.0));
    zone.bake.probe_spacing = 1.9;
    zone.bake.probe_lit = loose;
    // Behind the picture there are no probes to ask how bright its air is.
    zone.bake.fog_takes_probe_light = false;
    let mut post = look::with_shafts(look::base().with_exposure(1.0), 0.13, 0.006);
    post.light_shafts.max_distance = 55.0;
    // There is dust in the drum, and none in the air of that afternoon.
    post.light_shafts.bounds = Some((
        [MIDDLE.x - WIDE, 0.0, 0.15],
        [MIDDLE.x + WIDE, HIGH, MIDDLE.z + WIDE],
    ));
    zone.post = without_ghosts(post);

    let by = machine.clone();
    let (wheels, valve, bed) = (desk.wheels, slide.valve, deck.airbed());
    zone.puzzle = Some(Box::new(move |_: &mut Scene| {
        let items = vec![key.clone(), toy.clone()];
        gameplay(wheels, valve, bed.clone(), items, &by)
    }));
    zone.animate = Some(Box::new(move |scene, time| {
        let room = machine.borrow();
        pool.draw(scene, &room);
        deck.draw(scene, &room, &heads, time);
        slide.draw(scene, &room);
        echo.draw(scene, &room, time);
        boat::draw(boat, scene, &room);
        tunnel::draw(tunnel, scene, &room);
        cone.draw(scene, &room);
        desk.draw(scene, &room);
        film.draw(scene, &room, time);
        cast.draw(scene, &room);
        neon.run(scene, time, 0.15 + 0.85 * room.awake());
    }));
    zone.shots = shots(arrival);
    zone.script = play::script();
    Ok(zone)
}

/// The sun in the picture, which also falls through the gate into the drum, and the light that is only
/// baked.
fn light(scene: &mut Scene) -> BakedLights {
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(
            512,
            256,
            SUN.normalize_or(Vec3::Y),
        ))
        .with_intensity(0.10)
        .with_background_intensity(0.0),
    ));
    scene.ambient_light = AmbientLight::new(0xffdcb4, 0.0);
    scene.directional_light = DirectionalLight::new(SUN, 6.4)
        .with_color_hex(0xffb676)
        .with_csm(2, 44.0)
        .with_shadow_bias(0.0018);
    // A little air between here and the last trees, and none yet at the top of the drum.
    scene.fog = Some(Fog::new(0xffcfa6, 42.0, 125.0));
    let mut baked = BakedLights::default();
    // The sky over the picture, from in front of it and from above.
    baked.rects.push(RectAreaLight::look_at(
        Vec3::new(1.0, 15.0, -5.5),
        Vec3::new(1.0, 0.0, -4.0),
        0xe9e6e2,
        4.4,
        17.0,
        10.0,
    ));
    baked.rects.push(RectAreaLight::look_at(
        Vec3::new(1.0, 5.4, -1.2),
        Vec3::new(1.0, 1.0, -8.0),
        0xffd9ae,
        1.3,
        13.0,
        3.0,
    ));
    // What of the afternoon comes back from the drum, on all that faces it.
    baked.rects.push(RectAreaLight::look_at(
        Vec3::new(1.0, 5.5, 5.0),
        Vec3::new(1.0, 1.8, -3.0),
        0xffd2a0,
        2.6,
        13.0,
        4.0,
    ));
    // The slide is lit from inside, as wet plastic in the sun is.
    for (z, bright) in [(-9.2, 2.6), (-11.4, 3.4)] {
        let at = WAY_OUT.with_z(z) + Vec3::Y * 1.3;
        baked
            .points
            .push(PointLight::new(at, 0xffb890, bright, 5.0));
    }
    // What the lamp up in the reel leaves in the drum, and the glow of its film.
    baked
        .points
        .push(PointLight::new(MIDDLE.with_y(9.0), 0xffcc98, 170.0, 32.0));
    for k in 0..6 {
        let at = MIDDLE + drum::out(1.0 + TAU * 0.72 * k as f32 / 5.0) * (WIDE - 3.5);
        baked
            .points
            .push(PointLight::new(at.with_y(5.6), 0xffc084, 42.0, 14.0));
    }
    baked
}

/// The named views.
fn shots(arrival: Pose) -> Vec<Shot> {
    let eye = Vec3::Y * 1.62;
    let middle = Vec3::new((GATE.0 + GATE.1) * 0.5, 2.6, -2.0);
    vec![
        Shot::new("arrival", arrival.position + eye, middle),
        Shot::new(
            "wheel",
            stand(Bay::Pool) + eye,
            HUBS[0] + Vec3::new(0.0, 0.75, 0.0),
        ),
        Shot::new(
            "drum",
            Vec3::new(6.5, 1.5, 24.0),
            Vec3::new(-1.0, 15.0, 7.0),
        )
        .with_fov(85.0),
        Shot::new(
            "gate",
            Vec3::new(3.6, 1.7, 9.0),
            Vec3::new(SEAMS[0], 2.4, -3.0),
        ),
        Shot::new(
            "ledge",
            Vec3::new(0.2, LEDGE, -1.6) + eye,
            take::ENTRY + Vec3::Y * 0.8,
        ),
        Shot::new(
            "tower",
            Vec3::new(4.9, TOP, -5.4) + eye,
            Vec3::new(-2.0, 2.0, 0.0),
        ),
    ]
}

/// The names of the wheels, by what is on their dials: from the side of the picture one sees none of these.
const WINDS: [&str; 3] = [
    "wheel of the dive",
    "wheel of the gust",
    "wheel of the throw",
];

/// What there is to do.
fn gameplay(
    wheels: [NodeId; 3],
    valve: NodeId,
    bed: Vec<NodeId>,
    items: Vec<Item>,
    machine: &Shared<Cutting>,
) -> Gameplay {
    let mut toys: Vec<Toy> = wheels
        .into_iter()
        .zip(HUBS)
        .zip(WINDS)
        .map(|((wheel, hub), name)| Toy {
            name,
            verb: "Turn",
            // One takes hold of it while looking over it at what it does.
            focus: hub + Vec3::Y * 0.45,
            radius: RIM + 0.25,
            parts: vec![wheel],
            states: 1,
            start: 0,
            // Clockwise is forwards.
            wheel: Some(Wheel::pawled(-TAU, 12)),
        })
        .collect();
    // A second handle on the third take, for whoever is up there and finds the slide dry.
    toys.push(Toy {
        name: "valve",
        verb: "Turn",
        focus: tower::VALVE,
        radius: tower::GRIP + 0.10,
        parts: vec![valve],
        states: 1,
        start: 0,
        wheel: Some(Wheel::pawled(-TAU, 8)),
    });
    // The airbed that has come down, for whoever is next to it.
    debug_assert_eq!(toys.len(), AIRBED);
    toys.push(Toy {
        name: "airbed",
        verb: "Climb on",
        focus: gust::AFLOAT + Vec3::Y * 0.2,
        radius: 1.0,
        parts: bed,
        states: 1,
        start: 0,
        wheel: None,
    });
    let chain = Collider::aabb(
        WAY_OUT + Vec3::new(-0.95, 0.0, 0.26),
        WAY_OUT + Vec3::new(0.95, 1.6, 0.36),
    );
    let mut things = vec![Thing::today(0.0).unmarked(); items.len()];
    if let Some(key) = things.get_mut(KEY) {
        key.waits = true;
    }
    Gameplay {
        display_name: "Cutting Room",
        items,
        toys,
        film: Some(FilmSet {
            things,
            machine: Some(run_by(machine)),
            cradles: vec![Cradle {
                name: "padlock",
                verb: "Open",
                year: Year::Today,
                accepts: vec![KEY],
                // The slide itself says that there is a chain, and an open lock says nothing.
                wrong: "",
                rest: tower::locked(0.0),
                focus: tower::PADLOCK,
                radius: 0.3,
            }],
            barriers: vec![set::surface(), chain],
            decks: (0..PERCHES)
                .map(|index| Floor {
                    solids: vec![set::solid(index)],
                })
                .collect(),
            wet: take::CLOTS,
            stays_grey: true,
            ..FilmSet::default()
        }),
        // What sinks in the pool is back where it was.
        pits: vec![(
            take::POOL.0 - Vec3::Y * (take::DEEP + 0.2),
            // Above what bears the feet of whoever climbs out.
            take::POOL.1 - Vec3::Y * 0.2,
        )],
        bounds: Some((
            Vec3::new(MIDDLE.x - WIDE - 2.0, -4.0, plan::DEEP - 6.0),
            Vec3::new(MIDDLE.x + WIDE + 2.0, HIGH, MIDDLE.z + WIDE + 5.0),
        )),
        ..Gameplay::default()
    }
}
