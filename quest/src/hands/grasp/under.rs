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
            item_pos: Vec3::new(-0.015, -0.218, -0.052),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.20),
            fingers: FingerPose {
                thumb: 0.22,
                index: 0.26,
                middle: 0.28,
                ring: 0.30,
                pinky: 0.28,
                thumb_oppose: 0.34,
            },
        },
        // 90 cm inflatable swimming ring (`r = 0.34 m`, tube `r = 0.115 m` in XZ):
        // gripped tangentially around one side of the tube, tilted upright beside/ahead of the hand.
        "rubber ring" => GraspPose {
            item_pos: Vec3::new(0.285, -0.118, -0.150),
            item_rot: Quat::from_rotation_z(0.18),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.16),
            fingers: FingerPose {
                thumb: 0.30,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.40,
            },
        },
        // Cork-and-canvas lifebuoy (`r = 0.28 m`, tube `r = 0.062 m` in XZ):
        // firm grip around the canvas tube rim, hanging naturally down/forward.
        "lifebuoy" => GraspPose {
            item_pos: Vec3::new(0.248, -0.076, -0.125),
            item_rot: Quat::from_rotation_z(0.16),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.50,
                middle: 0.52,
                ring: 0.54,
                pinky: 0.52,
                thumb_oppose: 0.50,
            },
        },
        // Rubber duck (`scale = 1.5..1.6`, `+Y` head, `+Z` orange beak): seated upright on palm, beak ahead.
        "rubber duck" => GraspPose {
            item_pos: Vec3::new(0.008, -0.066, -0.048),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.48,
                middle: 0.52,
                ring: 0.54,
                pinky: 0.52,
                thumb_oppose: 0.50,
            },
        },
        // Galvanised bucket (`r_top = 0.141 m`, `y = -0.13..+0.13 m`, open mouth with resting bail):
        // pinched over the top galvanised steel rim so thumb hooks inside the lip and fingers wrap outside.
        "bucket" => GraspPose {
            item_pos: Vec3::new(0.118, -0.168, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.52,
                index: 0.68,
                middle: 0.72,
                ring: 0.74,
                pinky: 0.72,
                thumb_oppose: 0.60,
            },
        },
        // Foam kickboard (`0.29 X × 0.034 Y × 0.44 Z`, rounded nose at `-Z`):
        // pinched across its 3.4 cm thickness (`Y` along glove `Y`) along the `+X` rail, extending forward.
        "kickboard" => GraspPose {
            item_pos: Vec3::new(-0.132, -0.033, -0.145),
            item_rot: Quat::from_rotation_z(-0.06),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.44,
            },
        },
        // Tubular stacking chair (`0.48 X × 0.80 Y × 0.54 Z`, top backrest at `y = +0.40, z = -0.24`):
        // gripped squarely on the top backrest rail inside the curled fingers so the chair hangs below.
        "chair" => GraspPose {
            item_pos: Vec3::new(0.375, -0.030, -0.285),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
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
            item_pos: Vec3::new(0.015, -0.050, -0.044),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.56,
                index: 0.72,
                middle: 0.76,
                ring: 0.78,
                pinky: 0.78,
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
        // Empty paint tin (`r = 0.0885 m`, `y = -0.097..+0.097 m`): tangential wide cylinder wrap upright.
        "paint tin" => GraspPose {
            item_pos: Vec3::new(0.005, -0.104, -0.046),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.40,
                middle: 0.42,
                ring: 0.44,
                pinky: 0.42,
                thumb_oppose: 0.44,
            },
        },
        // Claw hammer (wooden shaft along `Y` `-0.165..+0.155 m`, steel face `+X`, claw `-X` at `+Y`):
        // gripped squarely inside the finger tunnel (`z = -0.046`) around the lower wooden shaft.
        "hammer" => GraspPose {
            item_pos: Vec3::new(-0.065, -0.029, -0.046),
            item_rot: upright_plus_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.66,
                index: 0.94,
                middle: 1.02,
                ring: 1.06,
                pinky: 1.10,
                thumb_oppose: 0.74,
            },
        },
        // Bricklayer's trowel (wooden handle `y = +0.066..+0.186` at `z = +0.046`, pointed blade `y = -0.175`):
        // wooden handle seated along the finger tunnel (`z = -0.046`) with crank rising up and steel blade
        // pointing straight forward (`-Z`).
        "trowel" => GraspPose {
            item_pos: Vec3::new(0.046, -0.029, -0.171),
            item_rot: (Quat::from_rotation_z(-FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.92,
                middle: 0.98,
                ring: 1.02,
                pinky: 1.06,
                thumb_oppose: 0.72,
            },
        },
        // Jack plane (sole at `y = -0.0365`, nose `+X`, rear wooden tote handle `y = -0.033..+0.061`
        // at `x ≈ -0.094`): raised `-0.012 X` so the rear wooden tote horn fills the finger tunnel.
        "plane" => GraspPose {
            item_pos: Vec3::new(-0.012, -0.030, -0.136),
            item_rot: upright_plus_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.62,
                index: 0.88,
                middle: 0.94,
                ring: 0.98,
                pinky: 1.02,
                thumb_oppose: 0.70,
            },
        },
        // Wide paint brush (wooden handle `y = +0.005..+0.170`, orange bristles `y = -0.028..-0.094`):
        // gripped around the wooden handle (`y ≈ +0.095 -> z = -0.047`) with bristles pointing forward (`-Z`).
        "brush" => GraspPose {
            item_pos: Vec3::new(0.0, -0.028, -0.142),
            item_rot: (Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.06),
            fingers: FingerPose {
                thumb: 0.62,
                index: 0.88,
                middle: 0.94,
                ring: 0.98,
                pinky: 1.02,
                thumb_oppose: 0.70,
            },
        },
        // 60 cm spirit level (`0.60 X × 0.056 Y × 0.028 Z`): gripped across the rail so vials face eye.
        "level" => GraspPose {
            item_pos: Vec3::new(-0.010, -0.036, -0.048),
            item_rot: Quat::from_rotation_z(0.12),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.54,
                index: 0.74,
                middle: 0.78,
                ring: 0.80,
                pinky: 0.78,
                thumb_oppose: 0.62,
            },
        },
        // Builder's hard hat / 1988 sun hat (`half = (0.115, 0.074, 0.145)`): pinched cleanly on the
        // `-X` side brim with dome out on the `-Y` palm side so nothing touches the back of the hand.
        "hard hat" => GraspPose {
            item_pos: Vec3::new(-0.036, -0.148, -0.058),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.44,
                index: 0.54,
                middle: 0.56,
                ring: 0.58,
                pinky: 0.56,
                thumb_oppose: 0.52,
            },
        },
        // Moulded whale packing block (`0.62 X × 0.30 Y × 0.42 Z`): pinched over the `-X` side wall rim.
        "foam block" => GraspPose {
            item_pos: Vec3::new(0.115, -0.315, -0.160),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.42,
                index: 0.52,
                middle: 0.54,
                ring: 0.56,
                pinky: 0.54,
                thumb_oppose: 0.50,
            },
        },
        // Sawn scaffold-board offcut (`X` length, `0.038 Y × 0.225 Z`): pinched across its 3.8 cm
        // thickness (`Y` along glove `Y`) on its lower rail extending forward.
        "offcut" => GraspPose {
            item_pos: Vec3::new(-0.085, -0.035, -0.170),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.44,
            },
        },
        // Traffic cone (`y = -0.226..+0.238 m`, upper white sleeve `r ≈ 0.054 m` at `y = +0.135`):
        // gripped upright around the narrow upper reflective band.
        "cone" => GraspPose {
            item_pos: Vec3::new(0.135, -0.070, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.54,
                middle: 0.58,
                ring: 0.60,
                pinky: 0.58,
                thumb_oppose: 0.56,
            },
        },

        // --- Cistern (`src/zones/cistern/`) ---------------------------------------------------
        // Cast-iron weight (`r = 0.076 m`, iron ring at `y = +0.078`): gripped squarely by top iron ring.
        "iron weight" => GraspPose {
            item_pos: Vec3::new(0.082, -0.030, -0.046),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.14),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.92,
                middle: 0.96,
                ring: 0.98,
                pinky: 0.96,
                thumb_oppose: 0.72,
            },
        },
        // Clay or rubber brick (`0.215 X × 0.070 Y × 0.105 Z`): pinched cleanly across its 7 cm `Y`
        // thickness with length extending forward.
        "brick" | "diving brick" => GraspPose {
            item_pos: Vec3::new(0.005, -0.050, -0.078),
            item_rot: Quat::from_rotation_y(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.38,
                index: 0.46,
                middle: 0.48,
                ring: 0.50,
                pinky: 0.48,
                thumb_oppose: 0.48,
            },
        },
        // Six cork net floats threaded on stiff cord (`0.52 X × 0.104 Y × 0.22 Z`): gripped at middle cork.
        "net floats" => GraspPose {
            item_pos: Vec3::new(0.040, -0.056, -0.048),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_x(0.08),
            fingers: FingerPose {
                thumb: 0.48,
                index: 0.58,
                middle: 0.62,
                ring: 0.64,
                pinky: 0.62,
                thumb_oppose: 0.56,
            },
        },
        // Whittled wooden decoy drake (`0.36 X × 0.20 Y`, wide `±0.075 Z`, head `+Y`, bill `-X`):
        // seated flush against the leather palm along its full carved side with bill forward (`-Z`).
        "decoy" => GraspPose {
            item_pos: Vec3::new(-0.025, -0.064, -0.042),
            item_rot: upright_neg_x_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.14),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.40,
                middle: 0.42,
                ring: 0.44,
                pinky: 0.42,
                thumb_oppose: 0.44,
            },
        },
        // Made-up coil of rope (`r ≈ 0.145 m` in XZ, bundle `r ≈ 0.035 m`): rotated upright into
        // `XY` so the top rope bundle sits inside the finger tunnel while the open coil hangs below!
        "coil of rope" => GraspPose {
            item_pos: Vec3::new(0.145, -0.042, -0.048),
            item_rot: Quat::from_rotation_x(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.50,
                index: 0.58,
                middle: 0.62,
                ring: 0.64,
                pinky: 0.62,
                thumb_oppose: 0.56,
            },
        },
        // Burning storm lantern (`half = (0.10, 0.15, 0.085)`, brass vent neck under top cap at `+Y`):
        // gripped around the narrow upper vent neck/cap so the lit globe hangs upright below the fist.
        "lantern" => GraspPose {
            item_pos: Vec3::new(0.156, -0.038, -0.046),
            item_rot: upright_plus_z_fwd,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.58,
                index: 0.76,
                middle: 0.80,
                ring: 0.82,
                pinky: 0.80,
                thumb_oppose: 0.64,
            },
        },

        // --- Deep End (`src/zones/deep_end/`) -------------------------------------------------
        // Figure-8 foam pull buoy (`0.12 X × 0.096 Y × 0.23 Z`): gripped across narrow `Y` thickness
        // (`±0.048 m`) on one rounded lobe so neither thumb nor fingers pierce the concave waist!
        "pull buoy" => GraspPose {
            item_pos: Vec3::new(0.015, -0.064, -0.056),
            item_rot: Quat::IDENTITY,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.12),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.42,
                middle: 0.44,
                ring: 0.46,
                pinky: 0.44,
                thumb_oppose: 0.44,
            },
        },
        // Rescue torpedo buoy (`r_shell = 0.080`, 3 white grab handles at `r = 0.110`, `z = -0.10..+0.10`):
        // oriented `rot_y(90°) * rot_z(60°)` so the `k = 0` white grab handle runs directly across all
        // 4 curled fingers (`glove X`) at `y = -0.028` with a clean `3 cm` gap above the red shell!
        "torpedo buoy" => GraspPose {
            item_pos: Vec3::new(0.0, -0.138, -0.048),
            item_rot: (Quat::from_rotation_y(-FRAC_PI_2) * Quat::from_rotation_z(PI / 3.0))
                .normalize(),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.16),
            fingers: FingerPose {
                thumb: 0.64,
                index: 0.90,
                middle: 0.94,
                ring: 0.96,
                pinky: 0.94,
                thumb_oppose: 0.70,
            },
        },
        // Rubber swim flipper (`0.184 X × 0.064 Y × 0.50 Z`): pinched on the moulded `+X` foot-pocket
        // side wall with the fin blade extending sleekly forward (`-Z`).
        "flipper" => GraspPose {
            item_pos: Vec3::new(-0.040, -0.030, -0.085),
            item_rot: Quat::from_rotation_z(-0.08),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.10),
            fingers: FingerPose {
                thumb: 0.36,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.44,
            },
        },
        // Weighted dive ring (`r = 0.074 m`, `0.010 m` tube in XZ): `+X` rim seated inside finger tunnel.
        "dive ring" => GraspPose {
            item_pos: Vec3::new(-0.074, -0.029, -0.048),
            item_rot: Quat::from_rotation_x(FRAC_PI_2),
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(0.12),
            fingers: FingerPose {
                thumb: 0.68,
                index: 0.94,
                middle: 0.98,
                ring: 1.00,
                pinky: 0.98,
                thumb_oppose: 0.74,
            },
        },
        // Weighted dive stick (`r = 0.011 m`, `0.20 m` along `X`): baton fist wrap across all 4 fingers!
        "dive stick" => GraspPose {
            item_pos: Vec3::new(-0.005, -0.028, -0.048),
            item_rot: Quat::IDENTITY,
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
            item_pos: Vec3::new(-0.010, -0.130, -0.048),
            item_rot: upright,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::from_rotation_z(-0.18),
            fingers: FingerPose {
                thumb: 0.30,
                index: 0.34,
                middle: 0.36,
                ring: 0.38,
                pinky: 0.36,
                thumb_oppose: 0.40,
            },
        },
        // 5-spoke red sluice wheel (`r ≈ 0.14 m` in XY, spindle hole along `Z`):
        // upright rim grip seated squarely inside the finger tunnel (`z = -0.048`).
        "wheel of the sluice" => GraspPose {
            item_pos: Vec3::new(-0.140, -0.030, -0.048),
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
        _ => return None,
    };
    Some(pose)
}
