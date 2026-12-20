//! The foot of the back wall where it holds the hill: planks of precast concrete, set on edge one
//! on the other between two piers. They came from the mould with their edges taken off, with a
//! socket at each quarter to lift them by, and with their number on them; every one sits a hair
//! further out or in than the one below. Water that stands in the hill comes out of the pipes
//! through the second row.

use relic::prelude::*;

use super::kit::{Batch, Rng, hollow, sheet};
use super::phases::Side;
use super::shell::towards;
use super::week::{Marks, cells};
use super::{CAST, Set};
use crate::zone::BuildResult;

/// From where to where along the back wall they stand: between the piers, as far as the ceiling of
/// the plant room behind them.
pub const BAYS: [(f32, f32); 2] = [(1.1, 5.7), (6.1, 10.7)];
/// How high they go, and how many of them it takes.
pub const TOP: f32 = 3.16;
const ROWS: usize = 7;
/// How far their faces stand off the blocks, and how much is taken off their edges.
const PROUD: f32 = 0.014;
const EDGE: f32 = 0.013;
/// Where in the bay the weep pipes are, and how high.
const WEEPS: [f32; 2] = [0.86, 3.74];
const WEEP: f32 = 0.655;

/// Puts them up, with what runs down them and what is written on them.
pub fn build(set: &mut Set<'_, '_>, marks: &mut Marks) -> BuildResult<()> {
    let look = set
        .ctx
        .material_with(&mut set.scene, "precast", 2.0, CAST)?
        .with_color_hex(0xc9c6be)
        .with_normal_scale(0.10)
        .with_rim(0.0);
    let mut rng = Rng::new(46);
    let (mut faces, mut pipes) = (Batch::new(), Batch::new());
    let high = TOP / ROWS as f32;
    for (bay, (from, to)) in BAYS.into_iter().enumerate() {
        for row in 0..ROWS {
            let low = row as f32 * high;
            let off = PROUD + rng.range(0.0, 0.004);
            plank(&mut faces, (from, to), (low, high), off, &mut rng);
            if row > 0 {
                marks.strip(Side::Back, (from, to), low + 0.030, cells::JOINT, 0.0190);
            }
            if row % 3 == bay {
                // Cast on a wet day: a shade darker all over.
                let ends = (from + 0.002, to - 0.002);
                let up = (low + high - 0.012, low + 0.012);
                marks.shade(Side::Back, ends, up, 0.0186);
            }
            for (k, s) in [0.25_f32, 0.75].into_iter().enumerate() {
                let at = from + (to - from) * s + rng.jitter(0.02);
                // Most of them were stopped with mortar once it stood.
                let cell = cells::SOCKET[usize::from((row * 2 + k + bay * 3) % 7 != 2)];
                marks.wall(Side::Back, (at, low + high - 0.095), 0.085, cell, 0.0192);
            }
        }
        for (k, s) in WEEPS.into_iter().enumerate() {
            let at = Side::Back.at(from + s, WEEP, 0.0);
            let along = Quat::from_rotation_arc(Vec3::Y, (Vec3::Z - Vec3::Y * 0.12).normalize());
            pipes.at(&hollow(0.030, 0.004, 0.052, 14), at, along);
            let cell = cells::WEEP[(k + bay) % 3];
            marks.hang(Side::Back, (from + s, WEEP - 0.024), 0.27, cell, 0.0196);
        }
    }
    batch(set, faces, look, "wall-planks");
    set.trim(pipes, set.stuff.plastic(0x4b4d4c), "weep-pipes");
    // One of them was let down the wrong way up.
    let row = |k: usize| (k as f32 + 0.45) * high;
    marks.wall(Side::Back, (2.0, row(4)), 0.95, cells::NUMBER, 0.0194);
    marks.wall(Side::Back, (9.75, row(5)), 0.95, cells::NUMBER, 0.0194);
    marks.over(Side::Back, (7.05, row(4)), 0.95, cells::OUTSIDE, 0.0194);
    marks.wall(Side::Back, (4.75, row(5)), 0.95, cells::OUTSIDE, 0.0194);
    Ok(())
}

fn batch(set: &mut Set<'_, '_>, faces: Batch, look: StandardMaterial, name: &str) {
    faces.spawn(&mut set.scene, look, name, false);
}

/// One plank from `a` to `b`, `low` up and `high` high: its face, and the two edges that were taken
/// off, which make the joint.
fn plank(faces: &mut Batch, (a, b): (f32, f32), (low, high): (f32, f32), off: f32, rng: &mut Rng) {
    const DEEP: f32 = 0.002;
    // Each shows a part of the picture of its own.
    let (u0, v0) = (rng.range(0.0, 2.0), rng.range(0.0, 2.0));
    // It leans by a millimetre or two over its length.
    let (lean, tip) = (rng.jitter(0.0015), rng.jitter(0.0015));
    let outline = [
        (0.0005, DEEP),
        (EDGE, off),
        (high - EDGE, off),
        (high - 0.0005, DEEP),
    ];
    for (k, pair) in outline.windows(2).enumerate() {
        let point = |u: f32, v: f32| {
            let (y, d) = (
                pair[1].0 + (pair[0].0 - pair[1].0) * v,
                pair[1].1 + (pair[0].1 - pair[1].1) * v,
            );
            let d = if d > DEEP {
                d + lean * (u - 0.5) * 2.0 + tip * (y / high - 0.5)
            } else {
                d
            };
            let s = a + (b - a) * u;
            (Side::Back.at(s, low + y, d), [u0 + s - a, v0 + high - y])
        };
        let way = match k {
            0 => Vec3::Z - Vec3::Y,
            1 => Vec3::Z,
            _ => Vec3::Z + Vec3::Y,
        };
        faces.add(&towards(sheet(1, 1, point), way), Mat4::IDENTITY);
    }
}
