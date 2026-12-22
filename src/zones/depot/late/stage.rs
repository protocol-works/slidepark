//! The film stage of 1936, whose sky is painted, and the real one that the rails lead to.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::super::{HALF_L, TRACKS};
use super::board::SIZE;
use super::{Kit, sheet};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};

/// Where the board hangs on its string, and the oil can that floats beside it.
pub const BOARD: Vec3 = Vec3::new(-2.55, 1.62, -16.6);
pub const CAN: Vec3 = Vec3::new(-1.95, 1.98, -16.8);
/// Where the painted sky hangs, clear of the leaves of the doors, and the size of each piece of it.
const FLATS: f32 = -HALF_L + 2.0;
const FLAT: Vec2 = Vec2::new(4.6, 6.7);

/// The camera of the film, and its lamps with how high they stand.
const CAMERA: Vec3 = Vec3::new(0.3, 1.42, -12.7);
const LAMPS: [(Vec3, f32); 2] = [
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

/// The can that somebody painted grey for the film. It weighs nothing.
pub fn can(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    let mut can = Parts::new();
    can.turned(
        &[
            (0.0, -0.1),
            (0.082, -0.1),
            (0.088, -0.094),
            (0.086, 0.02),
            (0.070, 0.055),
            (0.030, 0.072),
            (0.026, 0.092),
            (0.0, 0.094),
        ],
        28,
        Vec3::ZERO,
        Quat::IDENTITY,
    )
    .bent(
        &[
            Vec3::new(0.055, 0.035, 0.0),
            Vec3::new(0.11, 0.085, 0.0),
            Vec3::new(0.165, 0.150, 0.0),
        ],
        0.0065,
        8,
    )
    .bent(
        &[
            Vec3::new(-0.070, 0.045, 0.0),
            Vec3::new(-0.125, 0.035, 0.0),
            Vec3::new(-0.130, -0.035, 0.0),
            Vec3::new(-0.084, -0.060, 0.0),
        ],
        0.0055,
        8,
    );
    Item {
        name: "oil can",
        parts: vec![can.spawn(scene, kit.stuff.paint(0x8a8a88), "film-can", home)],
        half: Vec3::new(0.12, 0.1, 0.09),
        home,
        mass: 0.4,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// What stands in the shed for the film: the painted sky in both doorways, the string, a camera and
/// two lamps. Returns the meshes, and the string by itself.
pub fn studio(scene: &mut Scene, kit: &Kit) -> (Vec<NodeId>, NodeId) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut painted = Parts::new();
    let mut timber = Parts::new();
    let mut rope = Parts::new();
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
        for y in [0.05, top] {
            timber.rod(
                Vec3::new(x - FLAT.x * 0.5 - 0.1, y, FLATS),
                Vec3::new(x + FLAT.x * 0.5 + 0.1, y, FLATS),
                0.032,
                10,
            );
        }
        for side in [-1.0_f32, 1.0] {
            let from = Vec3::new(x + side * FLAT.x * 0.42, top, FLATS);
            rope.rod(from, from + Vec3::new(0.0, 1.9, 0.1), 0.008, 5);
        }
    }

    // A camera on its tripod, that looks at the board, and somebody's stool beside it.
    let camera = CAMERA;
    let aim = Quat::from_rotation_arc(Vec3::NEG_Z, (BOARD - camera).normalize());
    let mut black = Parts::new();
    let part = |at: Vec3| camera + aim * at;
    black
        .block(Vec3::new(0.17, 0.26, 0.36), 0.012, camera, aim)
        .block(
            Vec3::new(0.10, 0.09, 0.10),
            0.01,
            part(Vec3::new(0.0, 0.02, -0.23)),
            aim,
        );
    let lens = aim * Quat::from_rotation_x(-FRAC_PI_2);
    black.turned(
        &[
            (0.0, 0.0),
            (0.033, 0.0),
            (0.034, 0.05),
            (0.044, 0.055),
            (0.045, 0.10),
            (0.036, 0.10),
            (0.033, 0.06),
            (0.0, 0.055),
        ],
        22,
        part(Vec3::new(0.0, 0.02, -0.28)),
        lens,
    );
    // The two drums of film on top.
    let drum = aim * Quat::from_rotation_z(FRAC_PI_2);
    for z in [-0.115_f32, 0.135] {
        black.turned(
            &[
                (0.0, -0.032),
                (0.118, -0.032),
                (0.125, -0.026),
                (0.125, 0.026),
                (0.118, 0.032),
                (0.030, 0.034),
                (0.026, 0.042),
                (0.0, 0.042),
            ],
            30,
            part(Vec3::new(0.0, 0.245, z)),
            drum,
        );
    }
    black.bent(
        &[
            part(Vec3::new(0.085, -0.02, 0.06)),
            part(Vec3::new(0.14, -0.02, 0.06)),
            part(Vec3::new(0.145, -0.09, 0.07)),
            part(Vec3::new(0.19, -0.09, 0.07)),
        ],
        0.007,
        7,
    );
    let hub = camera - Vec3::Y * 0.16;
    black.turned(
        &[(0.0, 0.0), (0.06, 0.0), (0.06, 0.03), (0.0, 0.03)],
        18,
        hub,
        Quat::IDENTITY,
    );
    for k in 0..3 {
        let a = 0.5 + k as f32 * std::f32::consts::TAU / 3.0;
        let foot = Vec3::new(camera.x + a.sin() * 0.55, 0.0, camera.z + a.cos() * 0.55);
        for off in [-0.028_f32, 0.028] {
            let across = Vec3::new(a.cos(), 0.0, -a.sin()) * off;
            timber.rod(hub + across, foot + across * 0.4 + Vec3::Y * 0.02, 0.013, 7);
        }
    }

    // Two lamps on stands: dark drums with their doors open.
    for (at, height) in LAMPS {
        let head = at + Vec3::Y * height;
        let turn = Quat::from_rotation_arc(Vec3::Y, (BOARD - head).normalize());
        black.turned(
            &[
                (0.0, -0.26),
                (0.10, -0.25),
                (0.17, -0.19),
                (0.19, -0.10),
                (0.19, 0.14),
                (0.205, 0.145),
                (0.205, 0.165),
                (0.18, 0.165),
                (0.175, 0.02),
                (0.0, -0.03),
            ],
            28,
            head,
            turn,
        );
        for k in 0..4 {
            let a = k as f32 * FRAC_PI_2;
            let out = turn * Vec3::new(a.cos(), 0.0, a.sin());
            let along = turn * Vec3::Y;
            let side = out.cross(along);
            let hinge = head + along * 0.17 + out * 0.2;
            let far = hinge + (along * 0.8 + out * 0.6) * 0.2;
            black.strap(&[hinge, far], side, 0.26, 0.004);
        }
        black.rod(at + Vec3::Y * 0.35, head - Vec3::Y * 0.2, 0.016, 9);
        black.bent(
            &[
                head + Vec3::X * 0.21,
                head + Vec3::new(0.20, -0.17, 0.0),
                head - Vec3::Y * 0.23,
                head + Vec3::new(-0.20, -0.17, 0.0),
                head - Vec3::X * 0.21,
            ],
            0.009,
            7,
        );
        for k in 0..3 {
            let a = 0.3 + k as f32 * std::f32::consts::TAU / 3.0;
            let foot = at + Vec3::new(a.sin() * 0.5, 0.012, a.cos() * 0.5);
            black.rod(at + Vec3::Y * 0.62, foot, 0.011, 7);
        }
    }
    let nodes = vec![
        painted.spawn(scene, kit.canvas, "film-sky", still),
        timber.spawn(scene, kit.wood, "film-timber", still),
        rope.spawn(scene, kit.stuff.matt(0x8a8478), "film-rope", still),
        black.spawn(scene, kit.stuff.paint(0x2c2c2e), "film-camera", still),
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
