//! Her mesh, cut up as this room needs it: larger eyes, a smooth head, lips that part, and the eyes by
//! themselves.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use crate::zones::whale::body;

/// Her with eyes as large as the brass round one of them: a real whale's would be lost on her.
pub fn wide_eyed(mut mesh: MeshData) -> MeshData {
    const LARGER: f32 = 1.35;
    for vertex in &mut mesh.vertices {
        if (1.5..3.5).contains(&vertex.uv[0]) {
            let at = Vec3::from(vertex.pos);
            // Her right one is a ball about its own middle, which her shader puts in its place.
            let left = body::eye(-1.0).0;
            let middle = if at.distance(left) < 0.5 {
                left
            } else {
                Vec3::ZERO
            };
            vertex.pos = (middle + (at - middle) * LARGER).to_array();
        }
    }
    mesh
}

/// The same without the knobs on her head: they are drawn on glass, and would hang in it as bubbles.
pub fn smooth_headed(mesh: &MeshData) -> MeshData {
    let key = |v: &Vertex| v.pos.map(f32::to_bits);
    let knobs: HashSet<[u32; 3]> = (body::knobs().iter())
        .flat_map(|(_, knob)| knob.vertices.iter().map(key))
        .collect();
    let mut smooth = MeshData::new(mesh.vertices.clone(), Vec::new());
    for tri in mesh.indices.as_chunks::<3>().0 {
        let of = |k: &u16| mesh.vertices.get(usize::from(*k));
        if !(tri.iter().filter_map(of)).all(|v| knobs.contains(&key(v))) {
            smooth.indices.extend(tri);
        }
    }
    smooth
}

/// The skin cut open along the line of her mouth, with an edge above and one below it: what stood across
/// it would be drawn out into teeth when her jaw drops.
pub fn cut_lips(whole: &MeshData) -> MeshData {
    /// How far the two edges are from the line, as angles: enough for the shader to know them apart.
    const APART: f32 = 0.007;
    let under = |v: &Vertex| {
        let s = v.uv[0] * body::STUMP;
        if v.uv[0] >= 1.5 || v.uv[1] >= 0.7505 || s > body::CORNER {
            return None;
        }
        let a = v.uv[1] / body::BODY_V * TAU;
        let side = if a > PI { TAU - a } else { a };
        Some(side - body::mouth(s))
    };
    let mut cut = MeshData::new(whole.vertices.clone(), Vec::new());
    for tri in whole.indices.as_chunks::<3>().0 {
        let corners = tri.map(|k| whole.vertices[usize::from(k)]);
        let far = [0, 1, 2].map(|k: usize| under(&corners[k]));
        let [Some(a), Some(b), Some(c)] = far else {
            cut.indices.extend(tri);
            continue;
        };
        let far = [a, b, c];
        let Some(lone) = (0..3).find(|k| {
            let above = |k: usize| far[k % 3] <= 0.0;
            above(*k) != above(k + 1) && above(*k) != above(k + 2)
        }) else {
            cut.indices.extend(tri);
            continue;
        };
        let (i, j, k) = (lone, (lone + 1) % 3, (lone + 2) % 3);
        let mut between = |from: usize, to: usize, up: bool| {
            let t = far[from] / (far[from] - far[to]);
            let (p, q) = (corners[from], corners[to]);
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let pos = Vec3::from(p.pos).lerp(Vec3::from(q.pos), t);
            let n = Vec3::from(p.normal).lerp(Vec3::from(q.normal), t);
            let mut uv = [mix(p.uv[0], q.uv[0]), mix(p.uv[1], q.uv[1])];
            // On either side of her the line is counted from her back.
            let down = if uv[1] > body::BODY_V * 0.5 {
                -1.0
            } else {
                1.0
            };
            let off = if up { -0.001 } else { APART };
            uv[1] += down * off / TAU * body::BODY_V;
            (cut.vertices).push(Vertex::new(
                pos.to_array(),
                n.normalize_or(Vec3::Y).to_array(),
                uv,
            ));
            (cut.vertices.len() - 1) as u16
        };
        let up = far[i] <= 0.0;
        let own = [between(i, j, up), between(i, k, up)];
        let other = [between(i, j, !up), between(i, k, !up)];
        cut.indices.extend([tri[i], own[0], own[1]]);
        cut.indices.extend([other[0], tri[j], tri[k]]);
        cut.indices.extend([other[0], tri[k], other[1]]);
    }
    cut
}

/// Her glass as one sees it from within her, and as one sees it from outside, each to be drawn from one side only and in
/// this order: what is seen through her comes before what it is seen through. In one mesh the order of the triangles is
/// the loader's, and some of her far side would lie over the near one, in patches with ragged edges.
pub fn both_sides(mesh: &MeshData) -> [MeshData; 2] {
    let [mut within, mut outside] = [(); 2].map(|()| mesh.clone());
    let pairs = (within.indices.as_chunks_mut::<3>().0.iter_mut())
        .zip(outside.indices.as_chunks_mut::<3>().0);
    for (within, outside) in pairs {
        let [a, b, c] = outside.map(|k| mesh.vertices[usize::from(k)]);
        let at = |v: &Vertex| Vec3::from(v.pos);
        let out = Vec3::from(a.normal) + Vec3::from(b.normal) + Vec3::from(c.normal);
        // Not all of a mesh need go round the same way, but its normals point out of her.
        if (at(&b) - at(&a)).cross(at(&c) - at(&a)).dot(out) < 0.0 {
            outside.swap(1, 2);
        } else {
            within.swap(1, 2);
        }
    }
    [within, outside]
}

/// The skin of `whole` without its eyes, and the eyes: glass is drawn over what lies behind it, and a
/// ball must hide its own back.
pub fn eyes_apart(whole: &MeshData) -> [MeshData; 2] {
    [false, true].map(|eyes| {
        let is = |k: &u16| {
            let u = whole.vertices.get(usize::from(*k)).map_or(0.0, |v| v.uv[0]);
            (1.5..3.5).contains(&u)
        };
        let mut part = MeshData::new(Vec::new(), Vec::new());
        let mut now = vec![None; whole.vertices.len()];
        for tri in whole.indices.as_chunks::<3>().0 {
            if tri.iter().all(is) != eyes {
                continue;
            }
            for k in tri.iter().map(|k| usize::from(*k)) {
                let index = *now[k].get_or_insert_with(|| {
                    part.vertices.push(whole.vertices[k]);
                    part.vertices.len() as u16 - 1
                });
                part.indices.push(index);
            }
        }
        part
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However the triangles of a mesh go round, all of them face out of her in the one and into her in the other.
    #[test]
    fn her_glass_has_two_sides() {
        let at = |x: f32, z: f32| Vertex::new([x, 0.0, z], [0.0, 1.0, 0.0], [0.0; 2]);
        let corners = vec![at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)];
        let sides = both_sides(&MeshData::new(corners, vec![0, 1, 2, 0, 2, 1]));
        for (side, out) in sides.iter().zip([false, true]) {
            for tri in side.indices.as_chunks::<3>().0 {
                let [a, b, c] = tri.map(|k| Vec3::from(side.vertices[usize::from(k)].pos));
                assert_eq!((b - a).cross(c - a).y > 0.0, out);
            }
        }
    }
}
