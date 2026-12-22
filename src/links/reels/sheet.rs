//! One sheet along a ride: the wall of the tube, bent another way at every metre.
//!
//! A cross-section is told by how it is curved, not by where it goes: walking out from the middle of
//! the floor to either side, how fast it turns at each step. A closed tube turns the same all the
//! way round, a corridor only at four corners, a strip of film lying flat not at all. Whatever lies
//! between two of them is a mixture of the two curvatures, so a sheet always bends and never tears.

use relic::core::Vertex;
use relic::prelude::*;

use super::line::FLOOR;
use crate::links::meshkit::smooth;

/// Half a cross-section: from the middle of the floor out to one side.
pub(super) struct Side<'a> {
    /// Its length in metres.
    pub(super) wide: f32,
    /// How fast it turns up, in radians per metre, at so many metres from the middle.
    pub(super) turn: &'a dyn Fn(f32) -> f32,
}

/// The cross-section of a sheet at one place, and what the texture has there.
pub(super) struct Slice {
    /// Points from the left edge over the middle to the right edge, as `(y, z)`.
    points: Vec<Vec2>,
    /// The length of its two sides.
    wide: (f32, f32),
}

/// Steps over which the turning of a side is added up.
const FINE: usize = 800;

/// Walks `side` from the middle of the floor, `sign` telling which way, in `count` steps.
fn walk(side: &Side<'_>, sign: f32, count: usize) -> Vec<Vec2> {
    let step = side.wide / FINE as f32;
    let (mut at, mut angle) = (Vec2::ZERO, 0.0_f32);
    let mut fine = Vec::with_capacity(FINE + 1);
    fine.push(at);
    for i in 0..FINE {
        let turn = (side.turn)((i as f32 + 0.5) * step) * step;
        let along = angle + turn * 0.5;
        at += Vec2::new(along.sin(), along.cos() * sign) * step;
        angle += turn;
        fine.push(at);
    }
    (1..=count)
        .map(|k| {
            let f = k as f32 / count as f32 * FINE as f32;
            let i = (f as usize).min(FINE - 1);
            fine[i].lerp(fine[i + 1], f - i as f32)
        })
        .collect()
}

impl Slice {
    /// A slice of `2 * count` steps with these two sides, its middle `rise` metres over the floor.
    pub(super) fn new(left: &Side<'_>, right: &Side<'_>, count: usize, rise: f32) -> Self {
        let mut points: Vec<Vec2> = walk(left, -1.0, count);
        points.reverse();
        points.push(Vec2::ZERO);
        points.extend(walk(right, 1.0, count));
        // Where the two edges all but meet, they do.
        let last = points.len() - 1;
        let gap = points[last] - points[0];
        let shut = 0.5 * (1.0 - smooth(0.03, 0.10, gap.length()));
        points[0] += gap * shut;
        points[last] -= gap * shut;
        for p in &mut points {
            p.x += FLOOR + rise;
        }
        Self {
            points,
            wide: (left.wide, right.wide),
        }
    }

    /// How many metres of sheet lie between the middle of the floor and `v`, to the right.
    fn metres(&self, v: f32) -> f32 {
        v * if v < 0.0 { self.wide.0 } else { self.wide.1 }
    }

    /// Moves every point: `by` has it with how far out it is, `-1.0..=1.0` from edge to edge.
    pub(super) fn moved(mut self, by: impl Fn(f32, Vec2) -> Vec2) -> Self {
        let last = (self.points.len() - 1) as f32;
        for (i, p) in self.points.iter_mut().enumerate() {
            *p = by(i as f32 / last * 2.0 - 1.0, *p);
        }
        self
    }
}

/// The sheet through the slices at `stations`, facing in. Its texture coordinates are metres: along
/// the ride, and on the sheet from the middle of the floor to the right. `ruffle` moves each point
/// the way it faces, by the same two.
pub(super) fn sheet(
    stations: &[f32],
    slice: impl Fn(f32) -> Slice,
    ruffle: impl Fn(f32, f32) -> f32,
) -> Vec<MeshData> {
    let slices: Vec<Slice> = stations.iter().map(|x| slice(*x)).collect();
    let Some(wide) = slices.first().map(|s| s.points.len()) else {
        return Vec::new();
    };
    let flat = |i: usize, k: usize| {
        let p = slices[i].points[k];
        Vec3::new(stations[i], p.x, p.y)
    };
    let facing = |at: &dyn Fn(usize, usize) -> Vec3, i: usize, k: usize| {
        let (a, b) = (i.saturating_sub(1), (i + 1).min(stations.len() - 1));
        let (c, d) = (k.saturating_sub(1), (k + 1).min(wide - 1));
        // Along the ride by the way out to the right: up from the floor, in from the walls.
        (at(i, d) - at(i, c))
            .cross(at(b, k) - at(a, k))
            .normalize_or(Vec3::Y)
    };
    let mut points = Vec::with_capacity(stations.len() * wide);
    for i in 0..stations.len() {
        for k in 0..wide {
            let v = k as f32 / (wide - 1) as f32 * 2.0 - 1.0;
            let off = ruffle(stations[i], slices[i].metres(v));
            let p = flat(i, k);
            points.push(if off == 0.0 {
                p
            } else {
                p + facing(&flat, i, k) * off
            });
        }
    }
    let ruffled = |i: usize, k: usize| points[i * wide + k];

    // As many rows to a mesh as its indices allow; neighbours share a row.
    let rows = (60_000 / wide).max(2);
    let mut meshes = Vec::new();
    let mut start = 0;
    while start + 1 < stations.len() {
        let end = (start + rows - 1).min(stations.len() - 1);
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for i in start..=end {
            for k in 0..wide {
                let v = k as f32 / (wide - 1) as f32 * 2.0 - 1.0;
                mesh.vertices.push(Vertex::new(
                    ruffled(i, k).to_array(),
                    facing(&ruffled, i, k).to_array(),
                    [stations[i], slices[i].metres(v)],
                ));
            }
        }
        for i in 0..(end - start) as u16 {
            for k in 0..(wide - 1) as u16 {
                let a = i * wide as u16 + k;
                let (b, c, d) = (a + 1, a + wide as u16, a + wide as u16 + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
        meshes.push(mesh);
        start = end;
    }
    meshes
}

/// Stations from `from` to `to`, `step(x)` metres apart.
pub(super) fn stations(from: f32, to: f32, step: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut at = vec![from];
    let mut x = from;
    while x < to - 1e-3 {
        x = (x + step(x).max(0.02)).min(to);
        at.push(x);
    }
    at
}

/// The turning of a closed tube of `radius`.
pub(super) fn round(radius: f32) -> impl Fn(f32) -> f32 {
    move |_| 1.0 / radius
}

/// The turning of a corner: a right angle spread over `size` metres around `at`, softly.
pub(super) fn corner(u: f32, at: f32, size: f32) -> f32 {
    let k = 1.0 - ((u - at) / size).abs().min(1.0);
    std::f32::consts::FRAC_PI_2 * k / size
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    #[test]
    fn a_side_that_turns_evenly_closes_to_a_tube() {
        let radius = 0.8;
        let turn = round(radius);
        let side = Side {
            wide: PI * radius,
            turn: &turn,
        };
        let slice = Slice::new(&side, &side, 24, 0.0);
        let middle = Vec2::new(FLOOR + radius, 0.0);
        for p in &slice.points {
            assert!((p.distance(middle) - radius).abs() < 2e-3, "{p}");
        }
        assert!(slice.points[0].distance(slice.points[48]) < 5e-3);
    }

    #[test]
    fn four_corners_make_a_corridor() {
        let (half, high, size) = (1.1, 2.4, 0.05);
        let turn = |u: f32| corner(u, half, size) + corner(u, half + high, size);
        let side = Side {
            wide: 2.0 * half + high,
            turn: &turn,
        };
        let slice = Slice::new(&side, &side, 40, 0.0);
        let top = slice.points.iter().map(|p| p.x).fold(f32::MIN, f32::max);
        let wide = slice.points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!((top - FLOOR - high).abs() < 0.03, "{top}");
        assert!((wide - half).abs() < 0.03, "{wide}");
    }

    #[test]
    fn a_sheet_faces_the_rider() {
        let turn = round(0.8);
        let side = Side {
            wide: PI * 0.8,
            turn: &turn,
        };
        let meshes = sheet(
            &stations(0.0, 4.0, |_| 0.5),
            |_| Slice::new(&side, &side, 12, 0.0),
            |_, _| 0.0,
        );
        for mesh in &meshes {
            for tri in mesh.indices.as_chunks::<3>().0 {
                let p = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                let middle = (p[0] + p[1] + p[2]) / 3.0;
                let axis = Vec3::new(middle.x, FLOOR + 0.8, 0.0);
                let facing = (p[1] - p[0]).cross(p[2] - p[0]);
                assert!(facing.dot(axis - middle) > 0.0);
                let n = Vec3::from(mesh.vertices[usize::from(tri[0])].normal);
                assert!(n.dot(axis - p[0]) > 0.0);
            }
        }
    }
}
