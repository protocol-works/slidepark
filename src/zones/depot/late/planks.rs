//! The boards that lie over the two inspection pits on the last evening, in every year: whoever goes to and fro between
//! the queue and the shelf looks at people, and not at the floor.

use relic::prelude::*;

use super::super::TRACKS;
use super::super::floor::{PIT_HALF, PITS};
use super::Kit;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How thick they are, how wide each is with the gap to the next, and how far they lie over the edge of a pit.
const THICK: f32 = 0.036;
const WIDE: f32 = 0.235;
const OVER: f32 = 0.10;

/// What one walks on: a slab over either pit.
pub fn solids() -> [(Vec3, Vec3); 2] {
    PITS.map(|pit| {
        let half = PIT_HALF + OVER;
        let x = TRACKS[pit.track];
        (Vec3::new(x - half, -0.12, pit.z0 - 0.12), Vec3::new(x + half, THICK, pit.z1 + 0.12))
    })
}

/// The boards. No two are quite as long or lie quite straight, and three battens hold them together from below.
pub fn planks(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut wood = Parts::new();
    for (from, to) in solids() {
        let (middle, wide) = ((from.x + to.x) * 0.5, to.x - from.x);
        let count = ((to.z - from.z) / WIDE).round().max(1.0);
        let each = (to.z - from.z) / count;
        for k in 0..count as u32 {
            // From one to the next by a turn that never comes round again.
            let turn = k as f32 * 2.399 + middle;
            let (off, lean) = (0.016 * turn.sin(), 0.010 * (turn * 1.7).cos());
            let at = Vec3::new(middle + off, THICK * 0.5, from.z + each * (k as f32 + 0.5));
            let size = Vec3::new(wide - 0.02 * (turn * 0.9).sin().abs(), THICK, each - 0.006);
            wood.cuboid(size, at, Quat::from_rotation_y(lean));
        }
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    wood.spawn(scene, kit.timber, "pit-planks", still)
}
