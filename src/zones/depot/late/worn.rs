//! What two of the guests have on them besides their clothes: a pocket cassette player on a hip, and the
//! conductor's watch.

use relic::prelude::*;

use super::Kit;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// A pocket cassette player with its lead: one that ends before the collar, one that is plugged into
/// what sits over that, and the bright pin of the first. Its origin is on the floor under whoever wears it.
pub fn walkman(scene: &mut Scene, kit: &Kit) -> [NodeId; 4] {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let hip = Vec3::new(-0.205, 0.955, -0.045);
    let mut body = Parts::new();
    let turn = Quat::from_rotation_y(0.1);
    body.block(Vec3::new(0.034, 0.115, 0.086), 0.006, hip, turn)
        .block(
            Vec3::new(0.004, 0.05, 0.062),
            0.0015,
            hip + turn * Vec3::new(-0.018, 0.012, 0.0),
            turn,
        );
    for k in 0..4 {
        body.block(
            Vec3::new(0.008, 0.007, 0.013),
            0.002,
            hip + turn * Vec3::new(-0.004, 0.060, -0.027 + 0.018 * k as f32),
            turn,
        );
    }
    let body = body.spawn(scene, kit.stuff.plastic(0xf0c22c), "walkman", still);
    let socket = hip + Vec3::new(0.0, 0.058, 0.035);
    let up = [
        socket,
        socket + Vec3::new(-0.012, 0.07, -0.02),
        Vec3::new(-0.200, 1.21, -0.125),
        Vec3::new(-0.120, 1.40, -0.150),
    ];
    let mut loose = Parts::new();
    let mut points = up.to_vec();
    // Over the edge of the collar, and down before it: a plug that has nothing to be plugged into.
    points.extend([
        Vec3::new(-0.095, 1.475, -0.150),
        Vec3::new(-0.050, 1.500, -0.160),
        Vec3::new(-0.012, 1.470, -0.180),
        LOOSE,
    ]);
    loose.bent(&points, 0.0034, 8);
    let down = |far: f32| LOOSE - Vec3::Y * far;
    loose.rod(LOOSE, down(0.040), 0.0085, 12);
    // What is bright of it, or nobody sees that it is one.
    let mut pin = Parts::new();
    pin.rod(down(0.040), down(0.044), 0.0068, 12).rod(down(0.044), down(0.074), 0.0036, 10);
    let mut plugged = Parts::new();
    let mut points = up.to_vec();
    points.extend([
        // Over the collar, and to where the leads of the two pads meet.
        Vec3::new(-0.075, 1.50, -0.120),
        PLUG + Vec3::new(-0.035, -0.06, -0.035),
        PLUG,
    ]);
    plugged.bent(&points, 0.0024, 6);
    let black = kit.stuff.plastic(0x202024);
    [
        body,
        loose.spawn(scene, black, "walkman-lead", still),
        plugged.spawn(scene, black, "walkman-plugged", still),
        pin.spawn(scene, kit.stuff.paint(0xdcd8cc), "walkman-pin", still),
    ]
}

/// The end of the lead that is plugged into nothing, from the floor under whoever wears it.
pub const LOOSE: Vec3 = Vec3::new(0.0, 1.425, -0.190);

/// Where the leads of the headphones meet over the collar of whoever has them on.
const PLUG: Vec3 = Vec3::new(0.0, 1.562, -0.052);

/// The conductor's watch, face up in the palm, with its chain. Its origin is the middle of it.
pub fn watch(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut brass = Parts::new();
    brass
        .turned(
            &[
                (0.0, -0.006),
                (0.019, -0.006),
                (0.0245, -0.002),
                (0.0245, 0.003),
                (0.022, 0.006),
                (0.0, 0.0055),
            ],
            26,
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .ring(Vec3::new(0.0, 0.0, 0.031), Vec3::Y, 0.006, 0.0014)
        .bent(
            &[
                Vec3::new(0.0, 0.0, 0.037),
                Vec3::new(0.012, -0.05, 0.055),
                Vec3::new(0.03, -0.085, 0.085),
                Vec3::new(0.05, -0.06, 0.13),
            ],
            0.0016,
            5,
        );
    brass.spawn(
        scene,
        kit.brass,
        "conductor-watch",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}
