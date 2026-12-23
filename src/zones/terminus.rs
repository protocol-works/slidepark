//! Terminus: the tram's last stop, on a cloud, which the player comes back to after every room of the
//! last lap. It is the calm between them, and it grows with every visit, before the player's eyes: a
//! tram stop with a lantern, a ring of columns, a tower, and at last a hall of iron and leaded glass. All
//! the while another Terminus hangs upside down in the sky over it, first as a star. It comes nearer every
//! time, and the hall is what the two of them build together.
//!
//! One gets here by the tram's door the first time, and by slide after that. `plan.rs` says where
//! everything is and `state.rs` what happens; `ground.rs`, `arches.rs`, `niches.rs`, `shelter.rs`,
//! `tower.rs`, `room.rs`, `hall.rs` and `clouds.rs` build what stands still, `vault.rs`, `signs.rs`,
//! `tunnel.rs`, `board.rs`, `crane.rs`, `clock.rs` and `rig.rs` what moves, `depths.rs`, `water.rs` and `jelly.rs` the
//! sea it is with the diamond on, `thrown.rs` the pictures that light throws, `double.rs` the one overhead,
//! `people.rs` and `cast.rs` the guests, `stills.rs` what they have in the air when time stands still, `leans.rs` what hangs
//! towards the tower, and `props.rs` what can be taken and used. `third.rs` and `thirds.rs` are the rules
//! of the last two visits. The tram, the landing with its lantern and the sky are the ride's own ([`crate::links::station`]).

mod arches;
mod board;
mod cast;
mod clock;
mod clouds;
mod crane;
mod depths;
mod double;
mod first;
mod ground;
mod hall;
mod jelly;
mod leans;
mod niches;
mod people;
mod plan;
mod props;
mod rig;
mod room;
mod script;
mod set;
mod shelter;
mod show;
mod shut;
mod signs;
mod stair;
mod state;
mod stills;
#[cfg(test)]
mod tests;
mod third;
mod thirds;
mod thrown;
mod tower;
mod tram;
mod tunnel;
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
const MOVES: &[&str] = &[
    "water-",
    "tram-strap",
    "vault",
    "tunnel",
    "sign",
    "terminus-sign",
    "terminus-pole-block",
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
    "terminus-cap",
    "terminus-glint",
    "terminus-rope",
    "terminus-room",
    "terminus-great-hand",
    "terminus-great-iris",
    "terminus-great-lamp",
    "terminus-great-glass",
    // Too small to be made out from down here.
    "terminus-railing",
    "terminus-scrolls",
    "terminus-strokes",
    "terminus-bench",
    "terminus-mullions",
    "terminus-tower-mouldings",
    "terminus-tickets",
    "terminus-peg",
    "terminus-brackets",
    "buoy-rope",
];

/// TRIAL
fn trial(what: &str) -> bool {
    static X: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    X.get_or_init(|| std::env::var("TRIAL").unwrap_or_default())
        .split(',')
        .any(|x| x == what)
}

pub struct Kept(Vec<Mesh>, Vec<(NodeId, bool, bool, StandardMaterial)>, DirectionalLight, Vec<f32>, relic::prelude::PostProcessConfig);

pub fn kept(zone: &Zone) -> Kept {
    let scene = &zone.scene;
    Kept(
        Vec::new(),
        scene.meshes().iter().map(|m| (m.node, m.cast_shadow, m.receive_shadow, m.material))
            .chain(scene.instanced_meshes().iter().map(|m| (m.node, m.mesh.cast_shadow, m.mesh.receive_shadow, m.mesh.material))).collect(),
        scene.directional_light,
        scene.point_lights().iter().map(|l| l.intensity).collect(),
        zone.post.clone(),
    )
}

pub fn back(zone: &mut Zone, kept: Kept) {
    let scene = &mut zone.scene;
    for (node, casts, takes, skin) in kept.1 {
        if let Some(m) = scene.mesh_mut(node) {
            (m.cast_shadow, m.receive_shadow, m.material) = (casts, takes, skin);
        } else if let Some(m) = scene.instanced_mesh_mut(node) {
            (m.cast_shadow, m.receive_shadow, m.material) = (casts, takes, skin);
        }
    }
    scene.directional_light = kept.2;
    for (light, was) in scene.point_lights_mut().iter_mut().zip(kept.3) {
        light.intensity = was;
    }
    zone.post = kept.4;
    show_over(scene, true);
}

fn show_over(scene: &mut Scene, on: bool) {
    let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
    let mut found = None;
    for node in nodes {
        let mut at = Some(node);
        while let Some(n) = at {
            if name_of(scene, n) == "other-terminus" { found = Some(n); }
            at = scene.graph().node(n).and_then(|n| n.parent);
        }
        if found.is_some() { break; }
    }
    if let Some(n) = found { scene.set_visible(n, on); }
}

fn name_of(scene: &Scene, node: NodeId) -> String {
    scene.graph().node(node).map(|n| n.name.to_string()).unwrap_or_default()
}

pub fn trials(zone: &mut Zone, which: &str) {
    let trial = |what: &str| which.split(',').any(|x| x == what);
    let scene = &mut zone.scene;
    let gleams = scene.point_lights().iter().position(|l| l.range == 24.0);
    let single: Vec<_> = scene.meshes().iter().map(|m| m.node).collect();
    let many: Vec<_> = scene.instanced_meshes().iter().map(|m| m.node).collect();
    let bare = ["terminus-frieze", "terminus-arcade", "terminus-mouldings", "terminus-railing", "terminus-brackets", "terminus-lantern", "terminus-scrolls", "terminus-mullions", "terminus-tower-mouldings", "terminus-wall-iron", "terminus-slide-hoops", "terminus-chain", "terminus-hatch"];
    let glass = ["vault", "tunnel", "bunting", "still", "terminus-sign", "terminus-fanlights", "terminus-panes", "sign", "niche-", "terminus-frieze", "terminus-railing", "terminus-arcade", "terminus-columns"];
    for node in single.into_iter().chain(many) {
        let n = name_of(scene, node);
        let is = |names: &[&str]| names.iter().any(|p| n.starts_with(p));
        let (bare, glass) = (is(&bare), is(&glass));
        let edit = |cast: &mut bool, takes: &mut bool, skin: &mut StandardMaterial| {
            if trial("caps") && bare { *cast = false; }
            if trial("nocast") { *cast = false; }
            if trial("recv") && glass { *takes = false; }
            if trial("norecv") { *takes = false; }
            if trial("opaque") && (n == "vault-glass" || n == "tunnel-glass" || n == "terminus-fanlights") { skin.opacity = 1.0; skin.blend_mode = BlendMode::Opaque; skin.depth_write = true; }
        };
        if let Some(m) = scene.mesh_mut(node) {
            edit(&mut m.cast_shadow, &mut m.receive_shadow, &mut m.material);
        } else if let Some(m) = scene.instanced_mesh_mut(node) {
            edit(&mut m.cast_shadow, &mut m.receive_shadow, &mut m.material);
        }
    }
    if trial("csm1") { scene.directional_light = scene.directional_light.with_csm(1, 46.0); }
    if trial("nocsm") { scene.directional_light.cast_shadow = false; }
    if trial("noover") { show_over(scene, false); }
    let _ = gleams;
    for light in scene.point_lights_mut() {
        if trial("nogleams") && light.range == 24.0 { light.intensity = 0.0; }
        if trial("nolights") { light.intensity = 0.0; }
    }
    if trial("shafts") { zone.post.light_shafts.intensity = 0.0; zone.post.light_shafts.enabled = false; }
    if trial("nossr") { zone.post.ssr.enabled = false; }
    if trial("nossao") { zone.post.ssao.enabled = false; }
}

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
    room::build(&mut set, ctx)?;
    hall::build(&mut set);
    let niches = niches::Niches::new(&mut set, ctx)?;
    let vault = vault::Vault::new(&mut set);
    let signs = signs::Signs::new(&mut set);
    let water = water::Water::new(&mut set, quay.flame());
    let board = board::Board::new(&mut set, ctx)?;
    let rig = rig::Rig::new(&mut set);
    let crane = crane::Crane::new(&mut set);
    let shut = shut::Shut::new(&mut set, ctx)?;
    let clock = clock::Clock::new(&mut set);
    let tunnel = tunnel::Tunnel::new(&mut set);
    let bunting = leans::Bunting::new(&mut set);
    let thrown = thrown::Thrown::new(set.scene);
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
    let flame = scene
        .point_lights()
        .get(lantern)
        .map_or(0.0, |l| l.intensity);
    lights.extend(scene.point_lights().get(lantern).map(|flame| (*flame, 0)));
    let other = double::Double::new(
        &mut scene,
        (overhead, over),
        since,
        |name| MOVES.iter().any(|moves| name.starts_with(moves)),
        &lights,
    );
    let cast = cast::Cast::new(&mut scene, overhead);
    let stills = stills::Stills::new(&mut scene);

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
    let doubles: Shared<props::Twins> = Shared::default();
    let rig = Shared::new(rig);
    let mut show = show::Show {
        sky,
        clouds,
        quay,
        tram,
        since,
        over,
        lamps,
        lantern: (lantern, flame),
        gleams,
        thrown,
        board,
        niches,
        signs,
        vault,
        water,
        other,
        cast,
        crane,
        shut,
        clock,
        bunting,
        tunnel,
        stills,
        then: 0.0,
        lost: 0.0,
    };
    let (now, twins, moves) = (played.clone(), doubles.clone(), rig.clone());
    zone.animate = Some(Box::new(move |scene, time| {
        show.show(scene, &now.borrow(), &moves.borrow(), &twins.borrow(), time);
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, twins) = props::furnish(scene, &stuff, &skins, &rig.borrow(), &played);
        doubles.replace(twins);
        gameplay
    }));
    Ok(zone)
}
