//! The steps of the late tram. The car hangs higher than anybody can climb, so at either end of its side a step lets
//! itself down: four treads that hang from one another by chains, one after the other, each of them wider than the last
//! and round it, so that one gets up them from ahead and from both sides.

use std::f32::consts::FRAC_PI_2;

use relic::core::math::hash;
use relic::core::torus_mesh;
use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::Kit;
use super::queue::DOORS;
use super::sparing::board;
use super::state::{LIFT, ease};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;

/// How many treads there are before a door, how deep each is, and how much lower than the last.
pub const TREADS: usize = 4;
/// And before both.
pub const ALL: usize = TREADS * DOORS.len();
const DEEP: f32 = 0.30;
const LOWER: f32 = (LIFT + tram::STEP) / (TREADS + 1) as f32;
/// Half as wide as the doorway they lead to.
const HALF: f32 = 0.47;
/// The outer edge of the step the car has anyway.
const EDGE: f32 = TRACKS[1] - tram::HALF_WID - 0.36;
/// Seconds each takes, and from one to the next.
const TAKES: f32 = 1.5;
const NEXT: f32 = 0.55;
/// Seconds until the last of them is down.
pub const DOWN: f32 = TAKES + NEXT * (TREADS - 1) as f32;
/// So long the first of them has been on its way when it first looks out from under the car.
pub const PEEPS: f32 = 0.35;
/// How far it is on its way when the light in its edge comes on.
const LIGHTS: f32 = 0.25;
/// How thick a tread is.
const THICK: f32 = 0.045;
/// The boards of a tread: one ahead and one to either side. The first has none at its sides.
const BOARDS: usize = 3;
/// The chains of a tread: from its two corners, and from where its sides end under the car.
const CHAINS: usize = 4;

/// Where tread `k` is before the door at `z`, the middle of the top of its front, `t` seconds after they began to come
/// down.
fn tread(k: usize, z: f32, t: f32) -> Vec3 {
    let since = out(k, t);
    let k = k as f32;
    let under = Vec3::new(EDGE + 0.18, tram::STEP + LIFT - 0.07 - 0.05 * k, z);
    let there = Vec3::new(EDGE - DEEP * (k + 0.5), tram::STEP + LIFT - LOWER * (k + 1.0), z);
    // Out from under the car's own step first, and then down.
    let (out, down) = (ease(since * 1.8), ease((since - 0.25) / 0.75));
    let swings = 0.02 * (since * 9.0).sin() * (1.0 - since).clamp(0.0, 1.0);
    Vec3::new(
        under.x + (there.x - under.x) * out + swings,
        under.y + (there.y - under.y) * down,
        z,
    )
}

/// How far tread `k` is on its way by then: nothing of it is out before `0.0`.
fn out(k: usize, t: f32) -> f32 {
    (t - NEXT * k as f32) / TAKES
}

/// Half as wide as tread `k` is.
fn half(k: usize) -> f32 {
    HALF + DEEP * k as f32
}

/// Where board `part` of tread `k` lies: its middle, its turn and its length. Its outer edge is on its `-X`.
fn plank(k: usize, part: usize, z: f32, t: f32) -> (Vec3, Quat, f32) {
    let front = tread(k, z, t);
    if part == 0 {
        return (front, Quat::IDENTITY, half(k) * 2.0);
    }
    // Its sides reach back to the car, as far as it has come out from under that.
    let side = if part == 1 { 1.0_f32 } else { -1.0 };
    let long = (EDGE - front.x - DEEP * 0.5).max(0.0);
    let at = Vec3::new(EDGE - long * 0.5, front.y, z + side * (half(k) - DEEP * 0.5));
    (at, Quat::from_rotation_y(FRAC_PI_2 * side), long)
}

/// What stands in the way of feet when they are down: each tread, and all that is under it. The rest is the car's own.
pub fn solids() -> [(Vec3, Vec3); ALL] {
    std::array::from_fn(|index| {
        let (k, z) = (index % TREADS, DOORS[index / TREADS]);
        let top = tread(k, z, 60.0);
        (
            Vec3::new(top.x - DEEP * 0.5, 0.0, z - half(k)),
            Vec3::new(EDGE, top.y, z + half(k)),
        )
    })
}

/// The meshes of them: the treads, their lit edges, and the chains.
pub struct Steps {
    treads: NodeId,
    edges: NodeId,
    chains: NodeId,
}

impl Steps {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let mut many = |part: Parts, look, count: usize, name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, count)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false);
            scene.add_instanced_mesh(mesh)
        };
        // One metre of tread.
        let mut metre = Parts::new();
        for i in 0..3 {
            let x = (i as f32 - 1.0) * DEEP / 3.0;
            metre.block(
                Vec3::new(DEEP / 3.0 - 0.008, THICK, 0.985),
                0.006,
                Vec3::new(x, -THICK * 0.5, 0.0),
                Quat::IDENTITY,
            );
        }
        // A strip of light under its edge, so that nobody misses it in the dark.
        let mut edge = Parts::new();
        edge.block(
            Vec3::new(0.022, 0.014, 0.95),
            0.005,
            Vec3::new(-DEEP * 0.5 + 0.012, -THICK - 0.003, 0.0),
            Quat::IDENTITY,
        );
        // One metre of chain.
        let mut chain = Parts::new();
        for i in 0..22 {
            let turn = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
            // As round as a link of that size needs to be.
            let link = torus_mesh(0.016, 0.0045, 4, 10);
            let turned = Quat::from_rotation_arc(Vec3::Z, turn);
            chain.add(&link, Mat4::from_rotation_translation(turned, Vec3::Y * (i as f32 + 0.5) / 22.0));
        }
        let glow = plain(0xffc27a, 0.6, 0.0).with_emissive(2.2);
        Self {
            treads: many(metre, kit.wood, ALL * BOARDS, "late-treads"),
            edges: many(edge, glow, ALL * BOARDS, "late-tread-lights"),
            chains: many(chain, kit.brass, ALL * CHAINS, "late-tread-chains"),
        }
    }

    pub fn nodes(&self) -> [NodeId; 3] {
        [self.treads, self.edges, self.chains]
    }

    /// Draws them `t` seconds after they began to come down.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        let which = |index: usize| (index % TREADS, DOORS[index / TREADS]);
        for (node, from) in [(self.treads, 0.0), (self.edges, LIGHTS)] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|index, matrix| {
                    let (k, z) = which(index / BOARDS);
                    let (at, turn, long) = plank(k, index % BOARDS, z, t);
                    // Folded away there is nothing of them to see, and no light in their edges.
                    let there = out(k, t) > from && long > 0.02;
                    *matrix = if there {
                        Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, long), turn, at)
                    } else {
                        Mat4::ZERO
                    };
                });
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.chains) {
            mesh.refit_matrices(|index, matrix| {
                let ((k, z), corner) = (which(index / CHAINS), index % CHAINS);
                if out(k, t) <= 0.0 {
                    *matrix = Mat4::ZERO;
                    return;
                }
                let side = if corner < 2 { -1.0 } else { 1.0 };
                let (a, b) = if corner % 2 == 0 {
                    // From its corner to that of the tread before it, or to the car's own step.
                    let at = |k: usize| tread(k, z, t) + Vec3::new(0.04 - DEEP * 0.5, 0.0, side * (half(k) - 0.05));
                    let over = Vec3::new(EDGE + 0.05, tram::STEP + LIFT - 0.03, z + side * (HALF - 0.05));
                    (at(k), k.checked_sub(1).map_or(over, |k| at(k) - Vec3::Y * THICK))
                } else {
                    // And straight up under the car from where its side ends.
                    let high = tread(k, z, t).y;
                    let foot = Vec3::new(EDGE - 0.05, high, z + side * (half(k) - 0.05));
                    (foot, foot.with_y(tram::STEP + LIFT + 0.10) + Vec3::X * 0.42)
                };
                let long = a.distance(b).max(0.01);
                let turn = Quat::from_rotation_arc(Vec3::Y, (b - a) / long);
                *matrix = Mat4::from_scale_rotation_translation(Vec3::new(1.0, long, 1.0), turn, a);
            });
        }
    }
}

/// What one sees of the car from below once it hangs there: the planks of its deck, and the two rods that hold it
/// straight, each over two posts.
pub fn below(scene: &mut Scene, kit: &Kit) -> [NodeId; 2] {
    let (mut planks, mut iron) = (Parts::new(), Parts::new());
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let at = |x: f32, y: f32, z: f32| Vec3::new(TRACKS[1] + x, y, TRAM_Z + z);
    let under = tram::FLOOR - 0.05;
    const PLANKS: usize = 58;
    let wide = tram::HALF_LEN * 2.0 - 0.3;
    for k in 0..PLANKS {
        let own = hash(k as i32, 640);
        let z = (k as f32 + 0.5) / PLANKS as f32 * wide - wide * 0.5;
        board(
            &mut planks,
            Vec3::new(tram::HALF_WID * 2.0 - 0.10, 0.024, wide / PLANKS as f32 - 0.006),
            0.003,
            at(0.0, under - 0.013 - 0.003 * own, z),
            Quat::IDENTITY,
        );
    }
    for x in [-0.99_f32, 0.99] {
        // A sill along the planks, and the rod under it.
        board(&mut planks, Vec3::new(0.09, 0.10, wide), 0.006, at(x, under - 0.075, 0.0), Quat::IDENTITY);
        iron.bent(
            &[
                at(x, under - 0.12, -4.3),
                at(x, under - 0.33, -1.15),
                at(x, under - 0.33, 1.15),
                at(x, under - 0.12, 4.3),
            ],
            0.014,
            8,
        );
        for z in [-1.15_f32, 1.15] {
            iron.rod(at(x, under - 0.11, z), at(x, under - 0.335, z), 0.020, 8);
        }
    }
    [
        planks.spawn(scene, kit.timber, "late-planks", still),
        iron.spawn(scene, kit.stuff.metal(0x3b3835, 0.5), "late-truss", still),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_can_be_climbed_when_they_are_down() {
        for door in 0..DOORS.len() {
            let mut was = 0.0;
            let own = [tram::STEP, tram::FLOOR].map(|high| high + 0.012 + LIFT);
            let treads = &solids()[door * TREADS..][..TREADS];
            for top in treads.iter().rev().map(|(_, top)| top.y).chain(own) {
                assert!(top > was && top - was < 0.42, "from {was} to {top}");
                was = top;
            }
            // Each is round the one above it, by the depth of a foot, ahead and to both sides.
            for pair in treads.windows(2) {
                let ((from, to), (below, beyond)) = (pair[0], pair[1]);
                for more in [from.x - below.x, from.z - below.z, beyond.z - to.z] {
                    assert!((more - DEEP).abs() < 1e-3, "{more}");
                }
            }
        }
        let lowest = tread(TREADS - 1, DOORS[0], DOWN + 0.1).y;
        assert!((lowest - LOWER).abs() < 0.02, "{lowest}");
    }

    /// The boards of a tread lie where its solid part is: nobody stands on air, and none lies on another.
    #[test]
    fn the_boards_are_where_one_stands() {
        for (index, (from, to)) in solids().into_iter().enumerate() {
            let (k, z) = (index % TREADS, DOORS[index / TREADS]);
            let (front, _, wide) = plank(k, 0, z, 60.0);
            assert!((front.x - DEEP * 0.5 - from.x).abs() < 1e-3 && (wide - (to.z - from.z)).abs() < 1e-3);
            for part in 1..BOARDS {
                let (at, _, long) = plank(k, part, z, 60.0);
                assert!((at.x + long * 0.5 - EDGE).abs() < 1e-3);
                assert!((at.x - long * 0.5 - (front.x + DEEP * 0.5)).abs() < 1e-3);
                assert!((at.z - z).abs() + DEEP * 0.5 <= half(k) + 1e-3);
            }
        }
    }
}
