//! Puts a skin round water that is given as how much of it there is at every point of a grid:
//! naive surface nets, so that what runs together has one smooth face and what comes apart two.

use relic::core::Vertex;
use relic::prelude::*;

/// How much water there is at a point of the surface.
pub(super) const FACE: f32 = 0.3;
/// How far the water of one blob or thread reaches beyond its own radius, so that it has that
/// radius when there is nothing near it: where [`falloff`] is down to [`FACE`].
pub(super) const REACH: f32 = 1.487;

/// How much water a blob adds at `k` of its reach, squared.
fn falloff(k2: f32) -> f32 {
    let rest = (1.0 - k2).max(0.0);
    rest * rest
}

/// The water in a box, at the points of a grid.
pub(super) struct Tank {
    /// Points along each axis.
    size: [usize; 3],
    low: Vec3,
    cell: Vec3,
    water: Vec<f32>,
    /// One thread on its own, before it is added to the rest.
    thread: Vec<f32>,
    /// What of every layer has been touched: from and to along `x` and `z`.
    wet: Vec<[usize; 4]>,
    wet_thread: Vec<[usize; 4]>,
    /// Where the middles of the threads pass through every layer, and which threads they are; and
    /// the same of the one being laid, with how far off the layer that point was.
    lines: Vec<Vec<(Vec2, f32)>>,
    line: Vec<(Vec2, f32)>,
    threads: f32,
    /// The vertex of every cell of two layers.
    nets: Vec<u16>,
}

const DRY: [usize; 4] = [usize::MAX, 0, usize::MAX, 0];
const NONE: u16 = u16::MAX;

fn widen(a: &mut [usize; 4], b: [usize; 4]) {
    *a = [
        a[0].min(b[0]),
        a[1].max(b[1]),
        a[2].min(b[2]),
        a[3].max(b[3]),
    ];
}

impl Tank {
    /// An empty one from `low` to `high`.
    pub(super) fn new(low: Vec3, high: Vec3, cell: Vec3) -> Self {
        let size = ((high - low) / cell)
            .to_array()
            .map(|n| n.ceil() as usize + 1);
        let all = size[0] * size[1] * size[2];
        Self {
            size,
            low,
            cell,
            water: vec![0.0; all],
            thread: vec![0.0; all],
            wet: vec![DRY; size[1]],
            wet_thread: vec![DRY; size[1]],
            lines: vec![Vec::new(); size[1]],
            line: vec![(Vec2::ZERO, f32::MAX); size[1]],
            threads: 0.0,
            nets: vec![NONE; 2 * size[0] * size[2]],
        }
    }

    /// Empties it and stands it on `low`.
    pub(super) fn empty(&mut self, low: Vec3) {
        self.low = low;
        self.threads = 0.0;
        for y in 0..self.size[1] {
            self.lines[y].clear();
            let [x0, x1, z0, z1] = std::mem::replace(&mut self.wet[y], DRY);
            for z in z0..=z1 {
                if x0 <= x1 && z0 <= z1 {
                    let row = self.at(0, y, z);
                    self.water[row + x0..=row + x1].fill(0.0);
                }
            }
        }
    }

    fn at(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (z + self.size[2] * y)
    }

    /// The points within `reach` of the box from `a` to `b`, if there are any.
    fn around(&self, a: Vec3, b: Vec3, reach: Vec3) -> Option<[usize; 6]> {
        let low = ((a.min(b) - reach - self.low) / self.cell).ceil();
        let high = ((a.max(b) + reach - self.low) / self.cell).floor();
        let mut out = [0; 6];
        for k in 0..3 {
            let last = self.size[k] as f32 - 1.0;
            if high[k] < 0.0 || low[k] > last || high[k] < low[k] {
                return None;
            }
            out[2 * k] = low[k].max(0.0) as usize;
            out[2 * k + 1] = high[k].min(last) as usize;
        }
        Some(out)
    }

    /// Lays one piece of a thread from `a` to `b`, thick as it says at either end. The thread is
    /// as thick where two pieces overlap as anywhere else.
    pub(super) fn piece(&mut self, (a, ra): (Vec3, f32), (b, rb): (Vec3, f32)) {
        let most = ra.max(rb);
        if most <= 1e-4 {
            return;
        }
        let Some([x0, x1, y0, y1, z0, z1]) = self.around(a, b, Vec3::splat(most * REACH)) else {
            return;
        };
        let way = b - a;
        let square = way.length_squared().max(1e-9);
        for y in y0..=y1 {
            widen(&mut self.wet_thread[y], [x0, x1, z0, z1]);
            let level = self.low.y + y as f32 * self.cell.y - a.y;
            let on = a + way * (level * way.y / (way.y * way.y).max(1e-9)).clamp(0.0, 1.0);
            let off = (a.y + level - on.y).abs();
            if off < self.line[y].1 {
                self.line[y] = (Vec2::new(on.x, on.z), off);
            }
            for z in z0..=z1 {
                let row = self.at(0, y, z);
                for x in x0..=x1 {
                    let p = self.low + Vec3::new(x as f32, y as f32, z as f32) * self.cell - a;
                    let k = (p.dot(way) / square).clamp(0.0, 1.0);
                    let reach = (ra + (rb - ra) * k) * REACH;
                    let k2 = (p - way * k).length_squared() / (reach * reach).max(1e-9);
                    if k2 < 1.0 {
                        let here = &mut self.thread[row + x];
                        *here = here.max(falloff(k2));
                    }
                }
            }
        }
    }

    /// Adds the thread that has been laid to the water there is.
    pub(super) fn join(&mut self) {
        for y in 0..self.size[1] {
            let own = std::mem::replace(&mut self.wet_thread[y], DRY);
            let [x0, x1, z0, z1] = own;
            if x0 > x1 {
                continue;
            }
            let (on, _) = std::mem::replace(&mut self.line[y], (Vec2::ZERO, f32::MAX));
            self.lines[y].push((on, self.threads));
            widen(&mut self.wet[y], own);
            for z in z0..=z1 {
                let row = self.at(0, y, z);
                for x in x0..=x1 {
                    self.water[row + x] += std::mem::take(&mut self.thread[row + x]);
                }
            }
        }
        self.threads += 1.0;
    }

    /// How far round the thread that is nearest to `p` in layer `y` it is, in metres, with
    /// something of its own for every thread.
    fn round(&self, p: Vec3, y: usize) -> f32 {
        let here = Vec2::new(p.x, p.z);
        let (mut off, mut best) = (0.0, f32::MAX);
        for (on, own) in &self.lines[y] {
            let d = here - *on;
            if d.length_squared() < best {
                best = d.length_squared();
                off = d.x + 0.8 * d.y + own * 0.027;
            }
        }
        off
    }

    /// The skin of the water that is in it. `uv` is how far round its thread a point is, and how
    /// high.
    pub(super) fn skin(&mut self) -> MeshData {
        let [nx, ny, nz] = self.size;
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u16> = Vec::new();
        let layer = nx * nz;
        self.nets.fill(NONE);
        for y in 0..ny - 1 {
            let (here, below) = ((y % 2) * layer, ((y + 1) % 2) * layer);
            self.nets[here..here + layer].fill(NONE);
            let mut wet = self.wet[y];
            widen(&mut wet, self.wet[y + 1]);
            if wet[0] > wet[1] {
                continue;
            }
            let (x0, x1) = (wet[0].saturating_sub(1), wet[1].min(nx - 2));
            let (z0, z1) = (wet[2].saturating_sub(1), wet[3].min(nz - 2));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    let first = self.at(x, y, z);
                    let corner = |k: usize| {
                        self.water[first + (k & 1) + nx * (k >> 1 & 1) + layer * (k >> 2)] - FACE
                    };
                    let w: [f32; 8] = std::array::from_fn(corner);
                    let inside = w.iter().filter(|w| **w > 0.0).count();
                    if inside == 0 || inside == 8 || vertices.len() >= usize::from(NONE) {
                        continue;
                    }
                    let (at, slope) = place(&w);
                    let p =
                        self.low + (Vec3::new(x as f32, y as f32, z as f32) + swap(at)) * self.cell;
                    let out = -(swap(slope) / self.cell).normalize_or(Vec3::Y);
                    let own = vertices.len() as u16;
                    vertices.push(Vertex::new(
                        p.to_array(),
                        out.to_array(),
                        [self.round(p, y), p.y],
                    ));
                    self.nets[here + x + nx * z] = own;
                    // The three edges out of its first corner, each shared by four cells.
                    let cell = |dx: usize, dz: usize, lower: bool| {
                        let side = if lower { below } else { here };
                        (x >= dx && z >= dz).then(|| self.nets[side + (x - dx) + nx * (z - dz)])
                    };
                    let full = w[0] > 0.0;
                    let mut face = |a: Option<u16>, b: Option<u16>, c: Option<u16>, out: bool| {
                        let (Some(a), Some(b), Some(c)) = (a, b, c) else {
                            return;
                        };
                        if a == NONE || b == NONE || c == NONE {
                            return;
                        }
                        let quad = if out {
                            [own, a, b, own, b, c]
                        } else {
                            [own, b, a, own, c, b]
                        };
                        indices.extend(quad);
                    };
                    if full != (w[1] > 0.0) && y > 0 {
                        let (a, b, c) = (cell(0, 1, false), cell(0, 1, true), cell(0, 0, true));
                        face(a, b, c, !full);
                    }
                    if full != (w[2] > 0.0) && y > 0 {
                        let (a, b, c) = (cell(0, 0, true), cell(1, 0, true), cell(1, 0, false));
                        face(a, b, c, !full);
                    }
                    if full != (w[4] > 0.0) {
                        let (a, b, c) = (cell(1, 0, false), cell(1, 1, false), cell(0, 1, false));
                        face(a, b, c, !full);
                    }
                }
            }
        }
        if indices.is_empty() {
            // A mesh has to have something in it.
            vertices = vec![Vertex::new(self.low.to_array(), [0.0, 1.0, 0.0], [0.0; 2]); 3];
            indices = vec![0, 1, 2];
        }
        MeshData::new(vertices, indices)
    }
}

/// Corners are counted along `x`, `z`, `y`.
fn swap(v: Vec3) -> Vec3 {
    Vec3::new(v.x, v.z, v.y)
}

/// Where the face is in a cell with `w` at its corners (`x` first, then `z`, then `y`), and which
/// way there is more water.
fn place(w: &[f32; 8]) -> (Vec3, Vec3) {
    let at = |k: usize| Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
    let (mut sum, mut count) = (Vec3::ZERO, 0.0);
    for a in 0..8 {
        for bit in [1, 2, 4] {
            let b = a | bit;
            if b != a && (w[a] > 0.0) != (w[b] > 0.0) {
                sum += at(a).lerp(at(b), w[a] / (w[a] - w[b]));
                count += 1.0;
            }
        }
    }
    let p = sum / f32::max(count, 1.0);
    let mut slope = Vec3::ZERO;
    for (k, w) in w.iter().enumerate() {
        let c = at(k);
        let near = Vec3::ONE - (c - p).abs();
        let side = c * 2.0 - Vec3::ONE;
        slope += *w * side * Vec3::new(near.y * near.z, near.x * near.z, near.x * near.y);
    }
    (p, slope)
}
