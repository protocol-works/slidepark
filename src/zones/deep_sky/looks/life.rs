//! What lives in the sea, and what it is by night. A shoal of silver fish swims the same rounds as a
//! swarm of shooting stars; where a cloud hangs in the air, a jellyfish as large hangs in the water.

pub mod jellies;
mod kelp;
pub mod shoals;

use relic::prelude::*;

use self::shoals::{SHOALS, School};
use super::super::plan::PUFFS;
use super::super::state::{FALLING, Sky};
use crate::zone::{BuildCtx, BuildResult};

/// Everything that moves by itself in either world.
pub struct Life {
    fish: Vec<NodeId>,
    streaks: Vec<NodeId>,
    still: Vec<NodeId>,
    jellies: Vec<NodeId>,
    /// How many of the near swarms are there by night, `0.0..=1.0`, how many of those that go past the
    /// net, and when that was.
    swarms: f32,
    past: f32,
    then: f32,
}

/// The two swarms that go round far out: they are there from the first night on. The near ones come
/// with her second star.
const WIDE: usize = SHOALS.len() - 2;
/// Those of them that go past the one with the net: they stay away until the falling star is caught, so
/// that there is only the one to be seen there.
const PAST: [usize; 2] = [0, 3];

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
            swarms: 0.0,
            past: 0.0,
            then: 0.0,
        })
    }

    /// `sag` is how far each cloud, or jellyfish, is pressed in, in metres.
    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let (wet, who, sag) = (sky.wet, sky.eye, &sky.sag);
        let to = f32::from(u8::from(sky.lit() >= 2));
        self.swarms += (to - self.swarms).clamp(-dt / 4.0, dt / 4.0);
        let to = to * f32::from(u8::from(sky.things[FALLING].shines()));
        self.past += (to - self.past).clamp(-dt / 4.0, dt / 4.0);
        for node in self.fish.iter().chain(&self.still).chain(&self.jellies) {
            scene.set_visible(*node, wet);
        }
        for (k, node) in self.streaks.iter().enumerate() {
            let much = if PAST.contains(&k) {
                self.past
            } else if k < WIDE {
                self.swarms
            } else {
                0.55 + 0.45 * self.swarms
            };
            scene.set_visible(*node, !wet && much > 0.0);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[7] = [much, 6.0, 19.0, 0.0];
            }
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
