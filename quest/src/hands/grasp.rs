//! Per-item VR grasp poses: exact in-hand object placement, glove wrist turn/offset, and
//! 5-finger curl targets for every graspable object across all 4 Slidepark zones plus the
//! chest-holstered vintage flashlight.
//!
//! All poses are authored in **right-hand glove space** (`-Z` = fingers forward, `+Y` = back of
//! hand, `-Y` = palm hollow, `-X` = thumb side / world-up at natural Touch grip orientation)
//! and mirrored symmetrically for the left hand via [`GraspPose::for_hand`].

mod under;

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::interact::spec::Pose3;

use crate::visuals::gloved_hand::{GRIP_PALM_OFFSET, grip_to_hand_rotation};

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

    /// Computes the world-space pose of an object seated in `hand`'s gloved palm at blend `k`
    /// (`0.0..=1.0`, `1.0` = fully seated in [`Self`]).
    pub fn item_world_pose(self, hand: XrHand, grip: Pose3, k: f32) -> Pose3 {
        let side = match hand {
            XrHand::Left => -1.0_f32,
            XrHand::Right => 1.0_f32,
        };
        let hand_offset_rot = Quat::IDENTITY.slerp(self.hand_offset_rot, k);
        let hand_rot = (grip.rotation * grip_to_hand_rotation(side) * hand_offset_rot).normalize();
        let hand_pos = grip.position + hand_rot * (GRIP_PALM_OFFSET + self.hand_offset_pos * k);
        Pose3::new(
            hand_pos + hand_rot * self.item_pos,
            (hand_rot * self.item_rot).normalize(),
        )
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
    /// Optional world-space override locking the rendered glove directly onto an attached valve
    /// wheel rim or hinged lever handle.
    pub world_pose: Option<Pose3>,
    /// Blended local translation offset of the glove relative to raw `grip_pose`.
    pub hand_offset_pos: Vec3,
    /// Blended local rotation offset of the glove relative to raw `grip_pose`.
    pub hand_offset_rot: Quat,
    /// Blended target finger pose and its blend weight (`0.0` = live analog, `1.0` = full grasp).
    pub fingers: Option<(FingerPose, f32)>,
}

/// Returns the right-hand authored [`GraspPose`] for the chest-holstered vintage flashlight.
///
/// Uses an anatomical sabre / pointer torch grip:
/// - The cylindrical barrel (`r = 0.0215 m`) runs diagonally through the curled 4-finger tunnel
///   from the thumb-index opening (`-X, -Z`) out the pinky/hypothenar side (`+X, +Z`), completely
///   clear of the leather wrist cuff, with all four fingers wrapped evenly around the barrel.
/// - Combined with `-27°` ulnar wrist point (`hand_offset_rot`), the torch beam (`-Z`) shines
///   straight ahead along the controller's natural forward pointing axis without wrist strain.
/// - The brass sliding switch (`torch +Y`, `z = -0.006`) rolls directly under the opposing thumb
///   pad symmetrically in both right and left hands (`for_hand`).
pub fn flashlight_grasp_pose() -> GraspPose {
    let beam_dir = Vec3::new(-0.72, 0.08, -0.689).normalize();
    let torch_z = -beam_dir;
    let switch_up = Vec3::new(-0.32, 0.93, 0.16);
    let torch_x = switch_up.cross(torch_z).normalize();
    let torch_y = torch_z.cross(torch_x).normalize();
    let item_rot = Quat::from_mat3(&relic::glam::Mat3::from_cols(torch_x, torch_y, torch_z))
        .normalize();
    // Seat the knurled brass / rear-enamel grip station (`torch z = +0.008`) inside the curled
    // 4-finger tunnel (`y = -0.0335, z = -0.041`), placing the brass slide switch (`z = -0.006`)
    // dead-center beneath the opposing thumb pad and the diamond-knurled barrel across middle..pinky.
    let tunnel = Vec3::new(-0.004, -0.0335, -0.041);
    GraspPose {
        item_pos: tunnel - torch_z * 0.008,
        item_rot,
        hand_offset_pos: Vec3::ZERO,
        hand_offset_rot: Quat::from_rotation_y(-0.54),
        fingers: FingerPose {
            thumb: 0.50,
            index: 0.94,
            middle: 1.00,
            ring: 1.04,
            pinky: 1.08,
            thumb_oppose: 0.72,
        },
    }
}

/// Returns the bespoke right-hand [`GraspPose`] for any graspable item in Slidepark, matched by
/// `item_name` (from `Item::name`), with a sensible palm-centered fallback for unknown items.
pub fn grasp_pose_for(item_name: &str) -> GraspPose {
    match item_name {
        // Observatory: cast-iron red handwheel (ring in XY, r=0.15 m, spindle hole along Z).
        // Rim seated squarely inside the curled finger tunnel (`z = -0.048`) upright above the fist.
        "handwheel" => GraspPose {
            item_pos: Vec3::new(-0.148, -0.031, -0.048),
            item_rot: Quat::IDENTITY,
            hand_offset_pos: Vec3::new(0.0, 0.0, -0.008),
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.92,
                middle: 0.96,
                ring: 0.98,
                pinky: 0.96,
                thumb_oppose: 0.74,
            },
        },
        // Observatory: star atlas book (0.20 X × 0.06 Y × 0.27 Z).
        // Pinched cleanly across its 6 cm spine thickness (`Y` along glove `Y`) extending forward.
        "star atlas" => GraspPose {
            item_pos: Vec3::new(-0.072, -0.040, -0.125),
            item_rot: Quat::from_rotation_x(0.08),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.40,
                index: 0.44,
                middle: 0.46,
                ring: 0.48,
                pinky: 0.46,
                thumb_oppose: 0.48,
            },
        },
        // Observatory: tin mug (cylinder along Y, r = 0.045 m, D-handle at +X = 0.06..0.09 m).
        // Cylindrical palm-and-finger wrap flush against the tin body (`y = -0.060`) with the
        // D-handle protruding forward (`-Z`) past the thumb/index web and zero air gap.
        "tin mug" => GraspPose {
            item_pos: Vec3::new(0.008, -0.060, -0.045),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.54,
                middle: 0.58,
                ring: 0.60,
                pinky: 0.58,
                thumb_oppose: 0.54,
            },
        },
        // Greenhouse: timber flume section (~0.51 m along X, 0.11 m Y, 0.28 m Z).
        // Gripped firmly on the right side board (`+Z = +0.13 m`) upright and extending forward.
        "flume section" => GraspPose {
            item_pos: Vec3::new(0.035, -0.165, -0.180),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::new(0.0, -0.006, 0.0),
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.46,
                index: 0.66,
                middle: 0.68,
                ring: 0.70,
                pinky: 0.68,
                thumb_oppose: 0.54,
            },
        },
        // Greenhouse: clay flowerpot (vertical cone along Y, r=0.086..0.12 m).
        // Tangential wide curved wrap against the outer terracotta wall.
        "flowerpot" => GraspPose {
            item_pos: Vec3::new(0.010, -0.126, -0.048),
            item_rot: Quat::from_rotation_z(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.32,
                index: 0.36,
                middle: 0.38,
                ring: 0.40,
                pinky: 0.38,
                thumb_oppose: 0.42,
            },
        },
        // Cinema: 35mm metal film reel (disc in XZ, r=0.19 m, flange thickness ±0.021 m along Y).
        // Flat-pad rim pinch between opposing thumb and relaxed finger pads (`curl = 0.34..0.38`)
        // so zero fingers pierce the solid aluminum flange.
        "film reel" => GraspPose {
            item_pos: Vec3::new(-0.035, -0.035, -0.210),
            item_rot: Quat::from_rotation_y(0.32),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.38,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.46,
            },
        },
        // Cinema: cardboard popcorn tub (vertical cone along Y, r=0.055..0.075 m).
        "popcorn tub" => GraspPose {
            item_pos: Vec3::new(0.005, -0.084, -0.046),
            item_rot: Quat::from_rotation_z(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.46,
                middle: 0.48,
                ring: 0.50,
                pinky: 0.48,
                thumb_oppose: 0.48,
            },
        },
        // Tram depot: porcelain main fuse (0.34 m along X, r=0.045..0.05 m).
        // Cylinder wrap pointing forward (-Z) for easy slotting into the switchboard clips.
        "fuse" => GraspPose {
            item_pos: Vec3::new(0.0, -0.062, -0.044),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.58,
                middle: 0.62,
                ring: 0.64,
                pinky: 0.62,
                thumb_oppose: 0.58,
            },
        },
        // Tram depot: tin oil can (cone along Y, r = 0.075..0.090 m, spout toward +X).
        // Flush cylindrical palm-and-finger cradle around the tin body with spout aiming forward.
        "oil can" => GraspPose {
            item_pos: Vec3::new(-0.015, -0.098, -0.048),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.38,
                index: 0.42,
                middle: 0.44,
                ring: 0.46,
                pinky: 0.44,
                thumb_oppose: 0.46,
            },
        },
        "flashlight" => flashlight_grasp_pose(),
        // Observatory / Hall: coin-operated seaside TV goggles (`0.206 X × 0.108 Y × 0.082 Z`,
        // TV tube on `+Z`, rubber eyecups on `-Z`, rabbit ears on `+Y`), gripped by the right
        // side housing upright with eyecups facing the wearer.
        "goggles" => GraspPose {
            item_pos: Vec3::new(0.018, -0.050, -0.126),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(-FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.40,
                index: 0.56,
                middle: 0.60,
                ring: 0.62,
                pinky: 0.60,
                thumb_oppose: 0.52,
            },
        },
        other => under::grasp_pose_under(other).unwrap_or_else(fallback_grasp_pose),
    }
}

fn fallback_grasp_pose() -> GraspPose {
    GraspPose {
        item_pos: Vec3::new(0.0, -0.036, -0.046),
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
        "goggles",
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
