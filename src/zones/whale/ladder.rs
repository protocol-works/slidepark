//! The ladder against the back wall, next to the hooter that somebody was fixing. It does not stand
//! quite straight: pushed, it goes over along the wall until the hooter's board stops it.

use relic::prelude::*;

use super::hooter;
use super::kit::{self, Batch};
use super::{Set, WALL_Z};
use crate::zone::Collider;

/// Where it stands, and where its head leans on the wall.
pub const FOOT: Vec3 = Vec3::new(-0.85, 0.0, -10.15);
const HEAD: Vec3 = Vec3::new(FOOT.x, 4.55, -WALL_Z + 0.14);
/// Half its width over the rails.
const HALF: f32 = 0.218;
/// How long it takes to go over.
pub const FALLS: f32 = 0.85;

/// How far over it goes before its side meets the corner of the board.
pub fn over() -> f32 {
    let (x, y) = hooter::corner();
    let reach = Vec2::new(x - FOOT.x, y).length();
    // The right-hand rail runs beside the line through the foot about which it turns.
    (x - FOOT.x).atan2(y) - (HALF / reach).asin()
}

/// Where a hand would push it.
pub fn focus() -> Vec3 {
    Vec3::new(FOOT.x, 1.45, FOOT.z - 0.20)
}

/// What a push turns, and what then rattles in that.
#[derive(Clone)]
pub struct Ladder {
    pub turns: NodeId,
    pub rattles: NodeId,
    pub parts: Vec<NodeId>,
}

/// Builds it about its foot.
pub fn build(set: &mut Set<'_, '_>) -> Ladder {
    let turns = set.scene.add_group(
        "ladder-foot",
        Transform {
            position: FOOT,
            ..Transform::IDENTITY
        },
    );
    let rattles = set
        .scene
        .add_group_to(turns, "ladder-rattle", Transform::IDENTITY);
    let way = HEAD - FOOT;
    let (up, long) = (way.normalize(), way.length());
    let turn = Quat::from_rotation_arc(Vec3::Y, up);
    let mut rails = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let middle = up * (long * 0.5) + Vec3::X * (side * (HALF - 0.013));
        rails.block(Vec3::new(0.026, long, 0.066), 0.004, middle, turn);
    }
    for k in 1..(long / 0.28) as usize {
        let p = up * (k as f32 * 0.28);
        rails.rod(p - Vec3::X * 0.20, p + Vec3::X * 0.20, 0.0145, 10);
    }
    let mut feet = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let at = Vec3::new(side * (HALF - 0.013), 0.024, 0.0);
        feet.block(Vec3::new(0.034, 0.05, 0.085), 0.006, at, Quat::IDENTITY);
    }
    let mut parts = Vec::new();
    for (batch, look, name) in [
        (rails, set.mats.galv, "ladder"),
        (feet, set.stuff.matt(0x17181a), "ladder-feet"),
    ] {
        for mesh in batch.finish() {
            let mesh = Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_cast_shadow(name == "ladder");
            parts.push(kit::child(&mut set.scene, rattles, mesh));
        }
    }
    set.probe_lit.extend(&parts);
    set.colliders.push(Collider::aabb(
        FOOT - Vec3::new(0.24, 0.0, 0.75),
        FOOT + Vec3::new(0.24, 2.2, 0.05),
    ));
    Ladder {
        turns,
        rattles,
        parts,
    }
}

#[cfg(test)]
mod check {
    use super::*;

    /// It goes over far enough to be seen, and its rail comes to lie against the board.
    #[test]
    fn it_comes_to_rest_on_the_hooter() {
        let turn = over();
        assert!((0.10..0.30).contains(&turn), "{turn}");
        let (x, y) = hooter::corner();
        let side = Vec2::new(turn.cos(), -turn.sin());
        let gap = Vec2::new(x - FOOT.x, y).dot(side) - HALF;
        assert!(gap.abs() < 0.01, "{gap}");
    }
}
