//! A boat that somebody has folded out of the newspaper. It is the one dry thing in the pool: it goes
//! up on the water that springs back, and stands on it as long as time does.

use std::f32::consts::PI;

use relic::prelude::*;

use super::mats::{Works, place};
use super::plan::{Bay, ease};
use super::state::Cutting;
use super::take::{self, RIM};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Where it lies before that, and from when on the water draws it in.
const LIES: Vec3 = Vec3::new(-4.75, 0.0, -1.15);
const DRAWN: f32 = 6.9;
/// Half of its length, and of its width.
const HALF: Vec2 = Vec2::new(0.19, 0.075);

/// Folds it out of `paper` and puts it on the water.
pub fn build(works: &mut Works<'_>, paper: StandardMaterial) -> NodeId {
    let mut boat = Parts::new();
    for side in [-1.0_f32, 1.0] {
        boat.sheet(12, 3, |u, v| {
            let along = (2.0 * u - 1.0) * side;
            // From the keel, which is short, up to the edge, which runs up to both its ends.
            let x = along * HALF.x * (0.45 + 0.55 * v);
            let y = v * (0.062 + 0.050 * along * along);
            let z = side * HALF.y * (0.18 + 0.82 * v) * (1.0 - along.abs().powf(1.6));
            (Vec3::new(x, y, z), [0.1 + 0.8 * u, 0.55 - 0.3 * v])
        });
        // And half of what stands up in the middle of it.
        boat.sheet(2, 1, |u, v| {
            let along = (2.0 * u - 1.0) * side * (1.0 - v);
            let z = side * 0.010 * (1.0 - v);
            (
                Vec3::new(along * 0.092, 0.035 + 0.135 * v, z),
                [0.3 + 0.4 * u, 0.9 - 0.3 * v],
            )
        });
    }
    works.mover(boat, paper.with_double_sided(true), "cutting-boat", LIES)
}

/// Where it is at `t`.
pub fn boat(t: f32) -> Pose3 {
    let lands = take::lands(RIM);
    let leaves = 2.0 * take::SPRING - lands;
    let on = take::lump(RIM, t.clamp(leaves, lands));
    let on = on.with_y(on.y.max(0.0)) + Vec3::new(-0.20, 0.0, 0.10);
    let at = LIES.lerp(on, ease(t, DRAWN, leaves));
    // It bobs as the rings go under it, and turns a little with them.
    let wet = 1.0 - (at.y * 8.0).min(1.0);
    let rocks = wet * ease(t, 5.4, 6.4) * (1.0 - ease(t, 10.5, 15.0));
    let turn = Quat::from_rotation_y(0.7 + 0.12 * t + 0.5 * ease(t, DRAWN, lands))
        * Quat::from_rotation_z(0.14 * rocks * (t * 3.1).sin());
    let up = 0.012 + 0.018 * rocks * (t * 2.3 + PI).sin() - super::set::LOWER * wet;
    Pose3::new(at + Vec3::Y * up, turn)
}

/// Draws it as `room` has it.
pub fn draw(node: NodeId, scene: &mut Scene, room: &Cutting) {
    place(scene, node, boat(room.shown(Bay::Pool)));
}
