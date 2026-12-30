//! What stands and hangs about in the loft: the handwheel that rocks the table, the lamp with its
//! cord, the hook over the model, and the rack of balls.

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
    let iron = paints.stuff.metal(0x5d5a54, 0.38);
    let brass = paints.stuff.metal(0xcfa04a, 0.20);
    let turn = Quat::from_rotation_x(LEAN);
    let axle = turn * Vec3::Z;
    let foot = WHEEL_AT.with_y(0.0) - Vec3::Z * 0.06;
    let mut stand = Parts::new();
    stand.turned(
        &[
            (0.001, 0.0),
            (0.145, 0.0),
            (0.145, 0.018),
            (0.125, 0.024),
            (0.062, 0.055),
            (0.042, 0.12),
            (0.048, 0.135),
            (0.036, 0.15),
            (0.032, 0.78),
            (0.046, 0.80),
            (0.038, 0.82),
            (0.048, 0.87),
            (0.054, 0.95),
        ],
        28,
        foot,
        LEVEL,
    );
    // Floor-bolt heads around the cast-iron base flange.
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let bolt = foot + Vec3::new(a.cos() * 0.112, 0.022, a.sin() * 0.112);
        stand.rod(bolt - Vec3::Y * 0.006, bolt + Vec3::Y * 0.008, 0.009, 6);
    }
    let gear = WHEEL_AT - axle * 0.10;
    stand.block(Vec3::new(0.128, 0.148, 0.126), 0.018, gear, turn);
    // Side inspection plate and corner bolts on the gearbox.
    for side in [-1.0, 1.0] {
        stand.block(
            Vec3::new(0.010, 0.10, 0.09),
            0.003,
            gear + Vec3::X * (side * 0.065),
            turn,
        );
    }
    stand.rod(gear, WHEEL_AT, 0.015, 14);
    stand.ring(WHEEL_AT - axle * 0.035, axle, 0.026, 0.006);
    // The rod that hauls the table up and down.
    let crank = Vec3::new(1.12, 0.62, 0.80);
    stand.rod(gear - Vec3::Y * 0.05, crank, 0.011, 10);
    stand.block(Vec3::new(0.054, 0.074, 0.104), 0.008, crank, LEVEL);
    stand.spawn(scene, iron, "helm", HERE);
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, WHEEL_R, 0.0125);
    for k in 0..5 {
        let out = Quat::from_rotation_z(k as f32 / 5.0 * TAU) * Vec3::Y;
        wheel.cone(Vec3::ZERO, out * WHEEL_R, 0.012, 0.0075, 10);
        wheel.ring(out * 0.042, out, 0.013, 0.0035);
    }
    wheel.egg(Vec3::new(0.028, 0.028, 0.022), Vec3::ZERO, LEVEL);
    // Central brass hub cap nut.
    wheel.rod(Vec3::Z * 0.014, Vec3::Z * 0.030, 0.014, 6);
    let grip = Vec3::new(0.0, WHEEL_R, 0.0);
    wheel.rod(grip, grip + Vec3::Z * 0.060, 0.0065, 8);
    wheel.egg(
        Vec3::new(0.0135, 0.0135, 0.028),
        grip + Vec3::Z * 0.046,
        LEVEL,
    );
    wheel.ring(grip + Vec3::Z * 0.018, Vec3::Z, 0.011, 0.003);
    wheel.spawn(scene, brass, "handwheel", Pose3::new(WHEEL_AT, turn))
}

/// The lamp, modelled about where its flex hangs from: flex, shade and bulb.
pub fn lamp(long: f32) -> [Parts; 3] {
    let mut iron = Parts::new();
    // Ceiling rose at the top of the flex.
    iron.turned(
        &[(0.042, 0.0), (0.042, -0.014), (0.026, -0.024), (0.012, -0.030)],
        18,
        Vec3::ZERO,
        LEVEL,
    );
    iron.rod(Vec3::ZERO, Vec3::NEG_Y * (long - 0.2), 0.0055, 6);
    // Stepped ventilated gallery neck and porcelain socket collar.
    iron.turned(
        &[
            (0.014, 0.085),
            (0.022, 0.075),
            (0.022, 0.058),
            (0.032, 0.048),
            (0.036, 0.010),
            (0.034, -0.005),
            (0.024, -0.022),
        ],
        20,
        Vec3::NEG_Y * (long - 0.2),
        LEVEL,
    );
    let mut shade = Parts::new();
    let rim = -long;
    // Vitreous-enamel workshop shade with rolled bead lip.
    shade.turned(
        &[
            (0.204, rim - 0.004),
            (0.214, rim - 0.002),
            (0.218, rim + 0.004),
            (0.210, rim + 0.010),
            (0.162, rim + 0.074),
            (0.074, rim + 0.136),
            (0.046, rim + 0.192),
            (0.030, rim + 0.204),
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
    // It hangs slack: straight down over the acorn, then across to the shade.
    let to = LAMP - CORD + Vec3::new(0.0, 0.12, 0.0);
    let slack: Vec<Vec3> = (0..=16)
        .map(|i| {
            let k = i as f32 / 16.0;
            let across = k * k * (0.45 + 0.55 * k);
            Vec3::new(to.x * across, to.y * k, to.z * across)
        })
        .collect();
    cord.bent(&slack, 0.0034, 7);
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
