//! Bathrobes with nobody in them, as the rides to and from the Other Yous have them: a crowd that is drawn in a
//! few instanced meshes, each robe wherever its [`Figure`] says.

use std::f32::consts::TAU;

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use crate::interact::kit::Parts;

/// What they come in: pink, green and blue.
pub const WEARS: [u32; 3] = [0xf0_7a_9c, 0x46_b9_8a, 0x4f_86_e0];
/// Where the right shoulder is, in a robe's own frame.
pub const SHOULDER: Vec3 = Vec3::new(0.205, 1.375, 0.0);
/// Hands that hang, right and left.
pub const HANGS: [Vec3; 2] = [Vec3::new(0.27, 0.80, -0.05), Vec3::new(-0.27, 0.80, -0.05)];

/// One of them: its feet, its own upright frame looking along `-Z`, and its hands, right and left.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub at: Vec3,
    pub turn: Quat,
    pub hands: [Vec3; 2],
    /// How much air there is in it, `0.0..=1.0`.
    pub full: f32,
}

/// Which way somebody looks who goes `on` and stands `up`.
pub fn stands(on: Vec3, up: Vec3) -> Quat {
    let right = on.cross(up).normalize_or(Vec3::X);
    Quat::from_mat3(&relic::glam::Mat3::from_cols(right, up, right.cross(up)))
}

/// A robe for the grey box: as many corners as the real one has, at each of three distances.
fn bodies() -> [Geometry; 3] {
    [(96, 60), (28, 28), (10, 12)].map(|(round, high)| {
        let mut parts = Parts::new();
        parts.sheet(round, high, |u, v| {
            let a = -u * TAU;
            let y = 0.34 + 1.14 * v;
            let waist = 1.0 - 0.32 * (-((v - 0.6) / 0.16).powi(2)).exp();
            let r = (0.29 - 0.10 * v) * waist * (1.0 + 0.05 * (a * 8.0).sin() * (1.0 - v));
            (Vec3::new(r * a.cos(), y, 0.75 * r * a.sin()), [u, v])
        });
        Geometry::custom(parts.mesh())
    })
}

/// A sleeve, a metre long along `Y`.
fn sleeves() -> [Geometry; 3] {
    [(24, 50), (10, 14), (6, 2)].map(|(round, high)| {
        let mut parts = Parts::new();
        parts.sheet(round, high, |u, v| {
            let a = -u * TAU;
            let r = 0.075 + 0.035 * v;
            (Vec3::new(r * a.cos(), v, r * a.sin()), [u, v])
        });
        Geometry::custom(parts.mesh())
    })
}

/// Everybody, as the meshes that show them. The rider's own sleeve is the last of the sleeves.
pub struct Crowd {
    body: NodeId,
    sleeves: NodeId,
}

/// Where whoever is not there is: too small to be seen.
const NOWHERE: Mat4 = Mat4::from_cols_array(&[
    1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 900.0, 0.0, 1.0,
]);

/// A sleeve from one place to another.
fn sleeve(from: Vec3, to: Vec3) -> Mat4 {
    let way = to - from;
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Y));
    Mat4::from_scale_rotation_translation(Vec3::new(1.0, way.length().max(1e-3), 1.0), turn, from)
}

impl Crowd {
    /// As many as `wears` has colours, and the rider's own sleeve in the colour `own`.
    pub fn new(scene: &mut Scene, wears: &[u32], own: u32) -> Self {
        let cloth = StandardMaterial::new([1.0; 3], 0.0, 0.9)
            .with_double_sided(true)
            .with_translucency(0.45, 0xffffff);
        let mut add = |[near, across, far]: [Geometry; 3], colours: Vec<u32>, name: &str| {
            let mut mesh = InstancedMesh::new(near, cloth, colours.len())
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false);
            mesh.push_lod_level(5.0, across);
            mesh.push_lod_level(14.0, far);
            for (i, hex) in colours.into_iter().enumerate() {
                mesh.set_color_at(i, srgb_to_linear(hex_rgb(hex)));
            }
            scene.add_instanced_mesh(mesh)
        };
        let both = wears.iter().flat_map(|hex| [*hex; 2]).chain([own]);
        Self {
            body: add(bodies(), wears.to_vec(), "lucid-robes"),
            sleeves: add(sleeves(), both.collect(), "lucid-sleeves"),
        }
    }

    /// Puts them where `all` says, and the rider's own sleeve from one place to another.
    pub fn show(&self, scene: &mut Scene, all: &[Option<Figure>], own: Option<(Vec3, Vec3)>) {
        let stands = |one: Figure| {
            let wide = Vec3::new(1.0 + 0.22 * one.full, 1.0, 1.0 + 0.45 * one.full);
            Mat4::from_scale_rotation_translation(wide, one.turn, one.at)
        };
        let get = |i: usize| all.get(i).copied().flatten();
        if let Some(mesh) = scene.instanced_mesh_mut(self.body) {
            mesh.refit_matrices(|i, m| *m = get(i).map_or(NOWHERE, stands));
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.sleeves) {
            mesh.refit_matrices(|i, m| {
                *m = if i == all.len() * 2 {
                    own.map_or(NOWHERE, |(from, to)| sleeve(from, to))
                } else {
                    get(i / 2).map_or(NOWHERE, |one| {
                        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                        stands(one) * sleeve(SHOULDER * Vec3::new(side, 1.0, 1.0), one.hands[i % 2])
                    })
                };
            });
        }
    }
}
