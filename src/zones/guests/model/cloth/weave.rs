//! What cloth is seen to be from an arm's length: the ribs of a twill, the stitches of a jersey, and
//! the crumples of a thin nylon that has been in a bag all summer. Each is one small tile, packed as
//! the engine wants a detail map.

use std::f32::consts::TAU;

use relic::core::DETAIL_NEUTRAL;
use relic::core::math::hash;
use relic::prelude::*;

/// Packs a tile of `side` texels: `at(u, v)` is how high the cloth is there and how light, about
/// `0.0`; `steep` is how far it leans for its height.
fn tile(side: u32, steep: f32, at: impl Fn(f32, f32) -> (f32, f32)) -> Texture2D {
    let n = side as usize;
    let cells: Vec<(f32, f32)> = (0..n * n)
        .map(|k| {
            let (i, j) = ((k % n) as f32 + 0.5, (k / n) as f32 + 0.5);
            at(i / n as f32, j / n as f32)
        })
        .collect();
    let mean = cells.iter().map(|cell| cell.1).sum::<f32>() / cells.len() as f32;
    let high = |i: usize, j: usize| cells[(j % n) * n + i % n].0;
    let mut rgba = Vec::with_capacity(n * n * 4);
    for j in 0..n {
        for i in 0..n {
            let light = f32::from(DETAIL_NEUTRAL) + 127.0 * (cells[j * n + i].1 - mean);
            let dx = high(i + 1, j) - high(i + n - 1, j);
            let dy = high(i, j + 1) - high(i, j + n - 1);
            let lean = Vec3::new(-dx * steep, -dy * steep, 1.0).normalize_or(Vec3::Z);
            let code = |k: f32| (f32::from(DETAIL_NEUTRAL) + k * 127.0).round() as u8;
            rgba.extend([
                light.clamp(0.0, 255.0) as u8,
                code(lean.x),
                code(lean.y),
                255,
            ]);
        }
    }
    Texture2D::from_linear_rgba8(side, side, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(8)
}

/// Ribs that run up to the right, eight to a tile: blue threads over white ones, no two equally
/// thick.
pub fn twill() -> Texture2D {
    tile(256, 1.5, |u, v| {
        let rib = (u + v) * 8.0;
        let ridge = (0.5 + 0.5 * (rib * TAU).sin()).powf(0.8);
        let thread = (u * 64.0) as i32;
        let slub = hash(thread, 71) - 0.5;
        // The white one shows where the blue one goes under it.
        let under = (1.0 - ridge).powi(3) * (0.5 + 0.5 * (v * 32.0 * TAU).sin());
        let fleck = hash(thread + (v * 64.0) as i32 * 64, 72) - 0.5;
        (
            ridge,
            0.20 * ridge + 0.34 * under + 0.22 * slub + 0.12 * fleck,
        )
    })
}

/// The right side of a jersey: columns of small chevrons, eight by eight.
pub fn knit() -> Texture2D {
    tile(256, 1.7, |u, v| {
        let across = (u * 8.0).fract() - 0.5;
        let leg = (-((across.abs() - 0.24) / 0.15).powi(2)).exp();
        let stitch = 0.5 + 0.5 * ((v * 8.0 - across.abs() * 1.3) * TAU).cos();
        let high = leg * (0.35 + 0.65 * stitch);
        let fleck = hash((u * 256.0) as i32 + (v * 256.0) as i32 * 256, 73) - 0.5;
        (high, 0.30 * high + 0.06 * fleck)
    })
}

/// Noise of `-1.0..=1.0` that repeats after `period` knots.
fn round(x: f32, y: f32, period: i32, salt: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let knot = |dx: i32, dy: i32| {
        let i = (x0 as i32 + dx).rem_euclid(period);
        let j = (y0 as i32 + dy).rem_euclid(period);
        hash(i + j * 1973, salt)
    };
    let soft = |k: f32| k * k * (3.0 - 2.0 * k);
    let (u, v) = (soft(x - x0), soft(y - y0));
    let low = knot(0, 0) + (knot(1, 0) - knot(0, 0)) * u;
    let high = knot(0, 1) + (knot(1, 1) - knot(0, 1)) * u;
    (low + (high - low) * v) * 2.0 - 1.0
}

/// Creases in all directions, large ones and small ones between them, and the fine squares of the
/// weave.
pub fn crumple() -> Texture2D {
    tile(512, 7.0, |u, v| {
        let mut high = 0.0;
        for (k, (close, deep)) in [(3, 1.0_f32), (7, 0.55), (15, 0.22)]
            .into_iter()
            .enumerate()
        {
            let salt = 81 + k as i32 * 7;
            let knots = close as f32;
            let bend = |s: i32| 0.55 * round(u * knots, v * knots, close, salt + s);
            let (x, y) = (u * knots + bend(1), v * knots + bend(2));
            // Facets with an edge where they meet.
            high += deep
                * (1.0 - round(x, y, close, salt).abs() * 1.6)
                    .max(0.0)
                    .powf(1.2);
        }
        let weave = (u * 128.0 * TAU).sin() * (v * 128.0 * TAU).sin();
        (0.30 * high + 0.010 * weave, 0.05 * high + 0.05 * weave)
    })
}

/// How thin cotton lies that hangs, at `(u, v)` of a tile that repeats: long folds that run down and
/// a little askew, `-1.0..=1.0`.
pub fn hangs(u: f32, v: f32) -> f32 {
    let bend = 0.5 * round(u * 3.0, v * 3.0, 3, 91);
    let long = round(u * 5.0 + v + bend, v * 2.0, 5, 92);
    let short = round(u * 9.0 + bend, v * 6.0 - u * 3.0, 9, 93);
    0.7 * long + 0.3 * short
}

/// Which way it leans there: a normal map, for a tile `size` metres wide and folds `deep` metres deep.
pub fn drape(size: f32, deep: f32) -> Texture2D {
    const SIDE: u32 = 256;
    let step = 1.0 / SIDE as f32;
    let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let (u, v) = ((i as f32 + 0.5) * step, (j as f32 + 0.5) * step);
            let k = deep / (2.0 * step * size);
            let dx = (hangs(u + step, v) - hangs(u - step, v)) * k;
            let dy = (hangs(u, v + step) - hangs(u, v - step)) * k;
            let lean = Vec3::new(-dx, -dy, 1.0).normalize_or(Vec3::Z);
            let code = |k: f32| ((k * 0.5 + 0.5) * 255.0).round() as u8;
            rgba.extend([code(lean.x), code(lean.y), code(lean.z), 255]);
        }
    }
    Texture2D::from_linear_rgba8(SIDE, SIDE, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(8)
}
