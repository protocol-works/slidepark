//! Cutting a hole in the wall of a slide, so that what is behind it can stand there.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::door::FOOT;
use super::stretch::whereabouts;
use crate::links::rail::Rail;

/// The layers of the wall that are cut, and the light on it: their texture coordinates are metres
/// along the rail and turns round the bore.
const WALL: [&str; 4] = ["tube-lining", "tube-section", "office-glow", "door-spill"];
/// The strips that run along it inside and outside, which have coordinates of their own.
const STRIPS: [&str; 2] = ["tube-ribs", FLANGES];
const FLANGES: &str = "tube-flanges";
/// How much wider than an opening the steel outside is cut.
const CLEAR: Vec2 = Vec2::new(0.45, 0.4);

/// A corner of the wall, and where it is on the opening: metres along it and up from its foot.
type Corner = (Vertex, Vec2);

/// The two pieces of `shape` before and after the line where `axis` is `at`.
fn split(shape: &[Corner], axis: usize, at: f32) -> (Vec<Corner>, Vec<Corner>) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for (k, a) in shape.iter().enumerate() {
        let b = &shape[(k + 1) % shape.len()];
        let (da, db) = (a.1[axis] - at, b.1[axis] - at);
        if da <= 0.0 { &mut before } else { &mut after }.push(*a);
        if (da <= 0.0) != (db <= 0.0) {
            let t = da / (da - db);
            let mix = |p: f32, q: f32| p + (q - p) * t;
            let corner = Vertex::new(
                [0, 1, 2].map(|i| mix(a.0.pos[i], b.0.pos[i])),
                [0, 1, 2].map(|i| mix(a.0.normal[i], b.0.normal[i])),
                [0, 1].map(|i| mix(a.0.uv[i], b.0.uv[i])),
            );
            let cut = (corner, a.1.lerp(b.1, t));
            before.push(cut);
            after.push(cut);
        }
    }
    (before, after)
}

/// `mesh` without the part of it between `low` and `high` on an opening, `place` telling where on
/// the opening a vertex is; `None` if nothing of it is there.
fn without(
    mesh: &MeshData,
    (low, high): (Vec2, Vec2),
    place: impl Fn(&Vertex) -> Vec2,
) -> Option<MeshData> {
    let spots: Vec<Vec2> = mesh.vertices.iter().map(&place).collect();
    let mut left = MeshData::new(
        mesh.vertices.clone(),
        Vec::with_capacity(mesh.indices.len()),
    );
    let mut cut = false;
    for tri in mesh.indices.as_chunks::<3>().0 {
        let at = tri.map(|i| spots[usize::from(i)]);
        let least = at[0].min(at[1]).min(at[2]);
        let most = at[0].max(at[1]).max(at[2]);
        // The seam under the wall, where one side meets the other, is nowhere near an opening.
        let aside = least.cmpge(high).any() || most.cmple(low).any() || most.y - least.y > 2.0;
        if aside {
            left.indices.extend_from_slice(tri);
            continue;
        }
        cut = true;
        let mut rest: Vec<Corner> = tri
            .map(|i| (mesh.vertices[usize::from(i)], spots[usize::from(i)]))
            .to_vec();
        for axis in 0..2 {
            let (under, over) = split(&rest, axis, low[axis]);
            let (inside, beyond) = split(&over, axis, high[axis]);
            for piece in [under, beyond] {
                let base = left.vertices.len() as u16;
                left.vertices.extend(piece.iter().map(|c| c.0));
                for k in 1..(piece.len() as u16).saturating_sub(1) {
                    left.indices.extend([base, base + k, base + k + 1]);
                }
            }
            rest = inside;
        }
    }
    cut.then_some(left)
}

/// Cuts the wall of the slide, with what is on it by now, open `s` metres along `rail` on `side`.
/// `hole` is from where to where: metres to the right of there as one faces the wall, and up from
/// the foot of a door.
pub(super) fn open(scene: &mut Scene, rail: &Rail, s: f32, side: f32, hole: (Vec2, Vec2)) {
    let radius = super::super::style().radius;
    let curve = rail.turn(s).abs();
    cut(scene, |strip, v| {
        // A strip stops behind the frame; the steel outside, which stands off the wall, well beyond
        // it: no lamp shines there, and past the frame it is a black edge to the opening.
        let wider = match strip {
            Some(FLANGES) => CLEAR,
            Some(_) => Vec2::X * 0.06,
            None => Vec2::ZERO,
        };
        let (along, phi) = wall_at(rail, strip, v);
        let longer = 1.0 + curve * radius * phi.sin().abs();
        let at = Vec2::new((s - along) * side * longer, (side * phi - FOOT) * radius);
        (at, (hole.0 - wider, hole.1 + wider))
    });
}

/// Metres along `rail` and turns round the bore, from the bottom, of a corner of the wall or of
/// one of its strips.
fn wall_at(rail: &Rail, strip: Option<&str>, v: &Vertex) -> (f32, f32) {
    if strip.is_some() {
        let (along, phi) = whereabouts(rail, Vec3::from(v.pos));
        (along, (phi + PI).rem_euclid(TAU) - PI)
    } else {
        (v.uv[0], v.uv[1] * TAU)
    }
}

/// Cuts a hole in all of the wall. `place` tells for a corner of it, or of the strip of that name,
/// where on the opening it is, and from where to where that goes.
fn cut(scene: &mut Scene, place: impl Fn(Option<&str>, &Vertex) -> (Vec2, (Vec2, Vec2))) {
    let walls: Vec<(NodeId, Option<&str>)> = (scene.meshes().iter())
        .filter_map(|mesh| {
            let name = scene.graph().node(mesh.node)?.name.as_str();
            let strip = STRIPS.into_iter().find(|strip| *strip == name);
            (strip.is_some() || WALL.contains(&name)).then_some((mesh.node, strip))
        })
        .collect();
    for (node, strip) in walls {
        let Some(entry) = scene.mesh_mut(node) else {
            continue;
        };
        let mesh = entry.geometry.to_mesh_data();
        let Some(hole) = mesh.vertices.first().map(|v| place(strip, v).1) else {
            continue;
        };
        if let Some(left) = without(&mesh, hole, |v| place(strip, v).0) {
            entry.geometry = Geometry::custom(left);
        }
    }
}

/// Cuts the wall open overhead, about the point `s` metres along `rail`: as far to each side of
/// there along the slide and across it as `half`.
pub(super) fn crown(scene: &mut Scene, rail: &Rail, s: f32, half: Vec2) {
    /// Where what is under the middle counts as being: nowhere near an opening.
    const UNDERFOOT: f32 = 9.0;
    let radius = super::super::style().radius;
    cut(scene, |strip, v| {
        let (along, phi) = wall_at(rail, strip, v);
        let across = if phi.cos() > -0.3 {
            UNDERFOOT
        } else {
            radius * phi.sin()
        };
        let wider = match strip {
            Some(FLANGES) => CLEAR,
            Some(_) => Vec2::splat(0.03),
            None => Vec2::ZERO,
        };
        (Vec2::new(along - s, across), (-half - wider, half + wider))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_takes_out_what_is_in_it_and_nothing_else() {
        let wall = crate::assets::uv::wall_m(2.0, 1.0);
        let area = |m: &MeshData| {
            (m.indices.as_chunks::<3>().0.iter())
                .map(|t| {
                    let [a, b, c] = t.map(|i| Vec3::from(m.vertices[usize::from(i)].pos));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f32>()
        };
        let hole = (Vec2::new(-0.3, -0.2), Vec2::new(0.4, 0.25));
        let left = without(&wall, hole, |v| Vec3::from(v.pos).truncate()).expect("it is cut");
        assert!((area(&left) - (2.0 - 0.7 * 0.45)).abs() < 1e-4);
        let beside = (Vec2::splat(3.0), Vec2::splat(4.0));
        assert!(without(&wall, beside, |v| Vec3::from(v.pos).truncate()).is_none());
    }
}
