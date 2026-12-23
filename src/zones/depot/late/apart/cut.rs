//! Taking a mesh apart that was built in one piece: its triangles, one by one, and what is left of one between
//! four straight cuts.

use relic::core::MeshEntry;
use relic::prelude::*;

/// A corner of one: where it is, which way it faces, its place in the picture and in the light that was baked.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub out: Vec3,
    pub uv: Vec2,
    pub lit: Vec2,
}

pub type Triangle = [Corner; 3];

/// Every triangle of the mesh at `node`.
pub fn triangles(scene: &Scene, node: NodeId) -> Vec<Triangle> {
    let Some(mesh) = scene.meshes().iter().find(|mesh| mesh.node == node) else {
        return Vec::new();
    };
    let mesh = mesh.geometry.to_mesh_data();
    (mesh.indices.as_chunks::<3>().0.iter())
        .filter_map(|three| {
            let corner = |i: usize| {
                let which = three[i] as usize;
                let own = mesh.vertices.get(which)?;
                Some(Corner {
                    at: own.pos.into(),
                    out: own.normal.into(),
                    uv: own.uv.into(),
                    lit: mesh.lightmap_uv(which).into(),
                })
            };
            Some([corner(0)?, corner(1)?, corner(2)?])
        })
        .collect()
}

/// Hangs the meshes at `nodes` under the node `group`, with every other that has the same shape: the first lap has some of
/// them a second time, freshly painted, and shows one or the other.
pub fn gathered(scene: &mut Scene, group: NodeId, nodes: &[NodeId]) {
    let shape = |mesh: &MeshEntry| match &mesh.geometry {
        Geometry::Custom(shape) => Some(std::sync::Arc::as_ptr(shape)),
        _ => None,
    };
    let shapes: Vec<_> = (scene.meshes().iter())
        .filter(|mesh| nodes.contains(&mesh.node))
        .filter_map(shape)
        .collect();
    let all: Vec<NodeId> = (scene.meshes().iter())
        .filter(|mesh| nodes.contains(&mesh.node) || shape(mesh).is_some_and(|own| shapes.contains(&own)))
        .map(|mesh| mesh.node)
        .collect();
    under_one(scene, group, all);
}

/// Hangs `nodes` under `group`, which is there or not and must have been in the scene before them.
pub fn under_one(scene: &mut Scene, group: NodeId, nodes: Vec<NodeId>) {
    for node in nodes {
        let hangs = scene.graph_mut().set_parent(node, Some(group));
        debug_assert!(hangs, "a group comes before what is in it");
    }
}

/// How far `triangle` reaches each way.
pub fn reach(triangle: &Triangle) -> (Vec3, Vec3) {
    let [a, b, c] = triangle.map(|corner| corner.at);
    (a.min(b).min(c), a.max(b).max(c))
}

/// The point `k` of the way from `a` to `b`.
fn between(a: &Corner, b: &Corner, k: f32) -> Corner {
    Corner {
        at: a.at.lerp(b.at, k),
        out: a.out.lerp(b.out, k).normalize_or(Vec3::Z),
        uv: a.uv.lerp(b.uv, k),
        lit: a.lit.lerp(b.lit, k),
    }
}

/// What of `triangle` lies between `x0` and `x1` and between `y0` and `y1`, in triangles.
pub fn between_cuts(triangle: &Triangle, [x0, x1, y0, y1]: [f32; 4]) -> Vec<Triangle> {
    cut(triangle, &[(Vec3::X, x0), (Vec3::NEG_X, -x1), (Vec3::Y, y0), (Vec3::NEG_Y, -y1)])
}

/// The same on the floor: between `x0` and `x1` and between `z0` and `z1`.
pub fn between_floor_cuts(triangle: &Triangle, [x0, x1, z0, z1]: [f32; 4]) -> Vec<Triangle> {
    cut(triangle, &[(Vec3::X, x0), (Vec3::NEG_X, -x1), (Vec3::Z, z0), (Vec3::NEG_Z, -z1)])
}

/// What of `triangle` lies beyond every one of `cuts`, each a way and how far along it the cut is.
pub fn cut(triangle: &Triangle, cuts: &[(Vec3, f32)]) -> Vec<Triangle> {
    let mut shape = triangle.to_vec();
    for (way, from) in cuts {
        let far = |corner: &Corner| corner.at.dot(*way) - from;
        let mut left = Vec::with_capacity(shape.len() + 1);
        for (i, corner) in shape.iter().enumerate() {
            let next = &shape[(i + 1) % shape.len()];
            let (here, there) = (far(corner), far(next));
            if here >= 0.0 {
                left.push(*corner);
            }
            if (here > 0.0 && there < 0.0) || (here < 0.0 && there > 0.0) {
                left.push(between(corner, next, here / (here - there)));
            }
        }
        shape = left;
        if shape.len() < 3 {
            return Vec::new();
        }
    }
    (1..shape.len() - 1).map(|i| [shape[0], shape[i], shape[i + 1]]).collect()
}

/// A square of a wall: its four corners in turn, which way it faces, and where they are in the picture.
pub fn square(out: &mut Vec<Triangle>, corners: [Vec3; 4], uv: [Vec2; 4], facing: Vec3) {
    let turns = (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(facing) > 0.0;
    let at = |i: usize| Corner { at: corners[i], out: facing, uv: uv[i], lit: Vec2::ZERO };
    let faces = if turns { [[0, 1, 2], [0, 2, 3]] } else { [[0, 2, 1], [0, 3, 2]] };
    out.extend(faces.map(|three| three.map(at)));
}

/// All of `triangles` as meshes, as few as it goes.
pub fn meshes(triangles: &[Triangle]) -> Vec<MeshData> {
    const MOST: usize = u16::MAX as usize / 3;
    (triangles.chunks(MOST))
        .map(|some| {
            let corners = || some.iter().flatten();
            let vertices: Vec<Vertex> = corners()
                .map(|own| Vertex::new(own.at.to_array(), own.out.to_array(), own.uv.to_array()))
                .collect();
            let indices = (0..vertices.len() as u16).collect();
            let mut mesh = MeshData::new(vertices, indices);
            if corners().any(|own| own.lit != Vec2::ZERO) {
                mesh = mesh.with_lightmap_uvs(corners().map(|own| own.lit.to_array()).collect());
            }
            mesh.optimize_vertex_cache();
            mesh
        })
        .collect()
}

/// A box of `size` round the middle, whose picture is `uv(face, u, v)` on each of its six faces: the first shows
/// Z, and there `u` goes along X and `v` down.
pub fn block(size: Vec3, uv: impl Fn(usize, f32, f32) -> [f32; 2]) -> MeshData {
    let half = size * 0.5;
    let faces = [
        (Vec3::Z, Vec3::X),
        (Vec3::NEG_Z, Vec3::NEG_X),
        (Vec3::Y, Vec3::X),
        (Vec3::NEG_Y, Vec3::X),
        (Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_X, Vec3::Z),
    ];
    let mut all = Vec::new();
    for (which, (out, right)) in faces.into_iter().enumerate() {
        let up = out.cross(right);
        let at = |u: f32, v: f32| (out + right * (2.0 * u - 1.0) + up * (1.0 - 2.0 * v)) * half;
        let round = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let corners = round.map(|(u, v)| at(u, v));
        square(&mut all, corners, round.map(|(u, v)| uv(which, u, v).into()), out);
    }
    meshes(&all).pop().unwrap_or_else(|| MeshData::new(Vec::new(), Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(all: &[Triangle]) -> f32 {
        let one = |t: &Triangle| {
            let [a, b, c] = t.map(|corner| corner.at);
            (b - a).cross(c - a).length() * 0.5
        };
        all.iter().map(one).sum()
    }

    #[test]
    fn four_cuts_leave_what_is_between_them() {
        let at = |x: f32, y: f32| Corner {
            at: Vec3::new(x, y, 0.0),
            out: Vec3::Z,
            uv: Vec2::new(x, 1.0 - y),
            lit: Vec2::ZERO,
        };
        let whole = [at(0.0, 0.0), at(4.0, 0.0), at(0.0, 4.0)];
        let left = between_cuts(&whole, [0.0, 1.0, 0.0, 1.0]);
        assert!((area(&left) - 1.0).abs() < 1e-5);
        for corner in left.iter().flatten() {
            assert!((corner.uv.x - corner.at.x).abs() < 1e-5);
            assert!((corner.uv.y - 1.0 + corner.at.y).abs() < 1e-5);
        }
        assert!(between_cuts(&whole, [5.0, 6.0, 0.0, 1.0]).is_empty());
        let parts = [[0.0, 2.0, 0.0, 9.0], [2.0, 9.0, 0.0, 9.0]];
        let sum: f32 = parts.iter().map(|cuts| area(&between_cuts(&whole, *cuts))).sum();
        assert!((sum - 8.0).abs() < 1e-4);
    }

    #[test]
    fn a_block_faces_outwards() {
        let mesh = block(Vec3::new(1.0, 2.0, 3.0), |_, u, v| [u, v]);
        assert_eq!(mesh.triangle_count(), 12);
        for three in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(mesh.vertices[three[i] as usize].pos));
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
        }
    }
}
