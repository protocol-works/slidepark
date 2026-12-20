//! What the sand has half taken back: a rowing boat with its nose down, a castle somebody built
//! that nothing has washed away, and the block the buoy is chained to.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::Ground;
use crate::interact::kit::Parts;
use crate::links::meshkit::{hash1, smooth};

/// The boat's length, metres.
const BOAT: f32 = 3.9;

/// The outline of the boat at `t` from its stern to its bow: half its beam, the height of its
/// gunwale and of its keel.
fn lines(t: f32) -> (f32, f32, f32) {
    let beam = 0.74 * (1.0 - smooth(0.50, 1.0, t).powf(1.6)) * (0.78 + 0.22 * smooth(0.0, 0.35, t));
    let sheer = 0.56 + 0.22 * t.powi(3) + 0.05 * (1.0 - t).powi(2);
    let keel = 0.03 + 0.42 * smooth(0.80, 1.0, t).powi(2) + 0.06 * (1.0 - t).powi(3);
    (beam.max(0.012), sheer, keel)
}

/// Where its planking is, `t` along it and `k` from the keel (`0`) to the gunwale (`1`), `off`
/// towards its inside.
fn plank(t: f32, k: f32, off: f32) -> Vec3 {
    let (beam, sheer, keel) = lines(t);
    let round = (k * PI * 0.5).sin().powf(0.72);
    // Six strakes, each lapped over the one below.
    let lap = 0.016 * (1.0 - (k * 6.0).fract());
    Vec3::new(
        ((beam - off) * round + lap).max(0.004),
        keel + off + (sheer - keel - off) * k.powf(1.5),
        (t - 0.5) * BOAT,
    )
}

/// A rowing boat, keel down along `Z`, its bow to `+Z`. Its planks run the texture along them.
pub(super) fn boat() -> MeshData {
    let mut all = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for off in [0.0, 0.024] {
            all.sheet(24, 18, |u, v| {
                let p = plank(u, v, off);
                (
                    Vec3::new(p.x * side, p.y, p.z),
                    [p.z * 0.7 + (v * 6.0).floor() * 0.37, v * 1.05],
                )
            });
        }
        // The gunwale.
        let rail: Vec<Vec3> = (0..=16)
            .map(|i| plank(i as f32 / 16.0, 1.0, 0.0) * Vec3::new(side, 1.0, 1.0))
            .collect();
        all.strap(&rail, Vec3::X, 0.075, 0.034);
        // Ribs, steamed to its shape.
        for i in 1..9 {
            let t = i as f32 / 9.6;
            let rib: Vec<Vec3> = (0..=7)
                .map(|k| plank(t, k as f32 / 7.0, 0.036) * Vec3::new(side, 1.0, 1.0))
                .collect();
            all.strap(&rib, Vec3::Z, 0.036, 0.022);
        }
    }
    // The transom, two thwarts, and the keel with its stem.
    let (beam, sheer, keel) = lines(0.0);
    all.block(
        Vec3::new(beam * 1.72, sheer - keel - 0.06, 0.032),
        0.01,
        Vec3::new(0.0, (sheer + keel) * 0.5 + 0.03, -0.5 * BOAT + 0.02),
        Quat::IDENTITY,
    );
    for (t, deep) in [(0.12_f32, 0.30_f32), (0.40, 0.22), (0.68, 0.20)] {
        let (beam, sheer, _) = lines(t);
        all.block(
            Vec3::new(beam * 1.9, 0.030, deep),
            0.008,
            Vec3::new(0.0, sheer - 0.17, (t - 0.5) * BOAT),
            Quat::IDENTITY,
        );
    }
    let stem: Vec<Vec3> = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.0;
            let (_, sheer, keel) = lines(t);
            let up = keel + (sheer + 0.10 - keel) * smooth(0.97, 1.0, t);
            Vec3::new(0.0, up - 0.02, (t - 0.5) * BOAT)
        })
        .collect();
    all.strap(&stem, Vec3::X, 0.048, 0.075);
    all.mesh()
}

/// How high a castle of sand stands `at` metres from its middle, and the moat and the bank round
/// it: a keep on a mound, four towers turned out of a bucket and a wall between them.
fn castle(at: Vec2) -> f32 {
    let r = at.length();
    let mound = 0.16 * smooth(0.78, 0.52, r);
    let moat = -0.11 * (-((r - 0.90) / 0.10).powi(2)).exp();
    let bank = 0.07 * (-((r - 1.10) / 0.10).powi(2)).exp();
    let bucket = |middle: Vec2, wide: f32, tall: f32| {
        let d = (at - middle).length();
        // The bucket had battlements in its bottom.
        let a = (at - middle).to_angle();
        let notch = if d > wide * 0.60 && (a * 3.0).sin() > 0.25 {
            0.05
        } else {
            0.0
        };
        let top = if d < wide * 0.58 {
            tall - 0.035
        } else {
            tall - notch
        };
        top * smooth(wide * 1.16, wide * 0.90, d)
    };
    let mut high = bucket(Vec2::ZERO, 0.17, 0.46);
    for k in 0..4 {
        let turn = Vec2::from_angle(k as f32 * PI * 0.5 + 0.6);
        high = high.max(bucket(turn * 0.47, 0.105, 0.27));
        let next = Vec2::from_angle((k + 1) as f32 * PI * 0.5 + 0.6) * 0.47;
        let (a, b) = (turn * 0.47, next);
        let t = ((at - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        let off = (at - a.lerp(b, t)).length();
        high = high.max(0.15 * smooth(0.065, 0.035, off));
    }
    mound + moat + bank + high
}

/// The castle at `at`, as a patch of sand that runs out level into the `ground` round it.
pub(super) fn castle_on(ground: &Ground, at: Vec3) -> MeshData {
    const CELLS: u16 = 84;
    const HALF: f32 = 1.36;
    let high = |x: f32, z: f32| {
        let edge = smooth(1.0, 0.94, x.abs().max(z.abs()) / HALF);
        ground.height(at.x + x, at.z + z) + (castle(Vec2::new(x, z)) + 0.014) * edge - 0.006
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let step = 2.0 * HALF / f32::from(CELLS);
    for j in 0..=CELLS {
        for i in 0..=CELLS {
            let (x, z) = (f32::from(i) * step - HALF, f32::from(j) * step - HALF);
            let e = step * 0.6;
            let n = Vec3::new(
                high(x - e, z) - high(x + e, z),
                2.0 * e,
                high(x, z - e) - high(x, z + e),
            );
            mesh.vertices.push(Vertex::new(
                [at.x + x, high(x, z), at.z + z],
                n.normalize_or(Vec3::Y).to_array(),
                [at.x + x, at.z + z],
            ));
        }
    }
    for j in 0..CELLS {
        for i in 0..CELLS {
            let a = j * (CELLS + 1) + i;
            let c = a + CELLS + 1;
            mesh.indices.extend([a, c, a + 1, a + 1, c, c + 1]);
        }
    }
    mesh
}

/// The paper flags on the castle: a stick and a cloth each.
pub(super) fn flags(at: Vec3) -> (MeshData, MeshData) {
    let (mut sticks, mut cloth) = (Parts::new(), Parts::new());
    let mut add = |x: f32, z: f32, foot: f32, size: f32, seed: u32| {
        let foot = at + Vec3::new(x, foot, z);
        let lean = Vec3::new(hash1(seed, 141) - 0.5, 5.0, hash1(seed, 142) - 0.5).normalize();
        let top = foot + lean * (size * 2.6);
        sticks.rod(foot - lean * 0.05, top, 0.006, 5);
        cloth.sheet(8, 4, |u, v| {
            let wave = 0.10 * size * (u * 6.0 + seed as f32).sin() * u;
            let p = top
                + Vec3::new(0.85, 0.0, 0.53) * (u * size * 1.3)
                + Vec3::new(-0.53, 0.0, 0.85) * wave
                - Vec3::Y * (v * size * 0.8 + 0.12 * u * size);
            (p, [0.05 + 0.4 * v + 0.5 * (seed % 2) as f32, u * 0.3])
        });
    };
    add(0.0, 0.0, 0.58, 0.17, 1);
    for k in 0..4_u32 {
        let way = Vec2::from_angle(k as f32 * PI * 0.5 + 0.6) * 0.47;
        add(way.x, way.y, 0.40, 0.085, 2 + k);
    }
    (sticks.mesh(), cloth.mesh())
}

/// The block the buoy is chained to, sunk aslant.
pub(super) fn sinker() -> MeshData {
    let mut block = Parts::new();
    block.turned(
        &[
            (0.0, 0.0),
            (0.46, 0.0),
            (0.44, 0.34),
            (0.40, 0.40),
            (0.0, 0.41),
        ],
        18,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    block.ring(Vec3::Y * 0.45, Vec3::X, 0.075, 0.018);
    let mut mesh = block.mesh();
    for v in &mut mesh.vertices {
        v.uv = [v.pos[2].atan2(v.pos[0]) / TAU * 2.4, v.pos[1]];
    }
    mesh
}
