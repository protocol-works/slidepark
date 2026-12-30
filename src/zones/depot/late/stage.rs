//! The film stage of 1936, whose sky is painted, and the real one that the rails lead to.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::{HALF_GAUGE, HALF_L, TRACKS};
use super::board::SIZE;
use super::{Kit, gear, sheet};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Where the board hangs on its string.
pub const BOARD: Vec3 = Vec3::new(-2.55, 1.62, -16.6);
/// Where the painted sky hangs, clear of the leaves of the doors, and the size of each piece of it.
const FLATS: f32 = -HALF_L + 2.0;
const FLAT: Vec2 = Vec2::new(4.6, 6.7);

/// How bright the evening stands behind the painted sky and comes through the canvas: it is seen from the nose of the tram,
/// down the whole dark shed.
const GLOWS: f32 = 0.55;

/// The head of a rail in the floor, and a hair.
const FLAT_RAIL: f32 = super::path::FLAT + 0.003;

/// The camera of the film, and its lamps with how high they stand.
pub const CAMERA: Vec3 = Vec3::new(0.3, 1.42, -12.7);
pub const LAMPS: [(Vec3, f32); 2] = [
    (Vec3::new(0.9, 0.0, -15.4), 2.35),
    (Vec3::new(-5.6, 0.0, -14.4), 2.6),
];

/// What of all that nobody walks through.
pub fn solids() -> [(Vec3, Vec3); 5] {
    let round = |at: Vec3, wide: f32| {
        let half = Vec3::new(wide, 0.0, wide);
        ((at - half).with_y(0.0), (at + half).with_y(2.0))
    };
    let flat = |x: f32| {
        let half = Vec3::new(FLAT.x * 0.5, 0.0, 0.06);
        let at = Vec3::new(x, 0.0, FLATS);
        (at - half, at + half + Vec3::Y * FLAT.y)
    };
    let [near, far] = LAMPS.map(|(at, _)| round(at, 0.3));
    let [west, east] = TRACKS.map(flat);
    [round(CAMERA, 0.4), near, far, west, east]
}

/// A bag of sand that lies on `at`, tied at one end.
fn bag(parts: &mut Parts, at: Vec3, turn: Quat) {
    let neck = |x: f32| at + turn * Vec3::new(x, -0.018, 0.0);
    parts.sheet(30, 18, |u, v| {
        let (a, b) = ((1.0 - u) * TAU, (v - 0.5) * PI);
        // A pillow: square at the ends, flat below, and slack where the sand has run to.
        let square = |k: f32| k.signum() * k.abs().powf(0.62);
        let folds = 1.0 + 0.030 * (a * 9.0 + b * 2.0).sin() * (b * 1.2).sin().abs();
        let p = Vec3::new(
            0.20 * square(b.sin()),
            0.078 * a.sin() * square(b.cos()) * folds,
            0.125 * square(a.cos()) * square(b.cos()) * folds,
        );
        let sags = Vec3::Y * (-0.012 * (p.x * 9.0).cos());
        (at + turn * (p + sags), [u * 0.5, v * 0.45])
    });
    parts
        .cone(neck(0.185), neck(0.225), 0.040, 0.020, 14)
        .cone(neck(0.225), neck(0.275), 0.018, 0.050, 14)
        .ring(neck(0.225), turn * Vec3::X, 0.021, 0.007);
}

/// What stands in the shed for the film: the painted sky in both doorways, the string, a camera and
/// two lamps. Returns the meshes, and the string by itself.
pub fn studio(scene: &mut Scene, kit: &Kit) -> (Vec<NodeId>, NodeId) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut painted = Parts::new();
    let mut timber = Parts::new();
    let mut rope = Parts::new();
    let mut sand = Parts::new();
    for (k, x) in TRACKS.into_iter().enumerate() {
        let [x0, y0, x1, y1] = sheet::PAINTED;
        // Canvas that hangs from a batten and does not quite hang flat.
        painted.sheet(12, 10, |u, v| {
            let sag = 0.05 * (u * 11.0 + k as f32).sin() * (1.0 - v) + 0.03 * (v * 5.0).sin();
            let at = Vec3::new(
                x + FLAT.x * (u - 0.5),
                0.06 + FLAT.y * v + 0.03 * (u * 7.0).sin() * (1.0 - v),
                FLATS + sag,
            );
            let turned = if k == 0 { u } else { 1.0 - u };
            (at, [x0 + (x1 - x0) * turned, y1 + (y0 - y1) * v])
        });
        let top = 0.06 + FLAT.y;
        // A batten below, and one above that the canvas is laced to and that hangs from three ropes.
        for (y, thick) in [(0.05, 0.032), (top + 0.07, 0.045)] {
            timber.rod(
                Vec3::new(x - FLAT.x * 0.5 - 0.16, y, FLATS),
                Vec3::new(x + FLAT.x * 0.5 + 0.16, y, FLATS),
                thick,
                12,
            );
        }
        for i in 0..15 {
            let at = Vec3::new(x + FLAT.x * ((i as f32 + 0.5) / 15.0 - 0.5), top + 0.045, FLATS);
            rope.ring(at, Vec3::new(1.0, 0.0, 0.25), 0.074, 0.006);
        }
        for side in [-1.0_f32, 0.0, 1.0] {
            let from = Vec3::new(x + side * FLAT.x * 0.46, top + 0.07, FLATS);
            rope.rod(from, from + Vec3::new(0.0, 1.9, 0.1), 0.013, 7)
                .ring(from, Vec3::X, 0.056, 0.013)
                .ring(from + Vec3::X * 0.028, Vec3::X, 0.056, 0.013);
        }
        // Bags of sand on the batten below, so that no draught gets under it.
        for i in 0..7 {
            let wander = ((i * 7 + k * 3) % 5) as f32 - 2.0;
            // Two of them lie on top of others.
            let on = if i > 4 { 0.135 } else { 0.0 };
            let along = [0.08, 0.30, 0.42, 0.68, 0.90, 0.36, 0.79][i];
            let at = Vec3::new(
                x + FLAT.x * (along - 0.5) + 0.03 * wander,
                0.082 + on,
                FLATS + 0.15 + 0.012 * wander,
            );
            let way = if (i + k) % 2 == 0 { 0.0 } else { PI };
            bag(&mut sand, at, Quat::from_rotation_y(way + 0.14 * wander));
        }
    }

    let (mut black, mut iron, mut bright) = (Parts::new(), Parts::new(), Parts::new());
    gear::camera(&mut black, &mut bright, &mut timber);
    gear::lamps(&mut iron, &mut bright);
    // Both tracks lead to the painted sky, and trams still run on them: their heads are polished.
    for x in TRACKS {
        for side in [-1.0_f32, 1.0] {
            let along = HALF_L - 2.4;
            bright.card(
                Vec3::new(x + side * HALF_GAUGE, FLAT_RAIL, FLATS + 0.35 + along * 0.5 - 0.5),
                Vec3::X * 0.042,
                Vec3::NEG_Z * along,
                [0.0, 0.0, 0.2, along],
            );
        }
    }
    let sky = StandardMaterial { emissive_map: kit.canvas.albedo_map, ..kit.canvas }.with_emissive(GLOWS);
    let nodes = vec![
        painted.spawn(scene, sky, "film-sky", still),
        timber.spawn(scene, kit.wood, "film-timber", still),
        rope.spawn(scene, kit.stuff.matt(0x8a8478), "film-rope", still),
        sand.spawn(scene, kit.stuff.matt(0x5f584c), "film-sand", still),
        black.spawn(scene, kit.stuff.plastic(0x3c3c40), "film-camera", still),
        iron.spawn(scene, kit.stuff.plastic(0x5c6063), "film-lamps", still),
        bright.spawn(scene, kit.stuff.paint(0xc9cbcc).with_roughness(0.24), "film-steel", still),
    ];
    // The string the board bobs on, from a batten far above.
    let mut string = Parts::new();
    let eye = Vec3::new(0.24, SIZE.y * 0.5 + 0.02, 0.0);
    let knot = Vec3::Y * 0.5;
    for x in [-1.0_f32, 1.0] {
        string.rod(eye * Vec3::new(x, 1.0, 1.0), knot, 0.004, 6);
    }
    string.rod(knot, Vec3::Y * 4.6, 0.004, 6);
    let string = string.spawn(
        scene,
        kit.stuff.matt(0x24221f),
        "film-string",
        Pose3::new(BOARD, Quat::IDENTITY),
    );
    (nodes, string)
}
