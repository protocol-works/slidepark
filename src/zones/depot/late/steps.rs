//! The step of the late tram. The car hangs higher than anybody can climb, so its step lets itself down:
//! four treads that hang from one another by chains, one after the other.

use relic::prelude::*;

use super::super::{TRACKS, tram};
use super::Kit;
use super::queue::DOOR_Z;
use super::state::{LIFT, ease};
use crate::interact::kit::{Parts, plain};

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
/// How thick a tread is.
const THICK: f32 = 0.045;

/// Where tread `k` is, the middle of its top, `t` seconds after they began to come down.
fn tread(k: usize, t: f32) -> Vec3 {
    let k = k as f32;
    let under = Vec3::new(EDGE + 0.18, tram::STEP + LIFT - 0.07 - 0.05 * k, DOOR_Z);
    let there = Vec3::new(
        EDGE - DEEP * (k + 0.5),
        tram::STEP + LIFT - LOWER * (k + 1.0),
        DOOR_Z,
    );
    // Out from under the car's own step first, and then down.
    let since = (t - NEXT * k) / TAKES;
    let (out, down) = (ease(since * 1.8), ease((since - 0.25) / 0.75));
    let swings = 0.02 * (since * 9.0).sin() * (1.0 - since).clamp(0.0, 1.0);
    Vec3::new(
        under.x + (there.x - under.x) * out + swings,
        under.y + (there.y - under.y) * down,
        DOOR_Z,
    )
}

/// What stands in the way of feet when it is down: each tread, the car's own step, and the floor of the
/// car where it is now.
pub fn solids() -> [(Vec3, Vec3); TREADS + 2] {
    std::array::from_fn(|k| {
        let (z0, z1) = (DOOR_Z - HALF, DOOR_Z + HALF);
        if k < TREADS {
            let top = tread(k, 60.0);
            let from = Vec3::new(top.x - DEEP * 0.5, 0.0, z0);
            (from, Vec3::new(top.x + DEEP * 0.5, top.y, z1))
        } else if k == TREADS {
            let top = Vec3::new(EDGE + 0.36, tram::STEP + LIFT, z1);
            (Vec3::new(EDGE, 0.0, z0), top)
        } else {
            let floor = tram::FLOOR + 0.012 + LIFT;
            (
                Vec3::new(EDGE + 0.36, tram::FLOOR + 0.02, z0 - 0.05),
                Vec3::new(TRACKS[1] + 0.9, floor, z1 + 0.05),
            )
        }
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
                .with_pickable(false)
                .with_frustum_culled(false);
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
            Vec3::new(0.012, 0.012, HALF * 2.0 - 0.10),
            0.005,
            Vec3::new(-DEEP * 0.5 + 0.004, -THICK - 0.007, 0.0),
            Quat::IDENTITY,
        );
        // One metre of chain.
        let mut chain = Parts::new();
        for i in 0..22 {
            let turn = if i % 2 == 0 { Vec3::X } else { Vec3::Z };
            chain.ring(Vec3::Y * (i as f32 + 0.5) / 22.0, turn, 0.016, 0.0045);
        }
        let glow = plain(0xffc27a, 0.6, 0.0).with_emissive(7.0);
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
        for node in [self.treads, self.edges] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|k, matrix| *matrix = Mat4::from_translation(tread(k, t)));
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.chains) {
            mesh.refit_matrices(|index, matrix| {
                let (k, corner) = (index / 4, index % 4);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_can_be_climbed_when_it_is_down() {
        let mut was = 0.0;
        let all = solids();
        for (_, top) in all[..TREADS].iter().rev().chain(&all[TREADS..]) {
            assert!(top.y > was && top.y - was < 0.42, "from {was} to {}", top.y);
            was = top.y;
        }
        let lowest = tread(TREADS - 1, DOWN + 0.1).y;
        assert!((lowest - LOWER).abs() < 0.02, "{lowest}");
        // They end up in a row, none under another.
        for k in 1..TREADS {
            assert!((tread(k - 1, 60.0).x - tread(k, 60.0).x - DEEP).abs() < 1e-3);
        }
    }
}
