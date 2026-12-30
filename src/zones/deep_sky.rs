//! The Deep Sky: night air without the diamond, and the sea with it. Islands of the park hang under a
//! whale drawn in stars, three of which are missing.
//!
//! - `plan.rs`: where everything is.
//! - `state.rs`: what goes on, as pure state (`state/`: the air and its clouds, the things, the whale).
//! - `land.rs`: the islands.
//! - `looks.rs`: what it looks like, in either world.
//! - `script.rs`: the scripted walk.

use relic::prelude::*;

use crate::interact::film::{FilmSet, Thing, run_by};
use crate::interact::spec::{Gameplay, Item, Nature, Pose3, Toy};
use crate::interact::things::{self, Stuff};
use crate::portal::hole::Hole;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::shared::Shared;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Chute, Exit, Gate, Pose, Shot, Zone, blank_scene,
};
use looks::Looks;
use looks::parasol::Own as Parasol;
use plan::{ARRIVAL, BED, MOUTH};
use state::Sky;

mod land;
pub(crate) mod looks;
pub(crate) mod plan;
mod script;
mod state;
#[cfg(test)]
mod tests;

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    raise(ctx).map(|(zone, _)| zone)
}

/// The room and what happens in it.
fn raise(ctx: &mut BuildCtx<'_>) -> BuildResult<(Zone, Shared<Sky>)> {
    let mut scene = blank_scene(0x0a1030);
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(256, 128, looks::sky::MOON))
            .with_intensity(0.10)
            .with_skybox(false),
    ));
    let stuff = Stuff::new(ctx, &mut scene);
    let mut colliders = Vec::new();
    let mut looks = Looks::new(&mut scene, ctx, &mut colliders)?;

    let parasol = Parasol::new(&mut scene, ctx, state::home(state::PARASOL))?;
    let parts = [parasol.thing, looks.telescope];

    let exit = Exit::new(MOUTH, Vec3::NEG_X, 0.0);
    let mut zone = Zone::new(scene, Pose::new(ARRIVAL, 0.0), exit);
    zone.colliders = colliders;
    // Into her: far back in her mouth one sees the ride through her, and there is nothing else.
    zone.ways_out = vec![Gate::Open(plan::gullet())];
    let gullet = Hole::hang(&mut zone.scene, plan::gullet(), 0);
    zone.holes = vec![gullet.clone()];
    let lip = ARRIVAL + Vec3::new(0.0, 1.0, 1.2);
    zone.way_in = Some(Gate::Chute(Chute::new(vec![lip + Vec3::Z * 2.0, lip])));
    zone.bake = BakeSpec::disabled();
    // Without contact shadows: the engine looks for them in the picture alone, and finds steps of them in
    // the canvas of the parasol, which the moon shines through.
    zone.post = crate::vision::without_ghosts(crate::look::base())
        .with_contact_shadows(ContactShadowConfig::disabled());
    zone.shots = vec![Shot::new(
        "arrival",
        ARRIVAL + Vec3::Y * 1.62,
        Vec3::new(0.0, 8.0, -14.0),
    )];

    let sky = Shared::new(Sky::default());
    let played = sky.clone();
    zone.animate = Some(Box::new(move |scene, time| {
        let sky = played.borrow();
        looks.show(scene, time, &sky);
        gullet.set(sky.show.gullet());
        parasol.look(scene, &sky);
    }));
    let happens = sky.clone();
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        furnish(scene, &stuff, &sky, parts)
    }));
    zone.script = script::walk(&exit);
    Ok((zone, happens))
}

/// One of the three stars.
fn star(scene: &mut Scene, index: usize) -> Item {
    let home = Pose3::new(state::home(index), Quat::IDENTITY);
    let part = looks::star::add(scene, home.position);
    Item {
        name: "star",
        parts: vec![part],
        half: Vec3::splat(0.17),
        home,
        mass: 0.5,
        hold: Quat::IDENTITY,
        nature: Nature {
            light: false,
            ..Nature::HOVERS
        },
    }
}

fn furnish(scene: &mut Scene, stuff: &Stuff, sky: &Shared<Sky>, parts: [NodeId; 2]) -> Gameplay {
    let [parasol, telescope] = parts;
    let lies = |item: usize| Pose3::new(state::home(item), state::lies(item));
    let mut items: Vec<Item> = (0..state::STARS).map(|i| star(scene, i)).collect();
    items.push(things::beach_ball(
        scene,
        stuff,
        [0xd8452c, 0x3f7fae],
        lies(state::BALL),
    ));
    items.push(things::lifebuoy(scene, stuff, lies(state::BUOY)));
    items.push(Item {
        name: "parasol",
        parts: vec![parasol],
        half: Vec3::new(0.16, 0.22, 0.16),
        home: lies(state::PARASOL),
        mass: 0.4,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    });
    let far = Vec3::splat(plan::EDGE + 30.0);
    Gameplay {
        display_name: "The Deep Sky",
        exit_name: "whale",
        film: Some(FilmSet {
            things: items.iter().map(|_| Thing::today(1.0)).collect(),
            machine: Some(run_by(sky)),
            apart: true,
            stays_grey: true,
            settles: true,
            // Stars are taken in passing, by somebody who swims or flies.
            reach: Some(3.5),
            grasp: 0.30,
            ..FilmSet::default()
        }),
        items,
        toys: vec![Toy {
            name: "telescope",
            verb: "Turn",
            focus: plan::SCOPE,
            radius: 0.45,
            parts: vec![telescope],
            states: 1,
            start: 0,
            wheel: None,
        }],
        // She carries whoever is on her back a good way round behind the jetty.
        bounds: Some((Vec3::new(-150.0, -BED.abs() - 8.0, -far.z), far)),
        puzzle: puzzle(),
        solve: script::solve(),
        ..Gameplay::default()
    }
}

fn puzzle() -> PuzzleDef {
    // Which of them is next depends on where the stars go: the machine says how many are missing.
    let step = |toast| StepDef::new("Three of her stars are missing.").with_toast(toast);
    PuzzleDef {
        steps: vec![step(""), step(""), step("")],
        locked: "There is nothing at the end of the jetty yet",
        solved_objective: "She is awake.",
        solved_toast: "She is all there",
    }
}
