//! Water in the walls: what has come up from the floor and what has run down from the roof and from
//! under the tie beams. There is little of it and each stain is laid by itself, where water would
//! come; the bays that have been plastered or primed since have none.

use relic::prelude::*;

use super::kit::{Batch, Rng, sheet};
use super::phases::{self, Side};
use super::pipes::GAPS;
use super::shell::towards;
use super::{BACK_X, FRONT_X, MOUTH, Set, WALL_X, WALL_Z, ground, roof};
use crate::zone::BuildResult;

/// Undersides of the two tie beams, where water gathers and lets go.
const BEAMS: [f32; 2] = [3.15, 6.35];

/// The picture of them, which has somebody's tally in the third below.
pub const PICTURE: &str = "damp.webp";
/// How much of it the stains take up.
pub const STAINS: f32 = 2.0 / 3.0;

/// The stains in it: left, top, right, bottom of each.
#[derive(Clone, Copy, PartialEq)]
enum Stain {
    /// Long and narrow, down from an edge.
    Run,
    /// Three thin drips.
    Drips,
    /// Down from a point, spreading.
    Fan,
    /// Two lengths of rising damp that fade out at both ends.
    Low(bool),
}

impl Stain {
    fn cell(self) -> [f32; 4] {
        let third = 1.0 / 3.0;
        let at = |i: f32, j: f32| {
            let e = 0.004;
            [
                i * third + e,
                j * third + e,
                (i + 1.0) * third - e,
                (j + 1.0) * third - e,
            ]
        };
        let [left, top, right, bottom] = match self {
            Self::Run => at(0.0, 0.0),
            Self::Drips => at(2.0, 0.0),
            Self::Fan => at(2.0, 1.0),
            Self::Low(false) => [0.002, 0.668, 0.998, 0.832],
            Self::Low(true) => [0.002, 0.835, 0.998, 0.999],
        };
        [left, top * STAINS, right, bottom * STAINS]
    }
}

/// One wall, from left to right as one sees it.
struct Wall {
    from: Vec3,
    along: Vec3,
    out: Vec3,
    long: f32,
    /// What must stay clean: from, to along it and up it.
    keep: Vec<[f32; 4]>,
    /// No corner of a stain may lie in here: round each gap of the run everything has to look the
    /// same, and a corner there would not.
    corners: Vec<[f32; 4]>,
}

impl Wall {
    fn new(from: (f32, f32), to: (f32, f32), keep: Vec<[f32; 4]>, corners: Vec<[f32; 4]>) -> Self {
        let (from, to) = (Vec3::new(from.0, 0.0, from.1), Vec3::new(to.0, 0.0, to.1));
        let along = (to - from).normalize();
        Self {
            from,
            along,
            out: along.cross(Vec3::Y),
            long: (to - from).length(),
            keep,
            corners,
        }
    }

    /// Whether a stain may be at `[left, right, bottom, top]`.
    fn free(&self, r: [f32; 4]) -> bool {
        let meets = |k: &[f32; 4]| r[0] < k[1] && r[1] > k[0] && r[2] < k[3] && r[3] > k[2];
        let corner = |k: &[f32; 4]| {
            [r[0], r[1]].iter().any(|x| (k[0]..k[1]).contains(x))
                && [r[2], r[3]].iter().any(|y| (k[2]..k[3]).contains(y))
        };
        r[0] > -0.4
            && r[1] < self.long + 0.4
            && !self.keep.iter().any(meets)
            && !self.corners.iter().any(corner)
    }

    /// The height of the roof boards over the wall at `s` along it.
    fn top(&self, s: f32) -> f32 {
        roof::lining((self.from + self.along * s).x)
    }
}

/// Lays stains on one wall, each a hair in front of the one before.
struct Layer<'a> {
    wall: &'a Wall,
    batch: &'a mut Batch,
    count: u32,
    last: Vec<(f32, f32, Stain)>,
}

impl Layer<'_> {
    /// Lays `stain` with its middle at `s` and its top at `top`, if there is room.
    fn lay(&mut self, stain: Stain, s: f32, top: f32, size: Vec2, flip: (bool, bool)) -> bool {
        let r = [s - size.x * 0.5, s + size.x * 0.5, top - size.y, top];
        let low = matches!(stain, Stain::Low(_));
        // Nothing next to its like, unless it belongs in a row.
        let twin = !low
            && self.last.iter().any(|(x, y, other)| {
                *other == stain && (x - s).abs() < 5.5 && (y - top).abs() < 3.4
            });
        if twin || !self.wall.free(r) {
            return false;
        }
        self.last.push((s, top, stain));
        self.count += 1;
        let off = 0.006 + 0.0007 * (self.count % 12) as f32;
        let cell = stain.cell();
        let wall = self.wall;
        let long = wall.long;
        let point = |u: f32, v: f32| {
            // What would run over the corner of the room ends there.
            let x = (r[0] + (r[1] - r[0]) * u).clamp(0.0, long);
            let u = (x - r[0]) / (r[1] - r[0]);
            let (a, b) = (
                if flip.0 { 1.0 - u } else { u },
                if flip.1 { 1.0 - v } else { v },
            );
            (
                (wall.from + wall.along * x + wall.out * off).with_y(r[3] + (r[2] - r[3]) * v),
                [
                    cell[0] + (cell[2] - cell[0]) * a,
                    cell[1] + (cell[3] - cell[1]) * b,
                ],
            )
        };
        self.batch
            .add(&towards(sheet(1, 1, point), wall.out), Mat4::IDENTITY);
        true
    }
}

/// Lays all of them.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mouth = |s: f32| [s - 1.15, s + 1.15, MOUTH - 1.2, MOUTH + 1.25];
    let gaps = GAPS
        .iter()
        .map(|x| [x + WALL_X - 0.75, x + WALL_X + 0.75, 0.6, 2.05])
        .collect();
    let walls = [
        Wall::new(
            (-WALL_X, -WALL_Z),
            (WALL_X, -WALL_Z),
            [mouth(WALL_X + BACK_X)]
                .into_iter()
                .chain(
                    phases::covered(Side::Back).map(|r| [r[0] + WALL_X, r[1] + WALL_X, r[2], r[3]]),
                )
                .collect(),
            gaps,
        ),
        // The pool somebody built is in this one.
        Wall::new(
            (WALL_X, -WALL_Z),
            (WALL_X, WALL_Z),
            [[WALL_Z + 3.9, WALL_Z + 7.9, 3.4, 6.5]]
                .into_iter()
                .chain(
                    phases::covered(Side::Right)
                        .map(|r| [r[0] + WALL_Z, r[1] + WALL_Z, r[2], r[3]]),
                )
                .collect(),
            Vec::new(),
        ),
        Wall::new(
            (WALL_X, WALL_Z),
            (-WALL_X, WALL_Z),
            [mouth(WALL_X - FRONT_X)]
                .into_iter()
                .chain(
                    phases::covered(Side::Front)
                        .map(|r| [WALL_X - r[1], WALL_X - r[0], r[2], r[3]]),
                )
                .collect(),
            Vec::new(),
        ),
        Wall::new(
            (-WALL_X, WALL_Z),
            (-WALL_X, -WALL_Z),
            phases::covered(Side::Left)
                .map(|r| [WALL_Z - r[1], WALL_Z - r[0], r[2], r[3]])
                .collect(),
            Vec::new(),
        ),
    ];
    let mut batch = Batch::new();
    let mut rng = Rng::new(2024);
    for wall in &walls {
        one(wall, &mut batch, &mut rng);
    }
    let look = ground::layer(set, PICTURE)?;
    set.trim(batch, look, "damp");
    Ok(())
}

fn one(wall: &Wall, batch: &mut Batch, rng: &mut Rng) {
    let mut layer = Layer {
        wall,
        batch,
        count: 0,
        last: Vec::new(),
    };
    // Up from the floor, in lengths that run into each other, with dry places between.
    let mut s = rng.range(0.2, 1.2);
    while s < wall.long {
        let wide = rng.range(3.0, 6.4);
        let high = rng.range(0.55, 1.35);
        let flip = (rng.unit() < 0.5, false);
        let kind = Stain::Low(rng.unit() < 0.5);
        // Round what has to stay clean: try again with a narrower one, then go on.
        let mut laid = false;
        for k in 0..5 {
            let wide = wide * (1.0 - 0.17 * k as f32);
            laid = layer.lay(kind, s + wide * 0.5, high, Vec2::new(wide, high), flip);
            if laid {
                s += wide * rng.range(0.66, 0.92);
                break;
            }
        }
        if !laid {
            s += 0.55;
        } else if rng.unit() < 0.22 {
            s += rng.range(0.8, 2.2);
        }
    }
    // In under the roof, and less of it: upside down, from where the gutter runs over.
    let mut s = rng.range(0.5, 3.5);
    while s < wall.long {
        let wide = rng.range(2.4, 5.0);
        let high = rng.range(0.5, 1.1);
        let top = wall.top(s + wide * 0.5) + 0.12;
        let kind = Stain::Low(rng.unit() < 0.5);
        let flip = (rng.unit() < 0.5, true);
        layer.lay(kind, s + wide * 0.5, top, Vec2::new(wide, high), flip);
        s += wide * rng.range(0.9, 1.9);
    }
    // Down from the edges water gathers at.
    let edges = [None, Some(BEAMS[1]), Some(BEAMS[0])];
    for (edge, count) in edges.into_iter().zip([4, 4, 3]) {
        let mut laid = 0;
        for _ in 0..70 {
            if laid == count {
                break;
            }
            let s = rng.range(0.3, wall.long - 0.3);
            let top = edge.unwrap_or_else(|| wall.top(s) - 0.02);
            let (kind, size) = match (rng.unit() * 5.0) as i32 {
                0 | 1 => (
                    Stain::Run,
                    Vec2::new(rng.range(0.9, 1.7), rng.range(1.2, 2.9)),
                ),
                2 | 3 => (
                    Stain::Drips,
                    Vec2::new(rng.range(0.6, 1.2), rng.range(0.7, 1.7)),
                ),
                _ => (Stain::Fan, Vec2::splat(rng.range(0.8, 1.5))),
            };
            let flip = (rng.unit() < 0.5, false);
            laid += i32::from(layer.lay(kind, s, top, size, flip));
        }
    }
}
