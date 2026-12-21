//! Bespoke right-hand [`GraspPose`] definitions for all shared park props (`interact::things`)
//! and the second-lap rooms under the hill (Landing Hall, Phase Two / Whale, Cistern, Deep End).
//!
//! Right-hand glove space conventions (mirrored automatically for the left hand via
//! [`GraspPose::for_hand`]):
//! - `-Z`: fingers forward
//! - `-Y`: palm hollow
//! - `-X`: thumb side (world UP at natural Touch controller grip)
//! - `+X`: pinky side (world DOWN at natural Touch controller grip)

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::{FingerPose, GraspPose, align_axes};

/// Look up a bespoke right-hand [`GraspPose`] for shared park props and second-lap room items.
pub(super) fn grasp_pose_under(item_name: &str) -> Option<GraspPose> {
    let upright = Quat::from_rotation_z(FRAC_PI_2);
    let upright_plus_z_fwd = (upright * Quat::from_rotation_y(PI)).normalize();
    let upright_plus_x_fwd = (upright * Quat::from_rotation_y(FRAC_PI_2)).normalize();

    let pose = match item_name {
        // --- Shared park props (`src/interact/things.rs`) -------------------------------------
        "beach ball" => GraspPose {
            item_pos: Vec3::new(-0.015, -0.218, -0.052),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.20),
            fingers: FingerPose {
                thumb: 0.22,
                index: 0.25,
                middle: 0.28,
                ring: 0.30,
                pinky: 0.32,
                thumb_oppose: 0.34,
            },
        },
        // 90 cm swimming ring (`r = 0.34 m`, tube `r = 0.115 m` in XZ): torus kept in `XZ` so its
        // `+Y` outer tube wall (`y = -0.131 + 0.115 = -0.016`) rests flush on the palm with zero
        // mesh burial while the ring hangs downward (`+X`) below the hand.
        "rubber ring" => GraspPose {
            item_pos: Vec3::new(0.325, -0.131, -0.052),
            item_rot: Quat::from_rotation_z(-0.06),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.28,
                index: 0.30,
                middle: 0.33,
                ring: 0.35,
                pinky: 0.37,
                thumb_oppose: 0.38,
            },
        },
        // Cork-and-canvas lifebuoy (`r = 0.28 m`, tube `r = 0.062 m` in XZ): `+Y` outer canvas wall
        // (`y = -0.078 + 0.062 = -0.016`) flush on the palm with open wrap and zero mesh burial.
        "lifebuoy" => GraspPose {
            item_pos: Vec3::new(0.268, -0.078, -0.050),
            item_rot: Quat::from_rotation_z(-0.06),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.46,
                middle: 0.50,
                ring: 0.53,
                pinky: 0.56,
                thumb_oppose: 0.50,
            },
        },
        "rubber duck" => GraspPose {
            item_pos: Vec3::new(0.008, -0.066, -0.048),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.46,
                middle: 0.50,
                ring: 0.53,
                pinky: 0.55,
                thumb_oppose: 0.50,
            },
        },
        "bucket" => GraspPose {
            item_pos: Vec3::new(0.118, -0.168, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.66,
                middle: 0.70,
                ring: 0.74,
                pinky: 0.76,
                thumb_oppose: 0.60,
            },
        },
        // Foam kickboard (`0.29 X × 0.034 Y × 0.44 Z`): angled ~20° forward along forearm.
        "kickboard" => GraspPose {
            item_pos: Vec3::new(-0.118, -0.033, -0.155),
            item_rot: (Quat::from_rotation_y(0.34) * Quat::from_rotation_z(-0.08)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.33,
                middle: 0.35,
                ring: 0.37,
                pinky: 0.39,
                thumb_oppose: 0.44,
            },
        },
        "chair" => GraspPose {
            item_pos: Vec3::new(0.375, -0.030, -0.285),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.58,
                index: 0.82,
                middle: 0.86,
                ring: 0.90,
                pinky: 0.92,
                thumb_oppose: 0.64,
            },
        },
        // Green glass pop bottle (`r = 0.035 m`, tapering shoulder/neck): higher shoulder grip + ~16° tilt.
        "bottle" => GraspPose {
            item_pos: Vec3::new(-0.016, -0.044, -0.046),
            item_rot: (Quat::from_rotation_y(-0.28) * upright).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.12),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.78,
                middle: 0.74,
                ring: 0.70,
                pinky: 0.68,
                thumb_oppose: 0.62,
            },
        },

        // --- Landing Hall (`src/zones/hall/gear.rs`) ------------------------------------------
        // Slide foam mat (`0.50 X × 0.048 Y × 0.92 Z`): pinched along top `-X` rail so the mat hangs
        // cleanly down (`+X`) below the forearm without blocking forward vision.
        "foam mat" => GraspPose {
            item_pos: Vec3::new(0.225, -0.040, -0.220),
            item_rot: Quat::IDENTITY,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.40,
                index: 0.46,
                middle: 0.48,
                ring: 0.50,
                pinky: 0.48,
                thumb_oppose: 0.48,
            },
        },
        // Mop bucket on castors (`PAIL = (0.17, 0.23, 0.215)`, wire bail apex at `(0, +0.185, +0.19)`):
        // gripped around the steel wire bail arch above the tub so the bucket & wringer hang freely below.
        "mop bucket" => GraspPose {
            item_pos: Vec3::new(0.185, -0.218, -0.048),
            item_rot: upright_plus_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.94,
                middle: 0.98,
                ring: 1.00,
                pinky: 0.98,
                thumb_oppose: 0.72,
            },
        },

        // --- Phase Two / Whale (`src/zones/whale/`) -------------------------------------------
        // Heavy slide pipe section (`X` axis bore, `r = 0.184 m`): flush open-palm cradle lengthwise
        // pointing forward (`-Z`) below the forearm for aiming into the three overhead hoist slings.
        "length of pipe" => GraspPose {
            item_pos: Vec3::new(0.025, -0.195, -0.220),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::new(0.0, -0.006, 0.0),
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.24,
                index: 0.28,
                middle: 0.30,
                ring: 0.32,
                pinky: 0.30,
                thumb_oppose: 0.34,
            },
        },
        // Empty paint tin (`r = 0.0885 m`, `y = -0.097..+0.097 m`): thumb-web under top rolled lip.
        "paint tin" => GraspPose {
            item_pos: Vec3::new(-0.038, -0.102, -0.048),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.38,
                middle: 0.41,
                ring: 0.44,
                pinky: 0.46,
                thumb_oppose: 0.46,
            },
        },
        // Claw hammer: hickory shaft pitched ~24° forward toward `-Z` with graduated carpenter grip.
        "hammer" => GraspPose {
            item_pos: Vec3::new(-0.058, -0.029, -0.058),
            item_rot: (Quat::from_rotation_y(-0.42) * upright_plus_x_fwd).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.20),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.90,
                middle: 0.98,
                ring: 1.04,
                pinky: 1.10,
                thumb_oppose: 0.68,
            },
        },
        // Bricklayer's trowel: diagonal palm-crease handle grip, thumb toward ferrule, blade ahead.
        "trowel" => GraspPose {
            item_pos: Vec3::new(0.046, -0.030, -0.171),
            item_rot: (Quat::from_rotation_y(-0.18)
                * Quat::from_rotation_z(-FRAC_PI_2)
                * Quat::from_rotation_x(FRAC_PI_2))
            .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.20),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.90,
                middle: 0.96,
                ring: 1.02,
                pinky: 1.08,
                thumb_oppose: 0.68,
            },
        },
        // Jack plane: pitched ~14° forward/down (`+0.20 Y`) so rear sole heel clears wrist while
        // all 4 fingers wrap snugly through the rear wooden tote horn.
        "plane" => GraspPose {
            item_pos: Vec3::new(-0.006, -0.030, -0.132),
            item_rot: (Quat::from_rotation_y(0.18) * upright_plus_x_fwd).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.14),
            fingers: FingerPose {
                thumb: 0.58,
                index: 0.90,
                middle: 0.96,
                ring: 1.00,
                pinky: 1.05,
                thumb_oppose: 0.70,
            },
        },
        // Wide paint brush: diagonal sabre handle wrap with thumb toward ferrule and bristles ahead.
        "brush" => GraspPose {
            item_pos: Vec3::new(-0.006, -0.029, -0.140),
            item_rot: (Quat::from_rotation_y(-0.22)
                * Quat::from_rotation_z(FRAC_PI_2)
                * Quat::from_rotation_x(FRAC_PI_2))
            .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.22),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.86,
                middle: 0.92,
                ring: 0.98,
                pinky: 1.04,
                thumb_oppose: 0.68,
            },
        },
        // 60 cm spirit level: tilted ~38° forward-diagonal with vials readable toward eyes.
        "level" => GraspPose {
            item_pos: Vec3::new(-0.016, -0.036, -0.054),
            item_rot: (Quat::from_rotation_y(-0.62) * Quat::from_rotation_x(0.34)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_y(-0.20),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.72,
                middle: 0.76,
                ring: 0.80,
                pinky: 0.82,
                thumb_oppose: 0.62,
            },
        },
        "hard hat" => GraspPose {
            item_pos: Vec3::new(-0.036, -0.148, -0.058),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.50,
                middle: 0.54,
                ring: 0.57,
                pinky: 0.59,
                thumb_oppose: 0.52,
            },
        },
        // Moulded whale packing block: angled ~26° forward-diagonal on side wall rim.
        "foam block" => GraspPose {
            item_pos: Vec3::new(0.105, -0.312, -0.170),
            item_rot: (Quat::from_rotation_y(0.44) * upright_plus_z_fwd).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.50,
                middle: 0.53,
                ring: 0.56,
                pinky: 0.58,
                thumb_oppose: 0.50,
            },
        },
        // Sawn scaffold-board offcut: pinched across 3.8 cm thickness angled ~26° forward-diagonal.
        "offcut" => GraspPose {
            item_pos: Vec3::new(-0.078, -0.035, -0.174),
            item_rot: (Quat::from_rotation_y(1.14) * Quat::from_rotation_z(-0.06)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.33,
                middle: 0.35,
                ring: 0.37,
                pinky: 0.39,
                thumb_oppose: 0.44,
            },
        },
        "cone" => GraspPose {
            item_pos: Vec3::new(0.135, -0.068, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.60,
                middle: 0.57,
                ring: 0.54,
                pinky: 0.51,
                thumb_oppose: 0.56,
            },
        },

        // --- Cistern (`src/zones/cistern/`) ---------------------------------------------------
        "iron weight" => GraspPose {
            item_pos: Vec3::new(0.082, -0.030, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.90,
                middle: 0.94,
                ring: 0.97,
                pinky: 0.99,
                thumb_oppose: 0.72,
            },
        },
        // Clay / rubber brick (`0.215 X × 0.068 Y × 0.102 Z`): overhand mason's claw span across
        // the `10.2 cm` (`±0.051 Z`) width along glove `Z` (`z = +0.018` near face against opposed
        // thumb, `y = -0.016` face flush on palm, `z = -0.084` far face hooked evenly by all 4
        // curled fingers `index..pinky`).
        "brick" | "diving brick" => GraspPose {
            item_pos: Vec3::new(0.004, -0.050, -0.033),
            item_rot: Quat::from_rotation_x(PI),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.68,
                middle: 0.64,
                ring: 0.66,
                pinky: 0.68,
                thumb_oppose: 0.64,
            },
        },
        "net floats" => GraspPose {
            item_pos: Vec3::new(0.040, -0.056, -0.048),
            item_rot: (Quat::from_rotation_y(-0.24) * upright).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.56,
                middle: 0.60,
                ring: 0.63,
                pinky: 0.65,
                thumb_oppose: 0.56,
            },
        },
        // Whittled decoy drake (`bill` at `-X`, green head at `+Y`, flat belly at `-Y`):
        // `local +X` mapped to `+Z` so `-X` yellow bill aims straight forward (`-Z`) and `+Y` head
        // stands upright (`-X`), cradled snugly under its carved wooden side/belly!
        "decoy" => {
            let item_rot = align_axes(
                Vec3::new(0.18, 0.04, 0.983),
                Vec3::new(-0.94, -0.28, 0.18),
            );
            GraspPose {
                item_pos: Vec3::new(0.032, -0.070, -0.052),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_z(-0.14),
                fingers: FingerPose {
                    thumb: 0.38,
                    index: 0.42,
                    middle: 0.45,
                    ring: 0.48,
                    pinky: 0.50,
                    thumb_oppose: 0.46,
                },
            }
        }
        "coil of rope" => GraspPose {
            item_pos: Vec3::new(0.145, -0.042, -0.048),
            item_rot: (Quat::from_rotation_y(-0.18) * Quat::from_rotation_x(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.56,
                middle: 0.60,
                ring: 0.63,
                pinky: 0.65,
                thumb_oppose: 0.56,
            },
        },
        // Hurricane storm lantern (`fount y = -0.15..-0.084, r = 0.081`): upright cylindrical palm
        // wrap around the smooth `-Z` side of the lower brass fuel fount (`item_pos.x = -0.118`) so
        // the lit lantern stands vertically plumb above the hand clear of side tubes and wire bail.
        "lantern" => {
            let lx = Vec3::Z;
            let ly = Vec3::NEG_X;
            let lz = Vec3::NEG_Y;
            let item_rot = Quat::from_mat3(&relic::glam::Mat3::from_cols(lx, ly, lz)).normalize();
            GraspPose {
                item_pos: Vec3::new(-0.118, -0.096, -0.046),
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

        // --- Deep End (`src/zones/deep_end/`) -------------------------------------------------
        "pull buoy" => GraspPose {
            item_pos: Vec3::new(0.015, -0.064, -0.056),
            item_rot: Quat::from_rotation_y(-0.18),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.40,
                middle: 0.43,
                ring: 0.46,
                pinky: 0.48,
                thumb_oppose: 0.44,
            },
        },
        "torpedo buoy" => GraspPose {
            item_pos: Vec3::new(0.0, -0.138, -0.046),
            item_rot: (Quat::from_rotation_y(-FRAC_PI_2 + 0.18) * Quat::from_rotation_z(PI / 3.0))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.62,
                index: 0.88,
                middle: 0.92,
                ring: 0.95,
                pinky: 0.98,
                thumb_oppose: 0.70,
            },
        },
        // Rubber swim flipper (`heel` at `-Z`, blue blade at `+Z`): gripped by dark rubber heel pocket, blade ahead.
        "flipper" => GraspPose {
            item_pos: Vec3::new(-0.044, -0.036, -0.210),
            item_rot: (Quat::from_rotation_y(PI - 0.22) * Quat::from_rotation_x(0.14))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.44,
                middle: 0.47,
                ring: 0.50,
                pinky: 0.52,
                thumb_oppose: 0.50,
            },
        },
        "dive ring" => GraspPose {
            item_pos: Vec3::new(-0.070, -0.029, -0.056),
            item_rot: (Quat::from_rotation_y(-0.34) * Quat::from_rotation_x(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.90,
                middle: 0.94,
                ring: 0.98,
                pinky: 1.00,
                thumb_oppose: 0.74,
            },
        },
        // Weighted dive stick (`r = 0.011 m`): snug ~36° diagonal forward sabre baton grip.
        "dive stick" => {
            let item_rot = align_axes(
                Vec3::new(-0.68, 0.06, -0.731),
                Vec3::new(-0.30, 0.93, 0.20),
            );
            GraspPose {
                item_pos: Vec3::new(-0.006, -0.025, -0.038),
                item_rot,
                hand_offset_pos: Vec3::ZERO,
                hand_offset_rot: Quat::from_rotation_y(-0.34),
                fingers: FingerPose {
                    thumb: 0.68,
                    index: 1.04,
                    middle: 1.10,
                    ring: 1.14,
                    pinky: 1.18,
                    thumb_oppose: 0.80,
                },
            }
        }
        "water polo ball" | "playball" => GraspPose {
            item_pos: Vec3::new(-0.010, -0.130, -0.048),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.30,
                index: 0.32,
                middle: 0.35,
                ring: 0.37,
                pinky: 0.39,
                thumb_oppose: 0.40,
            },
        },
        "wheel of the sluice" => GraspPose {
            item_pos: Vec3::new(-0.140, -0.030, -0.046),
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
        _ => return None,
    };
    Some(pose)
}
