//! The same room again behind every arch: eleven more at either end, and one behind the arches under the sky, which
//! stands on its head.

use std::f32::consts::PI;

use relic::prelude::*;

use super::Works;
use crate::zones::yous::plan::{BALL, GAP, HALF, NEXT};

/// How many rooms follow at either end.
const DEEP: usize = 11;
/// In how many of the others everything is to be seen, and from how many triangles on a shape is left out of the rest.
const NEAR: usize = 5;
const FINE: usize = 1500;
/// In how many of them somebody is to be seen, the nearest first.
const PEOPLED: usize = 18;

/// From this room to every one, itself first and then the nearest.
pub struct Rooms {
    all: Vec<Mat4>,
}

impl Rooms {
    pub fn new() -> Self {
        let mut all = vec![Mat4::IDENTITY];
        for k in 1..=DEEP {
            for way in [-1.0, 1.0] {
                all.push(Mat4::from_translation(Vec3::Z * (way * k as f32 * NEXT)));
            }
            if k == 1 {
                // Behind the arches under the sky.
                let over = Vec3::X * (HALF.x * 2.0 + GAP);
                all.push(Mat4::from_rotation_translation(
                    Quat::from_rotation_z(PI),
                    over,
                ));
            }
        }
        Self { all }
    }

    /// The rooms in which `each` robes are drawn, if there are to be no more than `most` altogether.
    pub fn for_robes(&self, each: usize, most: usize) -> &[Mat4] {
        let count = (most / each.max(1)).clamp(1, PEOPLED).min(self.all.len());
        &self.all[..count]
    }

    /// All but this one.
    fn others(&self) -> &[Mat4] {
        &self.all[1..]
    }

    /// The shell and everything that stands in it once more for every room, with the light that has been baked for
    /// this one. To be called after that.
    pub fn furnish(&self, scene: &mut Scene, room: NodeId, still: &[NodeId]) {
        let shapes: Vec<(Mesh, bool)> = (scene.meshes().iter())
            .filter(|mesh| still.contains(&mesh.node))
            .map(|mesh| {
                let mut twin =
                    Mesh::new(mesh.geometry.clone(), mesh.material).with_name("yous-again");
                twin.lightmap = mesh.lightmap;
                (twin.cast_shadow, twin.pickable) = (false, false);
                let fine =
                    mesh.lightmap.is_none() && mesh.geometry.to_mesh_data().triangle_count() > FINE;
                (twin, fine)
            })
            .collect();
        for (k, there) in self.others().iter().enumerate() {
            let (_, turn, at) = there.to_scale_rotation_translation();
            // Bars and pipes far off in the haze are nothing but triangles.
            for (shape, _) in shapes.iter().filter(|(_, fine)| k < NEAR || !fine) {
                let mut shape = shape.clone();
                shape.transform = Transform::from_translation(at).with_rotation(turn);
                scene.add_mesh_to(room, shape);
            }
        }
    }

    /// The ball of water and its falls in the other rooms: simple shapes, for they are far off.
    pub fn waters(&self, works: &mut Works<'_>) {
        let mut mesh = InstancedMesh::new(
            Geometry::custom(sphere_mesh(1.0, 20, 32)),
            crate::interact::kit::plain(0x7f_c9_d2, 0.05, 0.0)
                .with_opacity(0.62)
                .with_clearcoat(1.0, 0.03)
                .with_rim(0.1),
            self.others().len(),
        )
        .with_name("yous-balls")
        .with_pickable(false)
        .with_cast_shadow(false);
        for (k, there) in self.others().iter().enumerate() {
            mesh.set_matrix_at(k, *there * Mat4::from_scale(Vec3::splat(BALL)));
        }
        works.crowd(mesh);
    }
}
