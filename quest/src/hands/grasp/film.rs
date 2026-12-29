//! Bespoke right-hand [`GraspPose`] definitions for what is loose in the film of 1936: the picture
//! house, the pier, the hotel and the miniature. Conventions as in [`super::under`]: `-Z` is where the
//! fingers point, `-Y` the hollow of the palm and `-X` up, for a hand held as one holds a controller.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::under::grasp_pose_under;
use super::{FingerPose, GraspPose, align_axes};

/// Fingers curled evenly by `curl` from the index to the little finger, a little more each.
pub(super) fn closed(thumb: f32, curl: f32, thumb_oppose: f32) -> FingerPose {
    FingerPose {
        thumb,
        index: curl,
        middle: curl + 0.03,
        ring: curl + 0.06,
        pinky: curl + 0.08,
        thumb_oppose,
    }
}

/// `item_pos` and `item_rot` with a hand that turns by `wrist` radians about its fingers.
pub(super) fn held(item_pos: Vec3, item_rot: Quat, wrist: f32, fingers: FingerPose) -> GraspPose {
    GraspPose {
        item_pos,
        item_rot: item_rot.normalize(),
        hand_offset_pos: Vec3::ZERO,
        hand_offset_rot: Quat::from_rotation_z(wrist),
        fingers,
    }
}

/// Look up a bespoke right-hand [`GraspPose`] for a thing of the film.
pub(super) fn grasp_pose_film(item_name: &str) -> Option<GraspPose> {
    let upright = Quat::from_rotation_z(FRAC_PI_2);
    // A leaf in its XY plane, upright, with its face to whoever holds it.
    let shown = align_axes(Vec3::Y, Vec3::new(-0.98, 0.0, 0.20));
    Some(match item_name {
        // A leaf of 0.21 by 0.29 m by its right edge, to be read.
        "programme" => held(
            Vec3::new(-0.055, -0.115, -0.052),
            shown,
            0.10,
            closed(0.52, 0.80, 0.62),
        ),
        // 0.23 by 0.30 m and 3 cm thick, by its frame.
        "small door" => held(
            Vec3::new(-0.050, -0.128, -0.056),
            shown,
            0.10,
            closed(0.46, 0.64, 0.56),
        ),
        // By the stalks, below the ribbon.
        "bouquet" => held(
            Vec3::new(-0.105, -0.036, -0.062),
            Quat::from_rotation_y(-0.18) * upright,
            0.12,
            closed(0.58, 0.88, 0.68),
        ),
        // Two leaves of plywood, 0.42 m from head to tail: flat in the palm with its head ahead.
        "plywood fish" => held(
            Vec3::new(-0.012, -0.030, -0.075),
            align_axes(Vec3::Y, Vec3::NEG_X),
            0.0,
            closed(0.44, 0.52, 0.50),
        ),
        // As big as the beach ball, and held like one.
        "moon" => grasp_pose_under("beach ball")?,
        // It weighs nothing, so one hand is enough, at the edge that is nearest.
        "grand piano" => held(
            Vec3::new(0.06, -0.50, -0.80),
            upright,
            0.0,
            closed(0.34, 0.36, 0.42),
        ),
        "coconut" => held(
            Vec3::new(-0.008, -0.102, -0.048),
            upright,
            -0.12,
            closed(0.36, 0.38, 0.46),
        ),
        "fire bucket" => grasp_pose_under("bucket")?,
        // Two wheels of 0.56 m and 0.10 m thick: by the rim, hanging beside the leg.
        "cartwheel" | "reel" => held(
            Vec3::new(0.225, -0.068, -0.050),
            Quat::from_rotation_z(-0.06) * Quat::from_rotation_x(-FRAC_PI_2),
            -0.12,
            closed(0.40, 0.44, 0.48),
        ),
        "can of colour" | "empty can" => grasp_pose_under("paint tin")?,
        // By the belly, with the spout ahead.
        "jug" => held(
            Vec3::new(-0.020, -0.094, -0.048),
            upright * Quat::from_rotation_y(PI),
            0.12,
            closed(0.38, 0.42, 0.48),
        ),
        "snow globe" => held(
            Vec3::new(-0.030, -0.078, -0.048),
            upright,
            0.06,
            closed(0.42, 0.46, 0.50),
        ),
        _ => return None,
    })
}
