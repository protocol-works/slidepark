//! The step of the late tram. The car hangs higher than anybody can climb, so its step lets itself down:
//! four treads that hang from one another by chains, one after the other.

use relic::core::math::hash;
use relic::core::torus_mesh;
use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::Kit;
use super::queue::DOOR_Z;
use super::sparing::board;
use super::state::{LIFT, ease};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;

/// How many treads there are, how deep each is, and how much lower than the last.
pub const TREADS: usize = 4;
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

/// Where tread `k` is, the middle of its top, `t` seconds after they began to come down.
fn tread(k: usize, t: f32) -> Vec3 {
    let since = out(k, t);
    let k = k as f32;
    let under = Vec3::new(EDGE + 0.18, tram::STEP + LIFT - 0.07 - 0.05 * k, DOOR_Z);
    let there = Vec3::new(
        EDGE - DEEP * (k + 0.5),
        tram::STEP + LIFT - LOWER * (k + 1.0),
        DOOR_Z,
    );
    // Out from under the car's own step first, and then down.
    let (out, down) = (ease(since * 1.8), ease((since - 0.25) / 0.75));
    let swings = 0.02 * (since * 9.0).sin() * (1.0 - since).clamp(0.0, 1.0);
    Vec3::new(
        under.x + (there.x - under.x) * out + swings,
        under.y + (there.y - under.y) * down,
        DOOR_Z,
    )
}

/// How far tread `k` is on its way by then: nothing of it is out before `0.0`.
fn out(k: usize, t: f32) -> f32 {
    (t - NEXT * k as f32) / TAKES
}

/// What stands in the way of feet when it is down: each tread. The rest is the car's own.
pub fn solids() -> [(Vec3, Vec3); TREADS] {
    std::array::from_fn(|k| {
        let top = tread(k, 60.0);
        (
            Vec3::new(top.x - DEEP * 0.5, 0.0, DOOR_Z - HALF),
            Vec3::new(top.x + DEEP * 0.5, top.y, DOOR_Z + HALF),
        )
    })
}

/// The meshes of it: the treads, their lit edges, and the chains.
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
        let mut board = Parts::new();
        for i in 0..3 {
            let x = (i as f32 - 1.0) * DEEP / 3.0;
            board.block(
                Vec3::new(DEEP / 3.0 - 0.008, THICK, HALF * 2.0 - 0.04),
                0.006,
                Vec3::new(x, -THICK * 0.5, 0.0),
                Quat::IDENTITY,
            );
        }
        // A strip of light under its edge, so that nobody misses it in the dark.
        let mut edge = Parts::new();
        edge.block(
            Vec3::new(0.022, 0.014, HALF * 2.0 - 0.10),
            0.005,
            Vec3::new(-DEEP * 0.5 + 0.012, -THICK - 0.003, 0.0),
            Quat::IDENTITY,
        );
        // One metre of chain.
        let mut chain = Parts::new();
        for i in 0..22 {
            let turn = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
            // As round as a link of that size needs to be.
            let link = torus_mesh(0.016, 0.0045, 5, 12);
            let turned = Quat::from_rotation_arc(Vec3::Z, turn);
            chain.add(&link, Mat4::from_rotation_translation(turned, Vec3::Y * (i as f32 + 0.5) / 22.0));
        }
        let glow = plain(0xffc27a, 0.6, 0.0).with_emissive(2.2);
        Self {
            treads: many(board, kit.wood, TREADS, "late-treads"),
            edges: many(edge, glow, TREADS, "late-tread-lights"),
            chains: many(chain, kit.brass, TREADS * 4, "late-tread-chains"),
        }
    }

    pub fn nodes(&self) -> [NodeId; 3] {
        [self.treads, self.edges, self.chains]
    }

    /// Draws it `t` seconds after it began to come down.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        for (node, from) in [(self.treads, 0.0), (self.edges, LIGHTS)] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|k, matrix| {
                    // Folded away there is nothing of them to see, and no light in their edges.
                    *matrix = if out(k, t) > from { Mat4::from_translation(tread(k, t)) } else { Mat4::ZERO };
                });
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.chains) {
            mesh.refit_matrices(|index, matrix| {
                let (k, corner) = (index / 4, index % 4);
                if out(k, t) <= 0.0 {
                    *matrix = Mat4::ZERO;
                    return;
                }
                let from = tread(k, t);
                let over = match k {
                    0 => Vec3::new(EDGE + 0.18, tram::STEP + LIFT - 0.03, DOOR_Z),
                    _ => tread(k - 1, t) - Vec3::Y * THICK,
                };
                let side = if corner < 2 { -1.0 } else { 1.0 } * (HALF - 0.05);
                let fore = if corner % 2 == 0 { -1.0 } else { 1.0 } * (DEEP * 0.5 - 0.04);
                let (a, b) = (
                    from + Vec3::new(fore, 0.0, side),
                    over + Vec3::new(fore, 0.0, side),
                );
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
    fn it_can_be_climbed_when_it_is_down() {
        let mut was = 0.0;
        let own = [tram::STEP, tram::FLOOR].map(|high| high + 0.012 + LIFT);
        for top in solids().iter().rev().map(|(_, top)| top.y).chain(own) {
            assert!(top > was && top - was < 0.42, "from {was} to {top}");
            was = top;
        }
        let lowest = tread(TREADS - 1, DOWN + 0.1).y;
        assert!((lowest - LOWER).abs() < 0.02, "{lowest}");
        // They end up in a row, none under another.
        for k in 1..TREADS {
            assert!((tread(k - 1, 60.0).x - tread(k, 60.0).x - DEEP).abs() < 1e-3);
        }
    }
}
