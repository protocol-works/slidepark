//! What stands and hangs about in the loft: the handwheel that rocks the table, the lamp with its
//! cord, the hook over the model, the rack of balls, somebody who looks like the player, and a very
//! large finger.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::loose::RINGS;
use super::paints::Paints;
use super::state::WHEEL_AT;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

const LEVEL: Quat = Quat::IDENTITY;
const HERE: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);

/// Radius of the handwheel, and how it leans towards whoever turns it.
pub const WHEEL_R: f32 = 0.17;
pub const LEAN: f32 = -0.55;
/// The lamp over the table: its shade's rim, and the end of its cord.
pub const LAMP: Vec3 = Vec3::new(-0.25, 2.12, -0.35);
pub const CORD: Vec3 = Vec3::new(0.02, 1.72, -0.22);
/// The hook over the model: where its ring is.
pub const HOOK_AT: Vec3 = Vec3::new(0.12, 1.62, 0.02);

/// The stand of the handwheel, with its rods down to the table. Returns the wheel.
pub fn helm(scene: &mut Scene, paints: &Paints) -> NodeId {
    let iron = paints.stuff.metal(0x4d4b46, 0.45);
    let brass = paints.stuff.metal(0xc99a45, 0.22);
    let turn = Quat::from_rotation_x(LEAN);
    let axle = turn * Vec3::Z;
    let foot = WHEEL_AT.with_y(0.0) - Vec3::Z * 0.06;
    let mut stand = Parts::new();
    stand.turned(
        &[
            (0.001, 0.0),
            (0.13, 0.0),
            (0.13, 0.02),
            (0.05, 0.05),
            (0.036, 0.12),
            (0.032, 0.80),
            (0.046, 0.86),
            (0.05, 0.95),
        ],
        28,
        foot,
        LEVEL,
    );
    let gear = WHEEL_AT - axle * 0.10;
    stand.block(Vec3::new(0.12, 0.14, 0.12), 0.02, gear, turn);
    stand.rod(gear, WHEEL_AT, 0.014, 14);
    // The rod that hauls the table up and down.
    let crank = Vec3::new(1.12, 0.62, 0.80);
    stand.rod(gear - Vec3::Y * 0.05, crank, 0.011, 10);
    stand.ring(crank, Vec3::Z, 0.03, 0.009);
    stand.spawn(scene, iron, "helm", HERE);
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, WHEEL_R, 0.0115);
    for k in 0..5 {
        let out = Quat::from_rotation_z(k as f32 / 5.0 * TAU) * Vec3::Y;
        wheel.cone(Vec3::ZERO, out * WHEEL_R, 0.011, 0.007, 10);
    }
    wheel.egg(Vec3::new(0.026, 0.026, 0.02), Vec3::ZERO, LEVEL);
    let grip = Vec3::new(0.0, WHEEL_R, 0.0);
    wheel.rod(grip, grip + Vec3::Z * 0.055, 0.006, 8);
    wheel.egg(
        Vec3::new(0.013, 0.013, 0.026),
        grip + Vec3::Z * 0.045,
        LEVEL,
    );
    wheel.spawn(scene, brass, "handwheel", Pose3::new(WHEEL_AT, turn))
}

/// The lamp, modelled about where its flex hangs from: flex, shade and bulb.
pub fn lamp(long: f32) -> [Parts; 3] {
    let mut iron = Parts::new();
    iron.rod(Vec3::ZERO, Vec3::NEG_Y * (long - 0.2), 0.0055, 6);
    iron.turned(
        &[(0.016, 0.06), (0.028, 0.05), (0.032, 0.0), (0.02, -0.02)],
        18,
        Vec3::NEG_Y * (long - 0.2),
        LEVEL,
    );
    let mut shade = Parts::new();
    let rim = -long;
    shade.turned(
        &[
            (0.21, rim),
            (0.214, rim + 0.004),
            (0.16, rim + 0.07),
            (0.07, rim + 0.13),
            (0.045, rim + 0.19),
            (0.03, rim + 0.20),
        ],
        40,
        Vec3::ZERO,
        LEVEL,
    );
    let mut bulb = Parts::new();
    bulb.egg(
        Vec3::new(0.036, 0.045, 0.036),
        Vec3::Y * (rim + 0.055),
        LEVEL,
    );
    [iron, shade, bulb]
}

/// The cord of the lamp, from its shade down to a wooden acorn at the origin.
pub fn cord() -> Parts {
    let mut cord = Parts::new();
    cord.rod(Vec3::ZERO, LAMP - CORD + Vec3::Y * 0.12, 0.0022, 5);
    cord.turned(
        &[
            (0.001, -0.034),
            (0.010, -0.026),
            (0.014, -0.008),
            (0.010, 0.008),
            (0.003, 0.014),
        ],
        14,
        Vec3::ZERO,
        LEVEL,
    );
    cord
}

/// The hook over the model: a chain from the tie beam and a ring in a fork that tips.
pub fn hook(scene: &mut Scene, paints: &Paints) {
    let mut iron = Parts::new();
    let top = 3.2;
    let mut y = HOOK_AT.y + 0.16;
    let mut k = 0;
    while y < top {
        let turn = Quat::from_rotation_y(k as f32 * PI * 0.5);
        iron.ring(HOOK_AT.with_y(y), turn * Vec3::X, 0.014, 0.0028);
        y += 0.022;
        k += 1;
    }
    let fork: Vec<Vec3> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * PI;
            HOOK_AT + Vec3::new(0.115 * a.cos(), 0.145 * a.sin(), 0.0)
        })
        .collect();
    iron.bent(&fork, 0.005, 8);
    iron.ring(HOOK_AT, Vec3::new(0.0, 0.8, 0.6), 0.108, 0.005);
    iron.spawn(scene, paints.stuff.metal(0x3f3d3a, 0.45), "hook", HERE);
}

/// The rack on the left wall, whose balls hang over their rings.
pub fn rack(scene: &mut Scene, paints: &Paints) {
    let mut iron = Parts::new();
    for ring in RINGS {
        iron.ring(ring - Vec3::Y * 0.085, Vec3::Y, 0.10, 0.006);
        let foot = ring.with_y(0.0);
        iron.rod(foot, ring - Vec3::Y * 0.19, 0.009, 10);
        for k in 0..3 {
            let out = Quat::from_rotation_y(k as f32 / 3.0 * TAU) * Vec3::X * 0.1;
            iron.rod(
                ring - Vec3::Y * 0.19,
                ring - Vec3::Y * 0.085 + out,
                0.005,
                8,
            );
        }
        iron.turned(
            &[
                (0.001, 0.0),
                (0.12, 0.0),
                (0.12, 0.012),
                (0.02, 0.03),
                (0.009, 0.05),
            ],
            24,
            foot,
            LEVEL,
        );
    }
    iron.spawn(scene, paints.stuff.paint(0xb9b2a0), "rack", HERE);
}

/// Somebody the size of the player, in what the player might have come in: a yellow oilskin and
/// boots. Whoever it is stands with their back to us.
pub fn somebody() -> [Parts; 3] {
    let mut coat = Parts::new();
    coat.turned(
        &[
            (0.25, 0.52),
            (0.262, 0.52),
            (0.23, 0.80),
            (0.205, 1.05),
            (0.215, 1.28),
            (0.18, 1.42),
            (0.09, 1.49),
        ],
        22,
        Vec3::ZERO,
        LEVEL,
    );
    // The hood is up.
    coat.egg(
        Vec3::new(0.125, 0.155, 0.135),
        Vec3::new(0.0, 1.60, 0.01),
        LEVEL,
    );
    for side in [-1.0, 1.0] {
        coat.bent(
            &[
                Vec3::new(side * 0.17, 1.38, 0.0),
                Vec3::new(side * 0.27, 1.18, -0.02),
                Vec3::new(side * 0.26, 0.98, -0.16),
                Vec3::new(side * 0.20, 0.96, -0.30),
            ],
            0.06,
            10,
        );
    }
    let mut boots = Parts::new();
    for side in [-1.0, 1.0] {
        boots.cone(
            Vec3::new(side * 0.10, 0.04, 0.0),
            Vec3::new(side * 0.10, 0.56, 0.0),
            0.07,
            0.085,
            12,
        );
        boots.egg(
            Vec3::new(0.06, 0.05, 0.13),
            Vec3::new(side * 0.10, 0.045, -0.05),
            LEVEL,
        );
    }
    let mut hands = Parts::new();
    for side in [-1.0, 1.0] {
        hands.egg(
            Vec3::new(0.04, 0.045, 0.06),
            Vec3::new(side * 0.195, 0.96, -0.36),
            LEVEL,
        );
    }
    [coat, boots, hands]
}

/// A hand in an oilskin sleeve with one finger out, pointing down along `-Y`; its tip is the
/// origin. It is modelled in the size of a hand.
pub fn finger() -> [Parts; 3] {
    let mut skin = Parts::new();
    // The finger that points: three joints.
    let r = 0.0088;
    let joints = [
        Vec3::new(0.0, r, 0.0),
        Vec3::new(0.0, 0.026, 0.001),
        Vec3::new(0.0, 0.050, 0.0045),
        Vec3::new(0.0, 0.092, 0.004),
    ];
    for (k, pair) in joints.windows(2).enumerate() {
        let r = r + k as f32 * 0.0007;
        skin.cone(pair[0], pair[1], r, r + 0.0008, 18);
        skin.egg(Vec3::splat(r + 0.0004), pair[0], LEVEL);
    }
    // The others are folded into the palm.
    for k in 0..3 {
        let x = 0.0175 * (k as f32 + 1.0);
        let r = 0.0092 - k as f32 * 0.0005;
        let knuckle = Vec3::new(x, 0.092 + k as f32 * 0.004, 0.004);
        let bend = knuckle + Vec3::new(0.0, -0.036 + k as f32 * 0.004, 0.012);
        let tip = bend + Vec3::new(0.0, 0.020, 0.018);
        skin.cone(bend, knuckle, r, r + 0.0008, 14);
        skin.cone(tip, bend, r * 0.94, r, 14);
        skin.egg(Vec3::splat(r * 1.02), bend, LEVEL);
        skin.egg(Vec3::splat(r * 0.96), tip, LEVEL);
    }
    let thumb = Vec3::new(0.018, 0.078, 0.034);
    skin.cone(thumb, Vec3::new(-0.012, 0.118, 0.018), 0.0095, 0.012, 14);
    skin.egg(Vec3::splat(0.0097), thumb, LEVEL);
    skin.block(
        Vec3::new(0.076, 0.085, 0.030),
        0.013,
        Vec3::new(0.026, 0.130, 0.006),
        LEVEL,
    );
    // The nail, on the back of the last joint.
    let mut nail = Parts::new();
    let back = Quat::from_rotation_x(0.10);
    nail.egg(
        Vec3::new(0.0062, 0.0088, 0.0016),
        Vec3::new(0.0, 0.0098, -0.0080),
        back,
    );
    let mut sleeve = Parts::new();
    sleeve.turned(
        &[
            (0.030, 0.0),
            (0.044, 0.0),
            (0.046, 0.008),
            (0.050, 0.16),
            (0.056, 0.40),
        ],
        30,
        Vec3::new(0.026, 0.175, 0.004),
        LEVEL,
    );
    [skin, sleeve, nail]
}

/// The shadow of the hand on the floor, pointing along `-X` from the tip of the finger; `soft` is
/// how far its edge has spread.
pub fn hand_shadow(soft: f32) -> Parts {
    let wide = |t: f32| {
        let finger = 0.19 + 0.03 * t;
        let hand = ((t - 1.75) / 0.35).clamp(0.0, 1.0);
        let sleeve = ((t - 3.25) / 0.10).clamp(0.0, 1.0);
        let round = (t / 0.19).clamp(0.0, 1.0);
        let tip = (1.0 - (1.0 - round).powi(2)).sqrt();
        finger * tip + 0.42 * hand * hand * (3.0 - 2.0 * hand) + 0.16 * sleeve
    };
    let mut shadow = Parts::new();
    shadow.sheet(1, 60, |u, v| {
        let t = v * 9.0 * (0.35 + 0.65 * v);
        // The folded fingers lie to one side of the one that points.
        let hand = ((t - 1.75) / 0.35).clamp(0.0, 1.0);
        let z = (u - 0.5) * 2.0 * (wide(t) + soft) + 0.24 * hand;
        (Vec3::new(t - soft, 0.0, z), [u, v])
    });
    shadow
}
