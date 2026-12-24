//! Dust in the evening sun of 1988: what makes a beam of light a beam. It hangs where the sun comes in, by
//! the arched windows and the two doors, and turns there slowly until the night comes.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::{DOOR_HALF, HALF_L, HALF_W, TRACKS, sun_dir};
use super::Kit;
use crate::interact::kit::plain;

/// How many motes there are.
const MOTES: usize = 900;

pub struct Dust {
    node: NodeId,
    /// Where each of them hangs.
    homes: Vec<Vec3>,
}

/// Something no larger than a point or two of the picture: eight faces, a metre from the middle to each corner.
pub fn speck() -> MeshData {
    let corners = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z];
    let vertices = (corners.iter())
        .map(|at| Vertex::new(at.to_array(), at.to_array(), [0.0; 2]))
        .collect();
    let faces = [[0, 1, 2], [0, 5, 1], [0, 2, 4], [0, 4, 5], [3, 2, 1], [3, 1, 5], [3, 4, 2], [3, 5, 4]];
    MeshData::new(vertices, faces.into_iter().flatten().collect())
}

/// A place in one of the beams, whose openings are `windows` and the doors.
fn home(index: usize, windows: &[(f32, f32)]) -> Vec3 {
    let own = |salt: i32| hash(index as i32 + 300, 500 + salt);
    let sun = sun_dir();
    let lit = |(_, side): &&(f32, f32)| side * sun.x > 0.0;
    let count = windows.iter().filter(lit).count();
    let across = (own(1) - 0.5) * 2.0;
    let pick = (own(2) * count as f32) as usize;
    // Half of it before the windows, and half in at the doors.
    let from = match windows.iter().filter(lit).nth(pick).filter(|_| index.is_multiple_of(2)) {
        Some((z, side)) => Vec3::new(side * HALF_W, 2.4 + 3.6 * own(3), z + across),
        _ => {
            let track = TRACKS[(index / 2) % 2];
            Vec3::new(track + across * DOOR_HALF * 0.9, 0.6 + 5.0 * own(3), -HALF_L)
        }
    };
    // As far along the beam as it goes before it meets the floor.
    let falls = (from.y - 0.25) / sun.y.max(0.05);
    let ends = ((HALF_L - 0.3 - from.z) / -sun.z).min((from.x + HALF_W - 0.1) / sun.x);
    from - sun * falls.min(ends).min(13.0) * own(4)
}

impl Dust {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let look = plain(0xffd9a0, 1.0, 0.0).with_emissive(1.5);
        let mesh = InstancedMesh::new(Geometry::custom(speck()), look, MOTES)
            .with_name("late-dust")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_reflect_in_mirrors(false);
        let node = scene.add_instanced_mesh(mesh);
        // Until somebody sees 1988 all of it is still in one place.
        scene.set_visible(node, false);
        Self {
            node,
            homes: (0..MOTES).map(|index| home(index, &kit.windows)).collect(),
        }
    }

    pub fn node(&self) -> NodeId {
        self.node
    }

    /// Draws it at `time`, with so much of the sun gone.
    pub fn draw(&self, scene: &mut Scene, time: f32, dark: f32) {
        scene.set_visible(self.node, dark < 1.0);
        let Some(mesh) = scene.instanced_mesh_mut(self.node).filter(|_| dark < 1.0) else {
            return;
        };
        mesh.refit_matrices(|index, matrix| {
            let own = |salt: i32| hash(index as i32 + 300, 520 + salt);
            let turn = |salt: i32, pace: f32| (time * pace * (0.6 + 0.8 * own(salt)) + own(salt + 1) * TAU).sin();
            let strays = Vec3::new(0.30 * turn(1, 0.17), 0.22 * turn(3, 0.13), 0.30 * turn(5, 0.15));
            // It catches the light as it turns.
            let glints = 0.75 + 0.25 * turn(7, 0.9);
            let size = (0.0011 + 0.0016 * own(9).powi(2)) * glints * (1.0 - dark);
            let at = self.homes.get(index).copied().unwrap_or_default() + strays;
            *matrix = Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, at);
        });
    }

    pub fn hide(&self, scene: &mut Scene) {
        scene.set_visible(self.node, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_speck_is_not_inside_out() {
        let mesh = speck();
        for three in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(mesh.vertices[three[i] as usize].pos));
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "{three:?}");
        }
    }

    #[test]
    fn it_hangs_in_the_shed() {
        for index in 0..MOTES {
            let at = home(index, &[(4.0, 1.0), (4.0, -1.0), (-6.0, 1.0)]);
            assert!(at.z.abs() <= HALF_L + 0.01);
            assert!(at.y > 0.2 && at.x.abs() <= HALF_W + 0.01, "{index} is at {at}");
        }
    }
}
