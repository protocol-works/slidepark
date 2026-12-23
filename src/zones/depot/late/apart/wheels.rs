//! What comes down out of the night where the roof was: great wheels of iron and leaded glass that hang between
//! the trusses, one behind the other down the shed, and turn against each other; a spiral over them; and webs of
//! glowing strands from truss to truss.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::{EAVES, HALF_W, RIDGE};
use super::super::state::ease;
use super::roof::GOES;
use crate::neon::{Neon, Shape, Turns, hue};
use crate::vision::{Bloom, Stuff};

/// The wheels: where along the shed, how high their middles hang and how large they are; petals in a ring; their
/// colours at the hub and at the rim; seconds to go round once; and when each begins to come down.
type Wheel = (f32, (f32, f32), u32, (f32, f32), f32, f32);
const WHEELS: [Wheel; 3] = [
    (-12.5, (9.5, 3.4), 20, (0.10, 0.62), 66.0, GOES + 1.0),
    (-2.5, (9.1, 4.3), 26, (0.50, 1.02), -84.0, GOES + 3.4),
    (7.5, (9.2, 3.9), 22, (0.82, 0.30), 72.0, GOES + 6.4),
];
/// How far they come down, and in how many seconds.
const COMES: (f32, f32) = (9.0, 12.0);
/// How bright their glass is.
const GLOWS: f32 = 1.35;
/// The bays the webs hang in, by where the truss before them stands.
const WEBS: [f32; 3] = [-10.0, 0.0, 10.0];
/// Strands from truss to truss in each of them, and straight pieces in a strand.
const STRANDS: u32 = 15;
const PIECES: u32 = 14;
/// How bright a strand is.
const SHINES: f32 = 2.2;

/// The strands of all the webs: each goes from the foot of one truss to the head of the next on the other side,
/// so that together they are a sheet that twists; and all of them sag.
fn strands() -> Vec<LineVertexData> {
    let mut ends = Vec::new();
    for (nth, z) in WEBS.into_iter().enumerate() {
        for flip in [-1.0_f32, 1.0] {
            for strand in 0..STRANDS {
                let k = strand as f32 / (STRANDS - 1) as f32;
                let across = (2.0 * k - 1.0) * 6.3;
                let from = Vec3::new(across * flip, EAVES - 0.2, z);
                let over = RIDGE - 0.35 - (RIDGE - EAVES) * across.abs() / HALF_W;
                let to = Vec3::new(-across * flip * 0.82, over, z + 5.0);
                let sags = 0.35 + 0.45 * (k * 3.1 * TAU).sin().abs();
                let at = |i: u32| {
                    let s = i as f32 / PIECES as f32;
                    from.lerp(to, s) - Vec3::Y * sags * 4.0 * s * (1.0 - s)
                };
                let tint = |i: u32| hue(0.42 + 0.23 * nth as f32 + 0.30 * k + 0.16 * i as f32 / PIECES as f32);
                for i in 0..PIECES {
                    ends.extend([i, i + 1].map(|i| LineVertexData { pos: at(i), color: tint(i) }));
                }
            }
        }
    }
    ends
}

pub struct Wheels {
    neon: Neon,
    wheels: [NodeId; WHEELS.len()],
    spiral: NodeId,
    webs: NodeId,
}

impl Wheels {
    pub fn new(scene: &mut Scene, stuff: &Stuff) -> Self {
        let mut neon = Neon::default();
        // Iron that never goes quite black before the sky.
        let light = stuff.iron.with_color_hex(0xb4b0aa).with_metallic(0.4).with_roughness(0.45);
        let stuff = &stuff.with_frames(light);
        let wheels = WHEELS.map(|(z, (y, radius), folds, hues, seconds, _)| {
            let place = Transform::from_translation(Vec3::new(0.0, y, z));
            let turns = Turns { round: Vec3::Z, seconds };
            let (node, _) = Bloom::rose(radius, folds, hues).raise(
                scene,
                &mut neon,
                stuff,
                (0.022, 2, GLOWS),
                place,
                turns,
            );
            node
        });
        let shape = Shape::spiral(8.5, 5, 1.7, 5.0, 0.52);
        // It opens upwards: whoever stands under it looks into it.
        let place = Transform {
            rotation: Quat::from_rotation_arc(Vec3::Z, Vec3::Y),
            ..Transform::from_translation(Vec3::new(0.0, 15.0, 2.0))
        };
        let spiral = neon.hang(scene, &shape, 0.09, place, Turns { round: Vec3::Z, seconds: -78.0 });
        let webs = scene.add_lines(
            LineSegments::from_colored_vertices(strands())
                .with_name("late-webs")
                .with_width_world(0.017)
                .with_emissive(0.0),
        );
        for node in wheels.into_iter().chain([spiral, webs]) {
            scene.set_visible(node, false);
        }
        Self { neon, wheels, spiral, webs }
    }

    /// Draws them `t` seconds after the car let go, at `time`.
    pub fn draw(&mut self, scene: &mut Scene, t: f32, time: f32) {
        self.neon.run(scene, time, ease((t - GOES) / 4.0));
        for (node, (z, (y, _), _, _, _, from)) in self.wheels.into_iter().zip(WHEELS) {
            scene.set_visible(node, t > from);
            let (far, seconds) = COMES;
            if let Some(place) = scene.transform_mut(node).filter(|_| t > from) {
                let still = 1.0 - ease((t - from) / seconds);
                let sways = 0.05 * (time * 0.31 + z).sin();
                place.position = Vec3::new(0.0, y + far * still + sways, z);
            }
        }
        scene.set_visible(self.spiral, t > GOES + 2.0);
        if let Some(place) = scene.transform_mut(self.spiral) {
            place.scale = Vec3::splat(ease((t - GOES - 2.0) / 9.0).max(1e-3));
        }
        let shines = ease((t - GOES - 3.5) / 7.0);
        scene.set_visible(self.webs, shines > 0.0);
        if let Some(lines) = scene.lines_mut(self.webs) {
            lines.emissive = SHINES * shines;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheels_hang_clear_of_heads_wires_and_trusses() {
        for (z, (y, radius), ..) in WHEELS {
            assert!(y - radius > 4.7, "{z}");
            // Between two trusses, which stand every five metres.
            let off = (z / 5.0).rem_euclid(1.0);
            assert!((off - 0.5).abs() < 0.01, "{z}");
            // Over the wires of the trams.
            let half = (radius * radius - 3.2 * 3.2_f32).max(0.0).sqrt();
            assert!(y - half > 5.6, "{z}: {}", y - half);
        }
    }

    #[test]
    fn the_webs_hang_over_everybody() {
        assert!(strands().iter().all(|end| end.pos.y > 6.2 && end.pos.y < RIDGE));
    }
}
