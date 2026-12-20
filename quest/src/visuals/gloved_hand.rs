//! Studio-grade articulated explorer leather-gloved VR hands modeled from real hand anatomy
//! (`19 cm` metric scale) and the leather glove reference sheet.
//!
//! Optimized for mobile VR draw-call budgets (`10` nodes/hand, `20` total — down from `42`):
//! - All 4 burnished saddle-leather panels (dorsal knuckle guard, palm grip patch, thenar patch,
//!   and wrap wrist strap) are merged into a single `guard_panels` draw call.
//! - Middle, ring, and pinky fingers share 2 merged articulated groups (`grip_prox`, `grip_dist`)
//!   driven smoothly by analog `squeeze` / `GraspPose`, while thumb (`2` nodes) and index (`2`
//!   nodes) remain independently articulated for trigger & distance-grab pointing.
//! - Every node sets `cast_shadow = false` and `reflect_in_mirrors = false`.

use std::f32::consts::PI;

use relic::prelude::*;
use relic_xr::{XrControllerState, XrPose};
use slidepark::interact::kit::Parts;

use super::loft::{RingSpec, loft_mid_distal, loft_patch, loft_phalanx, loft_rings, merge_meshes};
use crate::hands::{FingerPose, HandState, HandVisualBlend};

/// Natural anatomical offset from OpenXR `grip_pose` to the glove's local frame
/// (local `-Z` = fingers forward, `+Y` = back of hand, `-side * X` = thumb side).
pub fn grip_to_hand_rotation(side: f32) -> Quat {
    Quat::from_rotation_x(-12.0_f32.to_radians())
        * Quat::from_rotation_z(-side * 70.0_f32.to_radians())
}

/// Small local translation shifting the Touch grip center cleanly into the middle of the palm.
pub const GRIP_PALM_OFFSET: Vec3 = Vec3::new(0.0, -0.006, 0.016);

/// Pre-spawned nodes for one 2-segment articulated digit (or merged 3-finger grip group).
#[derive(Clone, Copy)]
struct DigitNodes {
    proximal: NodeId,
    distal: NodeId,
    pivot: Vec3,
    prox_len: f32,
    splay_yaw: f32,
    base_pitch: f32,
    is_thumb: bool,
}

/// Materials shared across left and right sculpted leather gloves.
#[derive(Clone, Copy)]
pub struct GloveMaterials {
    /// Primary worn chestnut leather (backhand, fingers, cuff).
    pub leather: StandardMaterial,
    /// Darker burnished saddle-leather for dorsal knuckle guard, palm grip patches, and wrist strap.
    pub guard: StandardMaterial,
    /// Deep matte charcoal-brown shadowed interior cuff lining.
    pub lining: StandardMaterial,
    /// Dark burnished antique bronze-brass for the `10 mm` wrist snap stud.
    pub brass: StandardMaterial,
}

/// Pre-spawned nodes for one articulated sculpted leather-gloved hand (`10` draw calls total).
pub struct GlovedHandNodes {
    palm: NodeId,
    lining: NodeId,
    guard_panels: NodeId,
    snap: NodeId,
    thumb: DigitNodes,
    index: DigitNodes,
    grip_fingers: DigitNodes,
    side: f32,
}

impl GlovedHandNodes {
    /// Spawns one sculpted explorer leather glove (`side = -1.0` for left, `+1.0` for right).
    pub fn spawn(scene: &mut Scene, prefix: &str, side: f32, mats: GloveMaterials) -> Self {
        let hand_rings = hand_profile_rings();
        let palm = add_hidden(
            scene,
            loft_rings(&hand_rings, 28, side, 4.2, false, true),
            mats.leather,
            format!("{prefix}-palm"),
        );
        let lining = add_hidden(
            scene,
            build_cuff_lining_mesh(side),
            mats.lining,
            format!("{prefix}-lining"),
        );

        // Merge all 4 saddle-leather panels into 1 single draw call per hand.
        let knuckle_guard = loft_patch(
            &hand_rings[7..=10],
            0.24,
            PI - 0.24,
            20,
            0.0028,
            side,
            4.2,
            true,
        );
        let palm_patch = loft_patch(
            &hand_rings[7..=10],
            PI + 0.30,
            2.0 * PI - 0.30,
            16,
            0.0020,
            side,
            4.2,
            false,
        );
        let thenar_patch = loft_patch(
            &hand_rings[4..=7],
            PI - 0.15,
            PI + 1.25,
            12,
            0.0020,
            side,
            4.2,
            false,
        );
        let wrist_strap = loft_patch(
            &hand_rings[1..=3],
            -0.15,
            PI + 0.15,
            20,
            0.0026,
            side,
            4.2,
            false,
        );
        let guard_panels = add_hidden(
            scene,
            merge_meshes(&[
                (knuckle_guard, Vec3::ZERO, Quat::IDENTITY),
                (palm_patch, Vec3::ZERO, Quat::IDENTITY),
                (thenar_patch, Vec3::ZERO, Quat::IDENTITY),
                (wrist_strap, Vec3::ZERO, Quat::IDENTITY),
            ]),
            mats.guard,
            format!("{prefix}-guard-panels"),
        );
        let snap = spawn_cuff_snap(scene, prefix, side, mats.brass);

        // 1. Opposing 2-segment thumb.
        let thumb = DigitNodes {
            proximal: add_hidden(
                scene,
                loft_phalanx(0.032, 0.0122, 0.0108, 0.0107, 0.0093, side, false),
                mats.leather,
                format!("{prefix}-thumb-prox"),
            ),
            distal: add_hidden(
                scene,
                loft_phalanx(0.028, 0.0105, 0.0091, 0.0088, 0.0074, side, true),
                mats.leather,
                format!("{prefix}-thumb-dist"),
            ),
            pivot: Vec3::new(-side * 0.035, -0.007, 0.006),
            prox_len: 0.032,
            splay_yaw: side * 0.56,
            base_pitch: -0.08,
            is_thumb: true,
        };

        // 2. Independent index finger (proximal + smoothly pre-curved mid/distal loft).
        let index = DigitNodes {
            proximal: add_hidden(
                scene,
                loft_phalanx(0.034, 0.0106, 0.0094, 0.0095, 0.0083, side, false),
                mats.leather,
                format!("{prefix}-index-prox"),
            ),
            distal: add_hidden(
                scene,
                loft_mid_distal(0.023, 0.020, 0.0094, 0.0082, 0.0070, 0.0058, side),
                mats.leather,
                format!("{prefix}-index-dist"),
            ),
            pivot: Vec3::new(-side * 0.025, 0.001, -0.045),
            prox_len: 0.034,
            splay_yaw: side * 0.07,
            base_pitch: -0.04,
            is_thumb: false,
        };

        // 3. Merged middle + ring + pinky grip group (2 draw calls instead of 9!).
        let grip_pivot = Vec3::new(side * 0.011, 0.001, -0.042);
        let grip_specs = [
            // (knuckle_pos, prox, mid, dist, rx, ry, splay, pitch)
            (
                Vec3::new(-side * 0.005, 0.0035, -0.049),
                0.038,
                0.026,
                0.021,
                0.0108,
                0.0096,
                0.0,
                -0.02,
            ),
            (
                Vec3::new(side * 0.013, 0.0015, -0.042),
                0.035,
                0.024,
                0.020,
                0.0102,
                0.0090,
                -side * 0.05,
                -0.04,
            ),
            (
                Vec3::new(side * 0.027, -0.0025, -0.032),
                0.027,
                0.019,
                0.017,
                0.0090,
                0.0080,
                -side * 0.13,
                -0.08,
            ),
        ];
        let mut prox_parts = Vec::with_capacity(3);
        let mut dist_parts = Vec::with_capacity(3);
        let shared_prox_len = 0.034;
        for (knuckle, prox, mid, dist, rx, ry, splay, pitch) in grip_specs {
            let local_off = knuckle - grip_pivot;
            let local_rot = Quat::from_rotation_y(splay) * Quat::from_rotation_x(pitch);
            prox_parts.push((
                loft_phalanx(prox, rx, ry, rx * 0.90, ry * 0.88, side, false),
                local_off,
                local_rot,
            ));
            // Position each distal segment relative to the shared PIP pivot.
            let tip_off = local_off + local_rot * (Vec3::NEG_Z * prox) + Vec3::Z * shared_prox_len;
            dist_parts.push((
                loft_mid_distal(mid, dist, rx * 0.89, ry * 0.87, rx * 0.66, ry * 0.62, side),
                tip_off,
                local_rot,
            ));
        }
        let grip_fingers = DigitNodes {
            proximal: add_hidden(
                scene,
                merge_meshes(&prox_parts),
                mats.leather,
                format!("{prefix}-grip-prox"),
            ),
            distal: add_hidden(
                scene,
                merge_meshes(&dist_parts),
                mats.leather,
                format!("{prefix}-grip-dist"),
            ),
            pivot: grip_pivot,
            prox_len: shared_prox_len,
            splay_yaw: 0.0,
            base_pitch: -0.05,
            is_thumb: false,
        };

        Self {
            palm,
            lining,
            guard_panels,
            snap,
            thumb,
            index,
            grip_fingers,
            side,
        }
    }

    /// Updates all glove panels and articulated digits from an OpenXR controller and active
    /// [`HandVisualBlend`] (zero per-frame heap allocations).
    pub fn update(
        &self,
        scene: &mut Scene,
        ctrl: &XrControllerState,
        state: HandState,
        blend: HandVisualBlend,
        walking: bool,
    ) {
        let show = walking && ctrl.active && ctrl.grip_pose.is_some();
        let (true, Some(XrPose { position, orientation })) = (show, ctrl.grip_pose) else {
            self.set_visible(scene, false);
            return;
        };

        let hand_rot =
            (orientation * grip_to_hand_rotation(self.side) * blend.hand_offset_rot).normalize();
        let hand_pos = position + hand_rot * (GRIP_PALM_OFFSET + blend.hand_offset_pos);
        let live = live_finger_pose(ctrl, state);
        let mut fingers = match blend.fingers {
            Some((target, weight)) => live.lerp(target, weight),
            None => live,
        };
        if matches!(state, HandState::HoldingFlashlight { .. }) {
            fingers.index = (fingers.index + ctrl.trigger * 0.65).min(1.25);
        }
        self.pose_fingers(scene, hand_pos, hand_rot, fingers);
    }

    /// Positions and articulates the glove directly from 3 scalar curls (used by headless previews).
    pub fn pose_explicit(
        &self,
        scene: &mut Scene,
        hand_pos: Vec3,
        hand_rot: Quat,
        index_curl: f32,
        grip_curl: f32,
        thumb_curl: f32,
    ) {
        self.pose_fingers(
            scene,
            hand_pos,
            hand_rot,
            FingerPose {
                thumb: thumb_curl,
                index: index_curl,
                middle: grip_curl,
                ring: (grip_curl * 1.07).min(1.28),
                pinky: (grip_curl * 1.15).min(1.34),
                thumb_oppose: 0.48 + thumb_curl * 0.42,
            },
        );
    }

    fn pose_fingers(&self, scene: &mut Scene, hand_pos: Vec3, hand_rot: Quat, fp: FingerPose) {
        self.set_visible(scene, true);
        for node in [self.palm, self.lining, self.guard_panels, self.snap] {
            if let Some(t) = scene.transform_mut(node) {
                t.position = hand_pos;
                t.rotation = hand_rot;
            }
        }
        let grip_avg = (fp.middle + fp.ring + fp.pinky) / 3.0;
        self.pose_digit(scene, hand_pos, hand_rot, &self.thumb, fp.thumb, fp.thumb_oppose);
        self.pose_digit(scene, hand_pos, hand_rot, &self.index, fp.index, 0.0);
        self.pose_digit(scene, hand_pos, hand_rot, &self.grip_fingers, grip_avg, 0.0);
    }

    fn pose_digit(
        &self,
        scene: &mut Scene,
        hand_pos: Vec3,
        hand_rot: Quat,
        d: &DigitNodes,
        curl: f32,
        thumb_oppose: f32,
    ) {
        let base_rot = if d.is_thumb {
            Quat::from_rotation_y(d.splay_yaw)
                * Quat::from_rotation_z(self.side * (0.42 + thumb_oppose * 0.48))
                * Quat::from_rotation_x(d.base_pitch - curl * 0.50)
        } else {
            Quat::from_rotation_y(d.splay_yaw) * Quat::from_rotation_x(d.base_pitch - curl * 0.68)
        };
        let prox_rot = (hand_rot * base_rot).normalize();
        let prox_pos = hand_pos + hand_rot * d.pivot;
        if let Some(t) = scene.transform_mut(d.proximal) {
            t.position = prox_pos;
            t.rotation = prox_rot;
        }
        let dist_bend = if d.is_thumb { -curl * 0.58 } else { -curl * 0.88 };
        let dist_rot = (prox_rot * Quat::from_rotation_x(dist_bend)).normalize();
        let dist_pos = prox_pos + prox_rot * (Vec3::NEG_Z * d.prox_len);
        if let Some(t) = scene.transform_mut(d.distal) {
            t.position = dist_pos;
            t.rotation = dist_rot;
        }
    }

    fn set_visible(&self, scene: &mut Scene, visible: bool) {
        for node in [
            self.palm,
            self.lining,
            self.guard_panels,
            self.snap,
            self.thumb.proximal,
            self.thumb.distal,
            self.index.proximal,
            self.index.distal,
            self.grip_fingers.proximal,
            self.grip_fingers.distal,
        ] {
            scene.set_visible(node, visible);
        }
    }
}

fn live_finger_pose(ctrl: &XrControllerState, state: HandState) -> FingerPose {
    let (index, grip, thumb) = match state {
        HandState::HoverDistance { .. } => (
            0.05,
            0.52 + ctrl.squeeze * 0.58,
            0.32 + ctrl.squeeze * 0.34,
        ),
        HandState::OperatingFixture { .. } => (0.84 + ctrl.trigger * 0.24, 1.04, 0.68),
        _ => (
            0.28 + ctrl.trigger * 0.94,
            0.36 + ctrl.squeeze * 0.90,
            0.26 + (ctrl.squeeze.max(ctrl.trigger)) * 0.48,
        ),
    };
    FingerPose {
        thumb,
        index,
        middle: grip,
        ring: (grip * 1.07).min(1.28),
        pinky: (grip * 1.15).min(1.34),
        thumb_oppose: 0.25 + thumb * 0.65,
    }
}

/// 13-ring anatomical hand profile (tailored cuff -> pleated wrist -> thenar/hypothenar swell ->
/// cupped palm -> curved metacarpal arch stepping back `1.8 cm` from middle to pinky).
fn hand_profile_rings() -> [RingSpec; 13] {
    let base = RingSpec::oval(0.0, Vec2::ZERO, 0.03, 0.02);
    [
        RingSpec {
            z: 0.092,
            center: Vec2::new(0.0, -0.002),
            rx: 0.0335,
            ry: 0.0240,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.082,
            center: Vec2::new(0.0, -0.0015),
            rx: 0.0330,
            ry: 0.0235,
            squircle: 0.24,
            ..base
        },
        RingSpec {
            z: 0.072,
            center: Vec2::new(0.0, -0.001),
            rx: 0.0318,
            ry: 0.0225,
            squircle: 0.26,
            ..base
        },
        RingSpec {
            z: 0.060,
            center: Vec2::new(-0.0005, -0.001),
            rx: 0.0305,
            ry: 0.0212,
            squircle: 0.28,
            pleats: 0.0014,
            ..base
        },
        RingSpec {
            z: 0.044,
            center: Vec2::new(-0.002, -0.001),
            rx: 0.0345,
            ry: 0.0195,
            dorsal_arch: 0.0015,
            palm_cup: 0.14,
            squircle: 0.34,
            thenar: 0.0040,
            hypothenar: 0.0025,
            pleats: 0.0008,
            ..base
        },
        RingSpec {
            z: 0.026,
            center: Vec2::new(-0.0045, -0.0005),
            rx: 0.0400,
            ry: 0.0178,
            dorsal_arch: 0.0025,
            palm_cup: 0.24,
            squircle: 0.38,
            z_slope_x: 0.002,
            thenar: 0.0072,
            hypothenar: 0.0038,
            ..base
        },
        RingSpec {
            z: 0.008,
            center: Vec2::new(-0.005, 0.0),
            rx: 0.0435,
            ry: 0.0162,
            dorsal_arch: 0.0035,
            palm_cup: 0.30,
            squircle: 0.42,
            z_slope_x: 0.0045,
            z_arch_x: 0.003,
            thenar: 0.0060,
            hypothenar: 0.0028,
            ..base
        },
        RingSpec {
            z: -0.010,
            center: Vec2::new(-0.002, 0.0005),
            rx: 0.0415,
            ry: 0.0148,
            dorsal_arch: 0.0045,
            palm_cup: 0.34,
            squircle: 0.44,
            z_slope_x: 0.0070,
            z_arch_x: 0.0055,
            thenar: 0.0020,
            hypothenar: 0.0015,
            ..base
        },
        RingSpec {
            z: -0.026,
            center: Vec2::new(0.0, 0.001),
            rx: 0.0405,
            ry: 0.0142,
            dorsal_arch: 0.0052,
            palm_cup: 0.28,
            squircle: 0.46,
            z_slope_x: 0.0085,
            z_arch_x: 0.0075,
            ..base
        },
        RingSpec {
            z: -0.039,
            center: Vec2::new(0.0005, 0.001),
            rx: 0.0392,
            ry: 0.0134,
            dorsal_arch: 0.0048,
            palm_cup: 0.20,
            squircle: 0.44,
            z_slope_x: 0.0092,
            z_arch_x: 0.0088,
            ..base
        },
        RingSpec {
            z: -0.046,
            center: Vec2::new(0.0005, 0.0005),
            rx: 0.0365,
            ry: 0.0112,
            dorsal_arch: 0.0036,
            palm_cup: 0.12,
            squircle: 0.38,
            z_slope_x: 0.0095,
            z_arch_x: 0.0092,
            ..base
        },
        RingSpec {
            z: -0.051,
            center: Vec2::new(0.0, 0.0),
            rx: 0.0300,
            ry: 0.0075,
            dorsal_arch: 0.0020,
            squircle: 0.30,
            z_slope_x: 0.0090,
            z_arch_x: 0.0085,
            ..base
        },
        RingSpec {
            z: -0.053,
            center: Vec2::new(0.0, 0.0),
            rx: 0.0180,
            ry: 0.0035,
            dorsal_arch: 0.0010,
            squircle: 0.20,
            z_slope_x: 0.0080,
            z_arch_x: 0.0075,
            ..base
        },
    ]
}

/// Slim recessed dark interior cuff lining (dark shadowed void inside the tailored wrist cuff).
fn build_cuff_lining_mesh(side: f32) -> MeshData {
    let base = RingSpec::oval(0.0, Vec2::new(0.0, -0.002), 0.03, 0.02);
    let rings = [
        RingSpec {
            z: 0.064,
            rx: 0.024,
            ry: 0.016,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.091,
            rx: 0.0305,
            ry: 0.0212,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.093,
            rx: 0.0334,
            ry: 0.0239,
            squircle: 0.22,
            ..base
        },
    ];
    loft_rings(&rings, 28, side, 3.0, true, false)
}

/// Small `10 mm` diameter dark burnished antique bronze-brass snap stud on the dorsal wrist strap.
fn spawn_cuff_snap(
    scene: &mut Scene,
    prefix: &str,
    side: f32,
    brass: StandardMaterial,
) -> NodeId {
    let mut parts = Parts::new();
    let x = -side * 0.009;
    let y = 0.0252;
    let z = 0.072;
    parts
        .cone(
            Vec3::new(x, y, z),
            Vec3::new(x, y + 0.0024, z),
            0.0052,
            0.0044,
            14,
        )
        .ring(Vec3::new(x, y + 0.0012, z), Vec3::Y, 0.0050, 0.0009);
    add_hidden(scene, parts.mesh(), brass, format!("{prefix}-snap"))
}

fn add_hidden(scene: &mut Scene, mesh: MeshData, mat: StandardMaterial, name: String) -> NodeId {
    let node = scene.add(
        Mesh::new(Geometry::custom(mesh), mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}
