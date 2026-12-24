//! The sun on the brass of the key, while it hangs where one can take it. All the other keys in the air are only
//! pictures of it, and have none.

use relic::prelude::*;

use super::mats::Works;
use super::state::Cutting;
use crate::interact::kit::Parts;

/// How far its rays go, how thick they are, and how far over the middle of the key it sits.
const RAYS: (f32, f32) = (0.105, 0.0035);
const RING: f32 = 0.045;
/// How it grows and shrinks: slowly, in radians per second, and never to nothing.
const BREATHES: f32 = 1.1;
/// How fast it turns, in radians per second.
const TURNS: f32 = 0.35;

/// Builds it, out of sight.
pub fn build(works: &mut Works<'_>) -> NodeId {
    let (long, thin) = RAYS;
    let mut star = Parts::new();
    for half in [
        Vec3::new(long, thin, thin),
        Vec3::new(thin, long, thin),
        Vec3::new(thin, thin, long),
    ] {
        star.egg(half, Vec3::ZERO, Quat::IDENTITY);
    }
    let sun = StandardMaterial::from_hex(0xffe7ae)
        .with_roughness(0.6)
        .with_emissive(1.4);
    let node = works.mover(star, sun, "cutting-glint", Vec3::ZERO);
    works.unshaded(node);
    works.scene.set_visible(node, false);
    node
}

/// Draws it as `room` has it.
pub fn draw(node: NodeId, scene: &mut Scene, room: &Cutting, time: f32) {
    let at = room.key_to_take();
    scene.set_visible(node, at.is_some());
    if let (Some(at), Some(place)) = (at, scene.transform_mut(node)) {
        place.position = at + Vec3::Y * RING;
        place.rotation = Quat::from_rotation_y(TURNS * time);
        place.scale = Vec3::splat(0.7 + 0.3 * (BREATHES * time).sin());
    }
}
