//! The wall of a niche behind an arch, round at the back and with half a dome over it, and the hole in it
//! where a slide goes out.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::{OPENING, SPRING};
use crate::interact::kit::Parts;

/// How deep and how wide a niche is, and how high its straight part.
pub const DEEP: f32 = 3.3;
const WIDE: f32 = OPENING + 0.45;
const TOP: f32 = SPRING - 0.1;
/// Into how many panes it is cut across, and into how many the dome from its foot to its top.
const ACROSS: usize = 28;
const DOME: usize = 9;
/// How large the hole is: less than the pipe that hides its edge.
const HOLE: f32 = super::arches::PIPE - 0.05;

/// The wall, `out` metres larger than the room if it is the back of it.
struct Wall {
    out: f32,
    /// The heights it is cut at, along itself: over [`TOP`] these go on over the dome.
    rows: Vec<f32>,
}

/// A place on the wall: how much of the way round from the left, and how many metres up.
type On = (f32, f32);

fn between(a: On, b: On, t: f32) -> On {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

impl Wall {
    /// The surface at `u` and `w`.
    fn round(&self, (u, w): On) -> Vec3 {
        let a = (u - 0.5) * PI;
        let up = ((w - TOP) / WIDE).clamp(0.0, FRAC_PI_2);
        let r = up.cos();
        Vec3::new(
            a.sin() * (WIDE + self.out) * r,
            w.min(TOP) + up.sin() * (WIDE + self.out),
            -a.cos() * (DEEP + self.out) * r,
        )
    }

    /// The same as it is built, of flat panes.
    fn flat(&self, (u, w): On) -> Vec3 {
        let along = (u * ACROSS as f32).clamp(0.0, ACROSS as f32 - 1e-3);
        let (i, s) = (along.floor(), along.fract());
        let row = (self.rows.windows(2))
            .position(|pair| w <= pair[1])
            .unwrap_or(self.rows.len() - 2);
        let (low, high) = (self.rows[row], self.rows[row + 1]);
        let at = |i: f32, w: f32| self.round((i / ACROSS as f32, w));
        let edge = |w: f32| at(i, w).lerp(at(i + 1.0, w), s);
        edge(low).lerp(edge(high), (w - low) / (high - low))
    }

    fn corner(&self, i: usize, row: usize) -> On {
        (i as f32 / ACROSS as f32, self.rows[row])
    }

    fn vertex(&self, (u, w): On) -> Vertex {
        const E: f32 = 2e-3;
        // At the very top it has no width.
        let near = w.min(TOP + WIDE * (FRAC_PI_2 - 0.02));
        let across = self.round((u + E, near)) - self.round((u - E, near));
        let up = self.round((u, near + E)) - self.round((u, near - E));
        let normal = across.cross(up).normalize_or(Vec3::NEG_Y);
        let normal = if self.out > 0.0 { -normal } else { normal };
        let over = (w - TOP).max(0.0) / (WIDE * FRAC_PI_2) * 3.4;
        let uv = [u * 8.0, w.min(TOP) + over];
        Vertex::new(self.flat((u, w)).to_array(), normal.to_array(), uv)
    }

    /// Adds rows of `across` corners each.
    fn weave(&self, parts: &mut Parts, across: usize, corners: &[On]) {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        mesh.vertices = corners.iter().map(|at| self.vertex(*at)).collect();
        for j in 1..corners.len() / across {
            for i in 1..across {
                let d = j * across + i;
                let (a, b, c) = (d - across - 1, d - across, d - 1);
                for [p, q, r] in [[a, b, d], [a, d, c]] {
                    let on = |k: usize| Vec2::from(corners[k]);
                    // Seen from within, and the back of it from without.
                    let left = (on(q) - on(p)).perp_dot(on(r) - on(p)) > 0.0;
                    let turned = if left == (self.out <= 0.0) {
                        [p, q, r]
                    } else {
                        [p, r, q]
                    };
                    mesh.indices.extend(turned.map(|k| k as u16));
                }
            }
        }
        parts.add(&mesh, Mat4::IDENTITY);
    }

    /// Adds the panes between two columns and two rows.
    fn lay(&self, parts: &mut Parts, columns: (usize, usize), rows: (usize, usize)) {
        if columns.0 < columns.1 && rows.0 < rows.1 {
            let corners: Vec<On> = (rows.0..=rows.1)
                .flat_map(|row| (columns.0..=columns.1).map(move |i| self.corner(i, row)))
                .collect();
            self.weave(parts, columns.1 - columns.0 + 1, &corners);
        }
    }

    /// Adds all of the wall but where `pipe` goes through it.
    fn pierced(mut self, parts: &mut Parts, pipe: &[Vec3]) {
        // Where the pipe comes through.
        let (_, middle) = (0..=140)
            .flat_map(|i| (0..=200).map(move |j| (i as f32 / 140.0, 1.0 + j as f32 * 0.04)))
            .map(|at| (off(pipe, self.round(at)), at))
            .fold((f32::MAX, (0.5, 0.0)), |a, b| if b.0 < a.0 { b } else { a });
        // The hole needs a pane of its own that is larger than it.
        const ROOM: f32 = HOLE + 0.12;
        let (low, high) = (middle.1 - ROOM, middle.1 + ROOM);
        self.rows.push(low);
        if high < TOP {
            self.rows.push(high);
        }
        self.rows.sort_by(f32::total_cmp);
        let last = self.rows.len() - 1;
        let row = |at: f32| self.rows.iter().position(|w| *w >= at - 1e-3);
        let (from, to) = (row(low).unwrap_or(0), row(high).unwrap_or(last));
        let axis = self.round(middle).x;
        let clear =
            |i: usize| (from..=to).all(|k| (self.round(self.corner(i, k)).x - axis).abs() > ROOM);
        let at = (middle.0 * ACROSS as f32) as usize;
        let left = (0..=at).rev().find(|i| clear(*i)).unwrap_or(0);
        let right = (at + 1..=ACROSS).find(|i| clear(*i)).unwrap_or(ACROSS);
        self.lay(parts, (0, ACROSS), (0, from));
        self.lay(parts, (0, left), (from, to));
        self.lay(parts, (right, ACROSS), (from, to));
        self.lay(parts, (0, ACROSS), (to, last));
        // Once round the edge of that pane, by all the corners it shares.
        let mut turns = Vec::new();
        turns.extend((left..right).map(|i| (i, from, 2)));
        turns.extend((from..to).map(|k| (right, k, 6)));
        turns.extend((left + 1..=right).rev().map(|i| (i, to, 2)));
        turns.extend((from + 1..=to).rev().map(|k| (left, k, 6)));
        turns.push((left, from, 1));
        let mut edge: Vec<On> = Vec::new();
        for pair in turns.windows(2) {
            let [(i, k, parts), (j, l, _)] = [pair[0], pair[1]];
            let (a, b) = (self.corner(i, k), self.corner(j, l));
            edge.extend((0..parts).map(|n| between(a, b, n as f32 / parts as f32)));
        }
        edge.push(self.corner(left, from));
        // From there in to where the pipe is.
        const RINGS: usize = 3;
        let rims: Vec<On> = (edge.iter())
            .map(|far| {
                let (mut a, mut b) = (0.0, 1.0);
                for _ in 0..16 {
                    let t = (a + b) * 0.5;
                    if off(pipe, self.flat(between(middle, *far, t))) < HOLE {
                        a = t;
                    } else {
                        b = t;
                    }
                }
                between(middle, *far, b)
            })
            .collect();
        let corners: Vec<On> = (0..=RINGS)
            .flat_map(|ring| {
                let t = ring as f32 / RINGS as f32;
                (edge.iter().zip(&rims)).map(move |(far, rim)| between(*far, *rim, t))
            })
            .collect();
        self.weave(parts, edge.len(), &corners);
    }
}

/// How far `at` is from the line `path`.
fn off(path: &[Vec3], at: Vec3) -> f32 {
    (path.windows(2))
        .map(|pair| {
            let way = pair[1] - pair[0];
            let t = (at - pair[0]).dot(way) / way.length_squared().max(1e-6);
            at.distance(pair[0] + way * t.clamp(0.0, 1.0))
        })
        .fold(f32::MAX, f32::min)
}

/// The wall of a niche, with a hole where a slide along `pipe` goes through it. It is seen from within
/// only, and `out` metres larger from without.
pub fn apse(out: f32, pipe: Option<&[Vec3]>) -> Parts {
    let mut parts = Parts::new();
    let dome = |k: usize| TOP + WIDE * FRAC_PI_2 * k as f32 / DOME as f32;
    let wall = Wall {
        out,
        rows: std::iter::once(0.0).chain((0..=DOME).map(dome)).collect(),
    };
    match pipe {
        Some(pipe) => wall.pierced(&mut parts, pipe),
        None => wall.lay(&mut parts, (0, ACROSS), (0, wall.rows.len() - 1)),
    }
    if out <= 0.0 {
        parts.sheet(20, 3, |u, v| {
            let a = (u - 0.5) * PI;
            let at = Vec3::new(a.sin() * WIDE * v, 0.012, -a.cos() * DEEP * v);
            (at, [at.x, at.z])
        });
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::terminus::{arches, niches, plan};

    fn triangles(mesh: &MeshData) -> Vec<[Vec3; 3]> {
        let at = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
        (mesh.indices.chunks(3))
            .map(|t| [at(t[0]), at(t[1]), at(t[2])])
            .collect()
    }

    #[test]
    fn nothing_of_the_wall_is_in_a_slide_and_its_pipe_hides_the_edge() {
        for (k, _) in arches::mouths() {
            let pipe = niches::pipe(k).unwrap();
            for out in [0.0, 0.12] {
                let mut near = f32::MAX;
                for [a, b, c] in triangles(&apse(out, Some(&pipe)).mesh()) {
                    for t in (0..=20).map(|step| step as f32 / 20.0) {
                        for p in [a.lerp(b, t), b.lerp(c, t), c.lerp(a, t)] {
                            near = near.min(off(&pipe, p));
                        }
                    }
                }
                assert!(near > 0.90 && near < arches::PIPE, "{k} {out}: {near}");
            }
        }
    }

    #[test]
    fn beside_the_hole_the_wall_is_whole() {
        for (k, _) in arches::mouths() {
            let pipe = niches::pipe(k).unwrap();
            let all = triangles(&apse(0.0, Some(&pipe)).mesh());
            let from = Vec3::new(0.0, plan::exits()[k].mouth.y, -0.4);
            for i in 0..900 {
                let a = ((i as f32 * 0.618_034).fract() - 0.5) * 2.8;
                let up = 0.55 * ((i as f32 * 0.754_877).fract() * 2.0 - 1.0);
                let way = Vec3::new(a.sin(), up, -a.cos()).normalize();
                // Only what faces the room is there for whoever stands in it.
                let whole = all.iter().any(|[a, b, c]| {
                    let (e, f) = (*b - *a, *c - *a);
                    let p = way.cross(f);
                    let det = e.dot(p);
                    let t = from - *a;
                    let q = t.cross(e);
                    let (u, v) = (t.dot(p) / det, way.dot(q) / det);
                    det > 1e-7 && u > -1e-4 && v > -1e-4 && u + v < 1.0002 && f.dot(q) / det > 0.0
                });
                let out = (150..500)
                    .map(|n| from + way * n as f32 * 0.012)
                    .any(|p| off(&pipe, p) < HOLE + 0.01);
                assert!(whole || out, "{k}: {way}");
            }
        }
    }
}
