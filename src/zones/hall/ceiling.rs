//! The suspended ceiling: pale blue tiles on a grid that has given way here and there, what
//! shows through the gaps, and the fluorescent battens under it.

use relic::prelude::*;

use super::fallen;
use super::geo::{Point, Sheets, brick, frames, hash, smooth, tube};
use super::paint::Paint;
use super::{BACK, HALF_X, NEAR, SLAB, mouth};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::route::MOUTHS;

/// One tile of the grid, and how many there are each way.
pub(super) const TILE: f32 = 0.6;
pub(super) const COLS: usize = 47;
pub(super) const ROWS: usize = 29;
/// The grid's first corner: the outer tiles run into the walls.
pub(super) const START: Vec2 = Vec2::new(-14.1, -9.15);
/// Height of the ceiling where it still hangs straight.
const LEVEL: f32 = 3.3;
/// Middle of the hole the tenth slide came through, and its size.
pub(super) const HOLE: Vec2 = Vec2::new(9.0, 2.85);
pub(super) const HOLE_R: f32 = 1.12;
/// Where the ceiling has taken on water: middle, reach and depth of each sag.
const SAGS: [(Vec2, f32, f32); 6] = [
    (Vec2::new(-7.4, 1.3), 1.9, 0.34),
    (Vec2::new(2.3, -0.6), 1.6, 0.27),
    (Vec2::new(-11.9, -2.6), 1.3, 0.16),
    (Vec2::new(-1.6, 5.6), 1.5, 0.16),
    (Vec2::new(5.9, -4.2), 1.3, 0.18),
    (HOLE, 2.0, 0.22),
];

/// How far the middle of a soaked tile hangs below its bars, at least and at most.
const BELLY: (f32, f32) = (0.012, 0.06);

/// Height of the ceiling over a point in plan.
pub(super) fn height(p: Vec2) -> f32 {
    let wave = 0.035 * ((p.x * 0.41 + 0.6).sin() * (p.y * 0.53 + 1.1).cos() - 1.0);
    let sag: f32 = SAGS
        .iter()
        .map(|(at, reach, deep)| deep * (-(p - *at).length_squared() / (reach * reach)).exp())
        .sum();
    LEVEL + wave - sag
}

/// How wet the ceiling is over a point in plan, `0..1`.
fn damp(p: Vec2) -> f32 {
    SAGS.iter()
        .map(|(at, reach, _)| smooth(reach * 1.25, reach * 0.2, (p - *at).length()))
        .fold(0.0, f32::max)
}

/// The middle of the tile `(column, row)` in plan.
pub(super) fn middle_of(i: usize, j: usize) -> Vec2 {
    START + (Vec2::new(i as f32, j as f32) + 0.5) * TILE
}

/// The cells of the grid beside the sign whose tiles are only just held.
pub(super) const SHAKY: [(usize, usize); 2] = [(12, 12), (10, 13)];

/// Whether the tile `(column, row)` has gone.
pub(super) fn missing(i: usize, j: usize) -> bool {
    let middle = middle_of(i, j);
    if (middle - HOLE).length() < HOLE_R {
        return true;
    }
    if SHAKY.contains(&(i, j)) {
        return true;
    }
    // Never right over the mouths, where the number plates want a plain background.
    let odds = if middle.y < -7.2 { 0.0 } else { 0.012 };
    hash(i as i32, j as i32, 88) < odds + 0.62 * damp(middle).powi(2)
}

/// The sixteen tiles of the picture, by how they have fared: column and row.
const SOUND: [(u8, u8); 7] = [(1, 0), (2, 0), (3, 0), (3, 1), (2, 2), (2, 3), (3, 3)];
const PEELED: [(u8, u8); 3] = [(0, 1), (1, 2), (0, 3)];
const STAINED: [(u8, u8); 6] = [(0, 0), (1, 1), (2, 1), (0, 2), (3, 2), (1, 3)];

/// One of the pictured tiles, and which way round it was put in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Put {
    pub tile: (u8, u8),
    pub turned: u8,
    pub over: bool,
}

impl Put {
    /// Whether it is one of those the water has marked.
    #[cfg(test)]
    pub fn stained(self) -> bool {
        STAINED.contains(&self.tile)
    }

    /// The place on the picture of the point `(s, t)` of the tile, each `0..1`.
    pub fn uv(self, s: f32, t: f32) -> Vec2 {
        let (mut s, t) = (s, t);
        if self.over {
            s = 1.0 - s;
        }
        let (s, t) = match self.turned {
            0 => (s, t),
            1 => (t, 1.0 - s),
            2 => (1.0 - s, 1.0 - t),
            _ => (1.0 - t, s),
        };
        (Vec2::new(f32::from(self.tile.0), f32::from(self.tile.1)) + Vec2::new(s, t)) * TILE
    }
}

/// What lies in every place of the grid, row by row. Only where the water comes in are there
/// stains, and none of them is there twice.
pub(super) fn laid() -> Vec<Put> {
    let mut stains = 0;
    (0..ROWS)
        .flat_map(|j| (0..COLS).map(move |i| (i, j)))
        .map(|(i, j)| {
            let (a, b) = (i as i32, j as i32);
            let wet = damp(middle_of(i, j));
            let ways = STAINED.len() * 8;
            let way = (hash(a, b, 23) * 8.0) as u8;
            let (tile, way) = if hash(a, b, 21) < 0.86 * wet.sqrt() && stains < ways {
                // Every picture before one comes back another way round.
                let k = stains;
                stains += 1;
                let which = (k * 5 + k / 6) % 6;
                (STAINED[which], ((k / 6) * 3 + which) as u8 % 8)
            } else if hash(a, b, 22) < 0.05 + 0.4 * wet {
                (PEELED[(hash(a, b, 24) * 3.0) as usize % 3], way)
            } else {
                (SOUND[(hash(a, b, 25) * 7.0) as usize % 7], way)
            };
            Put {
                tile,
                turned: way % 4,
                over: way >= 4,
            }
        })
        .collect()
}

/// The tile in the place `(column, row)`: its corners, and for one that is soaked the points
/// between as well, for it bellies out between the bars that hold it.
fn tile(i: usize, j: usize, put: Put) -> Vec<Vec<Point>> {
    let (a, b) = (i as i32, j as i32);
    let soaked = hash(a, b, 17) < 0.06 + 0.8 * damp(middle_of(i, j));
    let parts = if soaked { 2 } else { 1 };
    (0..=parts)
        .map(|r| {
            (0..=parts)
                .map(|c| {
                    let part = |k: usize| k as f32 / parts as f32;
                    let (s, t) = (part(c), part(r));
                    let p = START + Vec2::new(i as f32 + s, j as f32 + t) * TILE;
                    let belly = if soaked && c == 1 && r == 1 {
                        BELLY.0 + (BELLY.1 - BELLY.0) * hash(a, b, 18)
                    } else {
                        0.0
                    };
                    (Vec3::new(p.x, height(p) - belly, p.y), put.uv(s, t))
                })
                .collect()
        })
        .collect()
}

/// The tiles that are left, the tiles that have gone (put back when the hall is new), and the
/// bars of the grid.
fn grid(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let (mut left, mut gone) = (Sheets::new(), Sheets::new());
    for (k, put) in laid().into_iter().enumerate() {
        let (i, j) = (k % COLS, k / COLS);
        if !missing(i, j) {
            left.whole(&tile(i, j, put), false);
        } else if (middle_of(i, j) - HOLE).length() >= HOLE_R {
            gone.whole(&tile(i, j, put), false);
        }
    }
    left.spawn(scene, paint.ceiling, "hall-ceiling");
    let mut nodes = gone.spawn(scene, paint.ceiling, "hall-ceiling-then");

    let mut bars = Sheets::new();
    let gone = |p: Vec2| (p - HOLE).length() < HOLE_R - 0.1;
    let mut bar = |from: Vec2, step: Vec2, count: usize| {
        let side = Vec3::new(step.y, 0.0, step.x).normalize_or(Vec3::X) * 0.012;
        let down = Vec3::Y * 0.004;
        let mut a = 0;
        while a < count {
            let at = |k: usize| from + step * k as f32;
            let end = (a..count)
                .find(|k| gone(at(*k)) != gone(at(a)))
                .unwrap_or(count);
            if !gone(at(a)) && end > a {
                let line: Vec<Vec3> = (a..=end.min(count))
                    .map(|k| {
                        let p = at(k);
                        Vec3::new(p.x, height(p) - 0.006, p.y)
                    })
                    .collect();
                // The flange seen from below, and the web above it seen through the gaps.
                for (offset, lift) in [(side, Vec3::ZERO), (Vec3::ZERO, Vec3::Y * 0.034)] {
                    let edge = |s: f32| -> Vec<Point> {
                        line.iter()
                            .map(|p| {
                                let q = *p + offset * s - down + lift * (s * 0.5 + 0.5);
                                (q, Vec2::new((*p - line[0]).length(), s * 0.1))
                            })
                            .collect()
                    };
                    bars.whole(&[edge(-1.0), edge(1.0)], false);
                }
            }
            a = end.max(a + 1);
        }
    };
    for j in 0..=ROWS {
        bar(
            START + Vec2::Y * (j as f32 * TILE),
            Vec2::X * (TILE * 0.5),
            COLS * 2,
        );
    }
    for i in 0..=COLS {
        bar(
            START + Vec2::X * (i as f32 * TILE),
            Vec2::Y * (TILE * 0.5),
            ROWS * 2,
        );
    }
    nodes.extend(bars.spawn(scene, paint.enamel.with_double_sided(true), "hall-bars"));
    nodes
}

/// Pipes, a duct and hanger wires in the dark above the tiles.
fn void(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let mut pipes = Parts::new();
    let mut wires = Parts::new();
    for (z, y, r) in [
        (-6.6, 3.82, 0.055),
        (-4.2, 3.9, 0.036),
        (1.1, 3.8, 0.055),
        (2.0, 3.94, 0.03),
        (6.1, 3.85, 0.045),
    ] {
        pipes.rod(Vec3::new(-HALF_X, y, z), Vec3::new(HALF_X, y, z), r, 12);
        for k in 0..9 {
            let x = -12.6 + k as f32 * 3.15;
            pipes.ring(Vec3::new(x, y, z), Vec3::X, r + 0.004, 0.009);
            wires.rod(Vec3::new(x, y + r, z), Vec3::new(x, SLAB, z), 0.004, 6);
        }
    }
    for i in (1..COLS).step_by(3) {
        for j in (1..ROWS).step_by(3) {
            let p = START + Vec2::new(i as f32, j as f32) * TILE;
            if (p - HOLE).length() > HOLE_R {
                wires.rod(
                    Vec3::new(p.x, height(p), p.y),
                    Vec3::new(p.x, SLAB, p.y),
                    0.0016,
                    4,
                );
            }
        }
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let line = [
        Vec3::new(-HALF_X, 3.83, -0.4),
        Vec3::new(HALF_X, 3.83, -0.4),
    ];
    let mut duct = Sheets::new();
    duct.whole(
        &tube(&frames(&line, Vec3::Y), 0.24, 24, Vec2::new(1.0, 1.5)),
        true,
    );
    let mut nodes = duct.spawn(scene, paint.steel, "hall-duct");
    nodes.push(pipes.spawn(scene, paint.rust, "hall-pipes", still));
    nodes.push(wires.spawn(scene, paint.steel, "hall-wires", still));
    nodes
}

/// A fluorescent batten under the ceiling.
#[derive(Clone, Copy, Debug)]
pub(super) struct Batten {
    /// Its two tubes: one mesh, whose glow is the light's.
    pub tubes: NodeId,
    /// Middle of the tubes.
    pub at: Vec3,
    /// How it behaves now.
    pub health: Health,
}

/// How a batten has lasted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Health {
    /// Lit, with a tremble nobody notices.
    Good,
    /// Lit most of the time.
    Flickers,
    /// Out.
    Dead,
}

/// Half the length of a batten.
pub(super) const HALF_BATTEN: f32 = 0.76;

/// The middles of the battens in plan and their health: the nine over the mouths first, then
/// the middle of the hall, then the near wall's three. The windows light the left side; on the right one
/// still burns, and its neighbour thinks about it.
pub(super) fn battens() -> Vec<(Vec2, Health)> {
    let mut all: Vec<(Vec2, Health)> = (0..MOUTHS)
        .map(|i| {
            let health = match i {
                7 => Health::Good,
                6 => Health::Flickers,
                _ => Health::Dead,
            };
            (Vec2::new(mouth(i).x, -5.35), health)
        })
        .collect();
    let middle = [
        (-12.0, Health::Dead),
        (-7.5, Health::Dead),
        (-2.1, Health::Dead),
        (3.0, Health::Dead),
        (6.6, Health::Dead),
        (12.0, Health::Dead),
    ];
    all.extend(middle.map(|(x, health)| (Vec2::new(x, 1.75), health)));
    all.extend([-8.4, -3.6, 4.2].map(|x| (Vec2::new(x, 6.45), Health::Good)));
    all
}

/// The middles of those that can burn, in the same order.
pub(super) fn burning() -> impl Iterator<Item = Vec3> {
    let alive = battens().into_iter().filter(|b| b.1 != Health::Dead);
    alive.map(|(at, _)| Vec3::new(at.x, 3.2, at.y))
}

/// The battens themselves. The dead one over the middle of the hall has lost a hanger.
fn lamps(scene: &mut Scene, paint: &Paint) -> (Vec<Batten>, Vec<NodeId>) {
    let mut housing = Parts::new();
    let mut black = Parts::new();
    let mut list = Vec::new();
    for (k, (at, health)) in battens().into_iter().enumerate() {
        let end = |s: f32| {
            let p = at + Vec2::Y * (s * HALF_BATTEN);
            let lost = if k == 10 && s > 0.0 { 0.62 } else { 0.0 };
            Vec3::new(p.x, height(p) - 0.04 - lost, p.y)
        };
        let (a, b) = (end(-1.0), end(1.0));
        let middle = (a + b) * 0.5;
        let turn = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize_or(Vec3::Z));
        let put = |v: Vec3| middle + turn * v;
        let long = (b - a).length();
        let body = Vec3::new(0.075, 0.052, long);
        brick(&mut housing, body, 0.01, put(Vec3::ZERO), turn);
        let tray = Vec3::new(0.2, 0.012, long - 0.01);
        brick(&mut housing, tray, 0.004, put(Vec3::Y * 0.02), turn);
        for s in [-1.0, 1.0] {
            let wing = turn * Quat::from_rotation_z(s * 0.5);
            brick(
                &mut housing,
                Vec3::new(0.085, 0.004, long - 0.02),
                0.0015,
                put(Vec3::new(s * 0.128, -0.002, 0.0)),
                wing,
            );
            brick(
                &mut housing,
                Vec3::new(0.12, 0.05, 0.026),
                0.008,
                put(Vec3::new(0.0, -0.045, s * (long * 0.5 - 0.02))),
                turn,
            );
        }
        let mut tubes = Parts::new();
        for s in [-1.0, 1.0] {
            let (from, to) = (long * 0.5 - 0.03, long * 0.5 - 0.075);
            tubes.rod(
                turn * Vec3::new(s * 0.036, 0.0, -to),
                turn * Vec3::new(s * 0.036, 0.0, to),
                0.013,
                12,
            );
            for e in [-1.0, 1.0] {
                let cap = |z: f32| put(Vec3::new(s * 0.036, -0.05, e * z));
                black.rod(cap(from), cap(to - 0.002), 0.0134, 12);
            }
        }
        let place = Pose3::new(put(Vec3::Y * -0.05), Quat::IDENTITY);
        let node = tubes.spawn(scene, paint.lit, "hall-tube", place);
        // They are the light: in its way, and a finger from it, they would only speckle the bake.
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
        list.push(Batten {
            tubes: node,
            at: place.position,
            health,
        });
    }
    // The wire the fallen end hangs by.
    let p = Vec2::new(-7.5, 1.75 + HALF_BATTEN);
    let top = Vec3::new(p.x, height(p), p.y);
    black.bent(
        &[
            top,
            top - Vec3::new(0.05, 0.3, 0.02),
            top - Vec3::new(-0.03, 0.62, 0.03),
        ],
        0.005,
        6,
    );
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let nodes = vec![
        housing.spawn(scene, paint.enamel, "hall-battens", still),
        black.spawn(scene, paint.rubber, "hall-batten-ends", still),
    ];
    (list, nodes)
}

/// Builds the ceiling and its lamps; returns the battens and what no lightmap is spent on.
pub(super) fn build(scene: &mut Scene, paint: &Paint) -> (Vec<Batten>, Vec<NodeId>) {
    debug_assert!(NEAR < START.y + ROWS as f32 * TILE && BACK > START.y);
    let mut small = grid(scene, paint);
    small.extend(fallen::loose(scene, paint));
    small.extend(void(scene, paint));
    let (battens, nodes) = lamps(scene, paint);
    small.extend(nodes);
    small.extend(battens.iter().map(|b| b.tubes));
    (battens, small)
}
