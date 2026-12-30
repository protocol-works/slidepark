//! The iron bars in the arched windows of 1988: those of a window are gone when that lifts out of its wall in others.

use relic::prelude::*;

use super::super::super::shell::WINDOW_SPRING;
use super::super::super::{HALF_W, WALL_T};
use super::super::tunnel::leaves_wall;
use super::cut::{self, Triangle};
use crate::shared::Shared;

pub struct Frames {
    /// The bars of all windows as they were built, those of the round one, and those of the arched ones, one by one.
    built: NodeId,
    round: Vec<NodeId>,
    bars: Vec<NodeId>,
    places: Vec<(f32, f32)>,
    /// How many of them were still there when they were last drawn.
    left: Shared<usize>,
}

impl Frames {
    /// Takes those at `built` apart and hangs them under `group`; the windows are at `places`, and the first of them is
    /// what the others are like.
    pub fn new(scene: &mut Scene, (group, built): (NodeId, &[NodeId]), places: &[(f32, f32)], look: StandardMaterial) -> Self {
        let all: Vec<Triangle> = built.iter().flat_map(|node| cut::triangles(scene, *node)).collect();
        let (arched, round): (Vec<Triangle>, Vec<Triangle>) = all.into_iter().partition(|one| cut::reach(one).0.x.abs() > HALF_W * 0.5);
        let (z, side) = places.first().copied().unwrap_or((0.0, 1.0));
        let middle = Vec3::new(side * (HALF_W + WALL_T * 0.45), WINDOW_SPRING, z);
        let one: Vec<Triangle> = (arched.into_iter())
            .filter(|one| one.iter().all(|corner| (corner.at - middle).with_y(0.0).length() < 1.6))
            .map(|one| one.map(|corner| cut::Corner { at: corner.at - middle, ..corner }))
            .collect();
        let round = (cut::meshes(&round).into_iter())
            .map(|mesh| scene.add(Mesh::new(Geometry::custom(mesh), look).with_name("late-round-bars").with_pickable(false)))
            .collect();
        let bars = (cut::meshes(&one).into_iter())
            .map(|mesh| {
                let mesh = InstancedMesh::new(Geometry::custom(mesh), look, places.len())
                    .with_name("late-bars")
                    .with_cast_shadow(false)
                    .with_pickable(false);
                scene.add_instanced_mesh(mesh)
            })
            .collect();
        cut::gathered(scene, group, built);
        let frames = Self { built: group, round, bars, places: places.to_vec(), left: Shared::new(usize::MAX) };
        for node in frames.round.iter().chain(&frames.bars) {
            scene.set_visible(*node, false);
        }
        frames
    }

    /// Shows them as they are `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: Option<f32>) {
        let there = |t: f32, z: f32| t < leaves_wall(z);
        let left = t.map_or(self.places.len(), |t| self.places.iter().filter(|(z, _)| there(t, *z)).count());
        let whole = left == self.places.len();
        scene.set_visible(self.built, whole);
        for node in self.round.iter().chain(&self.bars) {
            scene.set_visible(*node, !whole);
        }
        if whole || self.left.replace(left) == left {
            return;
        }
        let turned = |side: f32| if side == self.places[0].1 { 0.0 } else { std::f32::consts::PI };
        for node in &self.bars {
            if let Some(mesh) = scene.instanced_mesh_mut(*node) {
                mesh.refit_matrices(|index, matrix| {
                    let Some(&(z, side)) = self.places.get(index) else { return };
                    let size = if t.is_some_and(|t| there(t, z)) { 1.0 } else { 0.0 };
                    let at = Vec3::new(side * (HALF_W + WALL_T * 0.45), WINDOW_SPRING, z);
                    *matrix = Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(turned(side)), at);
                });
            }
        }
    }
}
