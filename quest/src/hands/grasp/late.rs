//! Bespoke right-hand [`GraspPose`] definitions for what is loose on the fourth lap: the lost property
//! of the tram depot, the photo booth's strip, the balls of the Other Yous, and what is carried at the
//! terminus, in the Deep Sky and in the cutting. Conventions as in [`super::under`]: `-Z` is where the
//! fingers point, `-Y` the hollow of the palm and `-X` up.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use relic::prelude::*;

use super::film::{closed, held};
use super::under::grasp_pose_under;
use super::{GraspPose, align_axes};

/// The middle of the tunnel that the curled fingers make.
const TUNNEL: Vec3 = Vec3::new(-0.004, -0.0335, -0.041);

/// Look up a bespoke right-hand [`GraspPose`] for a thing of the fourth lap.
pub(super) fn grasp_pose_late(item_name: &str) -> Option<GraspPose> {
    let upright = Quat::from_rotation_z(FRAC_PI_2);
    // A leaf in its XY plane, upright, with its face to whoever holds it.
    let shown = align_axes(Vec3::Y, Vec3::new(-0.98, 0.0, 0.20));
    // Puts `at`, a place on the thing, into the tunnel.
    let around = |at: Vec3, rot: Quat| TUNNEL - rot * at;
    Some(match item_name {
        // A steel band 12 mm wide: by its shoulder, right above the near pad, with the other pad ahead.
        "headphones" => {
            let rot = Quat::from_rotation_y(0.14) * align_axes(Vec3::NEG_Z, Vec3::NEG_X);
            held(
                around(Vec3::new(-0.076, 0.036, 0.0), rot),
                rot,
                0.10,
                closed(0.66, 1.02, 0.76),
            )
        }
        // By one arm, with the lenses above the fist and the other arm before the knuckles.
        "sunglasses" => {
            let rot = align_axes(Vec3::NEG_Z, Vec3::Y);
            held(
                around(Vec3::new(-0.071, 0.006, 0.064), rot),
                rot,
                0.10,
                closed(0.68, 1.06, 0.80),
            )
        }
        // The palm on the red band, below the wide top, and the peak ahead.
        "cap" => held(
            Vec3::new(-0.010, -0.118, -0.048),
            upright,
            -0.10,
            closed(0.38, 0.38, 0.46),
        ),
        // 0.08 by 0.32 m: by its lower end, with the pictures to whoever holds it.
        "strip of photos" => held(
            Vec3::new(-0.110, -0.052, -0.052),
            shown,
            0.10,
            closed(0.54, 0.86, 0.64),
        ),
        "ball" => grasp_pose_under("beach ball")?,
        // 0.64 by 0.20 m: by its right end, so that it can be read, and hung up.
        "tram board" => held(
            Vec3::new(-0.010, -0.330, -0.052),
            shown,
            0.10,
            closed(0.50, 0.78, 0.60),
        ),
        // A slab of 0.56 by 1.30 m and 0.13 m thick: flat against the palm, hanging beside the leg.
        "step" => held(
            Vec3::new(0.225, -0.081, -0.120),
            Quat::IDENTITY,
            -0.10,
            closed(0.32, 0.34, 0.42),
        ),
        // By the clay, right under the rim.
        "plant" => held(
            Vec3::new(0.004, -0.119, -0.048),
            upright,
            0.14,
            closed(0.34, 0.36, 0.44),
        ),
        // By the lowest of its points, with the light above the fist, and turned so that none of the
        // others goes into the wrist.
        "star" => {
            let rot = upright * Quat::from_rotation_y(FRAC_PI_4);
            held(
                around(Vec3::Y * -0.195, rot),
                rot,
                0.10,
                closed(0.60, 0.98, 0.72),
            )
        }
        // By the pole, above the crook. It is built around the place where the hand goes.
        "parasol" => held(TUNNEL, upright, 0.10, closed(0.66, 1.04, 0.78)),
        // By its float, which lies askew, with the key before the knuckles.
        "key" => {
            let rot = align_axes(Vec3::NEG_Z, Vec3::NEG_X) * Quat::from_rotation_z(0.4);
            held(
                Vec3::new(-0.004, -0.058, -0.046) - rot * Vec3::new(-0.064, -0.034, 0.014),
                rot,
                0.10,
                closed(0.50, 0.58, 0.58),
            )
        }
        _ => return None,
    })
}
