//! Where one thing goes over into another: the hills of the model run off the end of the table and
//! are the boards of the floor, and the curtain at the window streams out of it and is the clouds.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::ground;
use super::scale::{TABLE_MAX, TABLE_MIN};
use super::small::{Small, woven};
use crate::zones::cinema::hash;

/// The cascade of boards at the right end of the table: from where to where along the table, and
/// how far out it reaches.
const FROM: f32 = -1.17;
const TO: f32 = 0.24;
const REACH: f32 = 1.02;

/// A point on it, `s` of the way from the floor (`0.0`) up to the table (`1.0`), at `z`.
fn swell(s: f32, z: f32) -> Vec3 {
    let k = 1.0 - s;
    // It is widest in its middle, and lies flat before it ends.
    let side = ((z - FROM) / (TO - FROM) * 2.0 - 1.0).abs();
    let reach = REACH * (1.0 - 0.24 * side.powi(3));
    let top = ground::height(TABLE_MAX.x, z);
    let y = top * s.powf(2.3) * (1.0 + 0.10 * (s * 9.4 + z * 1.7).sin() * s * k * 4.0);
    Vec3::new(TABLE_MAX.x + reach * k, y, z)
}

/// The grass of it, which thins out on its way down.
pub fn grass() -> MeshData {
    woven(26, 30, |i, j| {
        let v = f32::from(j) / 30.0;
        let z = FROM + (TO - FROM) * v;
        // Its lower hem is ragged: it ends on some boards and not on others.
        let k = f32::from(i) / 26.0;
        let hem = 0.40 + 0.16 * hash(u32::from(j) / 2, 7) + 0.10 * (v * 11.0).sin();
        let s = 1.0 - k * (1.0 - hem);
        let at = swell(s, z) - Vec3::Y * 0.02 * k * k * k;
        let size = TABLE_MAX - TABLE_MIN;
        // The picture goes on over the edge, mirrored.
        let u = 1.0 - (at.x - TABLE_MAX.x + (at.y - 0.8).abs()) / size.x;
        (at, [u, (z - TABLE_MIN.y) / size.y])
    })
}

/// The boards of it: more and longer ones the nearer they are to the floor.
pub fn boards() -> Small {
    let mut wood = Small::new();
    const ROWS: usize = 11;
    for row in 0..ROWS {
        let s0 = row as f32 / ROWS as f32 * 0.93;
        let s1 = (row as f32 + 0.96) / ROWS as f32 * 0.93;
        // High up only stubs of them stick out of the grass.
        let bare = ((s0 - 0.28) / 0.65).clamp(0.0, 1.0);
        let pieces = if bare > 0.0 { 5 } else { 2 };
        for piece in 0..pieces {
            let h = |c: u32| hash((row * 9 + piece) as u32, c);
            let share = (TO - FROM) / pieces as f32;
            let middle = FROM + share * (piece as f32 + 0.5 + 0.4 * (h(1) - 0.5) * bare);
            let half = share * 0.5 * (1.0 - bare * (0.25 + 0.55 * h(2))) - 0.002;
            if h(3) < bare * 0.45 {
                continue;
            }
            // Each is a plank bent to the swell, a little proud of the grass.
            let lift = 0.004 + 0.012 * bare * (1.0 + h(4));
            wood.add(
                &woven(1, 3, |i, j| {
                    let s = s0 + (s1 - s0) * f32::from(j) / 3.0;
                    let z = middle + half * (1.0 - 2.0 * f32::from(i));
                    let at = swell(s, z.clamp(FROM, TO)) + Vec3::new(lift, lift, 0.0);
                    let run = row as f32 * 0.2 + 0.2 * f32::from(j) / 3.0;
                    (at, [run + 0.004, z + 0.7 * h(5)])
                }),
                Mat4::IDENTITY,
            );
            let (a, b) = (swell(s0, middle), swell(s1, middle));
            let turn = Quat::from_rotation_arc(Vec3::NEG_X, (b - a).normalize_or(Vec3::NEG_X));
            let size = Vec3::new(a.distance(b), 0.018, half * 2.0);
            let at = (a + b) * 0.5 + Vec3::new(lift, lift - 0.012, 0.0);
            wood.cuboid(size, at, turn);
        }
    }
    wood
}

/// Trees that stand on it, the last of them between the boards of the floor.
pub fn trees() -> Vec<Mat4> {
    [
        (0.90, -0.95, 0.070),
        (0.84, -0.62, 0.058),
        (0.90, -0.20, 0.050),
        (0.78, 0.05, 0.066),
        (0.66, -0.80, 0.075),
        (0.58, -0.42, 0.085),
        (0.44, -0.98, 0.095),
        (0.30, -0.30, 0.110),
        (0.14, -0.72, 0.130),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (s, z, high))| {
        let turn = Quat::from_rotation_y(k as f32 * 2.4);
        Mat4::from_scale_rotation_translation(Vec3::splat(high), turn, swell(s, z))
    })
    .collect()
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
    const ACROSS: u16 = 96;
    const ALONG: u16 = 92;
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
        // Folds first; far out they swell into heaps.
        let far = ((t - 0.55) / 0.40).clamp(0.0, 1.0);
        let folds = (u * TAU * 11.0 + (t * 9.0).sin() * 0.8).sin() * (1.0 - far);
        let mut heaps = 0.0;
        for (waves, share) in [(2.6, 0.60), (5.7, 0.30), (12.3, 0.14)] {
            let (a, b) = (u * waves, t * waves * 1.35);
            // Round tops with sharp valleys between them.
            heaps += share * billow(a + waves, b);
        }
        let depth = (0.040 + 0.02 * t) * w * folds + 0.50 * w * far * heaps;
        // The end of it rounds off into nothing.
        let round = 1.0 - (((t - 0.9) / 0.1).clamp(0.0, 1.0)).powi(2);
        let spread = (u - 0.5) * w * (0.35 + 0.65 * round) * (1.0 + 0.2 * far * heaps);
        (at + side * spread + out * depth, [u * 1.4, t * 5.0])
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
        for z in [FROM, -0.4, TO] {
            assert!(swell(0.0, z).y.abs() < 1e-4);
            let top = swell(1.0, z);
            assert!((top - Vec3::new(TABLE_MAX.x, top.y, z)).length() < 1e-4);
            assert!((top.y - ground::height(TABLE_MAX.x, z)).abs() < 1e-3);
        }
        assert!(grass().vertices.iter().all(|v| v.pos[1] > -0.02));
    }
}
