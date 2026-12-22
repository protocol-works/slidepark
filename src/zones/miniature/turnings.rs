//! Where one thing goes over into another: the hills of the model run off the end of the table and
//! are the boards of the floor, and the curtain at the window streams out of it and is the clouds.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::ground;
use super::scale::{TABLE_MAX, TABLE_MIN};
use super::small::{Small, woven};
use crate::zones::cinema::hash;

/// The wave the floor makes at the right end of the table: where along the table it is as high as
/// the model, how far it takes to die down on either side, and where it leaves the floor.
const CREST: (f32, f32) = (-1.10, -0.35);
const DIES: f32 = 0.72;
const START: f32 = 2.6;
/// How far below the boards it runs out, so that it ends in a clean line.
const SUNK: f32 = 0.014;
/// The boards in it.
const BOARDS: usize = 7;
const BOARD: f32 = 0.2;

/// How much of the wave there is at `z`, `0.0..=1.0`.
pub fn crest(z: f32) -> f32 {
    let off = (CREST.0 - z).max(z - CREST.1).max(0.0) / DIES;
    let k = (1.0 - off).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A point on it, `s` of the way from the floor (`0.0`) up to the table (`1.0`), at `z`.
fn swell(s: f32, z: f32) -> Vec3 {
    let top = ground::height(TABLE_MAX.x, z.clamp(TABLE_MIN.y, TABLE_MAX.y)) + SUNK;
    let y = top * s.powf(2.4) * crest(z) - SUNK;
    Vec3::new(START + (TABLE_MAX.x - START) * s, y, z)
}

/// Where the joints between its boards are, from the floor up: every board is as wide as those of
/// the floor, measured along the wave.
fn joints() -> [f32; BOARDS + 1] {
    const FINE: usize = 200;
    let z = (CREST.0 + CREST.1) * 0.5;
    let at = |i: usize| swell(i as f32 / FINE as f32, z);
    let mut far = [0.0; FINE + 1];
    for i in 1..=FINE {
        far[i] = far[i - 1] + at(i).distance(at(i - 1));
    }
    std::array::from_fn(|k| {
        let want = far[FINE] * k as f32 / BOARDS as f32;
        far.partition_point(|x| *x < want) as f32 / FINE as f32
    })
}

/// The boards of it, bent along their length as the floor rises to the table.
pub fn boards() -> MeshData {
    const ALONG: u16 = 34;
    let (from, to) = (CREST.0 - DIES, CREST.1 + DIES);
    let mut wood = Small::new();
    let joints = joints();
    for (k, pair) in joints.windows(2).enumerate() {
        // Each laps a little over the one below it, more so where it is steep.
        let proud = 0.004 + 0.010 * (k as f32 / BOARDS as f32);
        let edge = |s: f32, z: f32, lift: f32| {
            let slope = swell((s + 0.01).min(1.0), z) - swell((s - 0.01).max(0.0), z);
            let out = Vec3::new(-slope.y, slope.x, 0.0).normalize_or(Vec3::NEG_Y) * -1.0;
            swell(s, z) + out * lift * crest(z)
        };
        let along = |j: u16| from + (to - from) * f32::from(j) / f32::from(ALONG);
        let across = START - BOARD * k as f32;
        let mut face = |a: (f32, f32), b: (f32, f32), u: (f32, f32)| {
            let mesh = woven(1, ALONG, |i, j| {
                let (z, near) = (along(j), i == 0);
                let ((s, lift), u) = if near { (a, u.0) } else { (b, u.1) };
                (edge(s, z, lift), [u, z + 0.37 * k as f32])
            });
            wood.add(&mesh, Mat4::IDENTITY);
        };
        let gap = 0.004;
        face(
            (pair[0] + gap, proud),
            (pair[1] - gap, 0.0),
            (across - 0.004, across - BOARD + 0.004),
        );
        face(
            (pair[0] + gap, -0.02),
            (pair[0] + gap, proud),
            (across - 0.03, across - 0.05),
        );
    }
    wood.mesh()
}

/// How far down the wave its grass comes at `z`: in tongues, along some boards and not others.
fn hem(z: f32) -> f32 {
    let wave = 0.5 + 0.5 * (z * 7.3 + 1.1 * (z * 17.0).sin()).sin();
    0.88 - 0.30 * wave - 0.03 * (z * 43.0).sin() - 0.012 * (z * 131.0).sin()
}

/// The grass of it, which thins out on its way down.
pub fn grass() -> MeshData {
    const ALONG: u16 = 220;
    let (from, to) = (CREST.0 - DIES * 0.75, CREST.1 + DIES * 0.75);
    let from = from.max(TABLE_MIN.y);
    woven(14, ALONG, |i, j| {
        // Towards the window, so that it faces up.
        let z = to - (to - from) * f32::from(j) / f32::from(ALONG);
        let k = f32::from(i) / 14.0;
        let s = 1.0 - k * (1.0 - hem(z));
        // It is a thin turf: at its lower edge it dips into the boards.
        let thick = 0.022 * (1.0 - k.powi(6)) - 0.012 * k.powi(6);
        let at = swell(s, z) + Vec3::new(thick * s, thick * (1.0 - 0.6 * s), 0.0);
        let size = TABLE_MAX - TABLE_MIN;
        // The grass of the edge of the table, drawn out over it.
        let u = 0.997 - 0.11 * k;
        (at, [u, (z - TABLE_MIN.y) / size.y])
    })
}

/// Trees that stand on it, and tufts along the hem of the grass, the last of them between the
/// boards of the floor.
pub fn trees() -> Vec<Mat4> {
    let place = |k: usize, s: f32, z: f32, high: f32| {
        let turn = Quat::from_rotation_y(k as f32 * 2.4);
        Mat4::from_scale_rotation_translation(Vec3::splat(high), turn, swell(s, z))
    };
    let mut all: Vec<Mat4> = [
        (0.95, -1.05, 0.075),
        (0.92, -0.55, 0.062),
        (0.88, -0.86, 0.070),
        (0.82, -0.34, 0.082),
        (0.76, -1.12, 0.092),
        (0.70, -0.66, 0.100),
        (0.55, -0.98, 0.115),
        (0.42, -0.42, 0.130),
        (0.20, -0.80, 0.150),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (s, z, high))| place(k, s, z, high))
    .collect();
    for k in 0..64 {
        let z = CREST.0 - 0.12 + 1.15 * k as f32 / 63.0 + 0.03 * hash(k, 3);
        let high = 0.014 + 0.024 * hash(k, 5);
        let down = Mat4::from_translation(Vec3::NEG_Y * high * 0.35);
        all.push(down * place(k as usize, hem(z) + 0.03 * hash(k, 9), z, high));
    }
    all
}

/// The way of the curtain: over the rail, down, out by the lowest pane, and up into the sky; each
/// with how wide it is there.
const WAY: [(Vec3, f32); 8] = [
    (Vec3::new(-2.42, 2.36, -2.50), 0.98),
    (Vec3::new(-2.41, 1.98, -2.49), 0.96),
    (Vec3::new(-2.40, 1.55, -2.52), 0.90),
    (Vec3::new(-2.46, 1.38, -3.10), 1.05),
    (Vec3::new(-3.20, 2.60, -5.80), 2.6),
    (Vec3::new(-7.0, 9.0, -15.0), 8.0),
    (Vec3::new(-13.0, 21.0, -34.0), 22.0),
    (Vec3::new(-14.0, 34.0, -62.0), 52.0),
];

/// The curtain that is the clouds.
pub fn curtain() -> MeshData {
    const ACROSS: u16 = 128;
    const ALONG: u16 = 84;
    let middle = CatmullRomCurve::new(WAY.iter().map(|(at, _)| *at).collect());
    let wide = |t: f32| {
        let k = t * (WAY.len() - 1) as f32;
        let i = (k as usize).min(WAY.len() - 2);
        let f = k - i as f32;
        let f = f * f * (3.0 - 2.0 * f);
        WAY[i].1 + (WAY[i + 1].1 - WAY[i].1) * f
    };
    woven(ACROSS, ALONG, |i, j| {
        let u = f32::from(i) / f32::from(ACROSS);
        let t = f32::from(j) / f32::from(ALONG);
        let at = middle.point(t);
        let ahead = (middle.point((t + 0.01).min(1.0)) - middle.point((t - 0.01).max(0.0)))
            .normalize_or(Vec3::NEG_Y);
        let side = Vec3::X;
        let out = side.cross(ahead).normalize_or(Vec3::Z);
        let w = wide(t);
        // Folds first, no two alike; far out they swell into heaps.
        let far = ((t - 0.50) / 0.42).clamp(0.0, 1.0);
        let far = far * far * (3.0 - 2.0 * far);
        let wave = u * TAU * 8.0 + 1.3 * (u * 17.0).sin() + (t * 7.0).sin() * 0.7;
        let folds = (wave.sin() + 0.35 * (wave * 0.5 + 1.0).sin()) * (1.0 - far);
        let mut heaps = 0.0;
        for (waves, share) in [(2.6, 0.60), (5.7, 0.30), (12.3, 0.14)] {
            let (a, b) = (u * waves, t * waves * 1.35);
            // Round tops with sharp valleys between them.
            heaps += share * billow(a + waves, b);
        }
        let depth = (0.024 + 0.012 * t) * w * folds + 0.50 * w * far * heaps;
        // The end of it rounds off into nothing.
        let round = 1.0 - (((t - 0.9) / 0.1).clamp(0.0, 1.0)).powi(2);
        let spread = (u - 0.5) * w * (0.35 + 0.65 * round) * (1.0 + 0.2 * far * heaps);
        (at + side * spread + out * depth, [u, t])
    })
}

/// Heaps like those of a cloud, `0.0..=1.0`.
fn billow(x: f32, y: f32) -> f32 {
    let mut near = 9.0_f32;
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (kx, ky) = (cx + dx, cy + dy);
            let seed = (kx * 37 + 500) as u32;
            let at = Vec2::new(
                kx as f32 + hash(seed, (ky + 90) as u32),
                ky as f32 + hash(seed + 7, (ky + 190) as u32),
            );
            near = near.min(at.distance(Vec2::new(x, y)));
        }
    }
    (1.0 - near * near).max(0.0).sqrt()
}

/// The rail it hangs from, with its rings.
pub fn rail() -> Small {
    let mut rail = Small::new();
    let y = WAY[0].0.y + 0.02;
    let z = WAY[0].0.z;
    rail.rod(Vec3::new(-3.12, y, z), Vec3::new(-1.70, y, z), 0.012, 10);
    for end in [-3.12, -1.70] {
        rail.egg(Vec3::splat(0.026), Vec3::new(end, y, z), Quat::IDENTITY);
        let x = end + if end < -2.0 { 0.06 } else { -0.06 };
        rail.rod(Vec3::new(x, y, z), Vec3::new(x, y, z - 0.2), 0.008, 6);
    }
    for k in 0..12 {
        let x = -2.88 + k as f32 / 11.0 * 0.94;
        rail.ring(Vec3::new(x, y - 0.006, z), Vec3::X, 0.02, 0.0025);
    }
    rail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_swell_starts_on_the_floor_and_ends_on_the_table() {
        for z in [CREST.0, -0.7, CREST.1] {
            assert!(swell(0.0, z).y.abs() < 0.02);
            let top = swell(1.0, z);
            assert!((top.y - ground::height(TABLE_MAX.x, z)).abs() < 1e-3);
        }
        for z in [CREST.0 - DIES, CREST.1 + DIES] {
            assert!(swell(1.0, z).y < 0.0);
        }
        assert!(grass().vertices.iter().all(|v| v.pos[1] > -0.05));
    }
}
