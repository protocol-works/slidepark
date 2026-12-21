//! Scene-graph and mesh bounding-box kinematics helpers for [`super::VrMechanism`] extraction.

use relic::prelude::*;

use super::VrMechanism;
use crate::interact::spec::{EffectKind, Gameplay, Trigger};

pub(super) fn find_lever_turn(
    scene: &Scene,
    gameplay: &Gameplay,
    trigger: Trigger,
    parts: &[NodeId],
    fallback_focus: Vec3,
    current_k: f32,
    reversible: bool,
) -> Option<VrMechanism> {
    // Pick the rotating part >= 8.5 cm whose rest handle tip lies closest to `fallback_focus`
    // (`<= + 0.02` tie-break preserves later handle-bar parts such as Depot's switch crossbar,
    // while avoiding top-mounted locker number plates far above the door handle).
    let mut best: Option<(f32, Vec3, Vec3, f32, Vec3)> = None;
    for &part in parts {
        for effect in &gameplay.effects {
            if effect.trigger == trigger
                && let EffectKind::Turn {
                    node,
                    base,
                    axis,
                    angle,
                } = effect.kind
                && node == part
                && angle.abs() > 0.05
            {
                let pivot = node_world_pos(scene, node).unwrap_or(fallback_focus);
                let ax = axis.normalize_or(Vec3::X);
                // Tiny `< 8.5 cm` wall rocker toggles (e.g. Landing Hall's Bakelite light switch)
                // behave as tactile fingertip push-buttons (`VrMechanism::Button`), while real
                // `>= 8.5 cm` levers, knife switches, and locker doors expose a physical pull arc.
                let Some(grip_offset) = mesh_far_tip(scene, node)
                    .map(|local_tip| base * local_tip)
                    .filter(|off| (off - ax * off.dot(ax)).length() >= 0.085)
                else {
                    continue;
                };
                let dist = (pivot + grip_offset).distance(fallback_focus);
                if best.is_none_or(|(best_d, ..)| dist <= best_d + 0.02) {
                    best = Some((dist, pivot, ax, angle, grip_offset));
                }
            }
        }
    }
    let (_, pivot, axis, angle, grip_offset) = best?;
    Some(VrMechanism::Lever {
        pivot,
        axis,
        angle,
        grip_offset,
        current_k,
        reversible,
    })
}

pub(super) fn mesh_rim_radius(scene: &Scene, node: NodeId, axis: Vec3) -> Option<f32> {
    let entry = scene.meshes().iter().find(|m| m.node == node)?;
    let Geometry::Custom(data) = &entry.geometry else {
        return None;
    };
    let aabb = data.local_aabb()?;
    let rot = node_world_rot(scene, node).unwrap_or(Quat::IDENTITY);
    let u = ortho_unit(axis);
    let v = axis.cross(u).normalize_or(Vec3::Y);
    let c = rot * aabb.center();
    let h = aabb.half_extents();
    let rx = rot * Vec3::X;
    let ry = rot * Vec3::Y;
    let rz = rot * Vec3::Z;
    let support = |dir: Vec3| {
        c.dot(dir).abs()
            + h.x * rx.dot(dir).abs()
            + h.y * ry.dot(dir).abs()
            + h.z * rz.dot(dir).abs()
    };
    let r = support(u).max(support(v));
    (r > 1e-2).then(|| (r - 0.013).max(0.032))
}

fn mesh_far_tip(scene: &Scene, node: NodeId) -> Option<Vec3> {
    let entry = scene.meshes().iter().find(|m| m.node == node)?;
    let Geometry::Custom(data) = &entry.geometry else {
        return None;
    };
    let aabb = data.local_aabb()?;
    let c = aabb.center();
    let h = aabb.half_extents();
    if h.max_element() < 1e-3 && c.length() < 1e-3 {
        return None;
    }
    if c.length() >= h.max_element() * 0.65 {
        return Some(c);
    }
    let axis_tip = |lo: f32, hi: f32, mid: f32| {
        if hi.abs() > lo.abs() * 2.2 {
            hi * 0.88
        } else if lo.abs() > hi.abs() * 2.2 {
            lo * 0.88
        } else {
            mid
        }
    };
    Some(Vec3::new(
        axis_tip(aabb.min.x, aabb.max.x, c.x),
        axis_tip(aabb.min.y, aabb.max.y, c.y),
        axis_tip(aabb.min.z, aabb.max.z, c.z),
    ))
}

pub(super) fn node_world_pos(scene: &Scene, node: NodeId) -> Option<Vec3> {
    scene
        .graph()
        .is_live(node)
        .then(|| scene.world_matrix(node).to_scale_rotation_translation().2)
}

pub(super) fn node_world_rot(scene: &Scene, node: NodeId) -> Option<Quat> {
    scene
        .graph()
        .is_live(node)
        .then(|| scene.world_matrix(node).to_scale_rotation_translation().1)
}

pub(super) fn ortho_unit(axis: Vec3) -> Vec3 {
    let seed = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    axis.cross(seed).normalize_or(Vec3::X)
}
