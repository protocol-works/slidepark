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

use super::{FingerPose, GraspPose};

/// Look up a bespoke right-hand [`GraspPose`] for shared park props and second-lap room items.
pub(super) fn grasp_pose_under(item_name: &str) -> Option<GraspPose> {
    let upright = Quat::from_rotation_z(FRAC_PI_2);
    let upright_plus_z_fwd = (upright * Quat::from_rotation_y(PI)).normalize();
    let upright_plus_x_fwd = (upright * Quat::from_rotation_y(FRAC_PI_2)).normalize();
    let upright_neg_x_fwd = (upright * Quat::from_rotation_y(-FRAC_PI_2)).normalize();

    let pose = match item_name {
        // --- Shared park props (`src/interact/things.rs`) -------------------------------------
        // 40 cm inflatable beach ball (`r = 0.20 m`): wide open-finger spherical palm cradle.
        "beach ball" => GraspPose {
            item_pos: Vec3::new(-0.02, -0.215, -0.045),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.22),
            fingers: FingerPose {
                thumb: 0.26,
                index: 0.30,
                middle: 0.32,
                ring: 0.34,
                pinky: 0.32,
                thumb_oppose: 0.38,
            },
        },
        // 90 cm inflatable swimming ring (`r = 0.34 m`, tube `r = 0.115 m` in XZ):
        // gripped around one side of the tube, tilted upright beside/ahead of the hand.
        "rubber ring" => GraspPose {
            item_pos: Vec3::new(0.28, -0.085, -0.14),
            item_rot: Quat::from_rotation_z(0.22),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.48,
                middle: 0.50,
                ring: 0.52,
                pinky: 0.50,
                thumb_oppose: 0.44,
            },
        },
        // Cork-and-canvas lifebuoy (`r = 0.28 m`, tube `r = 0.062 m` in XZ):
        // firm grip around the canvas tube rim, hanging naturally down/forward.
        "lifebuoy" => GraspPose {
            item_pos: Vec3::new(0.24, -0.058, -0.11),
            item_rot: Quat::from_rotation_z(0.18),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.66,
                middle: 0.68,
                ring: 0.70,
                pinky: 0.68,
                thumb_oppose: 0.56,
            },
        },
        // Fist-sized rubber duck (`+Y` head, `+Z` orange beak): seated upright in palm, beak ahead.
        "rubber duck" => GraspPose {
            item_pos: Vec3::new(0.008, -0.044, -0.024),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.72,
                middle: 0.76,
                ring: 0.78,
                pinky: 0.76,
                thumb_oppose: 0.58,
            },
        },
        // Galvanised bucket (`r = 0.14 m`, `y = -0.13..+0.13 m`, handle near `+Y`):
        // gripped by the top rim/bail so the pail hangs down (`+X`) below the fist.
        "bucket" => GraspPose {
            item_pos: Vec3::new(0.125, -0.042, -0.025),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.60,
                index: 0.88,
                middle: 0.92,
                ring: 0.94,
                pinky: 0.92,
                thumb_oppose: 0.66,
            },
        },
        // Foam kickboard (`0.29 X × 0.036 Y × 0.44 Z`, rounded nose at `-Z`):
        // pinched along the side rail pointing forward.
        "kickboard" => GraspPose {
            item_pos: Vec3::new(-0.085, -0.034, -0.11),
            item_rot: Quat::from_rotation_z(0.28),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.20),
            fingers: FingerPose {
                thumb: 0.46,
                index: 0.78,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.80,
                thumb_oppose: 0.58,
            },
        },
        // Tubular stacking chair (`0.48 X × 0.80 Y × 0.54 Z`, top backrest at `y = +0.40, z = -0.24`):
        // gripped by the top backrest rail so the chair hangs below the hand without blocking sight.
        "chair" => GraspPose {
            item_pos: Vec3::new(0.36, -0.04, -0.18),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.18),
            fingers: FingerPose {
                thumb: 0.58,
                index: 0.84,
                middle: 0.88,
                ring: 0.90,
                pinky: 0.88,
                thumb_oppose: 0.64,
            },
        },
        // Green glass pop bottle (`r = 0.035 m`, `y = -0.12..+0.12 m`): upright cylinder wrap.
        "bottle" => GraspPose {
            item_pos: Vec3::new(0.015, -0.044, -0.020),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.60,
                index: 0.84,
                middle: 0.88,
                ring: 0.90,
                pinky: 0.90,
                thumb_oppose: 0.68,
            },
        },

        // --- Landing Hall (`src/zones/hall/gear.rs`) ------------------------------------------
        // Slide foam mat (`0.50 X × 0.048 Y × 0.92 Z`): gripped along the side rail beside forearm.
        "foam mat" => GraspPose {
            item_pos: Vec3::new(0.16, -0.038, -0.14),
            item_rot: Quat::from_rotation_z(0.35),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.22),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.76,
                middle: 0.78,
                ring: 0.80,
                pinky: 0.78,
                thumb_oppose: 0.56,
            },
        },
        // Mop bucket on castors (`0.34 X × 0.46 Y × 0.43 Z`, bail wire near `y = +0.18`):
        // held upright by the top bail hanging below the fist.
        "mop bucket" => GraspPose {
            item_pos: Vec3::new(0.20, -0.045, -0.04),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.18),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.92,
                middle: 0.96,
                ring: 0.98,
                pinky: 0.96,
                thumb_oppose: 0.70,
            },
        },

        // --- Phase Two / Whale (`src/zones/whale/`) -------------------------------------------
        // Heavy slide pipe section (`X` axis bore, `r = 0.184 m`): cradled lengthwise pointing
        // forward (`-Z`) below the forearm for clear aiming into the three overhead hoist slings.
        "length of pipe" => GraspPose {
            item_pos: Vec3::new(0.11, -0.165, -0.22),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::new(0.0, -0.012, 0.0),
            hand_offset_rot: Quat::from_rotation_z(-0.28),
            fingers: FingerPose {
                thumb: 0.34,
                index: 0.46,
                middle: 0.48,
                ring: 0.50,
                pinky: 0.48,
                thumb_oppose: 0.42,
            },
        },
        // Empty paint tin (`r = 0.0885 m`, `y = -0.097..+0.097 m`): wide cylinder wrap upright.
        "paint tin" => GraspPose {
            item_pos: Vec3::new(0.0, -0.094, -0.024),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.52,
                middle: 0.54,
                ring: 0.56,
                pinky: 0.54,
                thumb_oppose: 0.48,
            },
        },
        // Claw hammer (wooden shaft along `Y` `-0.165..+0.155 m`, steel face `+X`, claw `-X` at `+Y`):
        // gripped around the lower wooden shaft (`y ≈ -0.075`) upright with striking face forward.
        "hammer" => GraspPose {
            item_pos: Vec3::new(-0.075, -0.030, -0.020),
            item_rot: upright_plus_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.68,
                index: 0.96,
                middle: 1.04,
                ring: 1.08,
                pinky: 1.12,
                thumb_oppose: 0.76,
            },
        },
        // Bricklayer's trowel (wooden handle along `+Y` `0.066..0.186` at `z = 0.046`, blade `-Y`):
        // gripped around the wooden handle with pointed steel blade extending forward (`-Z`).
        "trowel" => GraspPose {
            item_pos: Vec3::new(0.046, -0.032, 0.122),
            item_rot: (Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.94,
                middle: 1.02,
                ring: 1.06,
                pinky: 1.10,
                thumb_oppose: 0.74,
            },
        },
        // Jack plane (sole at `-Y`, nose `+X`, rear wooden tote handle at `x ≈ -0.085`):
        // gripped on the rear tote with sole facing down (`+X`) and nose forward (`-Z`).
        "plane" => GraspPose {
            item_pos: Vec3::new(-0.015, -0.034, -0.088),
            item_rot: upright_plus_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.90,
                middle: 0.98,
                ring: 1.04,
                pinky: 1.08,
                thumb_oppose: 0.72,
            },
        },
        // Wide paint brush (wooden handle `y = +0.005..+0.17`, orange bristles `y = -0.03..-0.094`):
        // gripped around the wooden handle with bristles pointing forward (`-Z`).
        "brush" => GraspPose {
            item_pos: Vec3::new(0.0, -0.030, 0.075),
            item_rot: Quat::from_rotation_x(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.62,
                index: 0.88,
                middle: 0.96,
                ring: 1.00,
                pinky: 1.04,
                thumb_oppose: 0.70,
            },
        },
        // 60 cm spirit level (`0.60 X × 0.056 Y × 0.028 Z`): gripped across the rail so vials face eye.
        "level" => GraspPose {
            item_pos: Vec3::new(-0.01, -0.038, -0.04),
            item_rot: Quat::from_rotation_z(0.15),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.56,
                index: 0.82,
                middle: 0.86,
                ring: 0.88,
                pinky: 0.86,
                thumb_oppose: 0.64,
            },
        },
        // Builder's hard hat / 1988 sun hat (`0.23 X × 0.148 Y × 0.29 Z`): pinched by the side brim.
        "hard hat" => GraspPose {
            item_pos: Vec3::new(-0.045, -0.042, -0.105),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.80,
                middle: 0.82,
                ring: 0.84,
                pinky: 0.82,
                thumb_oppose: 0.62,
            },
        },
        // Moulded whale packing block (`0.62 X × 0.30 Y × 0.42 Z`): gripped by one side wall.
        "foam block" => GraspPose {
            item_pos: Vec3::new(0.12, -0.065, -0.22),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.24),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.62,
                middle: 0.64,
                ring: 0.66,
                pinky: 0.64,
                thumb_oppose: 0.50,
            },
        },
        // Sawn scaffold-board offcut (`X` length, `0.042 Y × 0.226 Z`): gripped along side edge.
        "offcut" => GraspPose {
            item_pos: Vec3::new(-0.06, -0.036, -0.09),
            item_rot: (Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(0.25)).normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.78,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.80,
                thumb_oppose: 0.58,
            },
        },
        // Traffic cone (`y = -0.239..+0.238 m`, narrow upper taper `r ≈ 0.045 m` at `y = +0.12`):
        // gripped upright near the upper white reflective sleeve.
        "cone" => GraspPose {
            item_pos: Vec3::new(0.11, -0.056, -0.024),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.76,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.80,
                thumb_oppose: 0.62,
            },
        },

        // --- Cistern (`src/zones/cistern/`) ---------------------------------------------------
        // Cast-iron weight (`r = 0.076 m`, iron ring at `y = +0.078`): gripped by top iron ring.
        "iron weight" => GraspPose {
            item_pos: Vec3::new(0.076, -0.032, -0.020),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.94,
                middle: 0.98,
                ring: 1.00,
                pinky: 0.98,
                thumb_oppose: 0.72,
            },
        },
        // Clay or rubber brick (`0.215 X × 0.07 Y × 0.105 Z`): classic across-the-width brick grip.
        "brick" | "diving brick" => GraspPose {
            item_pos: Vec3::new(0.0, -0.058, -0.032),
            item_rot: (Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_z(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.10),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.64,
                middle: 0.66,
                ring: 0.68,
                pinky: 0.66,
                thumb_oppose: 0.54,
            },
        },
        // Six cork net floats threaded on stiff cord (`0.52 X × 0.104 Y × 0.22 Z`): gripped at middle cork.
        "net floats" => GraspPose {
            item_pos: Vec3::new(0.04, -0.048, -0.035),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.76,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.80,
                thumb_oppose: 0.62,
            },
        },
        // Whittled wooden decoy drake (`0.36 X × 0.20 Y`, head `+Y`, bill `-X`):
        // cradled under the carved belly upright with bill pointing forward (`-Z`).
        "decoy" => GraspPose {
            item_pos: Vec3::new(-0.02, -0.072, -0.035),
            item_rot: upright_neg_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.60,
                middle: 0.62,
                ring: 0.64,
                pinky: 0.62,
                thumb_oppose: 0.50,
            },
        },
        // Made-up coil of rope (`r ≈ 0.17 m` in XZ): gripped at top of coil hanging below fist.
        "coil of rope" => GraspPose {
            item_pos: Vec3::new(0.135, -0.042, -0.035),
            item_rot: Quat::from_rotation_z(0.18),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.56,
                index: 0.82,
                middle: 0.86,
                ring: 0.88,
                pinky: 0.86,
                thumb_oppose: 0.64,
            },
        },
        // Burning storm lantern (`half = (0.10, 0.15, 0.085)`, bail/cap at `+Y`):
        // held by top bail so the lit globe hangs upright below the gloved fist.
        "lantern" => GraspPose {
            item_pos: Vec3::new(0.145, -0.036, -0.024),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.92,
                middle: 0.96,
                ring: 0.98,
                pinky: 0.96,
                thumb_oppose: 0.70,
            },
        },

        // --- Deep End (`src/zones/deep_end/`) -------------------------------------------------
        // Figure-8 foam pull buoy (`0.12 X × 0.096 Y × 0.23 Z`): gripped across narrow centre waist.
        "pull buoy" => GraspPose {
            item_pos: Vec3::new(0.0, -0.052, -0.030),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.72,
                middle: 0.76,
                ring: 0.78,
                pinky: 0.76,
                thumb_oppose: 0.58,
            },
        },
        // Rescue torpedo buoy (`0.18 X × 0.176 Y × 0.67 Z`): gripped by side handle pointing forward.
        "torpedo buoy" => GraspPose {
            item_pos: Vec3::new(0.06, -0.082, -0.14),
            item_rot: Quat::IDENTITY,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.16),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.72,
                middle: 0.74,
                ring: 0.76,
                pinky: 0.74,
                thumb_oppose: 0.56,
            },
        },
        // Rubber swim flipper (`0.184 X × 0.064 Y × 0.50 Z`): gripped at heel pocket, blade forward.
        "flipper" => GraspPose {
            item_pos: Vec3::new(0.0, -0.048, -0.14),
            item_rot: Quat::from_rotation_z(0.18),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.74,
                middle: 0.76,
                ring: 0.78,
                pinky: 0.76,
                thumb_oppose: 0.58,
            },
        },
        // Weighted dive ring (`r = 0.084 m`, `0.022 m` thick in XZ): rim grip upright.
        "dive ring" => GraspPose {
            item_pos: Vec3::new(-0.072, -0.028, -0.024),
            item_rot: Quat::from_rotation_x(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.92,
                middle: 0.96,
                ring: 0.98,
                pinky: 0.96,
                thumb_oppose: 0.72,
            },
        },
        // Weighted dive stick (`r = 0.014 m`, `0.20 m` along `Z`): baton wrap pointing up/forward.
        "dive stick" => GraspPose {
            item_pos: Vec3::new(-0.02, -0.028, -0.035),
            item_rot: Quat::from_rotation_y(0.45),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.70,
                index: 0.98,
                middle: 1.06,
                ring: 1.10,
                pinky: 1.14,
                thumb_oppose: 0.78,
            },
        },
        // Water polo ball (`r = 0.109 m`) and red rubber playball (`r = 0.115 m`): one-hand palming grip.
        "water polo ball" | "playball" => GraspPose {
            item_pos: Vec3::new(-0.01, -0.124, -0.032),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.20),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.44,
                middle: 0.46,
                ring: 0.48,
                pinky: 0.46,
                thumb_oppose: 0.46,
            },
        },
        // 5-spoke red sluice wheel (`r ≈ 0.14 m` in XY, spindle hole along `Z`):
        // upright rim grip ready to fit onto the plant-room sluice spindle.
        "wheel of the sluice" => GraspPose {
            item_pos: Vec3::new(-0.128, -0.028, -0.022),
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
        _ => return None,
    };
    Some(pose)
}
