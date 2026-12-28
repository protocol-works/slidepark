//! The Hotel: a ruined film set round one tall stairwell, and in 1936 every room of it has its own
//! down.
//!
//! `plan.rs` says where everything is, `state.rs` what happens and `fall.rs` how things fall from
//! room to room. The rest builds what there is to be seen: `shell.rs` the walls, `rooms.rs` and
//! `furniture.rs` what stands in them, `doors.rs`, `piano.rs`, `safe.rs` and `palm.rs` the big moving
//! parts, `fittings.rs` the small ones, `cast.rs` and `figures.rs` the guests.

mod bandstand;
mod bed;
mod board;
mod burst;
mod canvas;
mod cast;
mod doors;
mod fall;
mod figures;
mod fittings;
mod furniture;
mod garden;
mod kit;
mod light;
mod nut;
mod palm;
mod piano;
mod plan;
mod play;
mod rooms;
mod rope;
mod safe;
mod scenes;
mod shell;
mod signals;
mod slab;
mod state;
#[cfg(test)]
mod tests;
mod wreck;

use relic::prelude::*;

use crate::interact::film::Year;
use crate::interact::kit::{self as parts, plain};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Chute, Exit, Gate, Pose, Zone, blank_scene};

use kit::{Kind, Set, Skin, Skins, When};
use plan::{LIP, MOUTH, SOUTH};
use state::Hotel;

/// Builds it.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x000000);
    let stuff = Stuff::new(ctx, &mut scene);
    let skins = Skins::new(ctx, &mut scene, &stuff)?;
    let signs = ctx.material(&mut scene, "signs", 1.0)?.with_roughness(0.72);
    let signs = signs.with_rim(0.0).with_double_sided(false);
    let coir = ctx.material(&mut scene, "husk", 0.17)?.with_roughness(0.95);
    let leaf = ctx.material(&mut scene, "leaf", 1.0)?.with_roughness(0.55);
    let lacquer = ctx
        .material(&mut scene, "lacquer", 1.1)?
        .with_roughness(0.92);
    let coats = Coats {
        lacquer: lacquer.with_rim(0.0).with_color_hex(0x8f7a72),
        nut: [coir, plain(0x120b07, 0.85, 0.0)].map(|m| m.with_rim(0.0)),
        leaf: leaf.with_rim(0.0).with_double_sided(true),
    };

    let mut set = Set::new();
    shell::build(&mut set);
    shell::stairs(&mut set);
    rooms::build(&mut set);
    fittings::build(&mut set);
    safe::build(&mut set);
    bed::beside(&mut set);
    bandstand::sockets(&mut set);
    garden::build(&mut set);
    let plates = doors::fittings(&mut set, &mut scene, signs);
    let boards = rooms::signs(&mut scene, signs);
    let slides = safe::slides(&mut scene, slides(&stuff));
    let (mut probe_lit, colliders) = set.spawn(&mut scene, &skins);
    probe_lit.extend([slides, plates, boards]);

    let arrival = Pose::facing(Vec3::new(0.0, 0.0, SOUTH - 2.4), Vec3::ZERO);
    let exit = Exit::new(MOUTH, Vec3::NEG_Z, 0.0);
    let mut zone = Zone::new(scene, arrival, exit);
    zone.colliders = colliders;
    zone.ways_out = vec![Gate::Chute(Chute::new(vec![MOUTH, MOUTH - Vec3::Z * 2.0]))];
    zone.way_in = Some(Gate::Chute(Chute::new(vec![LIP + Vec3::Z * 2.0, LIP])));
    light::set(&mut zone, probe_lit);
    zone.shots = play::shots();
    zone.script = play::script(exit.trigger_center);

    let hotel = Shared::new(Hotel::default());
    // The nodes are made with the puzzle, once the light is baked; the hook that moves them is made
    // here and finds them then.
    let show: Shared<Option<Show>> = Shared::new(None);
    let (played, drawn) = (hotel.clone(), show.clone());
    zone.animate = Some(Box::new(move |scene, _| {
        if let Some(show) = &*drawn.borrow() {
            show.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let (gameplay, made) = furnish(scene, &stuff, &skins, (signs, coats), &hotel);
        show.replace(Some(made));
        gameplay
    }));
    Ok(zone)
}

/// Everything that moves.
struct Show {
    /// What there is only today, and only in 1936. This hook shows the one or the other by itself,
    /// so that `--shots` finds the room furnished too.
    years: [Vec<NodeId>; 2],
    grand: piano::Grand,
    vault: safe::Vault,
    palm: palm::Palm,
    doors: doors::Doors,
    band: [NodeId; 2],
    gear: fittings::Gear,
    garden: garden::Garden,
    figures: figures::Figures,
    rope: NodeId,
    keys: [NodeId; 2],
    ring: NodeId,
    clouds: [NodeId; burst::CLOUDS],
}

impl Show {
    fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let film = hotel.year == Year::Film;
        for (nodes, on) in self.years.iter().zip([!film, film]) {
            for node in nodes {
                scene.set_visible(*node, on);
            }
        }
        self.grand.draw(scene, hotel);
        self.vault.draw(scene, hotel);
        self.palm.draw(scene, hotel.sprout);
        self.doors.draw(scene, hotel);
        bandstand::draw(scene, self.band, hotel);
        self.gear.draw(scene, hotel);
        self.garden.draw(scene, hotel);
        self.figures.draw(scene, &hotel.guests);
        rope::draw(scene, self.rope, hotel);
        hotel.burst.draw(scene, self.keys);
        let lamps = f32::from(u8::from(film));
        burst::draw_clouds(scene, &self.clouds, &hotel.burst, lamps);
        burst::draw_ring(scene, self.ring, &hotel.burst, lamps);
        light::draw(scene, hotel);
    }
}

/// The plastic of the slides.
fn slides(stuff: &Stuff) -> StandardMaterial {
    stuff.plastic(0xc9b04a).with_double_sided(true)
}

/// What a coconut is made of, inside its eyes too, and the leaf of a palm.
#[derive(Clone, Copy)]
struct Coats {
    nut: [StandardMaterial; 2],
    leaf: StandardMaterial,
    /// Red lacquer that has come off the wood.
    lacquer: StandardMaterial,
}

fn furnish(
    scene: &mut Scene,
    stuff: &Stuff,
    skins: &Skins,
    (signs, coats): (StandardMaterial, Coats),
    hotel: &Shared<Hotel>,
) -> (crate::interact::Gameplay, Show) {
    let mut effects = Vec::new();
    let mut years = [Vec::new(), Vec::new()];
    // Everything that is a ruin today is new in 1936. What is of the shell has the same names as
    // the other things that are not fine, and must not get a second twin.
    for kind in [Kind::Prop, Kind::Fine, Kind::Sinks, Kind::Gives] {
        for skin in skins.all() {
            let film = skins.of(skin).1;
            let both = kit::name(kind, When::Both, skin);
            for node in parts::find(scene, &both) {
                years[0].push(node);
                years[1].extend(parts::twin(scene, node, film));
            }
            years[0].extend(parts::find(scene, &kit::name(kind, When::Today, skin)));
            years[1].extend(parts::find(scene, &kit::name(kind, When::Film, skin)));
        }
    }
    // The enamel plates take the lamps of 1936 as everything else does, and so do the slides.
    let plate = signs.with_color_hex(0x8a867d);
    let slide = slides(stuff).with_color_hex(0x4a4322);
    for (name, film) in [
        ("lever-plates", plate),
        ("hotel-signs", plate),
        ("hotel-slides", slide),
    ] {
        for node in parts::find(scene, name) {
            years[0].push(node);
            years[1].extend(parts::twin(scene, node, film));
        }
    }
    let mut items = fittings::items(scene, stuff, coats.nut);
    if let Some(pail) = items[state::BUCKET].parts.first()
        && let Some(mesh) = scene.mesh_mut(*pail)
    {
        mesh.material = stuff.paint(0xb3221a).with_double_sided(true);
    }
    for n in 0..state::DUCKS.len() {
        items.push(things::duck(scene, stuff, 2.3, scenes::in_bath(n)));
    }
    let ball = Pose3::new(plan::PLAYS, Quat::from_rotation_z(0.4));
    items.push(things::beach_ball(scene, stuff, [0xc8261c, 0xf0e6d0], ball));
    let (piano, grand) = piano::build(scene, stuff, signs);
    items.push(piano);
    let rope = rope::build(scene, stuff.matt(0x8f7444));
    let mut vault = safe::vault(scene, stuff);
    let named =
        |scene: &Scene, prefix: &str| parts::find_all(scene, |name| name.starts_with(prefix));
    vault.sinks = named(scene, "sinks-");
    vault.gives = named(scene, "gives-");
    let coat = palm::Coat {
        bark: skins.of(Skin::Bark).0,
        coir: coats.nut[0],
        leaf: coats.leaf,
        wood: skins.of(Skin::Wood).0,
        boards: skins.of(Skin::Boards).0,
    };
    let palm = palm::build(scene, &coat);
    let doors = doors::build(scene, skins, stuff, signs.with_color_hex(0xa8a398));
    let band = bandstand::build(scene);
    let gear = fittings::gear(scene, stuff, skins);
    let garden = garden::garden(scene, stuff, coats.leaf);
    let figures = figures::build(scene, stuff, &Hotel::default().guests);
    // The follow spot is on them: they are no whiter than what is left of the keyboard.
    let ivory = [plain(0x8e8778, 0.35, 0.0), plain(0x0d0c0c, 0.3, 0.0)];
    let keys = burst::keys(scene, ivory);
    let ring = burst::ring(scene);
    let clouds = burst::clouds(scene);

    let shown = |node: NodeId, when: Trigger| Effect::new(when, 0.0, EffectKind::Show(node));
    let film = (gear.film.iter().copied())
        .chain([grand.lid, grand.key, grand.white])
        .chain(doors.sleeper.nodes())
        .chain(gear.shades())
        .chain(gear.hats())
        .chain(garden.film())
        .chain(figures.nodes());
    years[1].extend(film);
    let grown = Trigger::Flag(state::FLAG_PALM);
    effects.extend(palm.today.iter().map(|node| shown(*node, grown)));
    let blooms = Trigger::Flag(state::FLAG_BLOOM);
    effects.extend(garden.family.iter().map(|node| shown(*node, blooms)));
    let sprouts = Trigger::Flag(state::FLAG_SPROUT);
    effects.extend(palm.sprout.iter().map(|node| shown(*node, sprouts)));
    let waits = Trigger::Flag(state::FLAG_REEL);
    effects.extend(vault.reel.iter().map(|node| shown(*node, waits)));
    let left = wreck::build(scene, stuff, skins, coats.lacquer);
    let lies = Trigger::Flag(state::FLAG_WRECK);
    effects.extend(left.into_iter().map(|node| shown(node, lies)));
    // The balustrade over the gap, until the palm leans on it.
    let mut gap = Set::new();
    shell::balustrade(&mut gap, When::Film, plan::GAP.0, plan::WIDE);
    let (rail, _) = gap.spawn(scene, skins);
    let whole = Trigger::Flag(state::FLAG_WHOLE);
    effects.extend(rail.into_iter().map(|node| shown(node, whole)));

    let [mut toys, more] = doors.toys();
    toys.extend(gear.toys());
    toys.extend(more);
    let gameplay = play::gameplay(
        play::Kit {
            items,
            toys,
            effects,
            reel: vault.reel.clone(),
            sugar: vec![gear.lump],
            flower: garden.flower(),
            last: doors.last(),
        },
        hotel,
    );
    let show = Show {
        years,
        grand,
        vault,
        palm,
        doors,
        band,
        gear,
        garden,
        figures,
        rope,
        keys,
        ring,
        clouds,
    };
    (gameplay, show)
}
