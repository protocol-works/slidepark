//! Meshes whose texture coordinates are in metres, so a tiling texture has a real-world size
//! on every face whatever the mesh's proportions.
//!
//! One UV unit is one metre. Pair these with a material made by [`super::Assets::material`],
//! whose `tile_m` argument says how many metres one repeat of the texture covers.
//!
//! The engine's own `BoxGeometry` and friends stretch `0..1` over each face, which is right for
//! plain colours but smears brick and tile.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

/// Appends a quad `p0 p1 p2 p3` (in order around its edge) facing `normal`. The winding is
/// corrected to be counter-clockwise seen from the side the normal points to.
fn push_quad(mesh: &mut MeshData, corners: [Vec3; 4], uvs: [Vec2; 4], normal: Vec3) {
    let base = mesh.vertices.len() as u16;
    for (p, uv) in corners.iter().zip(uvs) {
        mesh.vertices
            .push(Vertex::new(p.to_array(), normal.to_array(), uv.to_array()));
    }
    let facing = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .dot(normal);
    let order: [u16; 6] = if facing >= 0.0 {
        [0, 1, 2, 0, 2, 3]
    } else {
        [0, 2, 1, 0, 3, 2]
    };
    mesh.indices.extend(order.map(|i| base + i));
}

/// A box of `size` centred on the origin. Side faces run their texture upright (`v` grows
/// downward from the top edge); the top and bottom map `x` to `u` and `z` to `v`.
pub fn box_m(size: Vec3) -> MeshData {
    let h = size.abs() * 0.5;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let faces: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::Z, Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
        (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
    ];
    for (n, u_dir, v_dir) in faces {
        let (hu, hv) = ((u_dir * h).length(), (v_dir * h).length());
        let center = n * h;
        let corner = |su: f32, sv: f32| center + u_dir * (su * hu) + v_dir * (sv * hv);
        let uv = |su: f32, sv: f32| Vec2::new((su + 1.0) * hu, (sv + 1.0) * hv);
        push_quad(
            &mut mesh,
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
            [uv(-1.0, -1.0), uv(1.0, -1.0), uv(1.0, 1.0), uv(-1.0, 1.0)],
            n,
        );
    }
    mesh
}

/// A box of `size` centred on the origin with its edges and corners rounded to `radius` over
/// `steps` segments, smooth-shaded. Moulded plastic, cast iron, cushions and anything else that is
/// handled: a sharp edge catches no light. UVs as [`box_m`], measured along the flat.
pub fn rounded_box_m(size: Vec3, radius: f32, steps: u32) -> MeshData {
    let h = size.abs() * 0.5;
    let r = radius.clamp(1e-4, h.min_element());
    let steps = steps.clamp(1, 12);
    let inner = h - Vec3::splat(r);
    // Offsets from the middle along one axis: round the one edge, across the flat, round the other.
    let stops = |flat: f32| -> Vec<f32> {
        let bend = |i: u32| (std::f32::consts::FRAC_PI_4 * i as f32 / steps as f32).tan() * r;
        (0..=steps)
            .rev()
            .map(|i| -flat - bend(i))
            .chain((0..=steps).map(|i| flat + bend(i)))
            .collect()
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (n, u_dir, v_dir) in [
        (Vec3::Z, Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
        (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
    ] {
        let us = stops((u_dir * inner).length());
        let vs = stops((v_dir * inner).length());
        let (hu, hv) = ((u_dir * h).length(), (v_dir * h).length());
        let base = mesh.vertices.len() as u16;
        for v in &vs {
            for u in &us {
                let on_cube = n * h + u_dir * *u + v_dir * *v;
                let core = on_cube.clamp(-inner, inner);
                let normal = (on_cube - core).normalize_or(n);
                mesh.vertices.push(Vertex::new(
                    (core + normal * r).to_array(),
                    normal.to_array(),
                    [u + hu, v + hv],
                ));
            }
        }
        let across = us.len() as u16;
        for j in 0..vs.len() as u16 - 1 {
            for i in 0..across - 1 {
                let a = base + j * across + i;
                let (b, c, d) = (a + 1, a + across, a + across + 1);
                // `u` right and `v` down the face, so this winds outwards.
                mesh.indices.extend([a, c, b, b, c, d]);
            }
        }
    }
    mesh
}

/// A horizontal rectangle on `y = 0` facing up, `width` along X and `depth` along Z.
pub fn plane_m(width: f32, depth: f32) -> MeshData {
    let (hx, hz) = (width.abs() * 0.5, depth.abs() * 0.5);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let corner = |sx: f32, sz: f32| Vec3::new(sx * hx, 0.0, sz * hz);
    let uv = |sx: f32, sz: f32| Vec2::new((sx + 1.0) * hx, (sz + 1.0) * hz);
    push_quad(
        &mut mesh,
        [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        [uv(-1.0, -1.0), uv(1.0, -1.0), uv(1.0, 1.0), uv(-1.0, 1.0)],
        Vec3::Y,
    );
    mesh
}

/// A vertical rectangle centred on the origin facing `+Z`, `width` along X and `height` along Y.
pub fn wall_m(width: f32, height: f32) -> MeshData {
    let (hx, hy) = (width.abs() * 0.5, height.abs() * 0.5);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let corner = |sx: f32, sy: f32| Vec3::new(sx * hx, -sy * hy, 0.0);
    let uv = |sx: f32, sy: f32| Vec2::new((sx + 1.0) * hx, (sy + 1.0) * hy);
    push_quad(
        &mut mesh,
        [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        [uv(-1.0, -1.0), uv(1.0, -1.0), uv(1.0, 1.0), uv(-1.0, 1.0)],
        Vec3::Z,
    );
    mesh
}

/// A flat disc on `y = 0` facing up, for round floors.
pub fn disc_m(radius: f32, segments: u32) -> MeshData {
    let segments = segments.clamp(3, 512);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let up = Vec3::Y.to_array();
    mesh.vertices
        .push(Vertex::new([0.0; 3], up, [radius, radius]));
    for i in 0..=segments {
        let a = i as f32 / segments as f32 * TAU;
        let (x, z) = (a.cos() * radius, a.sin() * radius);
        mesh.vertices
            .push(Vertex::new([x, 0.0, z], up, [x + radius, z + radius]));
    }
    for i in 1..=segments as u16 {
        // Counter-clockwise seen from above.
        mesh.indices.extend([0, i + 1, i]);
    }
    mesh
}

/// The side of an upright cylinder (no caps) centred on the origin, or an arc of it.
///
/// `u` is the arc length in metres and `v` grows downward from the top edge. With `inward` the
/// surface faces the axis: the wall of a round room seen from inside.
pub fn cylinder_m(
    radius: f32,
    height: f32,
    segments: u32,
    arc: (f32, f32),
    inward: bool,
) -> MeshData {
    let segments = segments.clamp(1, 1024);
    let half = height.abs() * 0.5;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=segments {
        let a = arc.0 + (arc.1 - arc.0) * (i as f32 / segments as f32);
        let radial = Vec3::new(a.cos(), 0.0, a.sin());
        let normal = if inward { -radial } else { radial };
        let u = (a - arc.0).abs() * radius;
        for (y, v) in [(half, 0.0), (-half, height.abs())] {
            let p = radial * radius + Vec3::Y * y;
            mesh.vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), [u, v]));
        }
    }
    for i in 0..segments as u16 {
        let (a, b, c, d) = (i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 3);
        // Wind by checking one triangle against the wanted normal.
        let p = |k: u16| Vec3::from(mesh.vertices[k as usize].pos);
        let n = Vec3::from(mesh.vertices[a as usize].normal);
        if (p(b) - p(a)).cross(p(c) - p(a)).dot(n) >= 0.0 {
            mesh.indices.extend([a, b, c, c, b, d]);
        } else {
            mesh.indices.extend([a, c, b, c, d, b]);
        }
    }
    mesh
}

/// Rewrites a mesh's texture coordinates by box projection, in metres: each vertex is mapped
/// along the axis its normal mostly points along. `scale` is the mesh's world scale, so scaled
/// meshes keep the right texture size.
///
/// Works on any mesh (lathes, tubes, imported models). Faces at 45 degrees stretch a little, and
/// smooth meshes show a seam where the dominant axis changes.
pub fn box_project(mesh: &mut MeshData, scale: Vec3) {
    for vertex in &mut mesh.vertices {
        let p = Vec3::from(vertex.pos) * scale;
        let n = Vec3::from(vertex.normal).abs();
        vertex.uv = if n.y >= n.x && n.y >= n.z {
            [p.x, p.z]
        } else if n.x >= n.z {
            [-p.z * Vec3::from(vertex.normal).x.signum(), -p.y]
        } else {
            [p.x * Vec3::from(vertex.normal).z.signum(), -p.y]
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faces_out(mesh: &MeshData) -> bool {
        mesh.indices.as_chunks::<3>().0.iter().all(|t| {
            let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
            let n = Vec3::from(mesh.vertices[t[0] as usize].normal);
            (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).dot(n) > 0.0
        })
    }

    #[test]
    fn a_rounded_box_keeps_its_size_and_faces_outwards() {
        let size = Vec3::new(0.4, 0.2, 0.3);
        let mesh = rounded_box_m(size, 0.05, 3);
        let reach = mesh
            .vertices
            .iter()
            .fold(Vec3::ZERO, |m, v| m.max(Vec3::from(v.pos).abs()));
        assert!((reach - size * 0.5).length() < 1e-4, "{reach}");
        for t in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
            let face = (b - a).cross(c - a);
            assert!(face.dot(a + b + c) > -1e-9, "wound inwards at {a}");
        }
    }

    #[test]
    fn box_uvs_are_in_metres_on_every_face() {
        let mesh = box_m(Vec3::new(4.0, 3.0, 0.5));
        assert_eq!(mesh.vertices.len(), 24);
        assert!(faces_out(&mesh));
        // The +Z face is 4 m wide and 3 m tall.
        let max_u = mesh.vertices[..4]
            .iter()
            .map(|v| v.uv[0])
            .fold(0.0, f32::max);
        let max_v = mesh.vertices[..4]
            .iter()
            .map(|v| v.uv[1])
            .fold(0.0, f32::max);
        assert!((max_u - 4.0).abs() < 1e-5 && (max_v - 3.0).abs() < 1e-5);
        // Its top edge has v = 0.
        assert!(
            mesh.vertices[..4]
                .iter()
                .all(|v| (v.pos[1] > 0.0) == (v.uv[1] < 1e-5))
        );
    }

    #[test]
    fn simple_shapes_wind_counter_clockwise() {
        assert!(faces_out(&plane_m(3.0, 2.0)));
        assert!(faces_out(&wall_m(3.0, 2.0)));
        assert!(faces_out(&disc_m(2.0, 12)));
        assert!(faces_out(&cylinder_m(2.0, 3.0, 16, (0.0, TAU), false)));
        assert!(faces_out(&cylinder_m(2.0, 3.0, 16, (0.0, TAU), true)));
    }

    #[test]
    fn cylinder_u_is_arc_length() {
        let mesh = cylinder_m(2.0, 3.0, 8, (0.0, TAU), true);
        let max_u = mesh.vertices.iter().map(|v| v.uv[0]).fold(0.0, f32::max);
        assert!((max_u - TAU * 2.0).abs() < 1e-4);
    }
}
