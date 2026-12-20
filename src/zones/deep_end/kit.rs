//! The mesher of the baths: flat panels with openings cut in them, mouldings swept along an
//! edge, and displaced sheets. Everything has its UVs in metres of the world, so that the tile
//! joints run on from one panel to the next.

use std::collections::HashMap;

use relic::core::Vertex;
use relic::prelude::*;

/// Triangles of one material, cut into as many meshes as 16-bit indices need.
#[derive(Clone, Default)]
pub(super) struct Sheet {
    done: Vec<MeshData>,
    open: MeshBuf,
}

#[derive(Clone, Default)]
struct MeshBuf {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    seen: HashMap<[i32; 8], u16>,
}

impl Sheet {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Makes room for `more` vertices that have to stay in one mesh.
    fn reserve(&mut self, more: usize) {
        if self.open.vertices.len() + more > 64_000 {
            self.flush();
        }
    }

    fn flush(&mut self) {
        let full = std::mem::take(&mut self.open);
        if !full.indices.is_empty() {
            self.done.push(MeshData::new(full.vertices, full.indices));
        }
    }

    /// The index of a vertex; one that is already there is used again, so that neighbouring
    /// faces share an edge (and the light bake sees one surface).
    fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u16 {
        let key = [
            (p.x * 4000.0).round() as i32,
            (p.y * 4000.0).round() as i32,
            (p.z * 4000.0).round() as i32,
            (n.x * 200.0).round() as i32,
            (n.y * 200.0).round() as i32,
            (n.z * 200.0).round() as i32,
            (uv.x * 1000.0).round() as i32,
            (uv.y * 1000.0).round() as i32,
        ];
        let next = self.open.vertices.len() as u16;
        let index = *self.open.seen.entry(key).or_insert(next);
        if index == next {
            self.open
                .vertices
                .push(Vertex::new(p.to_array(), n.to_array(), uv.to_array()));
        }
        index
    }

    /// One triangle, wound to be seen from the side its normals point to.
    fn triangle(&mut self, corners: [(Vec3, Vec3, Vec2); 3]) {
        let [a, b, c] = corners;
        let cross = (b.0 - a.0).cross(c.0 - a.0);
        if cross.length_squared() < 1e-14 {
            return;
        }
        let order = if cross.dot(a.1 + b.1 + c.1) >= 0.0 {
            [a, b, c]
        } else {
            [a, c, b]
        };
        self.reserve(3);
        for (p, n, uv) in order {
            let index = self.vertex(p, n, uv);
            self.open.indices.push(index);
        }
    }

    /// A quad whose corners go round, each with its own normal.
    pub(super) fn quad_n(&mut self, p: [Vec3; 4], n: [Vec3; 4], uv: [Vec2; 4]) {
        let at = |k: usize| (p[k], n[k], uv[k]);
        self.triangle([at(0), at(1), at(2)]);
        self.triangle([at(0), at(2), at(3)]);
    }

    /// A flat quad whose corners go round.
    pub(super) fn quad(&mut self, p: [Vec3; 4], n: Vec3, uv: [Vec2; 4]) {
        self.quad_n(p, [n; 4], uv);
    }

    /// A `nu` by `nv` grid of quads over the points `f` gives as position, normal and UV.
    pub(super) fn grid(&mut self, nu: u32, nv: u32, f: impl Fn(u32, u32) -> (Vec3, Vec3, Vec2)) {
        self.reserve(((nu + 1) * (nv + 1)) as usize);
        for j in 0..nv {
            for i in 0..nu {
                let c = [f(i, j), f(i + 1, j), f(i + 1, j + 1), f(i, j + 1)];
                self.triangle([c[0], c[1], c[2]]);
                self.triangle([c[0], c[2], c[3]]);
            }
        }
    }

    /// The same surface `d` metres proud of itself.
    pub(super) fn lifted(&self, d: f32) -> Self {
        let mut copy = self.clone();
        let lift = |v: &mut Vertex| {
            let p = Vec3::from(v.pos) + Vec3::from(v.normal) * d;
            v.pos = p.to_array();
        };
        copy.done
            .iter_mut()
            .flat_map(|m| &mut m.vertices)
            .for_each(lift);
        copy.open.vertices.iter_mut().for_each(lift);
        copy
    }

    /// Adds everything of `other`, so that both are drawn at once.
    pub(super) fn join(&mut self, other: &Self) {
        for mesh in other
            .done
            .iter()
            .map(|m| (&m.vertices, &m.indices))
            .chain([(&other.open.vertices, &other.open.indices)])
        {
            self.reserve(mesh.0.len());
            let base = self.open.vertices.len() as u16;
            self.open.vertices.extend_from_slice(mesh.0);
            self.open.indices.extend(mesh.1.iter().map(|i| i + base));
        }
    }

    /// Adds a mesh as it is.
    pub(super) fn take(&mut self, mesh: &MeshData) {
        self.reserve(mesh.vertices.len());
        let base = self.open.vertices.len() as u16;
        self.open.vertices.extend_from_slice(&mesh.vertices);
        self.open
            .indices
            .extend(mesh.indices.iter().map(|i| i + base));
    }

    pub(super) fn finish(mut self) -> Vec<MeshData> {
        self.flush();
        self.done
    }
}

/// A flat surface to build on: `u` to the right and `v` up it as it is looked at, `n` out of it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub(super) o: Vec3,
    pub(super) u: Vec3,
    pub(super) v: Vec3,
    pub(super) n: Vec3,
}

impl Frame {
    /// A wall in the plane through `o`, seen from the side `n` points to.
    pub(super) fn wall(n: Vec3, o: Vec3) -> Self {
        let u = Vec3::Y.cross(n).normalize_or(Vec3::X);
        Self {
            o,
            u,
            v: Vec3::Y,
            n,
        }
    }

    /// The wall `x = at` of a room on its `+x` side (`side` 1) or `-x` side (`side` -1).
    pub(super) fn wall_x(at: f32, side: f32) -> Self {
        Self::wall(Vec3::X * side, Vec3::X * at)
    }

    /// The wall `z = at` of a room on its `+z` side (`side` 1) or `-z` side (`side` -1).
    pub(super) fn wall_z(at: f32, side: f32) -> Self {
        Self::wall(Vec3::Z * side, Vec3::Z * at)
    }

    /// A floor at height `y`: `u` is `x` and `v` is `-z`.
    pub(super) fn floor(y: f32) -> Self {
        Self {
            o: Vec3::Y * y,
            u: Vec3::X,
            v: Vec3::NEG_Z,
            n: Vec3::Y,
        }
    }

    /// A ceiling at height `y`: `u` is `x` and `v` is `z`.
    pub(super) fn ceiling(y: f32) -> Self {
        Self {
            o: Vec3::Y * y,
            u: Vec3::X,
            v: Vec3::Z,
            n: Vec3::NEG_Y,
        }
    }

    /// The same plane `d` metres further out along its normal.
    pub(super) fn out(self, d: f32) -> Self {
        Self {
            o: self.o + self.n * d,
            ..self
        }
    }

    pub(super) fn at(&self, u: f32, v: f32, n: f32) -> Vec3 {
        self.o + self.u * u + self.v * v + self.n * n
    }

    /// The UV in metres of a world point, the same for every surface that faces this way.
    pub(super) fn uv(&self, p: Vec3) -> Vec2 {
        Vec2::new(p.dot(self.u), -p.dot(self.v))
    }

    /// The rotation that takes `+X`, `+Y`, `+Z` to `u`, `v`, `n`.
    pub(super) fn rotation(&self) -> Quat {
        let axes = Mat4::from_cols(
            self.u.extend(0.0),
            self.v.extend(0.0),
            self.n.extend(0.0),
            Vec3::ZERO.extend(1.0),
        );
        axes.to_scale_rotation_translation().1
    }
}

/// An opening in a panel, in the panel's own `u` and `v`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Hole {
    /// A rectangle whose two upper corners are rounded by `r`.
    Door {
        u: (f32, f32),
        v: (f32, f32),
        r: f32,
    },
    /// A circle.
    Round { centre: Vec2, radius: f32 },
}

impl Hole {
    pub(super) fn rect(u: (f32, f32), v: (f32, f32)) -> Self {
        Self::Door { u, v, r: 0.0 }
    }

    fn cuts(&self, out: &mut Vec<f32>) {
        const ARC: i32 = 10;
        match *self {
            Self::Door { u, r, .. } => {
                out.extend([u.0, u.1]);
                for k in 1..=ARC {
                    let d = r * (1.0 - (k as f32 / ARC as f32 * std::f32::consts::FRAC_PI_2).cos());
                    out.extend([u.0 + d, u.1 - d]);
                }
            }
            Self::Round { centre, radius } => {
                for k in 0..=28 {
                    let a = k as f32 / 28.0 * std::f32::consts::PI;
                    out.push(centre.x - radius * a.cos());
                }
            }
        }
    }

    /// The heights it spans at `u`, if it reaches there.
    fn span(&self, at: f32) -> Option<(f32, f32)> {
        match *self {
            Self::Door { u, v, r } => {
                if at < u.0 - 1e-4 || at > u.1 + 1e-4 {
                    return None;
                }
                let d = (at - u.0).min(u.1 - at).max(0.0);
                let drop = if d < r {
                    r - (r * r - (r - d) * (r - d)).max(0.0).sqrt()
                } else {
                    0.0
                };
                Some((v.0, v.1 - drop))
            }
            Self::Round { centre, radius } => {
                let d = at - centre.x;
                let h = radius * radius - d * d;
                (h > -1e-4).then(|| {
                    let h = h.max(0.0).sqrt();
                    (centre.y - h, centre.y + h)
                })
            }
        }
    }
}

/// The height of a vaulted end wall at `u`, over a chord of `2 * half` with `rise`.
pub(super) fn vault(half: f32, spring: f32, rise: f32, u: f32) -> f32 {
    let radius = (half * half + rise * rise) / (2.0 * rise);
    if u.abs() >= half {
        return spring;
    }
    spring + rise - radius + (radius * radius - u * u).sqrt()
}

/// A flat panel from `u.0` to `u.1` and `v.0` up to `v.1`, less its openings.
pub(super) struct Panel<'a> {
    pub(super) frame: Frame,
    pub(super) u: (f32, f32),
    pub(super) v: (f32, f32),
    pub(super) holes: &'a [Hole],
    /// For the end wall of a vault: `(half chord, rise)` above `v.1`.
    pub(super) vault: Option<(f32, f32)>,
}

impl Panel<'_> {
    pub(super) fn add_to(&self, sheet: &mut Sheet) {
        let mut cuts = vec![self.u.0, self.u.1];
        for hole in self.holes {
            hole.cuts(&mut cuts);
        }
        if let Some((half, _)) = self.vault {
            cuts.extend((0..=24).map(|k| -half + 2.0 * half * k as f32 / 24.0));
        }
        cuts.retain(|c| *c >= self.u.0 - 1e-4 && *c <= self.u.1 + 1e-4);
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 5e-4);
        let top = |u: f32| match self.vault {
            Some((half, rise)) => vault(half, self.v.1, rise, u),
            None => self.v.1,
        };
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let middle = (a + b) * 0.5;
            // The solid stretches of this column, as heights at its two sides.
            let mut solid = vec![([self.v.0, self.v.0], [top(a), top(b)])];
            for hole in self.holes {
                if hole.span(middle).is_none() {
                    continue;
                }
                let inner = |u: f32| hole.span(u).or_else(|| hole.span(middle));
                let (Some(left), Some(right)) = (inner(a), inner(b)) else {
                    continue;
                };
                let mut next = Vec::with_capacity(solid.len() + 1);
                for (lo, hi) in solid {
                    next.push((lo, [hi[0].min(left.0), hi[1].min(right.0)]));
                    next.push(([lo[0].max(left.1), lo[1].max(right.1)], hi));
                }
                solid = next;
            }
            for (lo, hi) in solid {
                if hi[0] - lo[0] < 1e-3 && hi[1] - lo[1] < 1e-3 {
                    continue;
                }
                let corners = [
                    self.frame.at(a, lo[0], 0.0),
                    self.frame.at(b, lo[1].min(hi[1]), 0.0),
                    self.frame.at(b, hi[1], 0.0),
                    self.frame.at(a, hi[0].max(lo[0]), 0.0),
                ];
                sheet.quad(corners, self.frame.n, corners.map(|p| self.frame.uv(p)));
            }
        }
    }
}

/// Boxes for a wall `thick` metres deep behind its face, with a doorway's width left out where
/// an opening reaches the ground `v` and solid above and below the others.
pub(super) fn solid_wall(panel: &Panel<'_>, thick: f32) -> Vec<(Vec3, Vec3)> {
    let mut cuts = vec![panel.u.0, panel.u.1];
    let boxes: Vec<((f32, f32), (f32, f32))> = panel
        .holes
        .iter()
        .map(|h| match *h {
            Hole::Door { u, v, .. } => (u, v),
            Hole::Round { centre, radius } => (
                (centre.x - radius, centre.x + radius),
                (centre.y - radius, centre.y + radius),
            ),
        })
        .collect();
    for (u, _) in &boxes {
        cuts.extend([u.0, u.1]);
    }
    cuts.retain(|c| *c >= panel.u.0 && *c <= panel.u.1);
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let mut out = Vec::new();
    let rise = panel.vault.map_or(0.0, |(_, rise)| rise);
    for pair in cuts.windows(2) {
        let middle = (pair[0] + pair[1]) * 0.5;
        let mut solid = vec![(panel.v.0, panel.v.1 + rise)];
        for (u, v) in &boxes {
            if middle > u.0 && middle < u.1 {
                solid = solid
                    .into_iter()
                    .flat_map(|(lo, hi)| [(lo, hi.min(v.0)), (lo.max(v.1), hi)])
                    .collect();
            }
        }
        for (lo, hi) in solid {
            if hi - lo > 0.02 {
                let a = panel.frame.at(pair[0], lo, 0.0);
                let b = panel.frame.at(pair[1], hi, -thick);
                out.push((a.min(b), a.max(b)));
            }
        }
    }
    out
}

/// A moulding: `(a, b)` points of a section, `a` to the left of the way it runs (seen with
/// `up` towards the viewer) and `b` along `up`.
pub(super) type Section = Vec<(f32, f32)>;

/// Sweeps `section` along `path`, which lies in a plane square to `up`, mitred at its corners.
/// `u` runs along the path in metres and `v` across the section, from `0.0` to its length.
pub(super) fn sweep(
    sheet: &mut Sheet,
    path: &[Vec3],
    closed: bool,
    up: Vec3,
    section: &[(f32, f32)],
) {
    let count = path.len();
    if count < 2 || section.len() < 2 {
        return;
    }
    let legs = if closed { count } else { count - 1 };
    let way = |k: usize| (path[(k + 1) % count] - path[k % count]).normalize_or(Vec3::X);
    let side = |t: Vec3| up.cross(t).normalize_or(Vec3::X);
    // The mitre at each point: which way "left" is there, stretched to keep the width.
    let mitre = |k: usize| {
        let (into, out) = if closed {
            (way((k + count - 1) % count), way(k % count))
        } else {
            (way(k.saturating_sub(1).min(legs - 1)), way(k.min(legs - 1)))
        };
        let (a, b) = (side(into), side(out));
        let m = (a + b).normalize_or(a);
        m / m.dot(a).max(0.2)
    };
    let smooth = |k: usize| {
        if !closed && (k == 0 || k >= legs) {
            return None;
        }
        let into = way((k + count - 1) % count);
        let out = way(k % count);
        (into.dot(out) > 0.85).then(|| (side(into) + side(out)).normalize_or(side(out)))
    };
    // Normals of the section, rounded over where it bends gently.
    let edges: Vec<Vec2> = section
        .windows(2)
        .map(|w| {
            let d = Vec2::new(w[1].0 - w[0].0, w[1].1 - w[0].1);
            Vec2::new(-d.y, d.x).normalize_or(Vec2::Y)
        })
        .collect();
    let blend = |own: Vec2, other: Option<&Vec2>| match other {
        Some(o) if own.dot(*o) > 0.6 => (own + *o).normalize_or(own),
        _ => own,
    };
    let mut across = vec![0.0_f32];
    for w in section.windows(2) {
        let d = Vec2::new(w[1].0 - w[0].0, w[1].1 - w[0].1).length();
        across.push(across.last().copied().unwrap_or(0.0) + d);
    }
    let mut along = 0.0;
    for k in 0..legs {
        let (p, q) = (path[k], path[(k + 1) % count]);
        let length = (q - p).length();
        let (mp, mq) = (
            mitre(k),
            mitre((k + 1) % if closed { count } else { count + 1 }),
        );
        let way_k = way(k);
        let own = side(way_k);
        let (sp, sq) = (smooth(k).unwrap_or(own), smooth(k + 1).unwrap_or(own));
        // At a sharp corner the mitre cuts through the pattern rather than slanting it.
        let cut = |k: usize, m: Vec3| smooth(k).map_or(m.dot(way_k), |_| 0.0);
        let (cp, cq) = (cut(k, mp), cut(k + 1, mq));
        for (j, edge) in edges.iter().enumerate() {
            let before = j.checked_sub(1).and_then(|i| edges.get(i));
            let n0 = blend(*edge, before);
            let n1 = blend(*edge, edges.get(j + 1));
            let (a, b) = (section[j], section[j + 1]);
            let turn = |s: Vec3, n: Vec2| (s * n.x + up * n.y).normalize_or(up);
            sheet.quad_n(
                [
                    p + mp * a.0 + up * a.1,
                    q + mq * a.0 + up * a.1,
                    q + mq * b.0 + up * b.1,
                    p + mp * b.0 + up * b.1,
                ],
                [turn(sp, n0), turn(sq, n0), turn(sq, n1), turn(sp, n1)],
                [
                    Vec2::new(along + cp * a.0, across[j]),
                    Vec2::new(along + length + cq * a.0, across[j]),
                    Vec2::new(along + length + cq * b.0, across[j + 1]),
                    Vec2::new(along + cp * b.0, across[j + 1]),
                ],
            );
        }
        along += length;
    }
}

/// Points of a quarter circle of `radius` about `centre` from angle `from` to `to` (radians).
pub(super) fn arc(centre: (f32, f32), radius: f32, from: f32, to: f32, steps: u32) -> Section {
    (0..=steps)
        .map(|k| {
            let a = from + (to - from) * k as f32 / steps as f32;
            (centre.0 + radius * a.cos(), centre.1 + radius * a.sin())
        })
        .collect()
}

/// The way up, over and down a doorway's edge, in `frame`.
pub(super) fn door_path(frame: &Frame, u: (f32, f32), v: (f32, f32), r: f32) -> Vec<Vec3> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let mut path = vec![frame.at(u.0, v.0, 0.0)];
    for (x, y) in arc((u.0 + r, v.1 - r), r, PI, FRAC_PI_2, 10) {
        path.push(frame.at(x, y, 0.0));
    }
    for (x, y) in arc((u.1 - r, v.1 - r), r, FRAC_PI_2, 0.0, 10) {
        path.push(frame.at(x, y, 0.0));
    }
    path.push(frame.at(u.1, v.0, 0.0));
    path
}
