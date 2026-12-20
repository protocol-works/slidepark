//! How far each bay of the walls has come: bare block, insulation boards, a first coat, smooth
//! plaster that is still drying, and two that are primed, with the painted bands of August 1988 set
//! out on them in chalk and string and the first of them begun.

use relic::prelude::*;

use super::kit::{Batch, Rng, fix_winding, sheet, smooth};
use super::shell::towards;
use super::{Set, WALL_X, WALL_Z, ground, planks, roof, works};
use crate::zone::BuildResult;

/// The middle of the bands, how far they swing, how often on the way round the hall, and how wide
/// one of them is.
pub const BANDS: (f32, f32, f32, f32) = (4.62, 0.50, 8.0, 0.23);

/// How high the middle of the bands is, `s` metres round the hall from its far left corner.
pub fn wave(s: f32) -> f32 {
    let round = 4.0 * (WALL_X + WALL_Z);
    BANDS.0 + BANDS.1 * (s / round * BANDS.2 * std::f32::consts::TAU + 0.9).sin()
}

/// A wall; places along it are world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Back,
    Right,
    Front,
    Left,
}

impl Side {
    /// The point `s` along it and `y` up it, `off` it.
    pub fn at(self, s: f32, y: f32, off: f32) -> Vec3 {
        match self {
            Self::Back => Vec3::new(s, y, off - WALL_Z),
            Self::Right => Vec3::new(WALL_X - off, y, s),
            Self::Front => Vec3::new(s, y, WALL_Z - off),
            Self::Left => Vec3::new(off - WALL_X, y, s),
        }
    }

    /// Into the hall.
    pub fn out(self) -> Vec3 {
        match self {
            Self::Back => Vec3::Z,
            Self::Right => Vec3::NEG_X,
            Self::Front => Vec3::NEG_Z,
            Self::Left => Vec3::X,
        }
    }
}

/// A coat of something on part of a bay.
pub struct Coat {
    side: Side,
    /// From, to along the wall and from, to up it.
    along: (f32, f32),
    up: (f32, f32),
    /// How far it comes short of that where the trowel stopped: at the start, the end, the bottom
    /// and the top.
    short: [f32; 4],
    seed: f32,
}

/// How thick a coat is.
const THICK: f32 = 0.013;
/// Over what part of its width and height it thins out to an open edge.
const THINS: f32 = 0.09;

/// Into how many steps a side `long` metres long is cut that falls `short` of the bay.
fn steps(long: f32, short: f32) -> u32 {
    if short > 0.0 {
        (long / 0.07).ceil() as u32
    } else {
        4
    }
}

/// How far a coat falls short at `x`, up to `most`: in broad sweeps, and on them the round ends of
/// the strokes with a notch between one and the next.
fn ragged(x: f32, seed: f32, most: f32) -> f32 {
    let wave = |f: f32, p: f32| (x * f + seed * p).sin();
    let broad = 0.5 + 0.27 * wave(1.7, 5.1) + 0.23 * wave(3.1, 2.3);
    let stroke = (x * 1.9 + seed * 1.3 + 0.5 * wave(1.9, 3.7)).rem_euclid(1.0);
    let deep = (0.4 * most).min(0.13) * (0.62 + 0.38 * wave(2.7, 4.3));
    let notch = deep * (2.0 * stroke - 1.0).powi(2);
    let crumbs = (0.05 * most).min(0.011) * (wave(19.0, 1.1) + 0.6 * wave(31.0, 0.7));
    ((most - deep) * broad + notch + crumbs).clamp(0.0, most)
}

impl Coat {
    /// Its outline at `(u, v)`, `v` from the top down.
    fn place(&self, u: f32, v: f32) -> (f32, f32) {
        let ((a, b), (low, high)) = (self.along, self.up);
        let (s, y) = (a + (b - a) * u, high + (low - high) * v);
        let cut = |k: usize, x: f32| ragged(x, self.seed + k as f32 * 1.9, self.short[k]);
        let (s0, s1) = (a + cut(0, y), b - cut(1, y));
        let (y0, y1) = (low + cut(2, s), high - cut(3, s));
        (s0 + (s1 - s0) * u, y1 + (y0 - y1) * v)
    }

    /// Once round the unit square that `place` draws out, in small steps where the trowel stopped
    /// and in wide ones along the sides of the bay.
    fn round(&self) -> Vec<(f32, f32)> {
        let (wide, high) = (self.along.1 - self.along.0, self.up.1 - self.up.0);
        let mut all = Vec::new();
        for (k, long) in [(3, wide), (1, high), (2, wide), (0, high)] {
            let count = steps(long, self.short[k]);
            all.extend((0..count).map(|i| {
                let t = i as f32 / count as f32;
                match k {
                    3 => (t, 0.0),
                    1 => (1.0, t),
                    2 => (1.0 - t, 1.0),
                    _ => (0.0, 1.0 - t),
                }
            }));
        }
        all
    }

    /// Its face, fine along its edge and as wide as it can be inside, where there is nothing small
    /// to show.
    fn face(&self) -> MeshData {
        let start = (self.along.0, self.up.1);
        let at = |u: f32, v: f32| {
            let (s, y) = self.place(u, v);
            // Not quite flat, as a hand leaves it, and thin where it runs out.
            let near = |k: usize, d: f32| {
                if self.short[k] > 0.0 {
                    smooth(0.0, THINS, d)
                } else {
                    1.0
                }
            };
            let thin = near(0, u)
                .min(near(1, 1.0 - u))
                .min(near(2, 1.0 - v))
                .min(near(3, v));
            let off = THICK * (0.55 + 0.45 * thin)
                + 0.0016 * (s * 2.3 + self.seed).sin() * (y * 2.9 + self.seed * 2.0).sin();
            (self.side.at(s, y, off), [s - start.0, start.1 - y])
        };
        let out = self.side.out();
        let corner = |u: f32, v: f32| {
            let (p, uv) = at(u, v);
            let span = |t: f32| ((t - 0.01).max(0.0), (t + 0.01).min(1.0));
            let ((u0, u1), (v0, v1)) = (span(u), span(v));
            let normal = (at(u1, v).0 - at(u0, v).0)
                .cross(at(u, v1).0 - at(u, v0).0)
                .normalize_or(out);
            let normal = if normal.dot(out) < 0.0 {
                -normal
            } else {
                normal
            };
            Vertex::new(p.to_array(), normal.to_array(), uv)
        };
        // A band along the edge, `THINS` wide where the trowel stopped, in which it thins out.
        let inside = |t: f32, from: usize, to: usize| {
            let margin = |k: usize| if self.short[k] > 0.0 { THINS } else { 0.0 };
            t.max(margin(from)).min(1.0 - margin(to))
        };
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let mut add = |(u, v): (f32, f32)| {
            mesh.vertices.push(corner(u, v));
            mesh.vertices.len() as u16 - 1
        };
        let mut pairs: Vec<(u16, u16)> = Vec::new();
        let (mut fill, mut last) = (Vec::new(), None);
        for (u, v) in self.round() {
            let outer = add((u, v));
            let place = (inside(u, 0, 1), inside(v, 3, 2));
            // Round a corner the band turns about one point, and along the bay's side it has none.
            let inner = match last {
                Some((before, i)) if before == place => i,
                _ if place == (u, v) => outer,
                _ => add(place),
            };
            if last.is_none_or(|(before, _)| before != place) {
                fill.push(inner);
            }
            last = Some((place, inner));
            pairs.push((outer, inner));
        }
        for (i, &(a, b)) in pairs.iter().enumerate() {
            let (c, d) = pairs[(i + 1) % pairs.len()];
            for t in [[b, a, c], [b, c, d]] {
                if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
                    mesh.indices.extend(t);
                }
            }
        }
        // All that is inside of it is flat.
        let contour: Vec<Vec2> = fill
            .iter()
            .map(|&i| Vec2::from(mesh.vertices[i as usize].uv))
            .collect();
        for t in triangulate_polygon(&contour, &[]) {
            mesh.indices.extend(t.map(|k| fill[k as usize]));
        }
        fix_winding(&mut mesh);
        mesh
    }

    /// Adds it: its face, and its edge wherever it ends in the open.
    fn lay(&self, batch: &mut Batch) {
        let start = (self.along.0, self.up.1);
        batch.add(&towards(self.face(), self.side.out()), Mat4::IDENTITY);
        for (k, way) in [(0, -1.0_f32), (1, 1.0), (2, -1.0), (3, 1.0)] {
            if self.short[k] <= 0.0 {
                continue;
            }
            let rim = |t: f32, d: f32| {
                let (u, v) = match k {
                    0 => (0.0, t),
                    1 => (1.0, t),
                    2 => (t, 1.0),
                    _ => (t, 0.0),
                };
                let (s, y) = self.place(u, v);
                let off = (THICK * 0.55 + 0.001) * (1.0 - d);
                (
                    self.side.at(s, y, off),
                    [s - start.0 + d * 0.01, start.1 - y],
                )
            };
            let out = if k < 2 {
                self.side.at(1.0, 0.0, 0.0) - self.side.at(0.0, 0.0, 0.0)
            } else {
                Vec3::Y
            };
            let long = if k < 2 {
                self.up.1 - self.up.0
            } else {
                self.along.1 - self.along.0
            };
            let count = steps(long, self.short[k]);
            batch.add(&towards(sheet(count, 1, rim), out * way), Mat4::IDENTITY);
        }
    }
}

const fn coat(side: Side, along: (f32, f32), up: (f32, f32), short: [f32; 4], seed: f32) -> Coat {
    Coat {
        side,
        along,
        up,
        short,
        seed,
    }
}

/// Between the tie beams, and from the floor to the first of them.
const MIDDLE: (f32, f32) = (3.40, 6.36);
const LOW: (f32, f32) = (0.0, 3.16);
/// Over the second.
const HIGH: f32 = 6.60;

/// The first coat, scratched crosswise for the next one to hold.
const SCRATCH: [Coat; 7] = [
    coat(Side::Back, (1.1, 5.7), MIDDLE, [1.5, 0.0, 0.0, 1.3], 3.1),
    coat(Side::Back, (11.1, 14.95), MIDDLE, [0.0, 1.9, 0.0, 0.7], 4.0),
    coat(Side::Right, (0.45, 3.8), LOW, [0.5, 0.0, 0.12, 0.5], 5.0),
    coat(
        Side::Right,
        (-3.8, -0.2),
        (HIGH, 9.2),
        [0.0, 0.0, 0.0, 1.5],
        6.0,
    ),
    coat(Side::Right, (8.2, 11.95), MIDDLE, [1.0, 0.0, 0.0, 0.9], 7.0),
    coat(Side::Front, (1.1, 5.7), MIDDLE, [0.0, 0.9, 0.0, 0.8], 8.6),
    coat(Side::Left, (4.2, 7.8), MIDDLE, [0.0, 1.4, 0.0, 0.9], 9.0),
];

/// The smooth coat. Each bay of it is of one day, and no two days look alike.
const SKIM: [Coat; 4] = [
    coat(Side::Back, (6.1, 10.7), MIDDLE, [0.0, 0.0, 0.0, 0.10], 1.5),
    coat(Side::Left, (-3.8, -0.2), MIDDLE, [0.0, 0.0, 0.0, 0.0], 2.5),
    coat(Side::Left, (0.2, 3.8), MIDDLE, [0.0, 0.0, 0.0, 0.25], 3.5),
    coat(
        Side::Right,
        (0.2, 3.8),
        (HIGH, 9.2),
        [0.0, 0.5, 0.0, 1.2],
        5.7,
    ),
];

/// Painted white, with a roller.
const PRIMED: [Coat; 2] = [
    coat(Side::Right, (-3.8, -0.2), MIDDLE, [0.0, 0.0, 0.0, 0.0], 5.5),
    coat(Side::Right, (0.2, 3.8), MIDDLE, [0.0, 0.0, 0.0, 0.0], 6.5),
];

/// The parts of `side` that are covered, as from, to along it and from, to up it: no water shows on
/// them.
pub fn covered(side: Side) -> impl Iterator<Item = [f32; 4]> {
    let coats = (SCRATCH.iter().chain(&SKIM).chain(&PRIMED))
        .filter(move |coat| coat.side == side)
        .map(|coat| [coat.along.0, coat.along.1, coat.up.0, coat.up.1]);
    let more = match side {
        Side::Right => vec![[-12.0, -3.9, 3.3, 9.6]],
        Side::Back => {
            let planks = planks::BAYS.map(|(a, b)| [a, b, 0.0, planks::TOP]);
            planks.into_iter().chain([works::OPENING]).collect()
        }
        _ => Vec::new(),
    };
    coats.chain(more)
}

/// Adds what lies flat on a wall. Its light is baked like that of the wall; it throws no shadow
/// that anybody could see.
fn flat(set: &mut Set<'_, '_>, batch: Batch, look: StandardMaterial, name: &str) {
    batch.spawn(&mut set.scene, look, name, false);
}

/// Puts all of it up.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let grain = super::PLASTER;
    let scratch = set
        .ctx
        .material_with(&mut set.scene, "keyed", 1.7, grain)?
        .with_normal_scale(0.75)
        .with_rim(0.0);
    let skim = set
        .ctx
        // One picture is as wide as the widest bay, so that nothing in it is seen twice there.
        .material_with(&mut set.scene, "skim", 4.8, grain)?
        .with_normal_scale(0.22)
        .with_rim(0.0);
    let mut white = skim
        .with_color_hex(0xe9e5da)
        .with_roughness(0.82)
        .with_normal_scale(0.16);
    white.albedo_map = None;
    for (coats, look, name) in [
        (&SCRATCH[..], scratch, "wall-keyed"),
        (&SKIM[..], skim, "wall-skim"),
        (&PRIMED[..], white, "wall-primed"),
    ] {
        let mut batch = Batch::new();
        for coat in coats {
            coat.lay(&mut batch);
        }
        flat(set, batch, look, name);
    }
    boards(set)?;
    setting_out(set)
}

/// One insulation board, and how much of one the first in a row is.
const BOARD: (f32, f32) = (1.2, 0.6);

/// Boards fixed over the blocks beside and above the rockwork, row by row from the corner, as far as
/// the delivery went. `rows` says how many half boards are up in each.
fn boards(set: &mut Set<'_, '_>) -> BuildResult<()> {
    const DEEP: f32 = 0.045;
    let (mut faces, mut edges) = (Batch::new(), Batch::new());
    // `(from along the right-hand wall, up, half boards in each row)`
    let bays: [(f32, f32, &[u32]); 4] = [
        (-11.95, 3.42, &[6, 6, 6, 6]),
        (-7.8, 3.42, &[6, 5, 4, 1]),
        (-11.95, 6.62, &[6, 6, 6, 6]),
        (-7.8, 6.62, &[6, 6, 3, 2]),
    ];
    for (z, y, rows) in bays {
        for (row, halves) in rows.iter().enumerate() {
            let low = y + row as f32 * BOARD.1;
            let long = (*halves as f32 * BOARD.0 * 0.5).min(3.72);
            let high = BOARD.1.min(roof::lining(WALL_X) - 0.05 - low);
            let face = |u: f32, v: f32| {
                let (s, up) = (long * u, high * (1.0 - v));
                // The picture is four rows high, its joints at whole ones.
                let down = (3 - row % 4) as f32 * BOARD.1 + (BOARD.1 - up);
                (Side::Right.at(z + s, low + up, DEEP), [s, down])
            };
            faces.add(&towards(sheet(1, 1, face), Vec3::NEG_X), Mat4::IDENTITY);
            // What is seen of the foam: the end of the row, its top and its underside.
            let middle = Side::Right.at(z + long * 0.5, low + high * 0.5, DEEP * 0.5 - 0.001);
            edges.cuboid(Vec3::new(DEEP - 0.002, high, long), middle, Quat::IDENTITY);
        }
    }
    let foil = set
        .ctx
        .material_with(&mut set.scene, "foil", 2.4, super::PLASTER)?
        .with_normal_scale(0.35)
        .with_metallic(0.45)
        .with_rim(0.0);
    flat(set, faces, foil, "wall-foil");
    set.detail(edges, set.stuff.matt(0xcdb87c), "wall-foam");
    Ok(())
}

/// Parts of `mural.webp` in its pixels: left, top, width, height.
const CHALK: [f32; 4] = [0.0, 0.0, 1024.0, 32.0];
const STRING: [f32; 4] = [0.0, 40.0, 1024.0, 16.0];
const STROKES: [f32; 4] = [0.0, 64.0, 1024.0, 96.0];

/// What the painter has drawn on the two white bays: upright lines every half metre, the string of
/// the middle height, the edges of the three bands, and as much of them as was done on the day.
fn setting_out(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut all = Batch::new();
    let uv = |r: [f32; 4], u: f32, v: f32| [(r[0] + r[2] * u) / 1024.0, (r[1] + r[3] * v) / 512.0];
    // The right-hand wall begins at its far corner, so far round the hall.
    let round = |z: f32| 2.0 * WALL_X + WALL_Z + z;
    let mut line = |part: [f32; 4],
                    wide: f32,
                    off: f32,
                    ends: (f32, f32),
                    count: u32,
                    path: &dyn Fn(f32) -> Vec2| {
        let point = |u: f32, v: f32| {
            let p = path(u);
            let way = (path((u + 0.01).min(1.0)) - path((u - 0.01).max(0.0))).normalize_or(Vec2::X);
            let q = p + Vec2::new(-way.y, way.x) * (0.5 - v) * wide;
            let t = ends.0 + (ends.1 - ends.0) * u;
            (Side::Right.at(q.x, q.y, off), uv(part, t, v))
        };
        all.add(
            &towards(sheet(count, 1, point), Vec3::NEG_X),
            Mat4::IDENTITY,
        );
    };
    let mut rng = Rng::new(88);
    for (a, b) in [(-3.8_f32, -0.2_f32), (0.2, 3.8)] {
        let chalk = THICK + 0.0030;
        for k in 0..8 {
            let z = a + 0.05 + (b - a - 0.1) * k as f32 / 7.0;
            let t = rng.range(0.0, 0.2);
            line(CHALK, 0.024, chalk, (t, t + 0.75), 1, &|u| {
                Vec2::new(z, MIDDLE.0 + 0.05 + (MIDDLE.1 - MIDDLE.0 - 0.1) * u)
            });
        }
        // The edges of the bands as they were to be.
        for k in 0..4 {
            let t = rng.range(0.0, 0.2);
            line(CHALK, 0.030, chalk + 0.0004, (t, t + 0.8), 24, &|u| {
                let z = a + (b - a) * u;
                Vec2::new(z, wave(round(z)) + (1.5 - k as f32) * BANDS.3)
            });
        }
    }
    // The string goes over the pier between them, from nail to nail.
    line(STRING, 0.012, 0.29, (0.0, 1.0), 1, &|u| {
        Vec2::new(-3.86 + 7.72 * u, BANDS.0)
    });
    // As far as each band came, from the right, in strokes as long as an arm.
    for (band, strokes) in [(0_usize, 4_usize), (1, 2), (2, 1)] {
        for k in 0..strokes {
            let from = 3.72 - 0.94 * k as f32 - 0.10 * (k * k % 3) as f32;
            let long = 1.12 + rng.jitter(0.06);
            let rect = [
                STROKES[0],
                STROKES[1] + 96.0 * band as f32,
                STROKES[2],
                STROKES[3],
            ];
            let off = THICK + 0.0042 + 0.0005 * (strokes - k) as f32;
            line(rect, BANDS.3 - 0.030, off, (0.0, 1.0), 10, &|u| {
                let z = from - long * u;
                Vec2::new(z, wave(round(z)) + (1.0 - band as f32) * BANDS.3)
            });
        }
    }
    // Notes: the colours by their bands, the height at the string, and what it all is to be.
    for (rect, z, y, high) in [
        ([0.0, 364.0, 168.0, 64.0], -0.62_f32, 0.0_f32, 0.11_f32),
        ([172.0, 364.0, 168.0, 64.0], -0.62, 1.0, 0.11),
        ([344.0, 364.0, 132.0, 64.0], -0.62, 2.0, 0.11),
        ([480.0, 364.0, 200.0, 64.0], -3.35, 3.0, 0.11),
        ([0.0, 436.0, 760.0, 70.0], -2.1, 4.0, 0.16),
        ([772.0, 368.0, 250.0, 140.0], 2.9, 5.0, 0.42),
    ] {
        let up = match y as i32 {
            k @ 0..=2 => wave(round(z)) + (1.0 - k as f32) * BANDS.3,
            3 => BANDS.0 + 0.10,
            4 => 5.86,
            _ => 3.78,
        };
        let long = high * rect[2] / rect[3];
        line(rect, high, THICK + 0.0036, (0.0, 1.0), 1, &|u| {
            Vec2::new(z - long * 0.5 + long * u, up)
        });
    }
    let look = ground::layer(set, "mural.webp")?;
    set.trim(all, look, "mural");
    Ok(())
}

#[cfg(test)]
mod check {
    use super::*;

    /// What is on the wall today lies on the bands of 1988, and no coat leaves its bay.
    #[test]
    fn the_coats_stay_in_their_bays() {
        for coat in SCRATCH.iter().chain(&SKIM).chain(&PRIMED) {
            for i in 0..=20 {
                for j in 0..=20 {
                    let (s, y) = coat.place(i as f32 / 20.0, j as f32 / 20.0);
                    assert!(s > coat.along.0 - 1e-3 && s < coat.along.1 + 1e-3, "{s}");
                    assert!(y > coat.up.0 - 1e-3 && y < coat.up.1 + 1e-3, "{y}");
                }
            }
        }
        for k in 0..200 {
            let y = wave(k as f32 * 0.54);
            assert!(y + 1.5 * BANDS.3 < MIDDLE.1 && y - 1.5 * BANDS.3 > MIDDLE.0);
        }
    }

    /// The face of a coat fills its outline once: nothing is folded over and nothing left open.
    #[test]
    fn no_coat_is_folded() {
        for coat in SCRATCH.iter().chain(&SKIM).chain(&PRIMED) {
            let mesh = coat.face();
            let at = |i: u16| Vec2::from(mesh.vertices[i as usize].uv);
            let laid: f32 = (mesh.indices.as_chunks::<3>().0.iter())
                .map(|t| t.map(at))
                .map(|[a, b, c]| 0.5 * (b - a).perp_dot(c - a).abs())
                .sum();
            let round: Vec<Vec2> = (coat.round().iter())
                .map(|&(u, v)| Vec2::from(coat.place(u, v)))
                .collect();
            let wanted: f32 = (0..round.len())
                .map(|i| 0.5 * round[i].perp_dot(round[(i + 1) % round.len()]))
                .sum();
            let bay = (coat.side, coat.along);
            assert!(
                (laid - wanted.abs()).abs() < 2e-3,
                "{laid} {wanted} {bay:?}"
            );
            assert!(
                mesh.indices.len() < 3 * 500,
                "{} {bay:?}",
                mesh.indices.len()
            );
        }
    }
}
