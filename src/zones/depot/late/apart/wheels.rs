//! What comes down out of the night where the roof was: great wheels of iron and leaded glass that hang between
//! the trusses, one behind the other down the shed, and turn against each other; and webs of glowing strands with beads
//! of light in them, from truss to truss, and one that stands across the way behind the wreck.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::super::{EAVES, HALF_W, RIDGE};
use super::super::state::ease;
use super::roof::GOES;
use crate::neon::{Neon, Turns, hue};
use crate::vision::{Bloom, Stuff};

/// The wheels: where along the shed, how high their middles hang and how large they are; petals in a ring; their
/// colours at the hub and at the rim; seconds to go round once; and when each begins to come down. The last hangs where
/// no car stands, and is so low that one walks through under its hub.
type Wheel = (f32, (f32, f32), u32, (f32, f32), f32, f32);
const WHEELS: [Wheel; 3] = [
    (-12.5, (9.5, 3.4), 20, (0.10, 0.62), 66.0, GOES - 2.0),
    (-2.5, (9.1, 4.3), 26, (0.50, 1.02), -84.0, GOES + 0.4),
    (7.5, (6.95, 4.45), 24, (0.82, 0.30), 72.0, GOES + 2.8),
];
/// How far they come down, and in how many seconds.
const COMES: (f32, f32) = (9.0, 12.0);
/// When the last of them has come down, in seconds after the car let go.
pub const DOWN: f32 = GOES + 2.8 + COMES.1;
/// How bright their glass is.
const GLOWS: f32 = 1.35;
/// The bays the webs hang in, by where the truss before them stands.
const WEBS: [f32; 3] = [-10.0, 0.0, 10.0];
/// The web that stands across the shed: where, its middle, how far it reaches, its spokes and its rounds.
const CROSS: (f32, Vec2, f32, usize, usize) = (12.1, Vec2::new(-0.6, 6.6), 3.15, 17, 13);
/// How many beads hang in the webs, and how large they are.
const BEADS: usize = 150;
const BEAD: f32 = 0.028;
/// Strands from truss to truss in each of them, and straight pieces in a strand.
const STRANDS: u32 = 15;
const PIECES: u32 = 14;
/// How bright a strand is.
const SHINES: f32 = 2.2;

/// Something of the webs from one point to another, and its two colours round the wheel.
type Strand = ((Vec3, f32), (Vec3, f32));

/// The strands of all the webs: each of the long ones goes from the foot of one truss to the head of the next on the
/// other side, so that together they are a sheet that twists; and all of them sag. Others go across from strand to
/// strand, as in any web.
fn strands() -> Vec<Strand> {
    let mut ends: Vec<Strand> = Vec::new();
    for (nth, z) in WEBS.into_iter().enumerate() {
        for flip in [-1.0_f32, 1.0] {
            let at = |strand: u32, i: u32| {
                let k = strand as f32 / (STRANDS - 1) as f32;
                let across = (2.0 * k - 1.0) * 6.3;
                let from = Vec3::new(across * flip, EAVES - 0.2, z);
                let over = RIDGE - 0.35 - (RIDGE - EAVES) * across.abs() / HALF_W;
                let to = Vec3::new(-across * flip * 0.82, over, z + 5.0);
                let sags = 0.35 + 0.45 * (k * 3.1 * TAU).sin().abs();
                let s = i as f32 / PIECES as f32;
                let tint = 0.42 + 0.23 * nth as f32 + 0.30 * k + 0.16 * s;
                (from.lerp(to, s) - Vec3::Y * sags * 4.0 * s * (1.0 - s), tint)
            };
            for strand in 0..STRANDS {
                ends.extend((0..PIECES).map(|i| (at(strand, i), at(strand, i + 1))));
                if strand + 1 < STRANDS {
                    // The rounds: here and there one is torn.
                    let whole = |i: &u32| hash((i + strand * 31) as i32, 977 + nth as i32) > 0.12;
                    ends.extend((1..PIECES).filter(whole).map(|i| (at(strand, i), at(strand + 1, i))));
                }
            }
        }
    }
    let (z, middle, wide, spokes, rounds) = CROSS;
    let own = |spoke: usize, salt: i32| hash((spoke % spokes) as i32, salt);
    let on = |spoke: usize, k: f32| {
        let turn = ((spoke % spokes) as f32 + 0.5 * (own(spoke, 990) - 0.5)) / spokes as f32 * TAU;
        let far = wide * (0.86 + 0.14 * own(spoke, 991));
        let at = middle + Vec2::from_angle(turn) * far * k;
        (at.extend(z + 0.22 * (k * 3.0 + own(spoke, 992) * 2.0).sin()), 0.55 + 0.45 * k)
    };
    for spoke in 0..spokes {
        ends.push((on(spoke, 0.0), on(spoke, 0.5)));
        ends.push((on(spoke, 0.5), on(spoke, 1.0)));
        for round in 1..=rounds {
            // One thread that goes round and round, and hangs through between the spokes.
            let k = |spoke: usize| 0.96 * (round as f32 + spoke as f32 / spokes as f32) / (rounds + 1) as f32;
            let (a, b) = (on(spoke, k(spoke)), on(spoke + 1, k(spoke + 1)));
            let half = a.0.lerp(b.0, 0.5).lerp(middle.extend(z), 0.05) - Vec3::Y * 0.03;
            let half = (half, (a.1 + b.1) * 0.5);
            ends.extend([(a, half), (half, b)]);
        }
    }
    ends
}

/// Where the beads hang: on the ends of strands that are not over each other.
fn beads() -> Vec<(Vec3, f32)> {
    let all = strands();
    (0..BEADS)
        .filter_map(|nth| {
            let at = hash(nth as i32, 995);
            // One in three hangs in the web that one can see from below.
            let from = if nth % 3 == 0 { 0.82 } else { 0.0 };
            all.get(((from + (0.999 - from) * at) * all.len() as f32) as usize).map(|(a, _)| *a)
        })
        .collect()
}

pub struct Wheels {
    neon: Neon,
    wheels: [NodeId; WHEELS.len()],
    webs: NodeId,
    beads: NodeId,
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
        let webs = scene.add_lines(
            LineSegments::from_colored_vertices(
                (strands().into_iter())
                    .flat_map(|(a, b)| [a, b].map(|(pos, tint)| LineVertexData { pos, color: hue(tint) }))
                    .collect(),
            )
                .with_name("late-webs")
                .with_width_world(0.017)
                .with_emissive(0.0),
        );
        let all = beads();
        let places = all.iter().map(|(at, _)| Mat4::from_scale_rotation_translation(Vec3::splat(BEAD), Quat::IDENTITY, *at));
        let look = crate::interact::kit::plain(0xffffff, 1.0, 0.0);
        let mut beads = InstancedMesh::from_matrices(Geometry::custom(super::super::dust::speck()), look, places)
            .with_name("late-beads")
            .with_cast_shadow(false)
            .with_pickable(false)
            .with_reflect_in_mirrors(false);
        for (i, (_, tint)) in all.iter().enumerate() {
            let [r, g, b, _] = hue(*tint + 0.05);
            beads.set_color_at(i, [r, g, b].map(|c| 0.35 + 0.65 * c));
        }
        let beads = scene.add_instanced_mesh(beads);
        for node in wheels.into_iter().chain([webs, beads]) {
            scene.set_visible(node, false);
        }
        Self { neon, wheels, webs, beads }
    }

    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.wheels.into_iter().chain([self.webs, self.beads])
    }

    /// Draws them `t` seconds after the car let go, at `time`.
    pub fn draw(&mut self, scene: &mut Scene, t: f32, time: f32) {
        self.neon.run(scene, time, ease((t - GOES + 2.0) / 4.0));
        for (node, (z, (y, _), _, _, _, from)) in self.wheels.into_iter().zip(WHEELS) {
            scene.set_visible(node, t > from);
            let (far, seconds) = COMES;
            if let Some(place) = scene.transform_mut(node).filter(|_| t > from) {
                let still = 1.0 - ease((t - from) / seconds);
                let sways = 0.05 * (time * 0.31 + z).sin();
                place.position = Vec3::new(0.0, y + far * still + sways, z);
            }
        }
        let shines = ease((t - GOES - 3.5) / 7.0);
        scene.set_visible(self.webs, shines > 0.0);
        scene.set_visible(self.beads, shines > 0.0);
        if let Some(beads) = scene.instanced_mesh_mut(self.beads) {
            beads.material.emissive = 5.0 * shines;
        }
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
            assert!(y - radius > 2.4, "{z}");
            // Between two trusses, which stand every five metres.
            let off = (z / 5.0).rem_euclid(1.0);
            assert!((off - 0.5).abs() < 0.01, "{z}");
            // Over the wires of the trams, and over the cars, which stand before the last.
            if z > 5.0 {
                continue;
            }
            let half = (radius * radius - 3.2 * 3.2_f32).max(0.0).sqrt();
            assert!(y - half > 5.6, "{z}: {}", y - half);
        }
    }

    #[test]
    fn the_webs_hang_over_everybody() {
        assert!(strands().iter().flat_map(|(a, b)| [a.0.y, b.0.y]).all(|y| y > 3.35 && y < RIDGE));
    }
}
