//! The water that carries the rider through her and away over the cloud, and what flies off it. There is nothing else
//! under them.

use relic::prelude::*;

use super::super::super::meshkit::smooth;
use super::super::super::rail::Rail;
use super::CLOSES;
use super::her::{HOLE, Her};
use crate::zones::deep_sky::looks::unseen;
use crate::zones::deep_sky::looks::whale::{gullet, stream};
use stream::Bed;

/// From where to where it leaves her tongue, metres along the ride.
const LIFTS: (f32, f32) = (8.0, 15.0);
/// How long one piece of it is, metres: each is drawn in its turn, the furthest first.
const PIECE: f32 = 13.0;
/// The last of it, in metres, lies in the mist.
const MISTY: f32 = 33.0;
/// Drops to a metre.
const DROPS: f32 = 44.0;
/// Over how many metres from where they sit down the water takes notice of the rider: before that they are in the
/// room.
const SITS: f32 = 2.5;
/// From where to where her mouth goes shut behind them.
const SHUTS: (f32, f32) = (20.0, 36.0);

/// From where on there is water, with her mouth open and shut.
const TONGUE: (f32, f32) = (-3.0, 11.0);

/// How far it reaches to either side where nothing holds it, in her and over the cloud, metres, and how far it wanders.
const HANGS: (f32, f32) = (1.55, 0.42);
const CLOUDS: (f32, f32) = (2.10, 0.40);

/// The stream `s` metres along `rail`.
pub(super) fn bed(rail: &Rail, out: f32, s: f32) -> Bed {
    let (_, right, up) = rail.frame(s);
    // On her tongue it lies as it does in the room before it.
    let on = smooth(1.0, 6.0, s);
    let up = Vec3::Y.lerp(up, on).normalize_or(Vec3::Y);
    let right = Vec3::Z.lerp(right, on).normalize_or(Vec3::Z);
    let free = smooth(LIFTS.0, LIFTS.1, s);
    let hole = smooth(out - 9.0, out - 1.5, s) * smooth(out + 9.0, out + 2.0, s);
    let far = smooth(out + 2.0, out + 16.0, s);
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let wide = mix(HANGS.0, CLOUDS.0, far);
    let strays = mix(HANGS.1, CLOUDS.1, far) * (1.0 - 0.7 * hole);
    let half = [0, 1].map(|side| {
        let wide = wide * (1.0 - 0.12 * hole);
        wide * (1.0 + strays * stream::wander(s / 5.2, 950 + 4 * side))
    });
    // What it has in width it has not in depth; but a turn further down somebody goes by below it.
    let thick = (0.60 * (2.0 * wide / (half[0] + half[1])).powf(1.4)).min(0.62);
    let low = smooth(48.0, 54.0, s) * smooth(64.0, 59.0, s);
    let thick = mix(thick, thick.min(0.44), low);
    // Towards the hole it goes close over whoever comes in below.
    let over = smooth(out - 17.0, out - 8.0, s) * smooth(out + 9.0, out + 2.0, s);
    let thick = mix(thick, 0.32, over);
    let lies = if free < 1.0 {
        gullet::wells(s).half
    } else {
        half
    };
    Bed {
        middle: rail.position(s) - up * stream::UNDER,
        right,
        up,
        half: [0, 1].map(|side| mix(lies[side], half[side], free)),
        thick: mix(0.10, thick, free),
        free,
    }
}

/// All of it.
pub struct Flow {
    /// Each piece, and from where to where it runs.
    pieces: Vec<(NodeId, (f32, f32))>,
    /// What flies off it in her, and outside.
    spray: [NodeId; 2],
    /// How far along it comes out of her, and where.
    out: f32,
    blows: Vec3,
}

impl Flow {
    pub fn new(scene: &mut Scene, rail: &Rail, her: &Her, heart: Vec3) -> Self {
        let last = CLOSES * rail.length() + 3.0;
        let out = her.out;
        let lay = |s: f32| bed(rail, out, s.clamp(0.0, rail.length()));
        let bounds = [LIFTS.1, out, last, TONGUE.0];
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
                let mut look = stream::look(from, heart, bounds);
                if from > last - MISTY {
                    // The mist about it is not cut off where it ends; and without its depth it would show its underside.
                    look.depth_write = false;
                    let under = ("if (below && air < 0.02)", "if (below)");
                    look.wgsl = look.wgsl.replace(under.0, under.1).into();
                }
                let mesh = unseen(mesh, look, "her-water").with_frustum_culled(true);
                (scene.add(mesh), (from, to))
            })
            .collect();
        let spray = [(0.0, out, 0.0), (out, last - 2.0, 1.0)].map(|(from, to, outside)| {
            let mesh = Geometry::custom(stream::spray(from, to, DROPS, lay));
            let look = stream::drops(heart, her.blows()).with_uniform(0, [0.0, 0.5, outside, 0.0]);
            scene.add(unseen(mesh, look, "her-spray"))
        });
        Self {
            pieces,
            spray,
            out,
            blows: her.blows(),
        }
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
                let within = s < self.out - 3.5 && from > self.out;
                let gap = if within { 0.8 * HOLE.0 } else { 0.0 };
                shader.uniforms[4] = self.blows.extend(gap).to_array();
                // Once her mouth is shut there is nothing left on her tongue.
                shader.uniforms[3][3] = TONGUE.0 + (TONGUE.1 - TONGUE.0) * (1.0 - Behind::open(s));
            }
        }
        for (k, node) in self.spray.into_iter().enumerate() {
            // Both of them at the hole itself.
            let seen = if k == 0 {
                s < self.out + 8.0
            } else {
                s > self.out - 5.0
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

    /// How far it is open for whoever is `s` metres on: once they are in she shuts it, slowly.
    pub fn open(s: f32) -> f32 {
        smooth(SHUTS.1, SHUTS.0, s)
    }

    pub fn show(&self, scene: &mut Scene, time: f32, s: f32, inside: bool) {
        for node in self.mouth.into_iter().chain([self.water]) {
            scene.set_visible(node, inside);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = time;
            }
        }
        for node in self.mouth {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][3] = 1.0 - Self::open(s);
            }
        }
        // What still runs in is less and less as it shuts.
        if let Some(shader) = scene.shader_mut(self.water) {
            shader.uniforms[0][3] = smooth(0.35, 0.9, Self::open(s));
        }
    }
}
