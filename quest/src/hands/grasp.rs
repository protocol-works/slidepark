//! Per-item VR grasp poses: exact in-hand object placement, glove wrist turn/offset, and
//! 5-finger curl targets for every graspable object across all 4 Slidepark zones plus the
//! chest-holstered vintage flashlight.
//!
//! All poses are authored in **right-hand glove space** (`-Z` = fingers forward, `+Y` = back of
//! hand, `-Y` = palm hollow, `-X` = thumb side / world-up at natural Touch grip orientation)
//! and mirrored symmetrically for the left hand via [`GraspPose::for_hand`].

mod film;
mod late;
mod under;

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::interact::spec::{Item, Pose3};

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

/// Builds a right-handed object orientation where `local_fwd` (`+X`, `+Y`, or `-Z` depending on
/// prop convention) maps to `glove_fwd` and `local_up` aligns with `glove_up`.
pub(super) fn align_axes(
    local_x_in_glove: Vec3,
    local_y_hint_in_glove: Vec3,
) -> Quat {
    let x = local_x_in_glove.normalize();
    let z = x.cross(local_y_hint_in_glove).normalize();
    let y = z.cross(x).normalize();
    Quat::from_mat3(&relic::glam::Mat3::from_cols(x, y, z)).normalize()
}

/// Returns the bespoke right-hand [`GraspPose`] for any graspable item in Slidepark, matched by
/// `item_name` (from `Item::name`), with a sensible palm-centered fallback for unknown items.
pub fn grasp_pose_for(item_name: &str) -> GraspPose {
    match item_name {
        // Observatory: cast-iron red handwheel (ring in XY, r=0.15 m, spindle hole along Z).
        // Rim seated squarely inside the curled finger tunnel (`z = -0.046`) upright above the fist.
        "handwheel" => GraspPose {
            item_pos: Vec3::new(-0.148, -0.031, -0.046),
            item_rot: Quat::from_rotation_y(-0.16),
            hand_offset_pos: Vec3::new(0.0, 0.0, -0.008),
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.90,
                middle: 0.94,
                ring: 0.97,
                pinky: 0.98,
                thumb_oppose: 0.74,
            },
        },
        // Observatory: star atlas book (`0.20 X × 0.06 Y × 0.27 Z`).
        // Held naturally by its 6 cm spine (`+X = +0.10`) cradled in the thumb-palm web, tilted
        // ~24° open toward the reader's eyes with thumb on the front cover and 4 fingers spread
        // supporting the back cover.
        "star atlas" => GraspPose {
            item_pos: Vec3::new(-0.014, -0.043, -0.108),
            item_rot: (Quat::from_rotation_z(-0.22) * Quat::from_rotation_x(0.20)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.38,
                index: 0.36,
                middle: 0.40,
                ring: 0.43,
                pinky: 0.45,
                thumb_oppose: 0.48,
            },
        },
        // Observatory: tin mug (cylinder along Y, r = 0.045 m, D-handle ring at `+X = 0.06..0.09 m`).
        // Held upright by its D-handle: index & middle hook cleanly inside the D-handle loop clear
        // of the tin wall, ring & pinky curl snugly beneath the lower handle root, and thumb braces
        // on top of the upper handle arch.
        "tin mug" => {
            let item_rot = align_axes(
                Vec3::new(0.18, 0.04, 0.983),
                Vec3::new(-0.983, 0.04, 0.18),
            );
            GraspPose {
                item_pos: Vec3::new(-0.010, -0.031, -0.138),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_z(0.12),
                fingers: FingerPose {
                    thumb: 0.50,
                    index: 0.98,
                    middle: 1.02,
                    ring: 1.06,
                    pinky: 1.10,
                    thumb_oppose: 0.70,
                },
            }
        }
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
                index: 0.60,
                middle: 0.64,
                ring: 0.67,
                pinky: 0.69,
                thumb_oppose: 0.54,
            },
        },
        // Greenhouse: clay flowerpot (vertical cone along Y, `y = -0.11..+0.11`, top flared rim
        // collar `r ≈ 0.118 m`): thumb-index web seated snugly right under the flared top collar
        // with conical finger graduation matching the pot's downward taper.
        "flowerpot" => GraspPose {
            item_pos: Vec3::new(-0.044, -0.124, -0.048),
            item_rot: Quat::from_rotation_z(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.34,
                index: 0.35,
                middle: 0.39,
                ring: 0.43,
                pinky: 0.47,
                thumb_oppose: 0.44,
            },
        },
        // Cinema: 35mm metal film reel (disc in XZ, r=0.19 m, flange thickness ±0.021 m along Y).
        // Flat-pad rim pinch between opposing thumb and relaxed finger pads (`curl = 0.32..0.38`)
        // so zero fingers pierce the solid aluminum flange.
        "film reel" => GraspPose {
            item_pos: Vec3::new(-0.035, -0.035, -0.210),
            item_rot: Quat::from_rotation_y(0.32),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.38,
                index: 0.32,
                middle: 0.35,
                ring: 0.37,
                pinky: 0.38,
                thumb_oppose: 0.46,
            },
        },
        // Cinema: cardboard popcorn tub (vertical cone along Y, r=0.055..0.075 m).
        // Held level/upright so popcorn wouldn't spill, with conical finger taper (`0.42..0.54`).
        "popcorn tub" => GraspPose {
            item_pos: Vec3::new(-0.014, -0.082, -0.046),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2 + 0.16) * Quat::from_rotation_x(-0.08))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.42,
                middle: 0.46,
                ring: 0.50,
                pinky: 0.54,
                thumb_oppose: 0.48,
            },
        },
        // Tram depot: porcelain main fuse (`0.34 m` along X, `r = 0.045..0.050 m`).
        // ~34° diagonal forward sabre grip through the 4-finger tunnel, ready to push into clips.
        "fuse" => {
            let item_rot = align_axes(
                Vec3::new(-0.56, 0.05, -0.827),
                Vec3::new(-0.32, 0.92, 0.22),
            );
            GraspPose {
                item_pos: Vec3::new(-0.004, -0.058, -0.052),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_y(-0.34),
                fingers: FingerPose {
                    thumb: 0.48,
                    index: 0.54,
                    middle: 0.58,
                    ring: 0.62,
                    pinky: 0.66,
                    thumb_oppose: 0.58,
                },
            }
        }
        // Tram depot: tin oil can (cone `y = -0.10..+0.06, r = 0.090..0.075`, long spout toward
        // `(+0.16, +0.14, 0)`, rear loop at `x = -0.11`): flush palm-and-4-finger cylindrical wrap
        // around the tin can body with the rear loop clear behind the thumb-web and the long
        // tapered spout (`+X`) aiming straight forward (`-Z`)!
        "oil can" => {
            let item_rot = align_axes(
                Vec3::new(-0.18, 0.04, -0.983),
                Vec3::new(-0.983, 0.03, 0.18),
            );
            GraspPose {
                item_pos: Vec3::new(0.012, -0.097, -0.046),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_z(0.10),
                fingers: FingerPose {
                    thumb: 0.38,
                    index: 0.40,
                    middle: 0.43,
                    ring: 0.46,
                    pinky: 0.48,
                    thumb_oppose: 0.46,
                },
            }
        }
        "flashlight" => flashlight_grasp_pose(),
        // Observatory / Hall: coin-operated seaside TV goggles (`0.206 X × 0.108 Y × 0.082 Z`,
        // front CRT tube `+Z`, rubber eyecups `-Z`, rabbit ears `+Y`).
        // Upright right-side housing hold (`goggles -X = -0.103` in right palm, `+Y` rabbit ears up
        // clear of fingers, `-Z` rubber eyecups facing back toward the wearer's eyes ready to lift).
        "goggles" => {
            let gx = Vec3::new(0.06, -0.985, 0.16).normalize();
            let gy = Vec3::new(-0.98, -0.08, -0.18).normalize();
            let gz = gx.cross(gy).normalize();
            let gy = gz.cross(gx).normalize();
            let item_rot = Quat::from_mat3(&relic::glam::Mat3::from_cols(gx, gy, gz)).normalize();
            GraspPose {
                item_pos: Vec3::new(0.012, -0.102, -0.050),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_z(0.14),
                fingers: FingerPose {
                    thumb: 0.44,
                    index: 0.54,
                    middle: 0.58,
                    ring: 0.62,
                    pinky: 0.64,
                    thumb_oppose: 0.56,
                },
            }
        }
        other => (under::grasp_pose_under(other))
            .or_else(|| film::grasp_pose_film(other))
            .or_else(|| late::grasp_pose_late(other))
            .unwrap_or_else(fallback_grasp_pose),
    }
}

/// [`grasp_pose_for`] the thing itself: a name can stand for things of more than one size.
pub fn grasp_pose_of(item: &Item) -> GraspPose {
    let mut pose = grasp_pose_for(item.name);
    if matches!(item.name, "beach ball" | "ball") {
        // The palm stays on the skin of the small ones of the film's model, too.
        pose.item_pos.y += PARK_BALL - item.half.y.min(PARK_BALL);
    }
    pose
}

/// Radius of the park's beach balls.
const PARK_BALL: f32 = 0.2;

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
        "programme",
        "small door",
        "bouquet",
        "plywood fish",
        "moon",
        "grand piano",
        "coconut",
        "fire bucket",
        "cartwheel",
        "reel",
        "can of colour",
        "empty can",
        "jug",
        "snow globe",
        "headphones",
        "sunglasses",
        "cap",
        "strip of photos",
        "ball",
        "tram board",
        "step",
        "plant",
        "star",
        "parasol",
        "key",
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
        let mut without = Vec::new();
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
                    // It grows out of the model, and says so to whoever wants to take it.
                    if item.name == "little tree" {
                        continue;
                    }
                    if grasp_pose_of(item) == fallback {
                        without.push(format!("{} in {}, half {}", item.name, loaded.name, item.half));
                    }
                }
            }
        }
        assert!(without.is_empty(), "only the generic grasp for: {without:#?}");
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
