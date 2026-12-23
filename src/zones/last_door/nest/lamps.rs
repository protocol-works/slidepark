//! The lamps that go along with the frames.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::frames::HOLE;
use super::super::state::LastDoor;
use super::super::state::smooth;
use super::super::{BEHIND, DOOR};
use super::order::{colour, stands, tint, winds};

const LAMPS: usize = 5;
/// How bright they are at first and in the end.
const BRIGHT: [f32; 2] = [1.1, 1.35];
/// Within how many metres of the door they are weaker, or its paint would be white with light, and how much of them is left.
const NEAR: (f32, f32) = (5.0, 0.35);

/// They are in the frames between the player and the door, and come and go gently.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lamps([usize; LAMPS]);

impl Lamps {
    /// Hangs them, dark.
    pub fn new(scene: &mut Scene) -> Self {
        Self(std::array::from_fn(|_| {
            scene.add_point_light(PointLight::new(Vec3::ZERO, 0xff_ff_ff, 0.0, 26.0))
        }))
    }

    /// Lights them in a nest that has `grown` so far, and of which there is so much `light`.
    pub fn draw(&self, scene: &mut Scene, door: &LastDoor, (grown, light): (f32, f32)) {
        let (passed, heat) = (door.passed, door.heat());
        let point = DOOR - Vec3::Z * BEHIND;
        for (n, lamp) in self.0.into_iter().enumerate() {
            let first = passed.floor() as i64;
            let id = first + (n as i64 - first).rem_euclid(LAMPS as i64);
            let along = ((id as f32 - passed + 1.0) / LAMPS as f32).clamp(0.0, 1.0);
            let far = stands(id, passed) * grown;
            let angle = 0.7 + n as f32 * 2.2 % 1.8;
            let at = Vec3::new(angle.cos(), angle.sin(), 0.0) * far * HOLE * 0.7;
            if let Some(light_at) = scene.point_lights_mut().get_mut(lamp) {
                let [r, g, b] = colour(id, tint(id) + 0.1, None);
                // Gold is to stay gold.
                light_at.color = [r, g * 0.85, b * 0.6].map(|c| 0.35 * c + 0.65);
                light_at.color[2] *= 0.62;
                light_at.position = point + winds(id, door.turns, heat) * far + Vec3::Z * far + at;
                let off = light_at.position.distance(DOOR + Vec3::Y * 1.4);
                let near = NEAR.1 + (1.0 - NEAR.1) * smooth(off / NEAR.0);
                let bright = (BRIGHT[0] + (BRIGHT[1] - BRIGHT[0]) * heat) * near;
                light_at.intensity =
                    light * bright * (along * PI).sin() * (2.4 + far.min(28.0).powi(2) * 0.07);
            }
        }
    }
}
