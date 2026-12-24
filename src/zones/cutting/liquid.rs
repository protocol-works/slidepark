//! Water as it is while it holds together: balls, columns and discs that melt into one another where
//! they are near, with one skin round all of them. Made once, while the room is built.

use relic::core::Vertex;
use relic::prelude::*;

/// Something of which a body of water is made up.
#[derive(Clone, Copy, Debug)]
enum Drop {
    /// Round a point, with half its size along each axis.
    Egg(Vec3, Vec3),
    /// From one point to another, as thick at each as it says.
    Neck(Vec3, f32, Vec3, f32),
}

impl Drop {
    /// How far `at` is from its skin; less than nothing inside.
    fn far(&self, at: Vec3) -> f32 {
        match *self {
            Self::Egg(middle, half) => {
                let p = at - middle;
                let (near, steep) = ((p / half).length(), (p / (half * half)).length());
                if steep < 1e-6 {
                    -half.min_element()
                } else {
                    near * (near - 1.0) / steep
                }
            }
            Self::Neck(a, ra, b, rb) => {
                let (along, to) = (b - a, at - a);
                let k = (to.dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
                to.distance(along * k) - (ra + (rb - ra) * k)
            }
        }
    }
}

/// A body of water.
#[derive(Clone, Debug, Default)]
pub struct Liquid {
    drops: Vec<Drop>,
    /// How near two of them have to be to run together.
    pub melts: f32,
    /// Nothing of it is over a dome that is so high in the middle, and so far across to its foot.
    pub dome: Option<(f32, f32)>,
}

impl Liquid {
    /// One of which what is nearer than `melts` runs together.
    pub const fn new(melts: f32) -> Self {
        Self {
            drops: Vec::new(),
            melts,
            dome: None,
        }
    }

    /// Adds a ball, a disc or an egg.
    pub fn egg(&mut self, at: Vec3, half: Vec3) -> &mut Self {
        self.drops.push(Drop::Egg(at, half));
        self
    }

    /// Adds a column.
    pub fn neck(&mut self, a: Vec3, ra: f32, b: Vec3, rb: f32) -> &mut Self {
        self.drops.push(Drop::Neck(a, ra, b, rb));
        self
    }

    /// How far `at` is from the skin of it all; less than nothing inside.
    pub fn far(&self, at: Vec3) -> f32 {
        let melt = |a: f32, b: f32| {
            let h = (self.melts - (a - b).abs()).max(0.0) / self.melts;
            a.min(b) - h * h * self.melts * 0.25
        };
        let all = self
            .drops
            .iter()
            .map(|drop| drop.far(at))
            .fold(f32::INFINITY, melt);
        let Some((high, wide)) = self.dome else {
            return all;
        };
        // The dome is part of a large ball. The shoulder under it is round.
        let ball = (wide * wide + high * high) / (2.0 * high);
        let over = at.distance(Vec3::Y * (high - ball)) - ball;
        const SHOULDER: f32 = 0.05;
        let h = (SHOULDER - (all - over).abs()).max(0.0) / SHOULDER;
        all.max(over) + h * h * SHOULDER * 0.25
    }

    /// How far out its skin is from `from` in the direction `way`.
    pub fn reach(&self, from: Vec3, way: Vec3) -> f32 {
        let mut out = 0.0;
        for _ in 0..80 {
            let left = -self.far(from + way * out);
            if left < 1e-4 {
                break;
            }
            out += left * 0.8;
        }
        out
    }

    /// Its skin between the corners `low` and `high`, in patches as large as `cell`.
    pub fn skin(&self, low: Vec3, high: Vec3, cell: f32) -> MeshData {
        let size = ((high - low) / cell).ceil().as_uvec3() + 1;
        let index = |x: u32, y: u32, z: u32| ((z * size.y + y) * size.x + x) as usize;
        let corner = |x: u32, y: u32, z: u32| low + Vec3::new(x as f32, y as f32, z as f32) * cell;
        let mut far = vec![0.0_f32; (size.x * size.y * size.z) as usize];
        for z in 0..size.z {
            for y in 0..size.y {
                for x in 0..size.x {
                    far[index(x, y, z)] = self.far(corner(x, y, z));
                }
            }
        }
        // One vertex in every cell that the skin goes through, where the edges it cuts are cut on
        // average, and then onto the skin.
        const NONE: u16 = u16::MAX;
        let mut own = vec![NONE; far.len()];
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for z in 0..size.z - 1 {
            for y in 0..size.y - 1 {
                for x in 0..size.x - 1 {
                    let ends: [(Vec3, f32); 8] = std::array::from_fn(|k| {
                        let k = k as u32;
                        let (x, y, z) = (x + (k & 1), y + (k >> 1 & 1), z + (k >> 2));
                        (corner(x, y, z), far[index(x, y, z)])
                    });
                    let (mut sum, mut count) = (Vec3::ZERO, 0.0);
                    for a in 0..8_usize {
                        for bit in [1, 2, 4] {
                            let b = a | bit;
                            if a & bit == 0 && (ends[a].1 < 0.0) != (ends[b].1 < 0.0) {
                                let k = ends[a].1 / (ends[a].1 - ends[b].1);
                                sum += ends[a].0.lerp(ends[b].0, k);
                                count += 1.0;
                            }
                        }
                    }
                    if count == 0.0 || mesh.vertices.len() >= NONE as usize {
                        continue;
                    }
                    let mut at = sum / count;
                    let out = self.out(at);
                    at -= out * self.far(at).clamp(-cell, cell);
                    own[index(x, y, z)] = mesh.vertices.len() as u16;
                    // Not in rows, however often the ripples on it repeat.
                    let bends = |a: f32, b: f32| 0.055 * (a * 8.3 + b * 3.1).sin();
                    let uv = [
                        at.x + bends(at.z, at.x) + 0.02 * (at.z * 23.0).sin(),
                        at.z + bends(at.x, 1.0 - at.z) + 0.02 * (at.x * 19.0).sin(),
                    ];
                    mesh.vertices
                        .push(Vertex::new(at.to_array(), self.out(at).to_array(), uv));
                }
            }
        }
        // A patch across every edge that is cut.
        let mut patch = |cells: [usize; 4], turned: bool| {
            let [a, b, c, d] = cells.map(|cell| own[cell]);
            if [a, b, c, d].contains(&NONE) {
                return;
            }
            if turned {
                mesh.indices.extend([a, c, b, a, d, c]);
            } else {
                mesh.indices.extend([a, b, c, a, c, d]);
            }
        };
        for z in 1..size.z - 1 {
            for y in 1..size.y - 1 {
                for x in 1..size.x - 1 {
                    let here = far[index(x, y, z)] < 0.0;
                    if here != (far[index(x + 1, y, z)] < 0.0) {
                        let cells = [
                            index(x, y - 1, z - 1),
                            index(x, y, z - 1),
                            index(x, y, z),
                            index(x, y - 1, z),
                        ];
                        patch(cells, !here);
                    }
                    if here != (far[index(x, y + 1, z)] < 0.0) {
                        let cells = [
                            index(x - 1, y, z - 1),
                            index(x - 1, y, z),
                            index(x, y, z),
                            index(x, y, z - 1),
                        ];
                        patch(cells, !here);
                    }
                    if here != (far[index(x, y, z + 1)] < 0.0) {
                        let cells = [
                            index(x - 1, y - 1, z),
                            index(x, y - 1, z),
                            index(x, y, z),
                            index(x - 1, y, z),
                        ];
                        patch(cells, !here);
                    }
                }
            }
        }
        mesh
    }

    /// The way out of it at `at`.
    fn out(&self, at: Vec3) -> Vec3 {
        const E: f32 = 2e-3;
        let along = |way: Vec3| self.far(at + way * E) - self.far(at - way * E);
        Vec3::new(along(Vec3::X), along(Vec3::Y), along(Vec3::Z)).normalize_or(Vec3::Y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skin_of_a_drop_faces_outwards_and_is_whole() {
        let mut water = Liquid::new(0.1);
        water
            .egg(Vec3::ZERO, Vec3::splat(0.3))
            .neck(Vec3::ZERO, 0.06, Vec3::NEG_Y * 0.6, 0.05);
        let mesh = water.skin(Vec3::new(-0.4, -0.8, -0.4), Vec3::new(0.4, 0.4, 0.4), 0.02);
        let mut edges = std::collections::HashMap::new();
        for three in mesh.indices.chunks(3) {
            let at = |k: usize| Vec3::from(mesh.vertices[three[k] as usize].pos);
            let face = (at(1) - at(0)).cross(at(2) - at(0));
            let out: Vec3 = (0..3)
                .map(|k| Vec3::from(mesh.vertices[three[k] as usize].normal))
                .sum();
            assert!(face.length() < 1e-6 || face.dot(out) > 0.0);
            for k in 0..3 {
                *edges.entry((three[k], three[(k + 1) % 3])).or_insert(0) += 1;
            }
        }
        assert!(!edges.is_empty());
        for (a, b) in edges.keys() {
            assert!(edges.contains_key(&(*b, *a)), "there is a hole in it");
        }
    }
}
