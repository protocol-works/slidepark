//! What the river runs in, over the water: a broad rim of gilt tracery with stones of glass in it, lit from
//! behind, and on top of it a roll with the scales of a peacock's neck. It is built in pieces of four
//! metres, whose joints are under a clasp; only how much light is in the stones changes along the way.
//!
//! - `rim/shape.rs`: a piece of it, near by and from afar; `rim/skins.rs`: enamel, scales and glass.

mod shape;
mod skins;

use relic::prelude::*;

use super::course::Way;
use crate::interact::kit::plain;
use crate::links::meshkit::{noise, smooth};
pub use skins::enamel;

/// How long one piece is.
const LONG: f32 = 4.0;

/// How much light is in its stones: first hardly any, and most of all in the last climb.
const LIT: [f32; 4] = [0.30, 0.75, 1.25, 1.9];

/// How far the rim has gone down into the still water at `s`.
pub fn sinks(way: &Way, s: f32) -> f32 {
    1.7 * smooth(way.stops.rose - 22.0, way.stops.rose - 1.0, s)
}

/// How large it is at `s`, as a share: it grows out of the lip of the tube.
pub fn grows(way: &Way, s: f32) -> f32 {
    0.42 + 0.58 * smooth(way.stops.mouth, way.stops.mouth + 34.0, s)
}

/// The edge of the water at `s`, to the right for `side` 1 and to the left for -1.
fn edge(way: &Way, s: f32, side: f32) -> Vec3 {
    let (at, _, right) = way.water(s);
    at + right * (side * way.half(s)) - Vec3::Y * sinks(way, s)
}

/// Every piece of it: where it is, and which of [`LIT`] it has.
fn pieces(way: &Way) -> Vec<(Mat4, usize)> {
    let stops = &way.stops;
    let (from, to) = (stops.mouth - 0.2, stops.rose);
    let many = ((to - from) / LONG).round() as u32;
    let mut all = Vec::new();
    for k in 0..many {
        let at = |k: u32| from + (to - from) * k as f32 / many as f32;
        let (a, b) = (at(k), at(k + 1));
        let s = 0.5 * (a + b);
        // A step up every so often, and not all of them at once.
        let rich = 0.9 * smooth(stops.bends[0], stops.bends[0] + 70.0, s)
            + 1.0 * smooth(stops.bends[2], stops.bends[4], s)
            + 1.1 * smooth(stops.lift + 20.0, stops.lift + 110.0, s)
            + 0.5 * noise(k as f32 * 0.37, 0.0, 991)
            - 0.25;
        let lit = (rich.max(0.0) as usize).min(LIT.len() - 1);
        for side in [-1.0_f32, 1.0] {
            // On the right it runs the other way, so that neither side is a mirror image.
            let (p, q) = if side < 0.0 { (a, b) } else { (b, a) };
            let (p, q) = (edge(way, p, side), edge(way, q, side));
            let (_, _, right) = way.water(s);
            let along = (q - p) / LONG;
            let up = along.cross(right * side).normalize_or(Vec3::Y);
            let out = up.cross(along).normalize_or(right * side);
            let size = grows(way, s);
            all.push((
                Mat4::from_cols(
                    (out * size).extend(0.0),
                    (up * size).extend(0.0),
                    along.extend(0.0),
                    p.extend(1.0),
                ),
                lit,
            ));
        }
    }
    all
}

/// Builds it all along the river.
pub fn raise(scene: &mut Scene, way: &Way) {
    let pieces = pieces(way);
    let skins = skins::Skins::new(scene);
    let mut lay =
        |shapes: [MeshData; 3], look: StandardMaterial, places: Vec<Mat4>, casts: bool| {
            if places.is_empty() {
                return;
            }
            let [near, mid, far] = shapes.map(Geometry::custom);
            scene.add_instanced_mesh(
                InstancedMesh::from_matrices(near, look, places)
                    .with_screen_height_lod(0.17, mid)
                    .with_screen_height_lod(0.055, far)
                    .with_name("again-rim")
                    .with_cast_shadow(casts)
                    .with_pickable(false),
            );
        };
    let all: Vec<Mat4> = pieces.iter().map(|piece| piece.0).collect();
    let gilt = plain(0xe2ab4e, 0.27, 1.0);
    lay(shape::DETAILS.map(shape::gilt), gilt, all.clone(), false);
    lay(
        shape::DETAILS.map(shape::plate),
        skins.enamel,
        all.clone(),
        true,
    );
    lay(shape::DETAILS.map(shape::roll), skins.scales, all, false);
    for (lit, light) in LIT.into_iter().enumerate() {
        for kind in 0..2 {
            let places = (pieces.iter().enumerate())
                .filter(|(n, piece)| piece.1 == lit && (n / 2) % 2 == kind)
                .map(|(_, piece)| piece.0)
                .collect();
            let glass = skins.glass.with_emissive(light);
            lay(
                shape::DETAILS.map(|detail| shape::stones(detail, kind)),
                glass,
                places,
                false,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// The pieces join, stand upright, and are none of them inside out.
    #[test]
    fn it_is_one_rim() {
        let way = way();
        let all = pieces(way);
        println!("{} pieces of the rim", all.len());
        let end = Vec3::new(0.0, 0.0, LONG);
        for (n, (piece, _)) in all.iter().enumerate() {
            assert!(piece.determinant() > 0.0, "{n}");
            assert!(piece.transform_vector3(Vec3::Y).normalize().y > 0.8, "{n}");
            if let Some((next, _)) = all.get(n + 2) {
                let left = n % 2 == 0;
                let (a, b) = if left {
                    (
                        piece.transform_point3(end),
                        next.transform_point3(Vec3::ZERO),
                    )
                } else {
                    (
                        piece.transform_point3(Vec3::ZERO),
                        next.transform_point3(end),
                    )
                };
                assert!(a.distance(b) < 0.01, "{n}: {a} {b}");
            }
        }
    }

    /// It has more and more light in it.
    #[test]
    fn it_gets_richer() {
        let all = pieces(way());
        let mean = |part: &[(Mat4, usize)]| {
            part.iter().map(|p| p.1 as f32).sum::<f32>() / part.len() as f32
        };
        let third = all.len() / 3;
        let (a, b, c) = (
            mean(&all[..third]),
            mean(&all[third..2 * third]),
            mean(&all[2 * third..]),
        );
        assert!(a < b && b < c, "{a} {b} {c}");
        for (what, faces) in [
            ("gilt", shape::DETAILS.map(shape::gilt)),
            ("stones", shape::DETAILS.map(|d| shape::stones(d, 0))),
            ("roll", shape::DETAILS.map(shape::roll)),
        ] {
            println!("{what}: {:?} faces", faces.map(|m| m.triangle_count()));
        }
    }
}
