//! The Other Yous: a bathhouse as high as it is wide, in which three of the player have a floor each and
//! everything takes three pairs of hands.
//!
//! - `plan.rs`: where everything is, in the room and in the three copies of it.
//! - `bath.rs`: the balls and the machinery, worked out again beat by beat from what everybody does.
//! - `state.rs`: who has a turn and whose time it is; `ride.rs`: what holds the player.
//! - `finale.rs`: the last round of everybody the player has been.
//! - `looks.rs`: what it looks like. For now these are grey boxes.
//! - `script.rs`: the scripted walk.

use relic::prelude::*;

use crate::interact::film::{FilmSet, Thing, Year, run_by};
use crate::interact::spec::{Gameplay, Item, Mark, Nature, Pose3, Toy};
use crate::interact::things::{self, Stuff};
use crate::interact::wheel::Wheel;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Chute, Collider, Exit, Gate, Pose, Shot, Zone, blank_scene,
};
use bath::BALLS;
use looks::Looks;
use plan::{BOWL, GUTTER, HALF, INSIDE, MOUTH, Side, TAP, WHEEL};
use state::Yous;

mod bath;
mod finale;
mod looks;
pub(crate) mod plan;
mod ride;
mod script;
mod state;
#[cfg(test)]
mod tests;

/// How far one state of the wheel is, in turns.
const WHEEL_STATE: f32 = 0.25;

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let (zone, _yous) = raise(ctx)?;
    #[cfg(test)]
    tests::LAST.with(|last| *last.borrow_mut() = Some(_yous));
    Ok(zone)
}

/// The room and what happens in it.
fn raise(ctx: &mut BuildCtx<'_>) -> BuildResult<(Zone, Shared<Yous>)> {
    let mut scene = blank_scene(0xdfe8ea);
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(256, 128, Vec3::new(0.4, 0.6, 0.3)))
            .with_intensity(0.12)
            .with_skybox(false),
    ));
    scene.set_hemisphere_light(Some(HemisphereLight::new(0xf4f9ff, 0xb9b4a8, 0.62)));
    let stuff = Stuff::new(ctx, &mut scene);
    let (mut looks, gutter) = Looks::new(&mut scene);
    let handles = looks.handles;

    let arrival = Pose::new(Side::Pink.own(Side::Pink.lies(INSIDE, 0.0, 11.1)), 0.0);
    let exit = Exit::new(MOUTH, Vec3::NEG_Z, GUTTER.y);
    let mut zone = Zone::new(scene, arrival, exit);
    let solids = plan::solids();
    zone.colliders = (Side::ALL.into_iter())
        .flat_map(|side| solids.iter().map(move |(block, _)| block.own(side)))
        .chain(gutter)
        .map(|block| Collider::aabb(block.low, block.high))
        .collect();
    zone.ways_out = vec![Gate::Chute(Chute::new(vec![MOUTH, MOUTH - Vec3::Z * 2.0]))];
    let lip = Side::Pink.own(Side::Pink.lies(INSIDE, 1.0, HALF.z));
    zone.way_in = Some(Gate::Chute(Chute::new(vec![lip + Vec3::Z * 2.0, lip])));
    zone.bake = BakeSpec::disabled();
    zone.post = crate::vision::without_ghosts(crate::look::base());
    zone.shots = shots();

    let yous = Shared::new(Yous::default());
    let played = yous.clone();
    zone.animate = Some(Box::new(move |scene, time| {
        looks.show(scene, time, &played.borrow());
    }));
    let happens = yous.clone();
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        furnish(scene, &stuff, &yous, handles)
    }));
    zone.script = script::walk(&exit);
    Ok((zone, happens))
}

fn shots() -> Vec<Shot> {
    let pink = |x, y, z| Side::Pink.own(Side::Pink.lies(x, y, z));
    vec![
        Shot::new("arrival", pink(INSIDE, 1.62, 11.1), pink(0.0, 4.0, 0.0)),
        Shot::new("room", pink(6.5, 2.4, 9.0), pink(-3.0, 9.0, -6.0)),
    ]
}

fn furnish(scene: &mut Scene, stuff: &Stuff, yous: &Shared<Yous>, handles: [NodeId; 4]) -> Gameplay {
    let start = bath::Bath::default();
    let items: Vec<Item> = (0..BALLS)
        .map(|index| {
            let ball = start.balls[index];
            let home = Pose3::new(Side::Pink.own(ball.at), ball.turn);
            let colours = [[0xd8452c, 0xf0b23c], [0xf0b23c, 0x3f7fae]][index % 2];
            let ball = things::beach_ball(scene, stuff, colours, home);
            Item {
                name: "ball",
                nature: Nature::BALL,
                ..ball
            }
        })
        .collect();
    let toy = |name, verb, focus: Vec3, radius, part, travel| Toy {
        name,
        verb,
        focus,
        radius,
        parts: vec![part],
        states: 4,
        start: 0,
        wheel: Some(Wheel { travel, teeth: 0 }),
    };
    let quarter = std::f32::consts::TAU * WHEEL_STATE;
    let hub = Side::Pink.own(Side::Pink.lies(WHEEL[0], WHEEL[1], WHEEL[2]));
    let mut toys = vec![toy("wheel", "Turn", hub, 0.5, handles[0], quarter)];
    for side in Side::ALL {
        let at = side.own(side.lies(TAP[0], TAP[1], TAP[2] - 0.1));
        let part = handles[1 + side as usize];
        toys.push(toy("tap", "Turn", at, 0.24, part, quarter));
    }
    let mark = |name, centre, radius| Mark {
        name,
        centre,
        radius,
        step: None,
        parts: Vec::new(),
    };
    let ball = |side: Side| mark("ball of water", side.own(Vec3::ZERO), plan::BALL);
    let bowl = Side::Green.own(Side::Green.lies(BOWL[0], BOWL[1], BOWL[2]));
    let solid = |block: plan::Block, side: Side| {
        let own = block.own(side);
        Collider::aabb(own.low, own.high)
    };
    let mut barriers = vec![
        solid(plan::shutter(), Side::Green),
        solid(plan::bridge(), Side::Blue),
    ];
    barriers.extend(Side::ALL.map(|side| solid(plan::iris(), side)));
    Gameplay {
        display_name: "The Other Yous",
        exit_name: "drain",
        film: Some(FilmSet {
            // Where they lie the room says, not physics: they are brought in the first tick.
            things: items.iter().map(|_| Thing::of(Year::Today).waiting()).collect(),
            machine: Some(run_by(yous)),
            barriers,
            apart: true,
            settles: true,
            ..FilmSet::default()
        }),
        items,
        toys,
        marks: vec![
            ball(Side::Pink),
            ball(Side::Green),
            mark("bowl", bowl, plan::BOWL_WIDE),
        ],
        bounds: Some((
            Vec3::new(-HALF.x - 4.0, -14.0, -HALF.z - 4.0),
            Vec3::new(GUTTER.x + 10.0, HALF.y * 2.0 + 8.0, HALF.z + 4.0),
        )),
        puzzle: puzzle(),
        solve: script::solve(),
        ..Gameplay::default()
    }
}

fn puzzle() -> PuzzleDef {
    // What there is to be said depends on whose turn it is: the machine says it.
    let step = |toast| StepDef::new("Three plates, and only one of us.").with_toast(toast);
    PuzzleDef {
        steps: vec![step(""), step(""), step("")],
        locked: "It takes all of us",
        solved_objective: "After them.",
        solved_toast: "All of us at once",
    }
}
