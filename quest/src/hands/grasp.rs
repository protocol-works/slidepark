//! Per-item VR grasp poses: exact in-hand object placement, glove wrist turn/offset, and
//! 5-finger curl targets for every graspable object across all 4 Slidepark zones plus the
//! chest-holstered vintage flashlight.
//!
//! All poses are authored in **right-hand glove space** (`-Z` = fingers forward, `+Y` = back of
//! hand, `-Y` = palm hollow, `-X` = thumb side / world-up at natural Touch grip orientation)
//! and mirrored symmetrically for the left hand via [`GraspPose::for_hand`].

mod under;

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;
use relic_xr::XrHand;

/// Target curl values for the 5 articulated glove fingers when grasping an object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FingerPose {
    /// Thumb curl (`0.0` relaxed .. `1.0` closed).
    pub thumb: f32,
    /// Index finger curl.
    pub index: f32,
    /// Middle finger curl.
    pub middle: f32,
    /// Ring finger curl.
    pub ring: f32,
    /// Pinky finger curl.
    pub pinky: f32,
    /// Extra thumb opposition across the palm (`0.0` .. `1.0`).
    pub thumb_oppose: f32,
}

impl FingerPose {
    /// Linearly interpolates between two finger poses.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        Self {
            thumb: mix(self.thumb, other.thumb),
            index: mix(self.index, other.index),
            middle: mix(self.middle, other.middle),
            ring: mix(self.ring, other.ring),
            pinky: mix(self.pinky, other.pinky),
            thumb_oppose: mix(self.thumb_oppose, other.thumb_oppose),
        }
    }
}

/// Complete authored grasp definition for one object type in glove-local space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraspPose {
    /// Object centre offset in glove-local space (`-Y` is inside the curled palm hollow).
    pub item_pos: Vec3,
    /// Object orientation in glove-local space.
    pub item_rot: Quat,
    /// Subtle visual wrist translation offset applied to the glove when holding this object.
    pub hand_offset_pos: Vec3,
    /// Subtle visual wrist rotation applied to the glove when holding this object.
    pub hand_offset_rot: Quat,
    /// Target 5-finger curl pose wrapping this object.
    pub fingers: FingerPose,
}

impl GraspPose {
    /// Mirrors a right-hand authored [`GraspPose`] into `hand`'s local glove space.
    ///
    /// Mirroring across the `YZ` plane (`x -> -x`) negates `pos.x` and quaternion `(qy, qz)`,
    /// preserving pitch (`X`) while mirroring yaw (`Y`) and roll (`Z`) symmetrically.
    pub fn for_hand(self, hand: XrHand) -> Self {
        match hand {
            XrHand::Right => self,
            XrHand::Left => Self {
                item_pos: Vec3::new(-self.item_pos.x, self.item_pos.y, self.item_pos.z),
                item_rot: mirror_quat_x(self.item_rot),
                hand_offset_pos: Vec3::new(
                    -self.hand_offset_pos.x,
                    self.hand_offset_pos.y,
                    self.hand_offset_pos.z,
                ),
                hand_offset_rot: mirror_quat_x(self.hand_offset_rot),
                fingers: self.fingers,
            },
        }
    }
}

/// Mirrors a quaternion across the `YZ` plane (`x -> -x`).
fn mirror_quat_x(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, -q.y, -q.z, q.w).normalize()
}

/// Smooth cubic ease-out (`0..=1 -> 0..=1`) for object float-in and glove catch animation.
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// Smoothly blended visual glove offset & finger target returned to the glove renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandVisualBlend {
    /// Blended local translation offset of the glove relative to raw `grip_pose`.
    pub hand_offset_pos: Vec3,
    /// Blended local rotation offset of the glove relative to raw `grip_pose`.
    pub hand_offset_rot: Quat,
    /// Blended target finger pose and its blend weight (`0.0` = live analog, `1.0` = full grasp).
    pub fingers: Option<(FingerPose, f32)>,
}

/// Returns the right-hand authored [`GraspPose`] for the chest-holstered vintage flashlight.
pub fn flashlight_grasp_pose() -> GraspPose {
    GraspPose {
        // Knurled brass barrel (torch local z ≈ +0.048) seated inside curled palm hollow;
        // flared brass bezel extends cleanly past the index knuckle.
        item_pos: Vec3::new(0.0, -0.028, -0.056),
        // Roll torch +Y (sliding brass thumb switch) toward -X (right thumb side).
        item_rot: Quat::from_rotation_z(FRAC_PI_2),
        hand_offset_pos: Vec3::ZERO,
        hand_offset_rot: Quat::from_rotation_x(0.06),
        fingers: FingerPose {
            thumb: 0.58,
            index: 0.34,
            middle: 1.06,
            ring: 1.12,
            pinky: 1.18,
            thumb_oppose: 0.72,
        },
    }
}

/// Returns the bespoke right-hand [`GraspPose`] for any graspable item in Slidepark, matched by
/// `item_name` (from `Item::name`), with a sensible palm-centered fallback for unknown items.
pub fn grasp_pose_for(item_name: &str) -> GraspPose {
    match item_name {
        // Observatory: cast-iron red handwheel (ring in XY, r=0.15 m, spindle hole along Z).
        // Rim held upright/forward so you can slot it straight onto the valve spindle.
        "handwheel" => GraspPose {
            item_pos: Vec3::new(-0.135, -0.028, -0.022),
            item_rot: Quat::IDENTITY,
            hand_offset_pos: Vec3::new(0.0, 0.0, -0.008),
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.68,
                index: 0.94,
                middle: 0.98,
                ring: 0.98,
                pinky: 0.94,
                thumb_oppose: 0.75,
            },
        },
        // Observatory: star atlas book (0.20 X × 0.06 Y × 0.27 Z).
        // Held by the spine/side edge with thumb resting on the front cover.
        "star atlas" => GraspPose {
            item_pos: Vec3::new(-0.078, -0.036, -0.035),
            item_rot: Quat::from_rotation_z(0.32),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.22),
            fingers: FingerPose {
                thumb: 0.40,
                index: 0.70,
                middle: 0.74,
                ring: 0.76,
                pinky: 0.74,
                thumb_oppose: 0.55,
            },
        },
        // Observatory: tin mug (cylinder along Y, handle at +X = 0.06 m).
        // Held upright with mug +Y mapped to hand -X (world up) and handle inside curled fingers.
        "tin mug" => GraspPose {
            item_pos: Vec3::new(0.0, -0.056, -0.018),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(PI)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.14),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.98,
                middle: 1.00,
                ring: 0.90,
                pinky: 0.80,
                thumb_oppose: 0.62,
            },
        },
        // Greenhouse: timber flume section (~0.51 m along X, 0.11 m Y, 0.28 m Z).
        // Cradled lengthwise pointing forward (-Z) with open trough facing up (-X).
        "flume section" => GraspPose {
            item_pos: Vec3::new(0.02, -0.068, -0.035),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::new(0.0, -0.008, 0.0),
            hand_offset_rot: Quat::from_rotation_z(-0.28),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.66,
                middle: 0.68,
                ring: 0.70,
                pinky: 0.68,
                thumb_oppose: 0.55,
            },
        },
        // Greenhouse: clay flowerpot (vertical cone along Y, r=0.08..0.11 m).
        // Wide curved wrap grip upright.
        "flowerpot" => GraspPose {
            item_pos: Vec3::new(0.0, -0.095, -0.022),
            item_rot: Quat::from_rotation_z(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.54,
                middle: 0.56,
                ring: 0.58,
                pinky: 0.56,
                thumb_oppose: 0.48,
            },
        },
        // Cinema: metal film reel can (disc in XZ, r=0.19 m, thickness ±0.03 m along Y).
        // Rim pinch angled gently flat so the label is visible and it drops cleanly onto the hoist.
        "film reel" => GraspPose {
            item_pos: Vec3::new(-0.125, -0.042, -0.035),
            item_rot: Quat::from_rotation_z(0.55),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.78,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.78,
                thumb_oppose: 0.60,
            },
        },
        // Cinema: cardboard popcorn tub (vertical cone along Y, r=0.055..0.075 m).
        "popcorn tub" => GraspPose {
            item_pos: Vec3::new(0.0, -0.072, -0.020),
            item_rot: Quat::from_rotation_z(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.64,
                middle: 0.66,
                ring: 0.68,
                pinky: 0.66,
                thumb_oppose: 0.54,
            },
        },
        // Tram depot: porcelain main fuse (0.34 m along X, r=0.045..0.05 m).
        // Tight cylinder wrap pointing forward (-Z) for easy slotting into the switchboard clips.
        "fuse" => GraspPose {
            item_pos: Vec3::new(0.0, -0.052, -0.018),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.62,
                index: 0.80,
                middle: 0.84,
                ring: 0.84,
                pinky: 0.82,
                thumb_oppose: 0.68,
            },
        },
        // Tram depot: tin oil can (vertical cone along Y, spout toward +X/+Y, handle at -X).
        // Upright with spout aiming forward (-Z).
        "oil can" => GraspPose {
            item_pos: Vec3::new(0.0, -0.068, -0.020),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.12),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.82,
                middle: 0.78,
                ring: 0.76,
                pinky: 0.74,
                thumb_oppose: 0.60,
            },
        },
        "flashlight" => flashlight_grasp_pose(),
        other => under::grasp_pose_under(other).unwrap_or_else(fallback_grasp_pose),
    }
}

fn fallback_grasp_pose() -> GraspPose {
    GraspPose {
        item_pos: Vec3::new(0.0, -0.036, -0.022),
        item_rot: Quat::IDENTITY,
        hand_offset_pos: Vec3::ZERO,
        hand_offset_rot: Quat::IDENTITY,
        fingers: FingerPose {
            thumb: 0.62,
            index: 0.85,
            middle: 0.92,
            ring: 0.94,
            pinky: 0.94,
            thumb_oppose: 0.65,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ITEMS: &[&str] = &[
        "handwheel",
        "star atlas",
        "tin mug",
        "flume section",
        "flowerpot",
        "film reel",
        "popcorn tub",
        "fuse",
        "oil can",
        "flashlight",
        "beach ball",
        "rubber ring",
        "lifebuoy",
        "rubber duck",
        "bucket",
        "kickboard",
        "chair",
        "bottle",
        "foam mat",
        "mop bucket",
        "length of pipe",
        "paint tin",
        "hammer",
        "trowel",
        "plane",
        "brush",
        "level",
        "hard hat",
        "foam block",
        "offcut",
        "cone",
        "iron weight",
        "brick",
        "diving brick",
        "net floats",
        "decoy",
        "coil of rope",
        "lantern",
        "pull buoy",
        "torpedo buoy",
        "flipper",
        "dive ring",
        "dive stick",
        "water polo ball",
        "playball",
        "wheel of the sluice",
    ];

    #[test]
    fn every_park_item_has_a_bespoke_grasp_pose() {
        let fallback = fallback_grasp_pose();
        for &name in ALL_ITEMS {
            let pose = grasp_pose_for(name);
            assert_ne!(pose, fallback, "item '{name}' fell back to generic grasp");
            assert!(pose.item_rot.is_normalized(), "item '{name}' rot not normalized");
            assert!(
                pose.hand_offset_rot.is_normalized(),
                "item '{name}' hand_offset_rot not normalized"
            );
        }

        let root_assets = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
        for zone_idx in 0..slidepark::zones::ZONES.len() {
            let world = slidepark::world::World::load(&slidepark::world::LoadOptions {
                quality: slidepark::bake::BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-grasp-test"),
                only_zone: Some(zone_idx),
                max_texels: Some(64 * 64),
                files: slidepark::files::Files::disk(&root_assets),
                ..Default::default()
            })
            .expect("zone builds");
            for loaded in world.zones.iter().flatten() {
                for item in &loaded.zone.gameplay.items {
                    let pose = grasp_pose_for(item.name);
                    assert_ne!(
                        pose, fallback,
                        "zone '{}' item '{}' fell back to generic grasp",
                        loaded.name, item.name
                    );
                }
            }
        }
    }

    #[test]
    fn left_right_mirroring_is_symmetric_and_normalized() {
        for &name in ALL_ITEMS {
            let r = grasp_pose_for(name).for_hand(XrHand::Right);
            let l = grasp_pose_for(name).for_hand(XrHand::Left);
            assert!((r.item_pos.x + l.item_pos.x).abs() < 1e-6);
            assert!((r.item_pos.y - l.item_pos.y).abs() < 1e-6);
            assert!((r.item_pos.z - l.item_pos.z).abs() < 1e-6);
            assert!(l.item_rot.is_normalized() && l.hand_offset_rot.is_normalized());
            // Mirroring twice returns the original right-hand pose.
            let back = l.for_hand(XrHand::Left);
            assert!((back.item_pos - r.item_pos).length() < 1e-6);
            assert!(back.item_rot.dot(r.item_rot).abs() > 1.0 - 1e-6);
        }
    }

    #[test]
    fn ease_out_cubic_starts_at_zero_and_converges_to_one() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert!(ease_out_cubic(0.5) > 0.8);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_out_cubic(1.5), 1.0);
    }
}
