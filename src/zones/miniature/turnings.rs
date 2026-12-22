//! Where one thing goes over into another: the hills of the model run off the end of the table and
//! are the boards of the floor, and the curtain at the window streams out of it and is the clouds.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::ground;
use super::scale::{TABLE_MAX, TABLE_MIN};
use super::small::{Small, Swatch, paint, woven};
use crate::interact::kit::Parts;
use crate::zones::cinema::hash;

/// The wave the floor makes at the right end of the table: where along the table it is as high as
/// the model, how far it takes to die down on either side, and where it leaves the floor.
const CREST: (f32, f32) = (-1.10, -0.35);
const DIES: f32 = 0.72;
const START: f32 = 2.6;
/// How far below the boards it runs out, so that it ends in a clean line.
const SUNK: f32 = 0.014;
/// The boards in it, how thick they are, and how far apart the uppermost lie.
const BOARDS: usize = 7;
const THICK: f32 = 0.024;
const GAPE: f32 = 0.030;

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

/// Board `k` at `z`: its middle, which way its width goes, which way its face looks, and half its
/// width. The higher it lies, the more it has come away from its neighbours.
fn plank(joints: &[f32; BOARDS + 1], k: usize, z: f32) -> (Vec3, Vec3, Vec3, f32) {
    let (low, high) = (swell(joints[k], z), swell(joints[k + 1], z));
    let wide = low.distance(high);
    let way = (high - low).normalize_or(Vec3::NEG_X);
    // Each has its own mind about where it lies.
    let free = f32::from(u8::from(k > 0));
    // The lowest is still one of the floor, and lies flush with it.
    let own = (hash(k as u32, 21) - 0.5) * crest(z) * free;
    let way = (Quat::from_rotation_z(own * 0.09) * way).normalize_or(way);
    let face = way.cross(Vec3::Z).normalize_or(Vec3::Y);
    let face = if face.y < 0.0 { -face } else { face };
    let up = k as f32 / (BOARDS - 1) as f32;
    let gap = 0.004 + GAPE * up * crest(z);
    let lift = (0.006 + 0.012 * hash(k as u32, 23)) * crest(z) * free;
    (
        (low + high) * 0.5 + face * lift,
        way,
        face,
        (wide - gap) * 0.5,
    )
}

/// The boards of it: whole planks, that bend along their length as the floor rises to the table.
pub fn boards() -> MeshData {
    const ALONG: u16 = 44;
    let (from, to) = (CREST.0 - DIES, CREST.1 + DIES);
    let mut wood = Small::new();
    let joints = joints();
    for k in 0..BOARDS {
        let tint = START - 0.2 * k as f32;
        // Round it: down the far edge, over the face, down the near edge, and back beneath.
        let round = [
            (-1.0, -1.0, 0.030),
            (-1.0, -0.12, 0.012),
            (-0.97, 0.0, 0.006),
            (0.97, 0.0, 0.194),
            (1.0, -0.12, 0.200),
            (1.0, -1.0, 0.218),
            (-1.0, -1.0, 0.418),
        ];
        // Every face has its own knots, so that its edges stay sharp.
        for pair in round.windows(2) {
            let mesh = woven(1, ALONG, |i, j| {
                let z = from + (to - from) * f32::from(j) / f32::from(ALONG);
                let (at, way, face, half) = plank(&joints, k, z);
                let (side, deep, u) = pair[usize::from(1 - i)];
                (
                    at + way * (half * side) + face * (THICK * deep),
                    [tint - u, z + 0.37 * k as f32],
                )
            });
            wood.add(&mesh, Mat4::IDENTITY);
        }
    }
    wood.mesh()
}

/// What is between and on the boards: the earth they lie on, nails, and the grass that comes up
/// through the gaps, thick at the table and only a blade here and there further down.
pub fn growth() -> MeshData {
    let mut all = Parts::new();
    let joints = joints();
    let (from, to) = (CREST.0 - DIES * 0.8, CREST.1 + DIES * 0.8);
    let (low, high) = (joints[1], 1.0);
    let earth = woven(6, 30, |i, j| {
        let z = to - (to - from) * f32::from(j) / 30.0;
        let s = high - (high - low) * f32::from(i) / 6.0;
        let at = swell(s, z);
        let sinks = 0.016 + 0.02 * (1.0 - crest(z));
        (at - Vec3::new(sinks * s, sinks, 0.0), [s, z])
    });
    all.add(&paint(earth, Swatch::Bark), Mat4::IDENTITY);
    // The ground of the model runs on over the first two: turf with a ragged end, and the path.
    let on_board = |k: usize, across: f32, z: f32, lift: f32| {
        let (at, way, face, half) = plank(&joints, k, z);
        at + way * (half * across) + face * lift
    };
    for k in [BOARDS - 1, BOARDS - 2] {
        let turf = woven(6, 64, |i, j| {
            let z = to - (to - from) * f32::from(j) / 64.0;
            let ragged = 0.5 + 0.28 * (z * 11.0 + k as f32).sin() + 0.22 * (z * 29.0).sin();
            let reach = if k == BOARDS - 1 {
                1.55 + 0.45 * ragged
            } else {
                1.25 * ragged
            };
            let u = f32::from(i) / 6.0;
            let hump = 0.004 + 0.010 * (u * std::f32::consts::PI).sin();
            let across = 1.0 - reach * u * crest(z);
            (
                on_board(k, across, z, hump * crest(z) - 0.002),
                [across * 0.1, z],
            )
        });
        all.add(&paint(turf, Swatch::Leaf), Mat4::IDENTITY);
        let path = woven(5, 8, |i, j| {
            let u = f32::from(j) / 8.0;
            let down = u + f32::from(u8::from(k < BOARDS - 1));
            let wide = 0.105 - 0.030 * down + 0.012 * (down * 13.0).sin();
            let mid = -0.62 + 0.10 * down + 0.03 * (down * 4.0).sin();
            let z = mid - (f32::from(i) / 5.0 - 0.5) * wide;
            let edge = (f32::from(i) / 5.0 - 0.5).abs() * 2.0;
            let lift = 0.013 + 0.004 * (1.0 - edge * edge);
            (on_board(k, 1.0 - 2.0 * u, z, lift), [u * 0.1, z])
        });
        all.add(&paint(path, Swatch::Skin), Mat4::IDENTITY);
    }
    let mut nails = Parts::new();
    for k in 0..BOARDS {
        for n in 0..3 {
            let z = CREST.0 - 0.42 + 0.79 * n as f32 + 0.03 * hash(k as u32, 31);
            let (at, way, face, half) = plank(&joints, k, z);
            for side in [-0.72, 0.72] {
                let at = at + way * (half * side);
                nails.rod(at - face * 0.004, at + face * 0.0008, 0.0042, 6);
            }
        }
    }
    all.add(&paint(nails.mesh(), Swatch::Iron), Mat4::IDENTITY);
    let mut blades = MeshData::new(Vec::new(), Vec::new());
    for k in 1..=BOARDS {
        let up = k as f32 / BOARDS as f32;
        let count = (12.0 + 300.0 * up * up) as u32 * if k + 1 >= BOARDS { 2 } else { 1 };
        for n in 0..count {
            let seed = k as u32 * 1000 + n;
            let z = from + (to - from) * (n as f32 + hash(seed, 1)) / count as f32;
            // It grows in patches, and nowhere where the wave has died down.
            let patch = 0.5 + 0.5 * (z * 9.0 + k as f32 * 1.9).sin() * (z * 3.7 + 0.6).cos();
            let rich = crest(z) * (0.35 + 0.65 * patch);
            if hash(seed, 2) > rich * (0.35 + 0.8 * up) {
                continue;
            }
            let (_, way, face, _) = plank(&joints, k.min(BOARDS - 1), z);
            let foot = swell(joints[k], z) + way * (0.007 * (hash(seed, 3) - 0.5)) - face * 0.018;
            let tall = (0.028 + 0.040 * hash(seed, 4)) * (0.45 + 0.55 * up);
            let lean = Vec3::new(hash(seed, 5) - 0.35, 0.0, hash(seed, 6) - 0.5) * 0.9;
            let ahead = (Vec3::Y * 0.8 + face * 0.6 + lean).normalize_or(Vec3::Y);
            let side = Quat::from_axis_angle(ahead, hash(seed, 7) * TAU)
                * ahead.any_orthonormal_vector()
                * (0.0024 + 0.0016 * hash(seed, 8));
            let normal = (face + Vec3::Y).normalize_or(Vec3::Y).to_array();
            let base = blades.vertices.len() as u16;
            let bend = foot + ahead * tall * 0.6;
            let tip = foot + ahead * tall + lean * tall * 0.35;
            for (at, uv) in [
                (foot - side, [0.0, 0.0]),
                (foot + side, [0.02, 0.0]),
                (bend - side * 0.7, [0.0, 0.5 * tall]),
                (bend + side * 0.7, [0.02, 0.5 * tall]),
                (tip, [0.01, tall]),
            ] {
                (blades.vertices).push(Vertex::new(at.to_array(), normal, uv));
            }
            let faces = [0, 1, 2, 1, 3, 2, 2, 3, 4];
            blades.indices.extend(faces.map(|i: u16| base + i));
        }
    }
    all.add(&paint(blades, Swatch::Leaf), Mat4::IDENTITY);
    all.mesh()
}

/// Trees that stand on it where it is still a hill.
pub fn trees() -> Vec<Mat4> {
    [
        (0.93, -1.05, 0.075),
        (0.94, -0.48, 0.062),
        (0.90, -0.80, 0.070),
        (0.80, -0.30, 0.080),
        (0.78, -1.00, 0.088),
        (0.63, -0.62, 0.096),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (s, z, high))| {
        let turn = Quat::from_rotation_y(k as f32 * 2.4);
        Mat4::from_scale_rotation_translation(Vec3::splat(high), turn, swell(s, z))
    })
    .collect()
}

/// The way of the curtain: over the rail, where it is drawn aside, down, out by the lowest pane, and
/// up into the sky to the left of all there is to see; each with how wide it is there.
const WAY: [(Vec3, f32); 7] = [
    (Vec3::new(-2.82, 2.36, -2.50), 0.50),
    (Vec3::new(-2.82, 1.98, -2.49), 0.48),
    (Vec3::new(-2.79, 1.56, -2.53), 0.46),
    (Vec3::new(-2.74, 1.40, -2.92), 0.46),
    (Vec3::new(-3.32, 2.60, -3.30), 0.75),
    (Vec3::new(-3.90, 5.30, -6.10), 2.30),
    (Vec3::new(-6.00, 11.0, -14.0), 6.50),
];
/// Where along it the cloth is paint, and may come apart.
const FAR: f32 = 0.60;
/// Where the paint begins, thinly, over the cloth.
const OVER: f32 = 0.48;

/// The clouds it comes apart into, on their way to the painted ones: where, how big, and which of
/// the two pictures.
const CLOUDS: [(Vec3, Vec2, u8); 6] = [
    (Vec3::new(-7.8, 14.0, -19.0), Vec2::new(11.0, 7.5), 0),
    (Vec3::new(-15.5, 17.5, -31.0), Vec2::new(17.0, 9.5), 1),
    (Vec3::new(-8.0, 22.0, -38.0), Vec2::new(24.0, 12.0), 1),
    (Vec3::new(-23.0, 27.0, -50.0), Vec2::new(32.0, 18.0), 0),
    (Vec3::new(-6.0, 34.0, -62.0), Vec2::new(44.0, 21.0), 0),
    (Vec3::new(-38.0, 38.0, -74.0), Vec2::new(52.0, 26.0), 1),
];

/// Those clouds, each turned to the window, the farthest first.
pub fn clouds() -> MeshData {
    let mut all = Parts::new();
    for (at, size, which) in CLOUDS.into_iter().rev() {
        let out = (Vec3::new(-0.8, 1.6, -1.9) - at).normalize_or(Vec3::Z);
        let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
        let up = out.cross(right);
        all.sheet(1, 1, |u, v| {
            let p = right * ((u - 0.5) * size.x) + up * ((v - 0.5) * size.y);
            (at + p, [(f32::from(which) + u) * 0.5, 1.0 - v])
        });
    }
    all.mesh()
}

/// The curtain that is the clouds: the cloth, and its far end, which is paint.
pub fn curtain() -> [MeshData; 2] {
    [
        cloth((0.0, FAR), (128, 64), |t| t * 0.5 / FAR),
        cloth((OVER, 1.0), (64, 36), |t| (t - OVER) / (1.0 - OVER)),
    ]
}

fn cloth((start, stop): (f32, f32), (across, along): (u16, u16), v: fn(f32) -> f32) -> MeshData {
    let middle = CatmullRomCurve::new(WAY.iter().map(|(at, _)| *at).collect());
    let wide = |t: f32| {
        let k = t * (WAY.len() - 1) as f32;
        let i = (k as usize).min(WAY.len() - 2);
        let f = k - i as f32;
        let f = f * f * (3.0 - 2.0 * f);
        WAY[i].1 + (WAY[i + 1].1 - WAY[i].1) * f
    };
    woven(across, along, |i, j| {
        let u = f32::from(i) / f32::from(across);
        let t = start + (stop - start) * f32::from(j) / f32::from(along);
        let at = middle.point(t);
        let ahead = (middle.point((t + 0.01).min(1.0)) - middle.point((t - 0.01).max(0.0)))
            .normalize_or(Vec3::NEG_Y);
        let side = Vec3::X;
        let out = side.cross(ahead).normalize_or(Vec3::Z);
        let w = wide(t);
        // Folds first, no two alike; far out they swell into heaps.
        let far = ((t - 0.52) / 0.42).clamp(0.0, 1.0);
        let far = far * far * (3.0 - 2.0 * far);
        let wave = u * TAU * 8.0 + 1.3 * (u * 17.0).sin() + (t * 7.0).sin() * 0.7;
        let folds = (wave.sin() + 0.35 * (wave * 0.5 + 1.0).sin()) * (1.0 - far);
        let mut heaps = 0.0;
        for (waves, share) in [(2.6, 0.60), (5.7, 0.30), (12.3, 0.14)] {
            let (a, b) = (u * waves, t * waves * 1.35);
            // Round tops with sharp valleys between them.
            heaps += share * billow(a + waves, b);
        }
        let depth = (0.024 + 0.012 * t) * w * folds + 0.34 * w * far * heaps;
        let spread = (u - 0.5) * w * (1.0 + 0.2 * far * heaps);
        // The paint lies on the side one sees.
        let at = at + side * spread + out * depth;
        let near = if start > 0.0 { 0.012 * w } else { 0.0 };
        let eye = Vec3::new(-0.8, 1.6, -1.9);
        (at + (eye - at).normalize_or(Vec3::Z) * near, [u, v(t)])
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
        let x = -3.05 + k as f32 / 11.0 * 0.46;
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
        assert!(growth().vertices.iter().all(|v| v.pos[1] > -0.08));
    }
}
