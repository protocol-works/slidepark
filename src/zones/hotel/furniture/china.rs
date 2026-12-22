//! What one drinks tea from.

use relic::prelude::*;

use super::{FLAT, v};
use crate::interact::kit::Parts;

/// A cup on its saucer.
pub fn cup(p: &mut Parts, at: Vec3) {
    p.turned(
        &[
            (0.001, 0.004),
            (0.05, 0.004),
            (0.072, 0.014),
            (0.07, 0.018),
            (0.03, 0.01),
            (0.001, 0.01),
        ],
        20,
        at,
        FLAT,
    )
    .turned(
        &[
            (0.02, 0.012),
            (0.024, 0.02),
            (0.038, 0.04),
            (0.043, 0.068),
            (0.040, 0.068),
            (0.034, 0.04),
            (0.001, 0.026),
        ],
        20,
        at,
        FLAT,
    )
    .ring(at + v(0.048, 0.045, 0.0), Vec3::Z, 0.016, 0.004);
}

/// A teapot, for six.
pub fn teapot(p: &mut Parts, at: Vec3) {
    let mut small = Parts::new();
    pot(&mut small, Vec3::ZERO);
    let large = Mat4::from_scale_rotation_translation(Vec3::splat(POT), FLAT, at);
    p.add(&small.mesh(), large);
}

/// How much larger it is than one for two.
pub const POT: f32 = 1.55;

fn pot(p: &mut Parts, at: Vec3) {
    p.turned(
        &[
            (0.045, 0.0),
            (0.05, 0.008),
            (0.085, 0.04),
            (0.092, 0.075),
            (0.075, 0.115),
            (0.04, 0.13),
            (0.045, 0.134),
            (0.02, 0.15),
            (0.008, 0.156),
            (0.014, 0.164),
            (0.015, 0.172),
            (0.010, 0.18),
            (0.001, 0.183),
        ],
        36,
        at,
        FLAT,
    )
    .bent(
        &[
            at + v(-0.075, 0.05, 0.0),
            at + v(-0.125, 0.07, 0.0),
            at + v(-0.15, 0.125, 0.0),
        ],
        0.015,
        12,
    )
    .bent(
        &[
            at + v(0.08, 0.10, 0.0),
            at + v(0.14, 0.11, 0.0),
            at + v(0.14, 0.05, 0.0),
            at + v(0.085, 0.04, 0.0),
        ],
        0.008,
        8,
    );
}
