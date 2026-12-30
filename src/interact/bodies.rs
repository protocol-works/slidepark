//! The rigid bodies of loose and fixed things, and when one of them hits a mark.

use relic::physics::{PhysicsShape, RigidBody};
use relic::prelude::*;

use super::fall::{self, Fall};
use super::spec::{Gameplay, Item, Pose3};
use crate::zone::Collider;

/// Slowest blow that counts as hitting a mark, metres per second.
const STRIKE_SPEED: f32 = 1.4;
/// Seconds before the same mark can be hit again.
pub(super) const STRIKE_PAUSE: f32 = 0.45;

/// A fixed body for `collider`.
pub(super) fn fixed_body(collider: &Collider) -> RigidBody {
    match collider {
        Collider::Box {
            center,
            half_extents,
            rotation,
        } => RigidBody::fixed(PhysicsShape::box_shape(
            half_extents.abs().max(Vec3::splat(0.005)),
        ))
        .with_position(*center)
        .with_rotation(*rotation),
        Collider::Mesh {
            mesh,
            position,
            rotation,
            scale,
        } => RigidBody::fixed(PhysicsShape::trimesh_scaled(mesh.clone(), *scale))
            .with_position(*position)
            .with_rotation(*rotation),
    }
}

/// A rigid body for `item` at `pose`, which falls as `said` or, if nothing is, as it is its nature.
pub(super) fn loose_body(item: &Item, said: Option<Fall>, pose: Pose3) -> RigidBody {
    let fall = said.unwrap_or_else(|| fall::of(item));
    let nature = item.nature;
    let half = item.half.abs().max(Vec3::splat(0.01));
    let shape = if nature.ball {
        PhysicsShape::sphere(half.x)
    } else {
        PhysicsShape::box_shape(half)
    };
    // The air holds a drifting thing back more than a falling one, and a ball rolls on.
    let (linear, angular) = match nature {
        _ if fall.weight == 0.0 => (0.75, 0.5),
        n if n.ball => (0.16, 0.3),
        _ => (0.08, 0.6),
    };
    RigidBody::dynamic(shape, item.mass.max(0.05))
        .with_position(pose.position)
        .with_rotation(pose.rotation)
        .with_friction(0.85)
        .with_restitution(nature.bounce)
        .with_damping(linear, angular)
        .with_gravity_scale(fall.upright())
}

/// The mark that `item` hits on its way from `from` to `to` in `dt` seconds. `since` is how long
/// ago each was last hit.
pub(super) fn struck(
    gameplay: &Gameplay,
    item: &Item,
    from: Vec3,
    to: Vec3,
    dt: f32,
    since: &[f32],
) -> Option<usize> {
    let path = to - from;
    if path.length() < STRIKE_SPEED * dt {
        return None;
    }
    let reach = item.half.abs().min_element() + 0.03;
    gameplay.marks.iter().zip(since).position(|(mark, since)| {
        let along = (mark.centre - from).dot(path) / path.length_squared();
        let nearest = from + path * along.clamp(0.0, 1.0);
        *since >= STRIKE_PAUSE && nearest.distance(mark.centre) < mark.radius + reach
    })
}
