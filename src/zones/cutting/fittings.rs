//! What belongs to the slide and can be worked by hand: the valve on its pipe, the chain with its
//! padlock, the lifeguard's chair with the hook, and the key.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::Works;
use super::plan::WAY_OUT;
use super::tower::{self, HOOK, PADLOCK, VALVE};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};

const LEVEL: Quat = Quat::IDENTITY;

/// The pipe that feeds it, and the wheel of its valve.
pub fn pipe(works: &mut Works<'_>) -> NodeId {
    let mut pipe = Parts::new();
    let up = VALVE - Vec3::Z * 0.12;
    pipe.bent(
        &[
            Vec3::new(up.x, 0.0, up.z),
            Vec3::new(up.x, 2.0, up.z),
            up,
            up + Vec3::new(0.0, 0.75, 0.0),
            up + Vec3::new(-0.25, 1.15, 0.0),
            up + Vec3::new(-0.75, 1.15, 0.05),
            up + Vec3::new(-0.95, 0.95, 0.1),
        ],
        0.055,
        16,
    );
    for y in [-0.12, 0.12] {
        pipe.turned(
            &[(0.0, 0.0), (0.095, 0.0), (0.095, 0.03), (0.0, 0.03)],
            20,
            up + Vec3::Y * y,
            LEVEL,
        );
    }
    pipe.rod(up, VALVE + Vec3::Z * 0.02, 0.02, 10);
    works.trinket(pipe, works.m.white.with_color_hex(0x6fb0b4), "cutting-pipe");
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, tower::GRIP, 0.016);
    for k in 0..5 {
        let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
        wheel.rod(Vec3::ZERO, Vec3::new(s, c, 0.0) * tower::GRIP, 0.009, 8);
    }
    wheel.bead(0.028, Vec3::ZERO, LEVEL);
    // One of its spokes has a knob, by which one sees how far round it is.
    wheel.rod(
        Vec3::Y * tower::GRIP,
        Vec3::new(0.0, tower::GRIP, 0.075),
        0.013,
        10,
    );
    let red = works.m.white.with_color_hex(0xc8321e);
    works.mover(wheel, red, "cutting-valve", VALVE)
}

/// The chain across the mouth: each half with its end at the origin and hanging along X, and the
/// padlock on the left one.
pub fn chain(works: &mut Works<'_>) -> [NodeId; 2] {
    let steel = plain(0xc8c4ba, 0.28, 0.9);
    let mut eyes = Parts::new();
    let halves = [-1.0_f32, 1.0].map(|side| {
        let mut half = Parts::new();
        const LINKS: usize = 17;
        let far = tower::EYE.x;
        let at = |k: f32| {
            let u = k / LINKS as f32;
            Vec3::new(-side * far * u, -0.26 * (1.0 - (1.0 - u).powi(2)), 0.0)
        };
        for k in 0..LINKS {
            let (a, b) = (at(k as f32), at(k as f32 + 1.0));
            let along = (b - a).normalize_or(Vec3::X);
            let twist = if k % 2 == 0 { 0.4 } else { 0.4 + PI * 0.5 };
            let turn =
                Quat::from_axis_angle(along, twist) * Quat::from_rotation_arc(Vec3::X, along);
            let link: Vec<Vec3> = (0..=10)
                .map(|n| {
                    let (s, c) = (TAU * n as f32 / 10.0).sin_cos();
                    a.midpoint(b) + turn * Vec3::new(c * 0.039, s * 0.021, 0.0)
                })
                .collect();
            half.bent(&link, 0.0065, 6);
        }
        let end = Vec3::new(WAY_OUT.x + side * far, PADLOCK.y + tower::EYE.y, PADLOCK.z);
        if side < 0.0 {
            let lock = at(LINKS as f32) - Vec3::Y * 0.055;
            half.block(Vec3::new(0.085, 0.075, 0.032), 0.008, lock, LEVEL);
            half.bent(
                &[
                    lock + Vec3::new(-0.026, 0.03, 0.0),
                    lock + Vec3::new(-0.026, 0.07, 0.0),
                    lock + Vec3::new(0.0, 0.092, 0.0),
                    lock + Vec3::new(0.026, 0.07, 0.0),
                    lock + Vec3::new(0.026, 0.03, 0.0),
                ],
                0.007,
                8,
            );
        }
        // The eye it is fastened to (merged across both sides into one batch).
        eyes.ring(end, Vec3::X, 0.03, 0.008);
        eyes.rod(end, end - Vec3::Z * 0.3, 0.014, 8);
        works.mover(half, steel, "cutting-chain", end)
    });
    works.trinket(eyes, steel, "cutting-eye");
    halves
}

/// Where one looks at the ladder of the lifeguard's chair.
pub const LADDER: Vec3 = Vec3::new(5.05, 0.75, -2.80);

/// The lifeguard's chair, with the hook for the key.
pub fn chair(works: &mut Works<'_>) {
    let at = Vec3::new(4.95, 0.0, -3.15);
    let mut chair = Parts::new();
    let corner = |x: f32, z: f32, y: f32| {
        // The legs lean together, and end under the seat.
        let k = 1.0 - 0.32 * y / 1.7;
        at + Vec3::new(x * 0.40 * k, y, z * 0.40 * k)
    };
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let foot = corner(x, z, 0.0);
        chair.rod(foot, corner(x, z, 1.72), 0.032, 10);
        chair.turned(
            &[(0.0, 0.0), (0.048, 0.0), (0.046, 0.016), (0.034, 0.024), (0.0, 0.024)],
            10,
            foot,
            LEVEL,
        );
    }
    // Footrest slat across the front legs beneath the seat.
    chair.cuboid(
        Vec3::new(0.62, 0.028, 0.095),
        at + Vec3::new(0.0, 1.38, 0.36),
        LEVEL,
    );
    for k in 0..5 {
        let y = 0.28 + 0.29 * k as f32;
        let (left, right) = (corner(-1.0, 1.0, y), corner(1.0, 1.0, y));
        match k {
            // Its ladder is no way up: one rung has snapped, one hangs by one end, and one is gone.
            1 => {
                chair.rod(left, left.lerp(right, 0.30) - Vec3::Y * 0.05, 0.02, 8);
                chair.rod(right, right.lerp(left, 0.18) - Vec3::Y * 0.02, 0.02, 8);
            }
            2 => {
                let hangs = left + Vec3::new(0.10, -0.50, 0.03);
                chair.rod(left, hangs, 0.02, 8);
            }
            3 => {
                for (end, other) in [(left, right), (right, left)] {
                    chair.rod(end, end.lerp(other, 0.06), 0.02, 8);
                }
            }
            _ => {
                chair.rod(left, right, 0.02, 8);
            }
        }
        if k % 2 == 1 {
            for x in [-1.0, 1.0] {
                chair.rod(corner(x, -1.0, y), corner(x, 1.0, y), 0.018, 8);
            }
        }
    }
    chair.block(
        Vec3::new(0.62, 0.05, 0.56),
        0.015,
        at + Vec3::Y * 1.74,
        LEVEL,
    );
    chair.block(
        Vec3::new(0.62, 0.42, 0.04),
        0.015,
        at + Vec3::new(0.0, 2.10, -0.29),
        Quat::from_rotation_x(-0.16),
    );
    for x in [-0.31, 0.31] {
        chair.rod(
            at + Vec3::new(x, 1.75, 0.22),
            at + Vec3::new(x, 1.98, 0.22),
            0.016,
            8,
        );
        chair.rod(
            at + Vec3::new(x, 1.98, 0.25),
            at + Vec3::new(x, 1.98, -0.3),
            0.02,
            8,
        );
        chair.rod(
            at + Vec3::new(x * 0.95, 1.7, -0.27),
            at + Vec3::new(x * 0.95, 2.3, -0.35),
            0.018,
            8,
        );
    }
    works.trinket(chair, works.m.white, "cutting-chair");
    works.solid(at - Vec3::new(0.4, 0.0, 0.4), at + Vec3::new(0.4, 2.3, 0.4));
    let mut hook = Parts::new();
    let top = HOOK + Vec3::Y * 0.075;
    hook.bent(
        &[
            // From under the corner of the seat.
            Vec3::new(5.20, 1.72, -2.92),
            top + Vec3::new(-0.07, 0.10, -0.11),
            top + Vec3::new(0.0, 0.02, -0.035),
            top + Vec3::new(0.0, -0.012, 0.0),
            top + Vec3::new(0.0, 0.020, 0.032),
        ],
        0.009,
        8,
    );
    works.trinket(hook, works.m.brass, "cutting-hook");
}

/// The key of the chain: large, of brass, on a red cork float, as keys are at a pool.
pub fn key(scene: &mut Scene, brass: StandardMaterial, home: Pose3) -> Item {
    // Out in the sun it is as bright as it is new.
    let brass = brass
        .with_color_hex(0xffdc90)
        .with_metallic(0.45)
        .with_roughness(0.22)
        .with_emissive(0.16);
    let (key, float) = key_parts();
    let parts = vec![
        key.spawn(scene, brass, "cutting-key", home),
        float.spawn(scene, plain(0xd23a22, 0.6, 0.0), "cutting-key-float", home),
    ];
    Item {
        name: "key",
        parts,
        half: Vec3::new(0.07, 0.085, 0.03),
        home,
        mass: 0.12,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// Its brass and its float.
pub fn key_parts() -> (Parts, Parts) {
    let mut key = Parts::new();
    key.ring(Vec3::Y * 0.045, Vec3::Z, 0.032, 0.007)
        .rod(Vec3::Y * 0.014, Vec3::Y * -0.075, 0.0075, 12)
        .block(
            Vec3::new(0.034, 0.012, 0.008),
            0.002,
            Vec3::new(0.018, -0.066, 0.0),
            LEVEL,
        )
        .block(
            Vec3::new(0.026, 0.012, 0.008),
            0.002,
            Vec3::new(0.014, -0.046, 0.0),
            LEVEL,
        );
    let mut float = Parts::new();
    float
        .egg(
            Vec3::new(0.042, 0.072, 0.042),
            Vec3::new(-0.064, -0.034, 0.014),
            Quat::from_rotation_z(-0.4),
        )
        .bent(
            &[
                Vec3::new(0.0, 0.070, 0.0),
                Vec3::new(-0.03, 0.068, 0.010),
                Vec3::new(-0.036, 0.026, 0.012),
            ],
            0.0025,
            6,
        );
    (key, float)
}
