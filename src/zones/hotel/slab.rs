//! Boxes with an edge that catches the light, for things there are hundreds of.

use relic::core::{Vertex, torus_mesh};
use relic::prelude::*;

use crate::assets::uv;
use crate::interact::kit::Parts;

/// The faces of a box: where each looks, and the ways its picture runs right and down.
const FACES: [[Vec3; 3]; 6] = [
    [Vec3::Z, Vec3::X, Vec3::NEG_Y],
    [Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y],
    [Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y],
    [Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y],
    [Vec3::Y, Vec3::X, Vec3::Z],
    [Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z],
];

/// Cheap shapes.
pub trait Slab {
    /// As [`Parts::block`], with as few corners as its edge can do with.
    fn slab(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self;
    /// As [`Parts::egg`], for studs and knobs.
    fn bead(&mut self, half: Vec3, at: Vec3, rotation: Quat) -> &mut Self;
    /// As [`Parts::ring`], for one no bigger than a coin.
    fn link(&mut self, at: Vec3, radius: f32, tube: f32) -> &mut Self;
}

impl Slab for Parts {
    fn slab(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        let place = Mat4::from_rotation_translation(rotation, at);
        if size.min_element() < 0.012 {
            // Paper, slats and the like: nobody sees an edge on them.
            self.add(&uv::box_m(size), place)
        } else if radius < 0.045 {
            self.add(&bevelled(size, radius), place)
        } else {
            self.add(&uv::rounded_box_m(size, radius, 1), place)
        }
    }

    fn bead(&mut self, half: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        let mesh = uv::rounded_box_m(Vec3::splat(2.0), 1.0, 1);
        self.add(
            &mesh,
            Mat4::from_scale_rotation_translation(half, rotation, at),
        )
    }

    fn link(&mut self, at: Vec3, radius: f32, tube: f32) -> &mut Self {
        self.add(&torus_mesh(radius, tube, 4, 9), Mat4::from_translation(at))
    }
}

/// A box whose edges are cut off, lit as if they were round: 44 triangles. One unit of its texture
/// coordinates is a metre.
fn bevelled(size: Vec3, radius: f32) -> MeshData {
    let h = size.abs() * 0.5;
    let r = radius.clamp(1e-4, h.min_element() * 0.8);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // The corner towards `sign` as the face looking along `n` has it.
    let corner = |sign: Vec3, n: Vec3| sign * (h - Vec3::splat(r)) + n * r;
    let picture = |face: [Vec3; 3], at: Vec3| {
        [
            face[1].dot(at) + face[1].abs().dot(h),
            face[2].dot(at) + face[2].abs().dot(h),
        ]
    };
    let mut fill = |corners: &[(Vec3, Vec3)], face: [Vec3; 3], out: Vec3| {
        let base = mesh.vertices.len() as u16;
        for (at, normal) in corners {
            mesh.vertices.push(Vertex::new(
                at.to_array(),
                normal.to_array(),
                picture(face, *at),
            ));
        }
        for k in 1..corners.len() as u16 - 1 {
            let [a, b, c] = [0, usize::from(k), usize::from(k) + 1].map(|i| corners[i].0);
            let faces_out = (b - a).cross(c - a).dot(out) > 0.0;
            let (b, c) = if faces_out { (k, k + 1) } else { (k + 1, k) };
            mesh.indices.extend([base, base + b, base + c]);
        }
    };
    for (index, face) in FACES.into_iter().enumerate() {
        let [n, u, v] = face;
        let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let flat = ring.map(|(a, b): (f32, f32)| (corner(n + u * a + v * b, n), n));
        fill(&flat, face, n);
        // The cut to every face that comes later.
        for [m, ..] in FACES.into_iter().skip(index + 1) {
            if n.dot(m).abs() > 0.5 {
                continue;
            }
            let along = n.cross(m);
            let (one, two) = (n + m - along, n + m + along);
            let cut = [
                (corner(one, n), n),
                (corner(two, n), n),
                (corner(two, m), m),
                (corner(one, m), m),
            ];
            fill(&cut, face, n + m);
        }
    }
    for k in 0..8_u8 {
        let side = |bit: u8| if k & 1 << bit == 0 { -1.0 } else { 1.0 };
        let sign = Vec3::new(side(0), side(1), side(2));
        let tip =
            [Vec3::X * sign.x, Vec3::Y * sign.y, Vec3::Z * sign.z].map(|n| (corner(sign, n), n));
        fill(&tip, FACES[0], sign);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slab_is_as_big_as_it_says_and_closed() {
        let size = Vec3::new(1.0, 0.2, 0.4);
        let mesh = bevelled(size, 0.02);
        assert_eq!(mesh.triangle_count(), 44);
        let at = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
        let far = (0..mesh.vertices.len() as u16).fold(Vec3::ZERO, |m, i| m.max(at(i).abs()));
        assert!(far.distance(size * 0.5) < 1e-5);
        // By the theorem of Gauss: what is closed and wound outwards has its volume.
        let volume: f32 = (mesh.indices.as_chunks::<3>().0.iter())
            .map(|[a, b, c]| at(*a).dot(at(*b).cross(at(*c))) / 6.0)
            .sum();
        assert!((0.077..0.08).contains(&volume), "{volume}");
    }
}
