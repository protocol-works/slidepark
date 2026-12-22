//! What lies about in the greenhouse to be played with, what the goggles show there, and the
//! visit that ends the second lap.

use relic::prelude::*;

use super::shell::{COPING_W, COPING_Y, POOL};
use super::{COL_X, HALF_L, HALF_W, WATER_Y};
use crate::interact::kit;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger, Water};
use crate::interact::things::{self, Stuff};
use crate::script::Step;
use crate::zone::Visit;

/// Where the rubber ring and the beach ball float, and the pin the bell hangs from.
const RING: Vec3 = Vec3::new(-1.6, WATER_Y + 0.05, 1.5);
const BALL: Vec3 = Vec3::new(3.1, WATER_Y + 0.15, 6.6);
const BELL: Vec3 = Vec3::new(-COL_X + 0.3, 2.35, -6.0);

/// The last visit, back from under the hill: somebody plays in the pool at last, and has one
/// more look through the goggles.
pub fn homecoming(_visit: &Visit) -> Vec<Step> {
    let mut steps = vec![
        Step::Wait(0.6),
        Step::LookAt(RING),
        // Until the room's name has gone from the middle of the picture.
        Step::Wait(5.4),
        Step::Interact,
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(0.3, 0.1, -1.0)),
        Step::Film {
            name: "ring-thrown",
            frames: 12,
            every: 0.16,
        },
        Step::Throw,
        Step::Wait(3.2),
    ];
    steps.extend(super::home::last_look());
    steps.extend(super::lens::found());
    steps.extend([Step::Wait(0.8), Step::Shot("home")]);
    steps
}

/// What the pool and the flood carry about, a bell, and what the goggles show.
pub fn add(scene: &mut Scene, stuff: &Stuff, gameplay: &mut Gameplay) {
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    let coping = POOL.max.x + COPING_W * 0.5;
    gameplay.items.extend([
        things::duck(scene, stuff, 1.0, at(-1.3, WATER_Y + 0.03, -1.1, 0.7)),
        things::duck(scene, stuff, 1.0, at(-1.7, WATER_Y + 0.03, -0.7, 1.1)),
        things::duck(scene, stuff, 2.4, at(1.5, WATER_Y + 0.06, -2.6, -2.2)),
        things::swim_ring(scene, stuff, 0xd9862c, at(RING.x, RING.y, RING.z, 0.3)),
        things::beach_ball(
            scene,
            stuff,
            [0xd8a530, 0x2c7a78],
            at(BALL.x, BALL.y, BALL.z, 0.4),
        ),
        // Nothing here is blue but the flume the player looks for.
        things::kickboard(scene, stuff, 0xb8503a, at(2.0, WATER_Y + 0.02, -6.9, 0.8)),
        things::bucket(scene, stuff, at(coping, COPING_Y + 0.13, 1.3, 0.5)),
    ]);
    gameplay.waters.push(Water {
        min: Vec3::new(-HALF_W, -1.2, -HALF_L),
        max: Vec3::new(HALF_W, WATER_Y, HALF_L),
        flipped: false,
        follows: None,
    });
    let (bell, swings) = things::bell(scene, stuff, BELL, Vec3::X, gameplay.marks.len());
    gameplay.marks.push(bell);
    gameplay.effects.extend(swings);

    // The summer the glass was whole and somebody weeded.
    let strings = [-9.0_f32, -3.0, 3.0, 9.0].map(|z| {
        let end = |side: f32| Vec3::new(side * (COL_X - 0.08), 4.3, z + side * 1.5);
        (end(-1.0), end(1.0), 0.6)
    });
    let shown = |node| Effect::new(Trigger::Past, 0.0, EffectKind::Show(node));
    gameplay.effects.extend(
        things::buntings(scene, stuff, &strings)
            .into_iter()
            .map(shown),
    );
    // The floor has nothing under it to shade, and the straps lie flat on boards that cast.
    // So do the hoops on the tube; and what floats throws its shadow where nobody can make it out.
    for name in [
        "floor",
        "flume-fixed-straps",
        "flume-section-straps",
        "tube-hoops",
        "duck-body",
        "kickboard",
    ] {
        for node in kit::find(scene, name) {
            things::unshadowed(scene, node);
        }
    }
    // White iron and two slides fresh out of their moulds.
    for (name, hex, roughness) in [
        ("iron-frame", 0xdcdacc_u32, 0.45),
        ("glazing-bars", 0xdcdacc, 0.45),
        ("railings", 0xdcdacc, 0.4),
        ("lattice", 0xd3d2c6, 0.45),
        ("pipes", 0xb9c2b2, 0.4),
        ("coral-tube", 0xd9694a, 0.3),
        ("coral-bore", 0xe08a70, 0.35),
        ("teal-tube", 0x2c9a92, 0.3),
    ] {
        gameplay.effects.extend(kit::swap(
            scene,
            name,
            (Trigger::Present, Trigger::Past),
            |own| kit::repainted(own, hex, roughness),
        ));
    }
    // Its bore is lit by the pink sky it runs out into. In a clean shell the daylight that soaks
    // through is teal as well, and there is less of it the deeper one looks.
    gameplay.effects.extend(kit::swap(
        scene,
        "teal-bore",
        (Trigger::Present, Trigger::Past),
        |own| {
            let depth = own.color[1];
            kit::scrubbed(kit::repainted(own, 0x2fb5a8, 0.3), depth).with_emissive(0.55)
        },
    ));
    for name in [
        "ivy-strands",
        "water-silt",
        "tide-line",
        "fallen-glass",
        "lily-pads",
        "lily-hearts",
        "lily-flowers",
    ] {
        let effects = kit::only(scene, name, Trigger::Present);
        gameplay.effects.extend(effects);
    }
    tidied(scene, gameplay);
}

/// In the summer the chair stands on its feet, and no pot has rolled into the water.
fn tidied(scene: &mut Scene, gameplay: &mut Gameplay) {
    let mut swap = |now: NodeId, then: NodeId| {
        gameplay.effects.extend([
            Effect::new(Trigger::Present, 0.0, EffectKind::Show(now)),
            Effect::new(Trigger::Past, 0.0, EffectKind::Show(then)),
        ]);
    };
    let twin = |scene: &mut Scene, node: NodeId| {
        let own = scene.meshes().iter().find(|m| m.node == node)?.material;
        kit::twin(scene, node, own)
    };
    for node in kit::find(scene, "chair") {
        if let Some(stands) = twin(scene, node) {
            // Turned a little to the pool, not square to the house.
            let up = Quat::from_rotation_y(0.5) * super::pond::chair_lies().inverse();
            let foot = super::pond::CHAIR.with_y(0.0);
            if let Some(mut chair) = scene.node_mut_by_id(stands) {
                chair
                    .set_rotation(up)
                    .set_position(foot - up * super::pond::CHAIR);
            }
            swap(node, stands);
        }
    }
    for node in kit::find(scene, "pots") {
        let Some(stands) = twin(scene, node) else {
            continue;
        };
        if let Some(entry) = scene.mesh_mut(stands) {
            let mut mesh = entry.geometry.to_mesh_data();
            let rolled = |i: &u16| {
                let p = Vec3::from(mesh.vertices[usize::from(*i)].pos);
                (super::props::ROLLED.iter())
                    .any(|(x, z)| p.y < 0.5 && Vec2::new(p.x - x, p.z - z).length() < 0.42)
            };
            let left = (mesh.indices.as_chunks::<3>().0.iter())
                .filter(|tri| !tri.iter().any(rolled))
                .flatten()
                .copied()
                .collect();
            mesh.indices = left;
            entry.geometry = Geometry::custom(mesh);
        }
        swap(node, stands);
    }
}
