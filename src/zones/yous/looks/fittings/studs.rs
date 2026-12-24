//! Glass studs from every plate along the floor and the wall to its lamp: whoever steps on the plate sees their colour
//! run to the lamp, and the lamp burns once it is there.

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::Works;
use crate::interact::kit::plain;
use crate::zones::yous::plan::{HALF, ISLAND, LAMP, LAMPS, MOAT, PLATE, Side, plate};

/// How far apart they are, how large, and in how many seconds the light is at the lamp.
const EVERY: f32 = 0.34;
const WIDE: f32 = 0.036;
const RUNS: f32 = 0.9;

pub struct Studs {
    node: NodeId,
    /// Which of them are whose: from one to another.
    of: [(usize, usize); 3],
    /// How far the light of each has come, `0.0..=1.0`, and how many burn.
    along: [f32; 3],
    burn: [usize; 3],
}

/// The ways from the plate of `side` to its lamp, in the room. The one of the blue one goes on beyond the water.
fn ways(side: Side) -> Vec<Vec<Vec3>> {
    let lamp = LAMPS[side as usize];
    let from = plate(side);
    let edge = PLATE + 0.12;
    match side {
        Side::Pink => {
            let floor = -HALF.y;
            vec![vec![
                Vec3::new(lamp.x, floor, from.z - 0.62),
                Vec3::new(lamp.x, floor, -HALF.z),
                lamp - Vec3::Y * (LAMP + 0.22),
            ]]
        }
        Side::Green => {
            let wall = -HALF.x;
            vec![vec![
                Vec3::new(wall, from.y, from.z - edge),
                Vec3::new(wall, lamp.y, 3.0),
                Vec3::new(wall, lamp.y, -HALF.z),
                lamp - Vec3::X * (LAMP + 0.22),
            ]]
        }
        Side::Blue => {
            let roof = HALF.y;
            vec![
                vec![
                    from - Vec3::X * edge,
                    Vec3::new(0.12 - ISLAND, roof, from.z),
                ],
                vec![
                    Vec3::new(-MOAT - 0.12, roof, from.z),
                    Vec3::new(lamp.x, roof, from.z - 0.2),
                    Vec3::new(lamp.x, roof, -HALF.z),
                    lamp + Vec3::Y * (LAMP + 0.22),
                ],
            ]
        }
    }
}

/// Places every so far along `way`.
fn places(way: &[Vec3], all: &mut Vec<Vec3>) {
    let mut left = 0.0;
    for pair in way.windows(2) {
        let long = pair[0].distance(pair[1]);
        while left < long {
            all.push(pair[0].lerp(pair[1], left / long));
            left += EVERY;
        }
        left -= long;
    }
}

fn colour(side: Side, burns: bool) -> [f32; 3] {
    let own = srgb_to_linear(hex_rgb(side.colour()));
    own.map(|c| if burns { c * 3.4 } else { 0.16 * c + 0.05 })
}

impl Studs {
    pub fn new(works: &mut Works<'_>) -> Self {
        let mut all = Vec::new();
        let of = Side::ALL.map(|side| {
            let from = all.len();
            for way in ways(side) {
                places(&way, &mut all);
            }
            (from, all.len())
        });
        let glass = plain(0xff_ff_ff, 0.12, 0.0)
            .with_clearcoat(0.8, 0.05)
            .with_rim(0.0);
        let bead = Geometry::custom(sphere_mesh(WIDE, 5, 10));
        let mut mesh = InstancedMesh::new(bead, glass, all.len())
            .with_name("yous-studs")
            .with_pickable(false)
            .with_cast_shadow(false);
        for (i, at) in all.iter().enumerate() {
            mesh.set_matrix_at(i, Mat4::from_translation(*at));
        }
        for (side, (from, to)) in Side::ALL.into_iter().zip(of) {
            for i in from..to {
                mesh.set_color_at(i, colour(side, false));
            }
        }
        Self {
            node: works.crowd(mesh),
            of,
            along: [0.0; 3],
            burn: [0; 3],
        }
    }

    /// Lets the light run for `dt` seconds from the plates that are stood `on`. Returns whose lamps it has come to.
    pub fn show(&mut self, scene: &mut Scene, dt: f32, on: [bool; 3]) -> [bool; 3] {
        for (k, side) in Side::ALL.into_iter().enumerate() {
            self.along[k] = if on[k] {
                (self.along[k] + dt / RUNS).min(1.0)
            } else {
                0.0
            };
            let (from, to) = self.of[k];
            let burn = (self.along[k] * (to - from) as f32) as usize;
            let was = std::mem::replace(&mut self.burn[k], burn);
            if was == burn {
                continue;
            }
            if let Some(mesh) = scene.instanced_mesh_mut(self.node) {
                for i in was.min(burn)..was.max(burn) {
                    mesh.set_color_at(from + i, colour(side, i < burn));
                }
            }
        }
        self.along.map(|along| along >= 1.0)
    }
}
