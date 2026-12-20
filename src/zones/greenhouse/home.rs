//! What the goggles show at the very end: back from under the hill the palm house stands at the
//! bottom of the sea, in a summer the park never had, and a whale longer than the house goes over
//! it. Then the sea goes down past the glass and leaves the evening.
//!
//! `home/course.rs` has her course and that of the water, `home/passing.rs` what they do to the
//! light and `home/parts.rs` to everything in the house, `home/whale.rs` the whale, `home/wake.rs` the kelp and the air it trails. `home/deep.rs`
//! is the water, `home/brink.rs` its edge against the glass, `home/bed.rs` the garden drowned in
//! it, `home/net.rs` the light it throws on the floor, `home/shade.rs` its shadow, `home/panes.rs` the
//! wet glass, and `home/left.rs` what stays behind.

mod bed;
mod brink;
mod course;
mod deep;
mod left;
mod net;
mod panes;
mod parts;
mod passing;
mod shade;
mod wake;
mod whale;

use relic::prelude::*;

pub use passing::Passing;

use super::sun_direction;
use crate::game::CUE;
use crate::interact::kit;
use crate::interact::spec::{Gameplay, Trigger};
use crate::script::Step;
use crate::sea::{self, Sea, Sunken};

/// The pictures it needs.
#[derive(Clone, Copy)]
pub struct Maps {
    /// The grass outside, and its relief.
    pub ground: (TextureId, TextureId),
    /// The whale's hide, and its relief.
    pub hide: (TextureId, TextureId),
    /// Blades of kelp.
    pub weed: TextureId,
}

/// What the water over the house is called, the ground under it, and its net of light.
const SEA: &str = "home-sea";
const BED: &str = "home-seabed";
const RIPPLES: &str = "home-ripples";
/// What stands outside on an ordinary evening, and nowhere at the bottom of the sea.
const OUTSIDE: [&str; 3] = ["hillside", "trees", "bushes-outside"];
/// What the pool need not show while the sea is over the house.
const UNSEEN: [&str; 12] = [
    "pipes",
    "railings",
    "tube-hoops",
    "chair",
    "duck-body",
    "loose-pot",
    "kickboard",
    "bucket-pail",
    "flume-frame",
    "flume-standpipe",
    "flume-valve",
    "fiddleheads",
];
/// What grows in the house.
const LEAVES: [&str; 7] = [
    "ferns",
    "shrubs",
    "reeds",
    "tufts",
    "flowers",
    "bushes-outside",
    "ivy-strands",
];
/// There while the goggles show the summer the park never had.
const THEN: &str = "then-glass";
/// How bright the water is.
const GAIN: f32 = 1.0;

/// The sea over the greenhouse: deep, clear and green, lit from where the sun always was, as the
/// surface bends it down.
fn water() -> Sea {
    let sun = sun_direction();
    Sea {
        sun: Vec3::new(sun.x * 0.6, 2.2, -1.1).normalize(),
        depth: 38.0,
        floor: 0.0,
        murk: 0.021,
        day: 0xa9dcc8,
        gain: GAIN,
        glass: (0.0, 0.0),
        ..Sea::default()
    }
}

/// What moves it all while it is looked at.
pub fn passing() -> Passing {
    Passing::new(water())
}

/// The last look, from beside the pool and down the house: she goes over high up, the goggles
/// come off, she comes back, the water goes down, and it is evening.
pub fn last_look() -> Vec<Step> {
    let nave = Vec3::new(0.5, 3.2, -8.0);
    let film = |name, frames, every| Step::Film {
        name,
        frames,
        every,
    };
    vec![
        Step::WalkTo(Vec3::new(1.4, 0.0, -1.6)),
        Step::WalkTo(Vec3::new(1.5, 0.0, 0.6)),
        Step::LookAt(nave),
        Step::Wait(0.6),
        // Seconds into the show from here on, at the head of each line; a turn takes its time.
        /*  0.0 */
        Step::Goggles,
        film("goggles-on", 14, 0.05),
        Step::Wait(1.2),
        film("first-pass", 11, 1.25),
        Step::Wait(1.8),
        /*  3.0 */ Step::LookAt(Vec3::new(0.4, 11.0, -7.0)),
        Step::Wait(4.9),
        /*  8.5 */ Step::Shot("high"),
        Step::Wait(1.5),
        Step::LookAt(Vec3::new(0.4, 15.0, -3.6)),
        Step::Wait(5.2),
        film("goggles-off", 14, 0.05),
        /* 15.6 */ Step::Goggles,
        Step::Wait(1.4),
        Step::Shot("still-there"),
        Step::Wait(1.2),
        /* 18.2 */ Step::LookAt(nave),
        Step::Wait(2.6),
        Step::Shot("bare"),
        // Her shadow comes over the water and the stones before any of her is seen.
        Step::LookAt(Vec3::new(0.4, 1.0, -8.0)),
        Step::Wait(3.6),
        film("second-pass", 22, 0.95),
        Step::Wait(4.1),
        /* 29.5 */ Step::Shot("shadow"),
        Step::Wait(0.1),
        Step::LookAt(Vec3::new(5.3, 10.4, -5.4)),
        Step::Wait(0.5),
        /* 30.7 */ Step::Shot("head"),
        Step::Wait(0.4),
        Step::LookAt(Vec3::new(6.8, 12.0, -0.4)),
        Step::Wait(1.7),
        /* 33.5 */ Step::Shot("eye"),
        Step::Wait(1.6),
        Step::LookAt(Vec3::new(3.5, 12.0, -3.4)),
        Step::Wait(0.7),
        /* 36.5 */ Step::Shot("flank"),
        Step::Wait(1.4),
        Step::LookAt(Vec3::new(7.3, 12.0, -3.2)),
        Step::Wait(3.4),
        /* 41.7 */ Step::Shot("flukes"),
        Step::Wait(2.4),
        Step::LookAt(Vec3::new(0.5, 8.6, -7.6)),
        Step::Wait(2.9),
        /* 47.7 */ film("ebb", 22, 0.75),
        // The ceiling of light comes down to the ridge, and the line runs down the vault.
        Step::Wait(7.6),
        Step::LookAt(Vec3::new(0.4, 7.0, -7.8)),
        /* 56.0 */ Step::Shot("going-down"),
        Step::Wait(1.6),
        Step::LookAt(Vec3::new(0.3, 5.2, -8.0)),
        Step::Wait(1.0),
        // Then the gold comes over the pool, and the still water in it is what the goodbye
        // stands before.
        Step::LookAt(Vec3::new(0.1, 2.7, -8.0)),
        Step::Wait(9.4),
        /* 71.0 */ Step::Shot("evening"),
        Step::Wait(4.6),
        Step::Shot("farewell"),
    ]
}

/// Puts the sea over the house, behind the goggles.
pub fn add(scene: &mut Scene, maps: Maps, gameplay: &mut Gameplay) {
    let sea = water();
    scene.add_group(CUE, Transform::IDENTITY);
    // All of it stays hidden until `Passing` shows it.
    let drown = |scene: &mut Scene, mesh: Mesh, shadow: bool| {
        let mesh = (mesh.with_cast_shadow(shadow).with_pickable(false)).with_frustum_culled(false);
        let node = scene.add(mesh);
        scene.set_visible(node, false);
    };
    if let Some(sky) = brink::sky(scene) {
        drown(scene, deep::around(&sea, sky).with_name(SEA), false);
        for mesh in bed::meshes(scene, sky) {
            drown(scene, mesh.with_reflect_in_mirrors(false), false);
        }
        if let Some(glass) = panes::mesh(scene, sky) {
            drown(scene, glass, false);
        }
    }
    drown(scene, left::falling(&left::drips(scene)), false);
    drown(scene, left::kelp(maps.weed), false);
    drown(scene, left::starfish(), true);
    let dark = kit::plain(0x0a1512, 1.0, 0.0);
    let whitewash = panes::shadows(scene, dark);
    for mesh in (shade::meshes(dark).into_iter()).chain([whitewash]) {
        drown(scene, mesh, true);
    }

    // The hillside is its floor.
    let grass = Sunken {
        tint: 0xb9bd8a,
        repeat: 0.5,
        relief: 1.4,
        thin: 0.0,
        shine: 0.0,
    };
    for node in kit::find(scene, "hillside") {
        let own = scene.meshes().iter().find(|m| m.node == node);
        if let Some(geometry) = own.map(|m| m.geometry.clone()) {
            let bed = Mesh::from_shader(geometry, sea::sunken(&sea, maps.ground, grass));
            // Nobody makes it out in the pool, which draws everything it reflects again.
            let bed = bed.with_name(BED).with_reflect_in_mirrors(false);
            drown(scene, bed, false);
        }
    }
    // Its net of light plays over everything that faces up.
    for name in ["brick", "stone", "pool-tile", "soil"] {
        for node in kit::find(scene, name) {
            let own = scene.meshes().iter().find(|m| m.node == node);
            if let Some(geometry) = own.map(|m| m.geometry.clone()) {
                let net = net::floor(&sea, 0xd8f2e0, 1.05);
                let net = (Mesh::from_shader(geometry, net).with_name(RIPPLES))
                    .with_reflect_in_mirrors(false);
                drown(scene, net.with_position(Vec3::Y * 0.006), false);
            }
        }
    }

    let skin = whale::material(&sea, maps);
    let skin = Mesh::from_shader(Geometry::custom(whale::skin()), skin)
        .with_name(whale::SKIN)
        .with_scale(Vec3::splat(whale::GROWN));
    drown(scene, skin, false);
    let core = kit::plain(0x0c1413, 1.0, 0.0);
    let pieces = whale::PIECES.map(|piece| (whale::CORE, piece.hidden()));
    for (name, piece) in (pieces.into_iter()).chain([(whale::GLIDE, whale::gliding())]) {
        let mesh = Mesh::new(Geometry::custom(piece), core)
            .with_name(name)
            .with_scale(Vec3::splat(whale::GROWN))
            .with_reflect_in_mirrors(false);
        drown(scene, mesh, true);
    }
    for mesh in wake::meshes(&sea, maps.weed) {
        drown(scene, mesh.with_reflect_in_mirrors(false), false);
    }
    // The strings of flags stir when it passes.
    for name in ["bunting-cord", "bunting-flags"] {
        for node in kit::find(scene, name) {
            wake::hung(scene, node, 4.3, 1.5);
        }
    }

    scene.add_group(THEN, Transform::IDENTITY);
    (gameplay.effects).extend(kit::only(scene, THEN, Trigger::Drowned));
    // The goggles show the glass as `home/panes.rs` has it, and no other.
    for name in panes::BUILT {
        (gameplay.effects).extend(kit::only(scene, name, Trigger::Dry));
    }
}
