//! The sun at the end of the river: a rose of five hundred petals of glass, two hundred metres across, that
//! goes round once in two minutes. It is there from the first moment, low over the valley, and gets
//! larger all through the ride. Its innermost petals fold away before the river, and in its heart lies
//! still water.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::course::Way;
use super::grey;
use crate::interact::kit::Parts;
use crate::links::meshkit::{hash1, smooth, tint};
use crate::vision::petal;

const FOLDS: usize = 50;
const RINGS: usize = 10;
/// How far out its petals reach, and the innermost of them at their outer ends.
const WIDE: f32 = 100.0;
const HEART: f32 = 17.0;
/// Seconds to go round once.
const ROUND: f32 = 120.0;
/// How far its middle is over the water that runs into it.
const OVER: f32 = 6.0;
/// Rings that fold away, and how far, in radians.
const FOLD: [f32; 2] = [1.75, 0.55];
/// Metres before the rose where they begin to, and where they have.
const OPENS: (f32, f32) = (150.0, 45.0);

/// Petal `n` in the coordinates of the rose, whose axis is Z, when it is `open`.
fn place(n: usize, open: f32) -> Mat4 {
    let ring = n / FOLDS;
    let grows = (WIDE / HEART).powf(1.0 / (RINGS - 1) as f32);
    let out = HEART * grows.powi(ring as i32);
    let long = if ring == 0 { HEART + 0.4 } else { 0.30 * out };
    let wide = out * TAU / FOLDS as f32 * if ring == 0 { 1.15 } else { 1.7 };
    let turn = ((n % FOLDS) as f32 + 0.5 * (ring % 2) as f32) / FOLDS as f32 * TAU;
    // They hang from their outer ends, and a little one over the other like scales.
    let folds = FOLD.get(ring).copied().unwrap_or(0.0) * open;
    Mat4::from_rotation_z(turn)
        * Mat4::from_translation(Vec3::new(0.0, out, 0.0))
        * Mat4::from_rotation_x(0.10 + folds)
        * Mat4::from_translation(Vec3::new(0.0, -0.5 * long, 0.0))
        * Mat4::from_scale(Vec3::new(wide, long, wide))
}

/// See the head of the file.
pub struct Rose {
    turns: NodeId,
    glass: NodeId,
    iron: NodeId,
    heart: NodeId,
    open: f32,
}

impl Rose {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let (at, on, _) = way.water(way.stops.rose);
        // Its face is towards whoever comes.
        let stands = Transform::from_translation(at + Vec3::Y * OVER)
            .with_rotation(Quat::from_rotation_arc(Vec3::NEG_Z, on));
        let turns = scene.add_group("again-rose", stands);
        let all = || (0..FOLDS * RINGS).map(|n| place(n, 0.0));
        let mut glass = InstancedMesh::from_matrices(
            Geometry::custom(petal(false, 6)),
            grey(0xffffff)
                .with_roughness(0.2)
                .with_emissive(0.9)
                .with_double_sided(true),
            all(),
        )
        .with_name("again-rose-glass")
        .with_pickable(false)
        .with_cast_shadow(false);
        for n in 0..FOLDS * RINGS {
            // From pale gold in the heart to a deep rose at the edge.
            const HUES: [u32; 5] = [0xffe9b4, 0xffc05a, 0xff9340, 0xf0603c, 0xc83a58];
            let ring = (n / FOLDS) as f32 / (RINGS - 1) as f32 * 3.99;
            let (a, b) = (HUES[ring as usize], HUES[ring as usize + 1]);
            let (a, b) = (Vec3::from(tint(a, 1.0)), Vec3::from(tint(b, 1.0)));
            let own = 0.72 + 0.4 * hash1(n as u32, 71);
            glass.set_color_at(n, (a.lerp(b, ring.fract()) * own).to_array());
        }
        let iron = InstancedMesh::from_matrices(
            Geometry::custom(petal(true, 6)),
            grey(0x4a4038).with_double_sided(true),
            all(),
        )
        .with_name("again-rose-iron")
        .with_pickable(false)
        .with_cast_shadow(false);
        let glass = scene.add_instanced_mesh(glass);
        let iron = scene.add_instanced_mesh(iron);
        for node in [glass, iron] {
            scene.graph_mut().set_parent(node, Some(turns));
        }
        // What one comes out into: a pale room without corners.
        let middle = way.water(0.5 * (way.stops.rose + way.stops.tail)).0;
        let mut room = Parts::new();
        room.egg(Vec3::new(50.0, 44.0, 62.0), Vec3::ZERO, Quat::IDENTITY);
        // Only its inside is drawn: from the river one sees through the near wall.
        let mut room = room.mesh();
        for tri in room.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
        for v in &mut room.vertices {
            v.normal = v.normal.map(|n| -n);
        }
        let heart = scene.add(
            Mesh::new(Geometry::custom(room), grey(0xf3e4d6).with_emissive(0.55))
                .with_name("again-heart")
                .with_position(middle + on * 42.0)
                .with_cast_shadow(false),
        );
        scene.set_visible(heart, false);
        Self {
            turns,
            glass,
            iron,
            heart,
            open: 0.0,
        }
    }

    /// Moves it on to `time` for a rider at `s`.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let on = way.water(way.stops.rose).1;
        if let Some(transform) = scene.transform_mut(self.turns) {
            transform.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, on)
                * Quat::from_rotation_z(time * TAU / ROUND);
        }
        let left = way.stops.rose - s;
        scene.set_visible(self.heart, left < OPENS.0 + 20.0);
        let open = smooth(OPENS.0, OPENS.1, left);
        if (open - self.open).abs() < 1e-5 {
            return;
        }
        self.open = open;
        for node in [self.glass, self.iron] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|n, matrix| {
                    if n < FOLDS * FOLD.len() {
                        *matrix = place(n, open);
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// Closed it has no hole in it that one could see the river go through, and open there is room for
    /// the river and its banks.
    #[test]
    fn it_opens_for_the_river() {
        let near = |open: f32| {
            (0..FOLDS * FOLD.len())
                .flat_map(|n| {
                    [-0.5, 0.0, 0.5].map(|y| place(n, open) * Vec3::Y.with_y(y).extend(1.0))
                })
                .filter(|p| p.z.abs() < 3.0)
                .map(|p| p.truncate().truncate().length())
                .fold(f32::MAX, f32::min)
        };
        assert!(near(0.0) < 1.0, "{}", near(0.0));
        assert!(
            near(1.0) > way().half(way().stops.rose) + 3.0,
            "{}",
            near(1.0)
        );
        // As slowly as something that large can.
        let way = way();
        let takes = way.when(way.stops.rose - OPENS.1) - way.when(way.stops.rose - OPENS.0);
        assert!(takes > 6.0, "{takes} s");
    }
}
