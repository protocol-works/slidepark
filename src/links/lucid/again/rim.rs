//! What the river runs in, over the water: a rim of enamel and gilt tracery with a few stones of glass in
//! it, and on top of it a roll with the scales of a peacock's neck. It is built in pieces of four metres,
//! whose joints are under a clasp.
//!
//! - `rim/shape.rs`: a piece of it, near by and from afar; `rim/skins.rs`: enamel, scales and glass.

mod shape;
mod skins;

use relic::prelude::*;

use super::course::Way;
use crate::interact::kit::plain;
use crate::links::meshkit::smooth;
pub use skins::enamel;

/// How long one piece is.
const LONG: f32 = 4.0;

/// How much light is in its stones: as much as shines through them.
const LIT: f32 = 0.45;

/// How much of its own colour each stuff of the rim has right beside the rider: gilt, enamel and stones. There a
/// wheel or a stone passes several times a second, and none of them may be a blink. At first the sun lies full on the
/// enamel, and the rest is dark on it; later it is the other way round.
const BESIDE: [[f32; 2]; 3] = [[1.30, 0.74], [0.88, 1.45], [1.30, 0.55]];

/// How far the rim has gone down into the still water at `s`.
pub fn sinks(way: &Way, s: f32) -> f32 {
    1.7 * smooth(way.stops.sea - 34.0, way.stops.sea - 6.0, s)
}

/// How large it is at `s`, as a share: it grows out of the opening the ride begins in.
pub fn grows(way: &Way, s: f32) -> f32 {
    0.42 + 0.58 * smooth(way.stops.mouth, way.stops.mouth + 34.0, s)
}

/// The edge of the water at `s`, to the right for `side` 1 and to the left for -1.
fn edge(way: &Way, s: f32, side: f32) -> Vec3 {
    let (at, _, right) = way.water(s);
    at + right * (side * way.half(s)) - Vec3::Y * sinks(way, s)
}

/// Every piece of it: its place, and how far along the way that is.
fn pieces(way: &Way) -> Vec<(Mat4, f32)> {
    let stops = &way.stops;
    let (from, to) = ((stops.mouth - 0.2).max(0.0), stops.sea);
    let many = ((to - from) / LONG).round() as u32;
    let mut all = Vec::new();
    for k in 0..many {
        let at = |k: u32| from + (to - from) * k as f32 / many as f32;
        let (a, b) = (at(k), at(k + 1));
        let s = 0.5 * (a + b);
        for side in [-1.0_f32, 1.0] {
            // On the right it runs the other way, so that neither side is a mirror image.
            let (p, q) = if side < 0.0 { (a, b) } else { (b, a) };
            let (p, q) = (edge(way, p, side), edge(way, q, side));
            let (_, _, right) = way.water(s);
            let along = (q - p) / LONG;
            let up = along.cross(right * side).normalize_or(Vec3::Y);
            let out = up.cross(along).normalize_or(right * side);
            let size = grows(way, s);
            let piece = Mat4::from_cols(
                (out * size).extend(0.0),
                (up * size).extend(0.0),
                along.extend(0.0),
                p.extend(1.0),
            );
            all.push((piece, s));
        }
    }
    all
}

/// The rim as it goes by.
pub struct Rim {
    /// From where to where along the way the sun goes off the enamel.
    turns: (f32, f32),
    parts: Vec<Part>,
}

/// All its pieces of one stuff.
struct Part {
    node: NodeId,
    /// How much of its own colour it has beside the rider: see [`BESIDE`].
    beside: [f32; 2],
    /// Of each piece how far along the way it is, and how lit.
    pieces: Vec<(f32, f32)>,
}

impl Rim {
    /// For a rider at `s`.
    pub fn show(&self, scene: &mut Scene, s: f32) {
        let turned = smooth(self.turns.0, self.turns.1, s);
        for part in &self.parts {
            let Some(mesh) = scene.instanced_mesh_mut(part.node) else {
                continue;
            };
            let beside = part.beside[0] + (part.beside[1] - part.beside[0]) * turned;
            for (n, (at, lit)) in part.pieces.iter().enumerate() {
                let by = smooth(10.0, 4.5, (at - s).abs());
                mesh.set_color_at(n, [lit * (1.0 + (beside - 1.0) * by); 3]);
            }
        }
    }
}

/// Builds it all along the river.
pub fn raise(scene: &mut Scene, way: &Way) -> Rim {
    let pieces = pieces(way);
    let all: Vec<Mat4> = pieces.iter().map(|piece| piece.0).collect();
    let skins = skins::Skins::new(scene);
    let lay = |scene: &mut Scene,
               shapes: [MeshData; 3],
               look: StandardMaterial,
               places: Vec<Mat4>,
               casts: bool| {
        let [near, mid, far] = shapes.map(Geometry::custom);
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(near, look, places)
                .with_screen_height_lod(0.17, mid)
                .with_screen_height_lod(0.055, far)
                .with_name("again-rim")
                .with_cast_shadow(casts)
                .with_pickable(false),
        )
    };
    let gilt = plain(0xe2ab4e, 0.27, 1.0);
    let whole: Vec<(f32, f32)> = pieces.iter().map(|piece| (piece.1, 1.0)).collect();
    let gilt = lay(
        scene,
        shape::DETAILS.map(shape::gilt),
        gilt,
        all.clone(),
        false,
    );
    let plate = lay(
        scene,
        shape::DETAILS.map(shape::plate),
        skins.enamel,
        all.clone(),
        true,
    );
    lay(
        scene,
        shape::DETAILS.map(shape::roll),
        skins.scales,
        all.clone(),
        false,
    );
    let part = |node, stuff: usize, pieces| Part {
        node,
        beside: BESIDE[stuff],
        pieces,
    };
    let mut parts = vec![part(gilt, 0, whole.clone()), part(plate, 1, whole)];
    // Two kinds of it in turn, so that no paint comes round too soon. Towards the end they go out.
    let lit = |s: f32| 1.0 - 0.85 * smooth(way.stops.bends[2], way.stops.bends[4], s);
    for kind in 0..2 {
        let (places, lights): (Vec<Mat4>, Vec<(f32, f32)>) = (pieces.iter().enumerate())
            .filter(|(n, _)| (n / 2) % 2 == kind)
            .map(|(_, (piece, s))| (*piece, (*s, lit(*s))))
            .unzip();
        let stones = lay(
            scene,
            shape::DETAILS.map(|detail| shape::stones(detail, kind)),
            skins.glass.with_emissive(LIT),
            places,
            false,
        );
        parts.push(part(stones, 2, lights));
    }
    let shade = way.stops.bends[0] + 26.0;
    let turns = (shade - 16.0, shade);
    let rim = Rim { turns, parts };
    rim.show(scene, 0.0);
    rim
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

    /// Near by it is whole, and from afar there is next to nothing of it.
    #[test]
    fn it_is_less_from_afar() {
        for (what, faces) in [
            ("gilt", shape::DETAILS.map(shape::gilt)),
            ("stones", shape::DETAILS.map(|d| shape::stones(d, 0))),
            ("roll", shape::DETAILS.map(shape::roll)),
        ] {
            let faces = faces.map(|m| m.triangle_count());
            println!("{what}: {faces:?} faces");
            assert!(faces[0] < 5000 && faces[2] < 90, "{what}: {faces:?}");
        }
    }
}
