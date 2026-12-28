//! Parts for the model: made of few triangles, because everything on the table hangs in the scene
//! twice and is lit by several lamps, and painted from one sheet of swatches.

use std::f32::consts::TAU;
use std::ops::{Deref, DerefMut};

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use crate::assets::uv;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// The swatches of `paints_albedo.jpg`, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Swatch {
    Slate,
    Iron,
    Dark,
    Teal,
    Coral,
    Yellow,
    Plush,
    White,
    Red,
    Gold,
    Cream,
    Leaf,
    Bark,
    Skin,
    Navy,
    /// Oilskin.
    Oil,
}

impl Swatch {
    /// The corners of its field on the sheet.
    pub fn field(self) -> [Vec2; 2] {
        let cell = self as u8;
        let corner = Vec2::new(f32::from(cell % 4), f32::from(cell / 4));
        [corner * 0.25, (corner + 1.0) * 0.25]
    }
}

/// How often a swatch fits into a metre of the model.
const TIGHT: f32 = 7.0;

/// Turns the texture coordinates of `mesh`, which are in metres, into places in `swatch`.
pub fn paint(mesh: MeshData, swatch: Swatch) -> MeshData {
    paint_at(mesh, swatch, 1.0)
}

/// The same with the swatch `dense` times as fine.
pub fn paint_at(mut mesh: MeshData, swatch: Swatch, dense: f32) -> MeshData {
    let cell = swatch as u8;
    let corner = Vec2::new(f32::from(cell % 4), f32::from(cell / 4));
    // There and back again, so that it stays inside its own field.
    let fold = |x: f32| 1.0 - ((x * TIGHT * dense).rem_euclid(2.0) - 1.0).abs();
    for v in &mut mesh.vertices {
        let at = Vec2::new(fold(v.uv[0]), fold(v.uv[1]));
        v.uv = ((corner + 0.06 + at * 0.88) * 0.25).to_array();
    }
    mesh
}

/// A cloth of `across` by `along` patches with a smooth surface: `point` gives the place and the
/// texture coordinates of each knot. It faces the way `across` crossed with `along` points.
pub fn woven(across: u16, along: u16, point: impl Fn(u16, u16) -> (Vec3, [f32; 2])) -> MeshData {
    let knots: Vec<(Vec3, [f32; 2])> = (0..=along)
        .flat_map(|j| (0..=across).map(move |i| (i, j)))
        .map(|(i, j)| point(i, j))
        .collect();
    let row = usize::from(across) + 1;
    let at = |i: u16, j: u16| knots[usize::from(j) * row + usize::from(i)].0;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=along {
        for i in 0..=across {
            let du = at((i + 1).min(across), j) - at(i.saturating_sub(1), j);
            let dv = at(i, (j + 1).min(along)) - at(i, j.saturating_sub(1));
            let normal = du.cross(dv).normalize_or(Vec3::Y).to_array();
            let (p, uv) = knots[usize::from(j) * row + usize::from(i)];
            mesh.vertices.push(Vertex::new(p.to_array(), normal, uv));
        }
    }
    let row = across + 1;
    for j in 0..along {
        for i in 0..across {
            let a = j * row + i;
            let (b, c, d) = (a + 1, a + row, a + row + 1);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
    mesh
}

/// [`Parts`] whose blocks, eggs, rings and bent rods are made of few triangles.
#[derive(Default)]
pub struct Small(Parts);

impl Deref for Small {
    type Target = Parts;
    fn deref(&self) -> &Parts {
        &self.0
    }
}

impl DerefMut for Small {
    fn deref_mut(&mut self) -> &mut Parts {
        &mut self.0
    }
}

impl Small {
    /// Nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The merged mesh.
    pub fn mesh(self) -> MeshData {
        self.0.mesh()
    }

    /// Adds the merged mesh to `scene` at `pose`.
    pub fn spawn(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        pose: Pose3,
    ) -> NodeId {
        self.0.spawn(scene, material, name, pose)
    }

    /// A box with a bevel of `radius`, or none if it is thin.
    pub fn block(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        let mut mesh = if size.min_element() < 0.0095 {
            uv::box_m(size)
        } else {
            uv::rounded_box_m(size, radius, 1)
        };
        // The grain runs along the longest side.
        let long = [Vec3::X, Vec3::Y, Vec3::Z]
            .into_iter()
            .max_by(|a, b| a.dot(size).total_cmp(&b.dot(size)))
            .unwrap_or(Vec3::X);
        let shift = (at.x * 3.7 + at.y * 5.3 + at.z * 2.9).fract();
        for v in &mut mesh.vertices {
            let (p, n) = (Vec3::from(v.pos), Vec3::from(v.normal).abs());
            let face = if n.x > n.y.max(n.z) {
                Vec3::X
            } else if n.y > n.z {
                Vec3::Y
            } else {
                Vec3::Z
            };
            let across = (Vec3::ONE - long - face).max(Vec3::ZERO);
            v.uv = [p.dot(long) + shift, p.dot(across) + shift + n.y * 0.31];
        }
        (self.0).add(&mesh, Mat4::from_rotation_translation(rotation, at));
        self
    }

    /// An ellipsoid with the half extents `half`.
    pub fn egg(&mut self, half: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        let world = Mat4::from_scale_rotation_translation(half, rotation, at);
        self.0.add(&sphere_mesh(1.0, 6, 9), world);
        self
    }

    /// A ring of `radius` and thickness `tube` about `axis`.
    pub fn ring(&mut self, at: Vec3, axis: Vec3, radius: f32, tube: f32) -> &mut Self {
        let axis = axis.normalize_or(Vec3::Z);
        let side = axis.any_orthonormal_vector();
        let up = axis.cross(side);
        let round: Vec<Vec3> = (0..=18)
            .map(|i| {
                let a = i as f32 / 18.0 * TAU;
                at + (side * a.cos() + up * a.sin()) * radius
            })
            .collect();
        self.through(&round, tube, 4)
    }

    /// A bent rod in a smooth curve through `points`.
    pub fn bent(&mut self, points: &[Vec3], radius: f32, sides: u32) -> &mut Self {
        if points.len() >= 8 {
            return self.through(points, radius, sides);
        }
        let curve = CatmullRomCurve::new(points.to_vec());
        let steps = points.len().saturating_sub(1) * 5;
        let fine: Vec<Vec3> = (0..=steps)
            .map(|i| curve.point(i as f32 / steps.max(1) as f32))
            .collect();
        self.through(&fine, radius, sides)
    }

    /// A rod with a joint at each of `points`.
    pub fn through(&mut self, points: &[Vec3], radius: f32, sides: u32) -> &mut Self {
        let last = points.len().saturating_sub(1);
        if last == 0 {
            return self;
        }
        let closed = points[0].distance(points[last]) < radius * 0.1;
        let way = |i: usize| {
            let (a, b) = if closed && (i == 0 || i == last) {
                (points[last - 1], points[1])
            } else {
                (points[i.saturating_sub(1)], points[(i + 1).min(last)])
            };
            (b - a).normalize_or(Vec3::Z)
        };
        let mut side = way(0).any_orthonormal_vector();
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let mut along = 0.0;
        for (i, p) in points.iter().enumerate() {
            let ahead = way(i);
            side = (side - ahead * side.dot(ahead)).normalize_or(ahead.any_orthonormal_vector());
            let up = ahead.cross(side);
            if i > 0 {
                along += p.distance(points[i - 1]);
            }
            for k in 0..=sides {
                let a = k as f32 / sides as f32 * TAU;
                let out = side * a.cos() + up * a.sin();
                let uv = [along, a * radius];
                mesh.vertices.push(Vertex::new(
                    (*p + out * radius).to_array(),
                    out.to_array(),
                    uv,
                ));
            }
        }
        let round = sides as u16 + 1;
        for i in 0..last as u16 {
            for k in 0..sides as u16 {
                let a = i * round + k;
                let (b, c, d) = (a + 1, a + round, a + round + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
        self.0.add(&mesh, Mat4::IDENTITY);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bent_rod_faces_outwards() {
        let mut rod = Small::new();
        rod.bent(&[Vec3::ZERO, Vec3::X, Vec3::new(2.0, 1.0, 0.0)], 0.1, 6);
        rod.ring(Vec3::new(0.0, 5.0, 0.0), Vec3::Y, 1.0, 0.1);
        let mesh = rod.mesh();
        for t in mesh.indices.chunks(3) {
            let corner = |k: usize| mesh.vertices[usize::from(t[k])];
            let p = [0, 1, 2].map(|k| Vec3::from(corner(k).pos));
            let facing = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(facing.dot(Vec3::from(corner(0).normal)) > -1e-9);
        }
    }
}
