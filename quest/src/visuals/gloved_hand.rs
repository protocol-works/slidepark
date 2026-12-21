//! Studio-grade articulated explorer leather-gloved VR hands modeled from real hand anatomy
//! (`19 cm` metric scale) and the leather glove reference sheet.
//!
//! Optimized for mobile VR draw-call budgets (`14` nodes/hand, `28` total — down from `42`):
//! - All 4 burnished saddle-leather panels (dorsal knuckle guard, palm grip patch, thenar patch,
//!   and wrap wrist strap) are merged into a single `guard_panels` draw call.
//! - Each of the 5 digits (`thumb`, `index`, `middle`, `ring`, `pinky`) articulates independently
//!   around its own exact anatomical MCP and PIP spherical joint centers so every finger stays
//!   seamlessly connected to the palm and proximal phalanx at all curl angles (`0.0..=1.2`).
//! - Every node sets `cast_shadow = false` and `reflect_in_mirrors = false`.

mod profile;

use std::f32::consts::PI;

use relic::prelude::*;
use relic_xr::{XrControllerState, XrPose};

use super::MeshMemo;
use super::loft::{RingSpec, loft_mid_distal, loft_patch, loft_phalanx, loft_rings, merge_meshes};
use crate::hands::{FingerPose, HandState, HandVisualBlend};
use profile::{build_cuff_lining_mesh, hand_profile_rings, spawn_cuff_snap};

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

/// Pre-spawned nodes for one articulated sculpted leather-gloved hand (`14` draw calls total).
pub struct GlovedHandNodes {
    palm: NodeId,
    lining: NodeId,
    guard_panels: NodeId,
    snap: NodeId,
    thumb: DigitNodes,
    index: DigitNodes,
    middle: DigitNodes,
    ring: DigitNodes,
    pinky: DigitNodes,
    side: f32,
}

impl GlovedHandNodes {
    /// Spawns one sculpted explorer leather glove (`side = -1.0` for left, `+1.0` for right).
    pub fn spawn(scene: &mut Scene, prefix: &str, side: f32, mats: GloveMaterials) -> Self {
        Self::spawn_shared(scene, &mut MeshMemo::default(), prefix, side, mats)
    }

    /// [`Self::spawn`], taking the geometry from `memo` when it was built there before, so that
    /// every zone scene shares one set of glove meshes.
    pub fn spawn_shared(
        scene: &mut Scene,
        memo: &mut MeshMemo,
        prefix: &str,
        side: f32,
        mats: GloveMaterials,
    ) -> Self {
        let hand_rings = hand_profile_rings();
        let palm = add_hidden(
            scene,
            memo,
            || loft_rings(&hand_rings, 28, side, 4.2, false, true),
            mats.leather,
            format!("{prefix}-palm"),
        );
        let lining = add_hidden(
            scene,
            memo,
            || build_cuff_lining_mesh(side),
            mats.lining,
            format!("{prefix}-lining"),
        );

        // Merge all 4 saddle-leather panels into 1 single draw call per hand.
        let guard_panels = add_hidden(
            scene,
            memo,
            || guard_panels_mesh(&hand_rings, side),
            mats.guard,
            format!("{prefix}-guard-panels"),
        );
        let snap = spawn_cuff_snap(scene, memo, prefix, side, mats.brass);

        // 1. Opposing 2-segment thumb.
        let thumb = DigitNodes {
            proximal: add_hidden(
                scene,
                memo,
                || loft_phalanx(0.032, 0.0122, 0.0108, 0.0107, 0.0093, side, false),
                mats.leather,
                format!("{prefix}-thumb-prox"),
            ),
            distal: add_hidden(
                scene,
                memo,
                || loft_phalanx(0.028, 0.0105, 0.0091, 0.0088, 0.0074, side, true),
                mats.leather,
                format!("{prefix}-thumb-dist"),
            ),
            pivot: Vec3::new(-side * 0.035, -0.007, 0.006),
            prox_len: 0.032,
            splay_yaw: side * 0.56,
            base_pitch: -0.08,
            is_thumb: true,
        };

        // 2. Four independently articulated fingers (`index`, `middle`, `ring`, `pinky`), each
        // rotating around its own exact anatomical MCP knuckle and PIP hinge along the curved
        // metacarpal arch so zero joint shear or ulnar detachment can occur at any curl angle.
        let mut spawn_finger = |scene: &mut Scene,
                            tag: &str,
                            pivot: Vec3,
                            (prox, mid, dist): (f32, f32, f32),
                            (rx, ry): (f32, f32),
                            splay_yaw: f32,
                            base_pitch: f32| DigitNodes {
            proximal: add_hidden(
                scene,
                memo,
                || loft_phalanx(prox, rx, ry, rx * 0.90, ry * 0.88, side, false),
                mats.leather,
                format!("{prefix}-{tag}-prox"),
            ),
            distal: add_hidden(
                scene,
                memo,
                || loft_mid_distal(mid, dist, rx * 0.89, ry * 0.87, rx * 0.66, ry * 0.62, side),
                mats.leather,
                format!("{prefix}-{tag}-dist"),
            ),
            pivot,
            prox_len: prox,
            splay_yaw,
            base_pitch,
            is_thumb: false,
        };
        let index = spawn_finger(
            scene,
            "index",
            Vec3::new(-side * 0.0255, 0.0008, -0.0435),
            (0.034, 0.023, 0.019),
            (0.0105, 0.0094),
            side * 0.06,
            -0.04,
        );
        let middle = spawn_finger(
            scene,
            "middle",
            Vec3::new(-side * 0.0065, 0.0024, -0.0475),
            (0.037, 0.025, 0.020),
            (0.0108, 0.0096),
            0.0,
            -0.03,
        );
        let ring = spawn_finger(
            scene,
            "ring",
            Vec3::new(side * 0.0115, 0.0012, -0.0415),
            (0.034, 0.023, 0.019),
            (0.0102, 0.0090),
            -side * 0.04,
            -0.04,
        );
        let pinky = spawn_finger(
            scene,
            "pinky",
            Vec3::new(side * 0.0262, -0.0010, -0.0295),
            (0.027, 0.0185, 0.0165),
            (0.0092, 0.0082),
            -side * 0.09,
            -0.06,
        );

        Self {
            palm,
            lining,
            guard_panels,
            snap,
            thumb,
            index,
            middle,
            ring,
            pinky,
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

        let (hand_pos, hand_rot) = if let Some(attached) = blend.world_pose {
            (attached.position, attached.rotation)
        } else {
            let rot = (orientation * grip_to_hand_rotation(self.side) * blend.hand_offset_rot)
                .normalize();
            let pos = position + rot * (GRIP_PALM_OFFSET + blend.hand_offset_pos);
            (pos, rot)
        };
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
        self.pose_digit(scene, hand_pos, hand_rot, &self.thumb, fp.thumb, fp.thumb_oppose);
        self.pose_digit(scene, hand_pos, hand_rot, &self.index, fp.index, 0.0);
        self.pose_digit(scene, hand_pos, hand_rot, &self.middle, fp.middle, 0.0);
        self.pose_digit(scene, hand_pos, hand_rot, &self.ring, fp.ring, 0.0);
        self.pose_digit(scene, hand_pos, hand_rot, &self.pinky, fp.pinky, 0.0);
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
            // Natural metacarpal adduction: outer fingers converge gently inward as the fist closes.
            let adduction = 1.0 - curl.clamp(0.0, 1.15) * 0.72;
            Quat::from_rotation_y(d.splay_yaw * adduction)
                * Quat::from_rotation_x(d.base_pitch - curl * 0.68)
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
            self.middle.proximal,
            self.middle.distal,
            self.ring.proximal,
            self.ring.distal,
            self.pinky.proximal,
            self.pinky.distal,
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
        HandState::DistanceLock { .. } => (0.18 + ctrl.trigger * 0.32, 0.78, 0.52),
        HandState::InFlight { .. } => (0.22, 0.30, 0.28),
        HandState::AttachedWheel { .. } | HandState::AttachedLever { .. } => (0.94, 0.98, 0.68),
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

pub(super) fn add_hidden(
    scene: &mut Scene,
    memo: &mut MeshMemo,
    mesh: impl FnOnce() -> MeshData,
    mat: StandardMaterial,
    name: String,
) -> NodeId {
    let geometry = memo.geometry(&name, mesh);
    let node = scene.add(
        Mesh::new(geometry, mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

/// All 4 saddle-leather panels of one glove (dorsal knuckle guard, palm grip patch, thenar patch
/// and wrist strap), merged into one mesh.
fn guard_panels_mesh(hand_rings: &[RingSpec], side: f32) -> MeshData {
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
    merge_meshes(&[
        (knuckle_guard, Vec3::ZERO, Quat::IDENTITY),
        (palm_patch, Vec3::ZERO, Quat::IDENTITY),
        (thenar_patch, Vec3::ZERO, Quat::IDENTITY),
        (wrist_strap, Vec3::ZERO, Quat::IDENTITY),
    ])
}
