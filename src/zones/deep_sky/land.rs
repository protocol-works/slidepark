//! The islands: a piece of ground, torn out of the park with the rock under it, some with a hole
//! right through.

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::Island;

/// What an island is made of, all of it about the middle of its top.
pub struct Ground {
    /// What one walks on.
    pub top: MeshData,
    /// The rock under it.
    pub rock: MeshData,
}

/// A hole through an island: its middle, from that of the island, and its radius.
pub type Hole = (Vec2, f32);

/// Rings and spokes of a top and of the rock under it.
const ROUND: usize = 72;
const OUT: usize = 9;
const DOWN: usize = 16;

/// A deterministic hash of a lattice point, `0.0..1.0`.
fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// Smooth noise, `-1.0..1.0`, that closes after `round` steps of `x`.
fn noise(x: f32, y: f32, round: i32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (x - fx, y - fy);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let at = |i: i32, j: i32| {
        let x = fx as i32 + i;
        let x = if round > 0 { x.rem_euclid(round) } else { x };
        hash(x, fy as i32 + j, seed)
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    2.0 * (top + (bottom - top) * sy) - 1.0
}

/// How far the edge of `island` is from its middle at `angle`.
pub fn edge(island: &Island, seed: u32, angle: f32) -> f32 {
    let a = angle.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
    let wide = 0.055 * noise(a * 5.0, 0.5, 5, seed) + 0.035 * noise(a * 13.0, 1.5, 13, seed);
    let fine = 0.018 * noise(a * 34.0, 2.5, 34, seed);
    island.radius * (1.0 + wide + fine)
}

/// Gives `mesh` normals that are smooth across every vertex. Its last column is its first again.
fn smooth_normals(mesh: &mut MeshData, columns: usize) {
    let mut sums = vec![Vec3::ZERO; mesh.vertices.len()];
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
        let n = (b - a).cross(c - a);
        for i in tri {
            sums[usize::from(*i)] += n;
        }
    }
    for row in 0..sums.len() / columns {
        let (first, last) = (row * columns, row * columns + columns - 1);
        let both = sums[first] + sums[last];
        (sums[first], sums[last]) = (both, both);
    }
    for (vertex, sum) in mesh.vertices.iter_mut().zip(sums) {
        vertex.normal = sum.normalize_or(Vec3::Y).to_array();
    }
}

/// A sheet of `rows` by `columns` points as triangles, facing the side from which rows go down and
/// columns to the right.
fn sheet(
    rows: usize,
    columns: usize,
    point: impl Fn(usize, usize) -> (Vec3, [f32; 2]),
) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for row in 0..rows {
        for column in 0..columns {
            let (at, uv) = point(row, column);
            mesh.vertices
                .push(Vertex::new(at.to_array(), [0.0, 1.0, 0.0], uv));
        }
    }
    for row in 0..rows - 1 {
        for column in 0..columns - 1 {
            let a = (row * columns + column) as u16;
            let (b, c, d) = (a + 1, a + columns as u16, a + columns as u16 + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    smooth_normals(&mut mesh, columns);
    mesh
}

/// Builds `island`. `seed` makes it one of its own.
pub fn ground(island: &Island, seed: u32, hole: Option<Hole>) -> Ground {
    let columns = ROUND + 1;
    let angle = |column: usize| (column % ROUND) as f32 / ROUND as f32 * std::f32::consts::TAU;
    let (middle, inner) = hole.unwrap_or((Vec2::ZERO, 0.0));
    let round = |column: usize| Vec2::from_angle(angle(column));
    let rim = |column: usize| round(column) * edge(island, seed, angle(column));
    let core = |column: usize| middle + round(column) * inner;
    let bumps = |p: Vec2| {
        0.045 * noise(p.x * 0.42 + 9.0, p.y * 0.42, 0, seed)
            + 0.012 * noise(p.x * 1.7, p.y * 1.7 + 4.0, 0, seed)
    };
    // Clockwise seen from above, so that it faces up.
    let top = sheet(OUT + 1, columns, |row, column| {
        let k = row as f32 / OUT as f32;
        // Rings crowd towards the edge, and round a hole.
        let k = if hole.is_some() {
            k * k * (3.0 - 2.0 * k)
        } else {
            1.0 - (1.0 - k).powf(1.35)
        };
        let p = core(column).lerp(rim(column), k);
        let away = ((p - middle).length() - inner).max(0.0);
        // Sand runs down into it.
        let dip = if hole.is_some() {
            -0.62 * (1.0 - (away / 1.5).min(1.0)).powi(2)
        } else {
            0.0
        };
        let falls = -0.16 * ((k - 0.93) / 0.07).clamp(0.0, 1.0).powi(2);
        let y = bumps(p) * (1.0 - k.powi(6)) + dip + falls;
        (Vec3::new(p.x, y, p.y), [p.x, p.y])
    });
    // The rock hangs down from the edge in ribs, and comes to a few points.
    let rock = sheet(DOWN + 1, columns, |row, column| {
        let u = row as f32 / DOWN as f32;
        let a = angle(column) / std::f32::consts::TAU;
        let ribs = noise(a * 9.0, u * 1.3, 9, seed + 7) * 0.5
            + noise(a * 23.0, u * 3.1, 23, seed + 8) * 0.28
            + noise(a * 47.0, u * 9.0, 47, seed + 9) * 0.16;
        let wide = 1.0 - u.powf(1.7);
        let out = wide
            * (1.0 + 0.05 * (u * 9.0).min(1.0) + ribs * 0.34 * (u * 2.6).min(1.0) * wide.max(0.12));
        let p = core(column).lerp(rim(column), out.max(0.0));
        let ledges = noise(a * 5.0, u * 6.0, 5, seed + 3) * 0.05;
        let down = u.powf(0.82) + ledges * (u * (1.0 - u) * 4.0);
        // Under one side it hangs lower.
        let lean = 0.78 + 0.22 * noise(a * 3.0, 0.4, 3, seed + 5) * (1.0 - u);
        let y = -0.16 - island.deep * down * lean;
        let length = island.radius * std::f32::consts::TAU * a;
        (Vec3::new(p.x, y, p.y), [length, -y * 1.2])
    });
    let mut rock = rock;
    if hole.is_some() {
        // Down through it.
        let from = |row: usize| {
            let (upper, lower) = (-0.62, -island.deep * 0.9);
            upper + (lower - upper) * row as f32 / 3.0
        };
        let wall = sheet(4, columns, |row, column| {
            let p = core(column);
            let a = angle(column);
            (Vec3::new(p.x, from(row), p.y), [a * inner, -from(row)])
        });
        let base = rock.vertices.len() as u16;
        rock.vertices.extend(wall.vertices.iter().map(|v| {
            let inwards = middle - Vec2::new(v.pos[0], v.pos[2]);
            let n = Vec3::new(inwards.x, 0.0, inwards.y).normalize_or(Vec3::Y);
            Vertex::new(v.pos, n.to_array(), v.uv)
        }));
        // It is seen from within.
        let inside = wall.indices.as_chunks::<3>().0.iter();
        rock.indices
            .extend(inside.flat_map(|[a, b, c]| [base + a, base + c, base + b]));
    }
    Ground { top, rock }
}

impl Ground {
    /// All of it as one, to stand on.
    pub fn whole(&self) -> MeshData {
        let mut whole = self.top.clone();
        let base = whole.vertices.len() as u16;
        whole.vertices.extend(self.rock.vertices.iter().copied());
        whole
            .indices
            .extend(self.rock.indices.iter().map(|i| base + i));
        whole
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{BEACH, FUNNEL, FUNNEL_RADIUS, ISLANDS};
    use super::*;

    /// Its top faces up and its rock out and down, or one would look through it.
    #[test]
    fn an_island_is_closed_and_faces_out() {
        for (index, island) in ISLANDS.iter().enumerate() {
            let hole = (index == BEACH).then(|| {
                let at = FUNNEL - island.at;
                (Vec2::new(at.x, at.z), FUNNEL_RADIUS)
            });
            let ground = ground(island, index as u32, hole);
            for v in &ground.top.vertices {
                assert!(v.normal[1] > 0.3, "{index}: {v:?}");
            }
            let out = (ground.rock.vertices.iter().take((ROUND + 1) * 4))
                .filter(|v| {
                    Vec2::new(v.pos[0], v.pos[2]).dot(Vec2::new(v.normal[0], v.normal[2])) > 0.0
                })
                .count();
            assert!(out > (ROUND + 1) * 3, "{index}: {out}");
        }
    }
}
