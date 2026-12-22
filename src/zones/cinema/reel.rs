//! The reel of film the projector is missing: two spoked sides of pressed steel, the film wound
//! between them, its torn leader hanging off, and the label on the hub's cover.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::interact::kit::{self, Parts};
use crate::interact::spec::Pose3;
use crate::interact::things::{self, Stuff};

/// The reel's radius.
pub const RADIUS: f32 = 0.19;
/// Half of its thickness over the hub.
pub const THICK: f32 = 0.030;

/// Where the pictures are on their sheet: the left, top, right and bottom of each.
const WOUND: [f32; 4] = [0.0, 0.0, 0.5, 1.0];
const LABEL: [f32; 4] = [0.502, 0.0, 1.0, 0.498];
/// The enamel plate on the hoist.
pub const PLATE: [f32; 4] = [0.5, 0.502, 1.0, 0.748];

/// How many spokes each side has.
const SPOKES: u32 = 5;
/// How far out the film is wound.
const FULL: f32 = 0.158;
/// Where the two steel sides are, from the middle.
const SIDE: f32 = 0.0205;

/// One steel side at height `y`, facing `way` (1 up, -1 down): a hub plate, spokes that widen to
/// both ends with a pressed rib, and a rolled rim.
fn side(steel: &mut Parts, y: f32, way: f32) {
    const HUB: f32 = 0.062;
    const RIM: f32 = RADIUS - 0.018;
    let flat = |r0: f32, r1: f32, at: f32, up: f32| {
        move |u: f32, v: f32| {
            let turn = v * TAU * up;
            let r = r0 + (r1 - r0) * u;
            (
                Vec3::new(turn.sin() * r, at, turn.cos() * r),
                [r * turn.sin(), r * turn.cos()],
            )
        }
    };
    // Both faces of a plate a millimetre and a half thick.
    for up in [1.0_f32, -1.0] {
        let at = y + up * 0.0008;
        // `u` outwards crossed with `v` round gives up for one turn and down for the other.
        steel.sheet(1, 48, flat(0.011, HUB, at, up));
        steel.sheet(2, 72, flat(RIM, RADIUS - 0.002, at, up));
        for k in 0..SPOKES {
            let middle = TAU * k as f32 / SPOKES as f32;
            steel.sheet(10, 4, |u, v| {
                let r = HUB - 0.002 + (RIM + 0.004 - HUB) * u;
                // Narrow in the middle, flaring into the hub and into the rim.
                let flare = (2.0 * u - 1.0).powi(2);
                let half = 0.0125 + 0.0135 * flare * flare + 0.004 * u;
                let off = (v - 0.5) * 2.0 * half * up;
                let rib = 0.0018 * way * (1.0 - (2.0 * v - 1.0).powi(2)) * (1.0 - flare * flare);
                let (out, along) = (
                    Vec3::new(middle.sin(), 0.0, middle.cos()),
                    Vec3::new(middle.cos(), 0.0, -middle.sin()),
                );
                (out * r + along * off + Vec3::Y * (at + rib), [r, off])
            });
        }
    }
    steel.ring(Vec3::Y * y, Vec3::Y, RADIUS - 0.0024, 0.0024);
    // Rivets round the hub.
    for k in 0..SPOKES {
        let turn = TAU * (k as f32 + 0.5) / SPOKES as f32;
        let at = Vec3::new(turn.sin() * 0.053, y + way * 0.001, turn.cos() * 0.053);
        steel.egg(Vec3::new(0.0036, 0.002, 0.0036), at, Quat::IDENTITY);
    }
}

/// Builds the reel lying flat at `home`, with its faces from the sheet `prints`.
pub fn build(
    scene: &mut Scene,
    stuff: &Stuff,
    prints: StandardMaterial,
    home: Pose3,
) -> Vec<NodeId> {
    let steel_look = stuff.metal(0xb4b6b2, 0.36);
    let celluloid = kit::plain(0x241a14, 0.22, 0.0)
        .with_clearcoat(0.5, 0.18)
        .with_double_sided(true);
    let (mut steel, mut film, mut print) = (Parts::new(), Parts::new(), Parts::new());
    side(&mut steel, SIDE, 1.0);
    side(&mut steel, -SIDE, -1.0);
    // The core with its square hole for the spindle, and the rings that stiffen it.
    steel.turned(
        &[
            (0.0105, -THICK),
            (0.024, -THICK),
            (0.027, -THICK + 0.003),
            (0.027, -SIDE),
            (0.027, SIDE),
            (0.027, THICK - 0.003),
            (0.024, THICK),
            (0.0105, THICK),
            (0.0105, -THICK),
        ],
        28,
        Vec3::ZERO,
        Quat::IDENTITY,
    );

    // The wound film: its edge all round, in hundreds of turns on both sides.
    film.sheet(96, 1, |u, v| {
        let turn = u * TAU;
        let r = FULL + 0.0012 * (turn * 3.0).sin();
        (
            Vec3::new(turn.sin() * r, (v - 0.5) * 0.035, turn.cos() * r),
            [u * TAU * r, v * 0.035],
        )
    });
    for way in [1.0_f32, -1.0] {
        print.dial(
            Vec3::Y * (way * 0.0175),
            Vec3::X * FULL,
            Vec3::Z * -way * FULL,
            0.16,
            WOUND,
        );
    }
    // The leader has come loose: it leaves the roll, sags past the rim and curls up at its end.
    let leader: Vec<Vec3> = (0..=40)
        .map(|k| {
            let t = k as f32 / 40.0;
            let turn = 0.55 + 1.25 * t;
            let r = FULL + 0.001 + 0.070 * t * t - 0.030 * (t - 0.72).max(0.0) * 3.0;
            let sag = -0.004 * t - 0.010 * (t * t);
            Vec3::new(turn.sin() * r, sag, turn.cos() * r)
        })
        .collect();
    film.strap(&leader, Vec3::Y, 0.034, 0.0006);

    // The paper label, pasted on the hub of the upper side.
    let at = Vec3::new(0.0, SIDE + 0.0026, -0.0435);
    print.card(at, Vec3::X * 0.052, Vec3::NEG_Z * 0.026, LABEL);

    let print = print.spawn(scene, prints, "film-wound", home);
    let film = film.spawn(scene, celluloid, "film-edge", home);
    things::unshadowed(scene, print);
    vec![
        steel.spawn(scene, steel_look, "film-reel", home),
        film,
        print,
    ]
}
