//! The grid that holds the ceiling's tiles, seen from below. From across the hall a bar is thinner
//! than a pixel, and as a mesh it broke up into dashes; so the bars lie in the picture of the tiles,
//! whose smaller copies average them. Only where a tile has gone is there a frame of its own.
//!
//! The light was baked with the real bars in the way: all this is put in once it is.

use relic::prelude::*;

use super::ceiling::{COLS, HOLE, HOLE_R, ROWS, SHAKY, START, TILE, height, missing};
use super::geo::{Sheets, smooth};
use super::paint::{Fresh, Paint};
use crate::interact::kit::{self, plain};

/// Half the width of a bar, and how far its shadow reaches over the tile that lies on it.
const HALF: f32 = 0.012;
const SHADE: f32 = 0.006;
/// What is seen of a bar through a gap, over its flange.
const WEB: f32 = 0.034;
/// The enamel of the bars, after thirty winters and when it was new.
const OLD: [f32; 3] = [0.86, 0.86, 0.82];
const NEW: [f32; 3] = [0.92, 0.925, 0.9];
/// Tiles along one side of the picture.
const TILES: usize = 4;

/// Metres from the texel at `x` of `wide` to the nearest edge of its tile that way.
fn from_edge(x: usize, wide: usize) -> f32 {
    let tile = (wide / TILES).max(1);
    let at = ((x % tile) as f32 + 0.5) / tile as f32 * TILE;
    at.min(TILE - at)
}

/// `photo` of the sixteen tiles with a map of how far each texel is from the edge of its tile:
/// what `change` makes of a texel there, given the width of one in metres.
fn over(photo: &Texture2D, change: impl Fn([u8; 4], f32, f32) -> [u8; 4]) -> Vec<u8> {
    let (wide, high) = (photo.width() as usize, photo.height() as usize);
    let texel = TILE * TILES as f32 / wide.max(1) as f32;
    let mut out = Vec::with_capacity(wide * high * 4);
    for (k, old) in photo.rgba().as_chunks::<4>().0.iter().enumerate() {
        let away = from_edge(k % wide, wide).min(from_edge(k / wide, high));
        out.extend(change(*old, away, texel));
    }
    out
}

/// The sixteen tiles of `photo` with half a bar in `enamel` along every edge of each.
fn barred(photo: &Texture2D, enamel: [f32; 3]) -> Texture2D {
    let rgba = over(photo, |old, away, texel| {
        let bar = ((HALF - away) / texel + 0.5).clamp(0.0, 1.0);
        // The tile lies on the flange, and a finger's breadth of it in the flange's shadow.
        let shade = 1.0 - 0.4 * smooth(HALF + SHADE, HALF, away);
        // What has settled on the tile has settled on the bar, only less of it has stayed.
        let grime = 0.88 + 0.12 * smooth(60.0, 150.0, f32::from(old[1]));
        let put = |c: usize| {
            let tile = f32::from(old[c]) / 255.0 * shade;
            let on = tile + (enamel[c] * grime - tile) * bar;
            (on.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
        };
        [put(0), put(1), put(2), old[3]]
    });
    Texture2D::from_rgba8(photo.width(), photo.height(), rgba)
        .with_wrap(photo.wrap())
        .with_filter(photo.filter())
        .with_anisotropy(photo.anisotropy())
}

/// The relief of the tiles with nothing of it on the bars.
fn flattened(relief: &Texture2D) -> Texture2D {
    let rgba = over(relief, |old, away, texel| {
        let bar = ((HALF + 0.002 - away) / texel + 0.5).clamp(0.0, 1.0);
        let put = |c: usize, flat: f32| {
            (f32::from(old[c]) + (flat - f32::from(old[c])) * bar + 0.5) as u8
        };
        [put(0, 127.5), put(1, 127.5), put(2, 255.0), old[3]]
    });
    Texture2D::from_linear_rgba8(relief.width(), relief.height(), rgba)
        .with_wrap(relief.wrap())
        .with_filter(relief.filter())
        .with_anisotropy(relief.anisotropy())
}

/// The tiles of 1988 in their bars.
pub(super) fn new(photo: &Texture2D) -> Texture2D {
    barred(photo, NEW)
}

/// Texels along one side of a frame's picture, and of the margin round it.
const CELL: usize = 128;
const MARGIN: usize = 16;

/// Frames for a gap, one for every choice of its four sides: bit `0` is its side towards `-x`, bit
/// `1` towards `+x`, then `-z` and `+z`. How opaque it is falls through a half where the bar ends.
/// The one with no sides would be empty: it is all bar, for whatever wants a plain piece of it.
fn frames() -> Texture2D {
    let side = CELL * TILES;
    let inner = (CELL - 2 * MARGIN) as f32;
    let mut out = Vec::with_capacity(side * side * 4);
    for k in 0..side * side {
        let (x, y) = (k % side, k / side);
        let which = x / CELL + y / CELL * TILES;
        let at = |p: usize| ((p % CELL) as f32 + 0.5 - MARGIN as f32) / inner * TILE;
        let (s, t) = (at(x), at(y));
        let away = [s, TILE - s, t, TILE - t]
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| which >> bit & 1 == 1)
            .map(|(_, away)| away)
            .fold(f32::MAX, f32::min);
        let here = if which == 0 {
            1.0
        } else {
            1.0 - away / (2.0 * HALF)
        };
        out.extend(OLD.map(|c| (c * 255.0 + 0.5) as u8));
        out.push((here.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
    }
    Texture2D::from_rgba8(side as u32, side as u32, out)
        .with_wrap(TextureWrap::ClampToEdge)
        .with_anisotropy(8)
}

/// Where the point `(s, t)` of a gap with the sides `which` is on the picture of the frames.
fn on_frame(which: usize, s: f32, t: f32) -> Vec2 {
    let inner = (CELL - 2 * MARGIN) as f32;
    let corner = Vec2::new((which % TILES) as f32, (which / TILES) as f32) * CELL as f32;
    let at = Vec2::splat(MARGIN as f32) + Vec2::new(s, t) * inner;
    (corner + at) / (CELL * TILES) as f32
}

/// The crossing `(i, j)` of the grid.
fn crossing(i: usize, j: usize) -> Vec3 {
    let p = START + Vec2::new(i as f32, j as f32) * TILE;
    Vec3::new(p.x, height(p), p.y)
}

/// Whether a tile has gone from the cell `(i, j)`; outside the grid there are walls.
fn gap(i: Option<usize>, j: Option<usize>) -> bool {
    match (i, j) {
        (Some(i), Some(j)) => i < COLS && j < ROWS && missing(i, j),
        _ => false,
    }
}

/// The frames of the gaps: the flange that faces down, and the web that stands up from it.
fn round_gaps() -> Sheets {
    let mut sheets = Sheets::new();
    for (i, j) in (0..ROWS).flat_map(|j| (0..COLS).map(move |i| (i, j))) {
        if !missing(i, j) {
            continue;
        }
        let [a, b] = [(i, j), (i + 1, j)].map(|(i, j)| crossing(i, j));
        let [c, d] = [(i, j + 1), (i + 1, j + 1)].map(|(i, j)| crossing(i, j));
        // A bar with nothing on either side of it went down with the tenth slide.
        let sides = [
            (a, c, gap(i.checked_sub(1), Some(j))),
            (b, d, gap(Some(i + 1), Some(j))),
            (a, b, gap(Some(i), j.checked_sub(1))),
            (c, d, gap(Some(i), Some(j + 1))),
        ]
        .map(|(from, to, open)| {
            let middle = (from + to) * 0.5;
            let near = (Vec2::new(middle.x, middle.z) - HOLE).length() < HOLE_R - 0.1;
            (from, to, open, !(open && near))
        });
        let which = (0..4).filter(|k| sides[*k].3).map(|k| 1 << k).sum();
        if which == 0 {
            continue;
        }
        // A tile that still lies there, if only just, lies on it.
        let low = Vec3::Y * if SHAKY.contains(&(i, j)) { 0.0095 } else { 0.0 };
        sheets.whole(
            &[
                vec![
                    (a - low, on_frame(which, 0.0, 0.0)),
                    (b - low, on_frame(which, 1.0, 0.0)),
                ],
                vec![
                    (c - low, on_frame(which, 0.0, 1.0)),
                    (d - low, on_frame(which, 1.0, 1.0)),
                ],
            ],
            false,
        );
        for (k, (from, to, open, there)) in sides.into_iter().enumerate() {
            // Between two gaps it is the one's or the other's.
            if !there || (open && k % 2 == 0) {
                continue;
            }
            let up = Vec3::Y * WEB;
            sheets.whole(
                &[
                    vec![(from, on_frame(0, 0.3, 0.5)), (to, on_frame(0, 0.7, 0.5))],
                    vec![
                        (from + up, on_frame(0, 0.3, 0.45)),
                        (to + up, on_frame(0, 0.7, 0.45)),
                    ],
                ],
                false,
            );
        }
    }
    sheets
}

/// Changes every vertex of the mesh at `node`.
fn bend(scene: &mut Scene, node: NodeId, change: impl Fn(&mut relic::core::Vertex)) {
    let Some(mesh) = scene.mesh_mut(node) else {
        return;
    };
    if let Geometry::Custom(data) = &mesh.geometry {
        let mut new = MeshData::clone(data);
        new.vertices.iter_mut().for_each(change);
        mesh.geometry = Geometry::custom(new);
    }
}

/// Puts the middle of a tile's edge on the line between its corners, where its neighbour's is: a
/// soaked tile sags, but the bar under its edge does not, and no bar hides a crack there now.
fn straighten(v: &mut relic::core::Vertex) {
    let at = (Vec2::new(v.pos[0], v.pos[2]) - START) / TILE;
    let off = (at - at.round()).abs();
    let halfway = |x: f32| (x - 0.5).abs() < 0.01;
    let along = if off.x < 0.01 && halfway(off.y) {
        Vec2::Y
    } else if off.y < 0.01 && halfway(off.x) {
        Vec2::X
    } else {
        return;
    };
    let p = Vec2::new(v.pos[0], v.pos[2]);
    let end = |s: f32| height(p + along * (TILE * 0.5 * s));
    v.pos[1] = (end(-1.0) + end(1.0)) * 0.5;
}

/// Takes the bars off the picture of a tile that no longer lies in them.
fn cut_out(v: &mut relic::core::Vertex) {
    let rim = HALF + SHADE + 0.004;
    v.uv = v.uv.map(|u| {
        let tile = (u / TILE + 1e-3).floor() * TILE;
        tile + rim + (u - tile) * (1.0 - 2.0 * rim / TILE)
    });
}

/// Lays the bars into the pictures of the ceiling, now that its light is baked.
pub(super) fn lay(scene: &mut Scene, paint: &Paint, fresh: &Fresh) {
    for (id, change) in [
        (
            paint.ceiling.albedo_map,
            (|photo| barred(photo, OLD)) as fn(&Texture2D) -> Texture2D,
        ),
        (fresh.ceiling.normal_map, flattened),
    ] {
        if let Some((id, old)) = id.and_then(|id| Some((id, scene.texture(id)?))) {
            let new = change(old);
            scene.replace_texture(id, new);
        }
    }
    for name in ["hall-hanging", "hall-fallen"] {
        for node in kit::find(scene, name) {
            bend(scene, node, cut_out);
        }
    }
    for name in ["hall-ceiling", "hall-ceiling-then"] {
        for node in kit::find(scene, name) {
            bend(scene, node, straighten);
        }
    }
    // In place of the bars the light was baked with.
    let picture = scene.add_texture(frames());
    let material = plain(0xe6ecec, 0.5, 0.0)
        .with_albedo_map(picture)
        .with_double_sided(true)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true);
    let mut round = round_gaps().finish().into_iter();
    for node in kit::find(scene, "hall-bars") {
        let new = round.next();
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.material = material;
            let none = || MeshData::new(Vec::new(), Vec::new());
            mesh.geometry = Geometry::custom(new.unwrap_or_else(none));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_lies_along_every_edge_of_every_tile_and_nowhere_else() {
        let blue = Texture2D::from_rgba8(512, 512, [90, 130, 140, 255].repeat(512 * 512));
        let new = barred(&blue, OLD);
        let red = |x: usize, y: usize| new.rgba()[(y * 512 + x) * 4];
        for k in 0..4 {
            assert!(red(k * 128, 60) > 150 && red(60, k * 128 + 127) > 150);
            assert_eq!(red(k * 128 + 64, 64), 90);
        }
    }

    #[test]
    fn a_frame_is_open_in_its_middle_and_has_only_the_sides_it_is_asked_for() {
        let picture = frames();
        let there = |which: usize, s: f32, t: f32| {
            let p = on_frame(which, s, t) * (CELL * TILES) as f32;
            picture.rgba()[(p.y as usize * CELL * TILES + p.x as usize) * 4 + 3] > 127
        };
        for which in 1..16 {
            assert!(!there(which, 0.5, 0.5));
            for (bit, (s, t)) in [(0.005, 0.5), (0.995, 0.5), (0.5, 0.005), (0.5, 0.995)]
                .into_iter()
                .enumerate()
            {
                assert_eq!(there(which, s, t), which >> bit & 1 == 1, "{which}, {bit}");
            }
        }
        assert!(there(0, 0.5, 0.5));
    }

    #[test]
    fn the_gaps_are_framed_for_a_fraction_of_what_the_grid_cost() {
        let meshes = round_gaps().finish();
        assert_eq!(meshes.len(), 1);
        let triangles = meshes[0].indices.len() / 3;
        assert!((200..2_000).contains(&triangles), "{triangles} triangles");
        let hole = |v: &&relic::core::Vertex| {
            (Vec2::new(v.pos[0], v.pos[2]) - HOLE).length() < HOLE_R * 0.5
        };
        assert!(meshes[0].vertices.iter().filter(hole).count() < 4);
    }

    #[test]
    fn a_tile_that_has_come_down_shows_none_of_the_bars() {
        for u in [0.0, 0.3, 0.59, 0.6, 1.19, 1.8, 2.39] {
            let mut v = relic::core::Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [u, u]);
            cut_out(&mut v);
            let off = v.uv[0] - (u / TILE + 1e-3).floor() * TILE;
            assert!(
                (HALF + SHADE..=TILE - HALF - SHADE).contains(&off),
                "{u} at {off}"
            );
        }
    }
}
