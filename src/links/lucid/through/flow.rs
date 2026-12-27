//! The water that carries the rider through her and away over the cloud, and what flies off it. There is nothing else
//! under them.

use relic::prelude::*;

use super::super::super::meshkit::smooth;
use super::super::super::rail::Rail;
use super::CLOSES;
use super::her::Her;
use crate::zones::deep_sky::looks::unseen;
use crate::zones::deep_sky::looks::whale::{gullet, stream};
use stream::Bed;

/// From where to where it leaves her tongue, metres along the ride.
const LIFTS: (f32, f32) = (8.0, 15.0);
/// How long one piece of it is, metres: each is drawn in its turn, the furthest first.
const PIECE: f32 = 13.0;
/// Drops to a metre.
const DROPS: f32 = 34.0;
/// Over how many metres from where they sit down the water takes notice of the rider: before that they are in the
/// room.
const SITS: f32 = 2.5;

/// The stream `s` metres along `rail`.
pub(super) fn bed(rail: &Rail, out: f32, s: f32) -> Bed {
    let (_, right, up) = rail.frame(s);
    // On her tongue it lies as it does in the room before it.
    let on = smooth(1.0, 6.0, s);
    let up = Vec3::Y.lerp(up, on).normalize_or(Vec3::Y);
    let right = Vec3::Z.lerp(right, on).normalize_or(Vec3::Z);
    let air = smooth(LIFTS.0, LIFTS.1, s);
    let hole = smooth(out - 9.0, out - 1.5, s) * smooth(out + 9.0, out + 2.0, s);
    let far = smooth(out + 2.0, out + 16.0, s);
    Bed {
        middle: rail.position(s) - up * stream::UNDER,
        right,
        up,
        half: 1.92 - 0.72 * air - 0.12 * hole + 0.30 * far,
        thick: 0.10 + 0.30 * air + 0.10 * far,
    }
}

/// All of it.
pub struct Flow {
    /// Each piece, and from where to where it runs.
    pieces: Vec<(NodeId, (f32, f32))>,
    /// What flies off it in her, and outside.
    spray: [NodeId; 2],
    out: f32,
}

impl Flow {
    pub fn new(scene: &mut Scene, rail: &Rail, her: &Her, heart: Vec3) -> Self {
        let last = CLOSES * rail.length() + 3.0;
        let out = her.out;
        let lay = |s: f32| bed(rail, out, s.clamp(0.0, rail.length()));
        let bounds = [LIFTS.1, out, last, -1.0e3];
        // One piece ends where it comes out of her: what is beyond that lies over her throat.
        let ends = [(0.0, out + 1.0), (out + 1.0, last)]
            .into_iter()
            .flat_map(|(from, to)| {
                let count = ((to - from) / PIECE).ceil();
                (0..count as u32).map(move |k| {
                    let at = |k: u32| from + (to - from) * k as f32 / count;
                    (at(k), at(k + 1))
                })
            });
        let pieces = ends
            .map(|(from, to)| {
                let mesh = Geometry::custom(stream::ribbon(from, to, lay));
                let look = stream::look(from, heart, bounds);
                let mesh = unseen(mesh, look, "her-water").with_frustum_culled(true);
                (scene.add(mesh), (from, to))
            })
            .collect();
        let spray = [(0.0, out, 0.0), (out, last - 2.0, 1.0)].map(|(from, to, outside)| {
            let mesh = Geometry::custom(stream::spray(from, to, DROPS, lay));
            let look = stream::drops(heart, her.blows()).with_uniform(0, [0.0, 0.5, outside, 0.0]);
            scene.add(unseen(mesh, look, "her-spray"))
        });
        Self { pieces, spray, out }
    }

    /// The rider is `s` metres on, at `at`; her heart shines as brightly as `much`, `swell` more for whoever struck her
    /// ribs.
    pub fn show(
        &self,
        scene: &mut Scene,
        time: f32,
        (s, at): (f32, Vec3),
        (much, swell): (f32, f32),
    ) {
        let outside = s > self.out - 0.2;
        let parts = s - 4.0 * smooth(SITS, 0.0, s);
        for &(node, (from, to)) in &self.pieces {
            let seen = if outside {
                to > self.out - 7.0
            } else {
                from < self.out + 14.0 && (from < self.out || s > self.out - 16.0)
            };
            scene.set_visible(node, seen);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [time, from, much, 1.0];
                shader.uniforms[1][3] = swell;
                shader.uniforms[2] = [at.x, at.y, at.z, parts];
            }
        }
        for (k, node) in self.spray.into_iter().enumerate() {
            // Both of them at the hole itself.
            let seen = if k == 0 {
                s < self.out + 8.0
            } else {
                s > self.out - 14.0
            };
            scene.set_visible(node, seen);
            if let Some(shader) = scene.shader_mut(node) {
                (shader.uniforms[0][0], shader.uniforms[0][1]) = (time, much);
                shader.uniforms[2] = [at.x, at.y, at.z, 0.0];
            }
        }
    }
}

/// Her mouth behind whoever has just gone in: the same as in the room, for a look over the shoulder, and
/// from above on the way out.
pub struct Behind {
    mouth: [NodeId; 2],
    water: NodeId,
}

impl Behind {
    pub fn new(scene: &mut Scene, heart: Vec3) -> Self {
        let mouth = gullet::hang(scene, Vec3::ZERO, Vec3::X);
        let (from, to) = gullet::WELLS;
        let water = Geometry::custom(stream::ribbon(from, to, gullet::wells));
        let look = stream::look(from, heart, [1.0e3, 1.0e3, 1.0e3, from]);
        let water = scene.add(unseen(water, look, "her-water"));
        Self { mouth, water }
    }

    pub fn show(&self, scene: &mut Scene, time: f32, inside: bool) {
        for node in self.mouth.into_iter().chain([self.water]) {
            scene.set_visible(node, inside);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = time;
            }
        }
    }
}
