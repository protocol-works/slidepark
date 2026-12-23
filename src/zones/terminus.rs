//! Terminus: the tram's last stop, on a cloud, which the player comes back to after every room of the
//! last lap. It is the calm between them, and it grows with every visit, before the player's eyes: a
//! tram stop with a lantern, a ring of columns, a tower, and at last a hall of iron and leaded glass. All
//! the while another Terminus hangs upside down in the sky over it, first as a star. It comes nearer every
//! time, and the hall is what the two of them build together.
//!
//! One gets here by the tram's door the first time, and by slide after that. `plan.rs` says where
//! everything is and `state.rs` what happens; `ground.rs`, `arches.rs`, `niches.rs`, `shelter.rs`,
//! `tower.rs`, `hall.rs` and `clouds.rs` build what stands still, `vault.rs`, `signs.rs`, `board.rs` and `rig.rs`
//! what moves, `water.rs` what swims there with the diamond, `double.rs` the one overhead, `cast.rs` the guests, and `props.rs` what can be taken and
//! used. The tram, the landing with its lantern and the sky are the ride's own ([`crate::links::station`]).

mod arches;
mod board;
mod cast;
mod clouds;
mod double;
mod ground;
mod hall;
mod niches;
mod plan;
mod props;
mod rig;
mod script;
mod set;
mod shelter;
mod show;
mod signs;
mod stair;
mod state;
#[cfg(test)]
mod tests;
mod tower;
mod tram;
mod vault;
mod water;

use relic::prelude::*;

use crate::interact::things::Stuff;
use crate::links::station;
use crate::shared::Shared;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Zone, blank_scene};

use set::Set;
use state::Terminus;

/// What the Terminus overhead has no copy of: what moves, and what the two of them share.
const MOVES: [&str; 16] = [
    "water-",
    "tram-strap",
    "vault",
    "sign",
    "niche-",
    "terminus-line",
    "terminus-pole",
    "terminus-knot",
    "terminus-diamond",
    "terminus-basket",
    "terminus-chain",
    "terminus-step",
    "terminus-hatch",
    "terminus-cord",
    "terminus-glint",
    "terminus-rope",
];

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x04040c);
    let mut rides = BuildCtx {
        assets: ctx.assets,
        dir: "links",
    };
    let sky = station::Heavens::new(&mut scene, &mut rides)?;
    // The ride's light reaches over a valley, ours over the setts: beyond them there is only cloud.
    scene.directional_light = scene.directional_light.with_csm(2, 46.0);
    let (quay, lantern) = station::Quay::new(&mut scene, &mut rides)?;
    let clouds = clouds::Clouds::new(&mut scene);
    let tram = station::tram(&mut scene, &mut rides)?;
    let stuff = Stuff::new(ctx, &mut scene);
    let mut set = Set::new(&mut scene, ctx)?;
    tram::solids(&mut set);
    ground::build(&mut set);
    arches::build(&mut set);
    shelter::build(&mut set);
    tower::build(&mut set);
    hall::build(&mut set);
    let niches = niches::Niches::new(&mut set, ctx)?;
    let vault = vault::Vault::new(&mut set);
    let signs = signs::Signs::new(&mut set);
    let water = water::Water::new(&mut set);
    let board = board::Board::new(&mut set, ctx)?;
    let rig = rig::Rig::new(&mut set);
    let Set {
        skins,
        solids,
        since,
        overhead,
        over,
        ..
    } = set;
    let light = |scene: &mut Scene, light: PointLight, from: u8| {
        (scene.add_point_light(light), light.intensity, from)
    };
    let mut lights = show::lamps();
    let lamps = lights
        .iter()
        .map(|(lamp, from)| light(&mut scene, *lamp, *from))
        .collect();
    let gleams = (0..show::GLEAMS.len())
        .map(|k| light(&mut scene, show::gleam(k), show::GLEAMS[k].3))
        .collect();
    // There is nobody to light the setts up there but us.
    lights.extend(show::glows());
    lights.extend(scene.point_lights().get(lantern).map(|flame| (*flame, 0)));
    let other = double::Double::new(
        &mut scene,
        (overhead, over),
        since,
        |name| MOVES.iter().any(|moves| name.starts_with(moves)),
        &lights,
    );
    let cast = cast::Cast::new(&mut scene, overhead);

    let [first, ..] = plan::exits();
    let mut zone = Zone::new(scene, plan::arrival(), first);
    zone.exits = plan::exits().to_vec();
    zone.ways_out = plan::ways_out();
    zone.colliders = solids;
    zone.door_in = Some(station::door());
    zone.post =
        crate::vision::without_ghosts(crate::look::with_wet_reflections(station::look(), 1.0));
    zone.post.ssr.max_distance = 26.0;
    zone.post.ssr.max_steps = 64;
    zone.post.ssr.max_roughness = 0.5;
    zone.bake = BakeSpec::disabled();
    zone.shots = script::shots();
    zone.script = script::first();
    zone.revisit = Some(script::again);

    let played = Shared::new(Terminus::default());
    let doubles: Shared<(Vec<NodeId>, Option<NodeId>)> = Shared::default();
    let rig = Shared::new(rig);
    let mut show = show::Show {
        sky,
        clouds,
        quay,
        tram,
        since,
        over,
        lamps,
        gleams,
        board,
        niches,
        signs,
        vault,
        water,
        other,
        cast,
    };
    let (now, twins, moves) = (played.clone(), doubles.clone(), rig.clone());
    zone.animate = Some(Box::new(move |scene, time| {
        let (ring, plant) = &*twins.borrow();
        show.show(scene, &now.borrow(), &moves.borrow(), (ring, *plant), time);
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, twins) = props::furnish(scene, &stuff, &skins, &rig.borrow(), &played);
        doubles.replace((twins.0, Some(twins.1)));
        gameplay
    }));
    Ok(zone)
}
