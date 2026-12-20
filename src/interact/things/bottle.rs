//! The bottles somebody left about the park.

use relic::prelude::*;

use super::{Parts, item, plain, unshadowed};
use crate::interact::spec::{Item, Nature, Pose3};

/// The outline of a bottle of pop, axis to axis: `(radius, height)` from its middle.
const OUTLINE: [(f32, f32); 13] = [
    (0.0, -0.118),
    (0.026, -0.12),
    (0.0335, -0.116),
    (0.035, -0.108),
    (0.035, 0.02),
    (0.031, 0.042),
    (0.018, 0.066),
    (0.0135, 0.08),
    (0.013, 0.108),
    (0.0155, 0.11),
    (0.0155, 0.12),
    (0.0115, 0.12),
    (0.0, 0.1195),
];

/// A green glass bottle with its label and its crown cap still on.
pub fn bottle(scene: &mut Scene, home: Pose3) -> Item {
    let mut glass = Parts::new();
    glass.turned(&OUTLINE, 28, Vec3::ZERO, Quat::IDENTITY);
    let material = plain(0xffffff, 0.05, 0.0)
        .with_transmission(0.94, 1.5)
        .with_thickness(0.05)
        .with_attenuation(0x5fa862, 0.04)
        .with_clearcoat(1.0, 0.03);

    // Printed paper and painted tin, faded alike: one part does for both.
    let mut printed = Parts::new();
    printed
        .turned(
            &[
                (0.035, -0.07),
                (0.0354, -0.0695),
                (0.0354, -0.0085),
                (0.035, -0.008),
            ],
            28,
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0158, 0.1085),
                (0.0172, 0.109),
                (0.0166, 0.1195),
                (0.0145, 0.1225),
                (0.0, 0.1235),
            ],
            21,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    let paint = plain(0xd8a24a, 0.55, 0.0);

    // Clear glass throws next to no shadow.
    let parts = [
        glass.spawn(scene, material, "bottle", home),
        printed.spawn(scene, paint, "bottle-label", home),
    ];
    item(
        "bottle",
        parts.map(|part| unshadowed(scene, part)).to_vec(),
        Vec3::new(0.035, 0.12, 0.035),
        home,
        0.4,
        Nature::PLAIN.with_bounce(0.18).with_density(0.5),
    )
}
