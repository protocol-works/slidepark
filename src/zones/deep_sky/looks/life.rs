//! What lives in the sea, and what it is by night. A shoal of silver fish swims the same rounds as a
//! swarm of shooting stars; where a cloud hangs in the air, a jellyfish as large hangs in the water.

pub mod jellies;
mod kelp;
pub mod shoals;

use relic::prelude::*;

use self::shoals::{SHOALS, School};
use super::super::plan::PUFFS;
use crate::zone::{BuildCtx, BuildResult};

/// Everything that moves by itself in either world.
pub struct Life {
    fish: Vec<NodeId>,
    streaks: Vec<NodeId>,
    still: Vec<NodeId>,
    jellies: Vec<NodeId>,
}

impl Life {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let school = School::new();
        let fish = SHOALS.iter().map(|one| school.fish(scene, one)).collect();
        let streaks = (SHOALS.iter())
            .map(|one| school.streaks(scene, one))
            .collect();
        let mut still = kelp::add(scene, ctx)?;
        let (jellies, swarms) = jellies::add(scene);
        still.extend(swarms);
        Ok(Self {
            fish,
            streaks,
            still,
            jellies,
        })
    }

    /// `sag` is how far each cloud, or jellyfish, is pressed in, in metres.
    pub fn show(&self, scene: &mut Scene, wet: bool, who: Vec3, sag: &[f32]) {
        for node in self.fish.iter().chain(&self.still).chain(&self.jellies) {
            scene.set_visible(*node, wet);
        }
        for node in &self.streaks {
            scene.set_visible(*node, !wet);
        }
        for node in if wet { &self.fish } else { &self.streaks } {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[3] = who.extend(0.0).to_array();
            }
        }
        for ((node, sag), puff) in self.jellies.iter().zip(sag).zip(&PUFFS) {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][2] = sag / puff.radius;
            }
        }
    }
}
