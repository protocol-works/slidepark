//! What stands in the loft and hangs on its walls: the trestle under the model, the bench under the
//! eaves, and what is on the plaster.

use relic::prelude::*;

use super::loose::BENCH;
use super::scale::{LOFT_BACK, LOFT_FRONT, TABLE_MAX, TABLE_MIN};
use super::small::Small;
use super::state::MOUTH;

const LEVEL: Quat = Quat::IDENTITY;

/// The trestle table under the model, which stays where it is while the board on it rocks.
pub fn trestle() -> Small {
    let mut timber = Small::new();
    let (a, b) = (TABLE_MIN, TABLE_MAX);
    let y = 0.46;
    let mid = (a + b) * 0.5;
    for x in [a.x + 0.25, b.x - 0.25] {
        for z in [a.y + 0.2, b.y - 0.2] {
            timber.block(
                Vec3::new(0.09, y, 0.09),
                0.006,
                Vec3::new(x, y * 0.5, z),
                LEVEL,
            );
        }
        timber.block(
            Vec3::new(0.07, 0.10, b.y - a.y - 0.4),
            0.006,
            Vec3::new(x, y - 0.05, mid.y),
            LEVEL,
        );
        timber.block(
            Vec3::new(0.05, 0.07, b.y - a.y - 0.4),
            0.006,
            Vec3::new(x, 0.14, mid.y),
            LEVEL,
        );
    }
    for z in [a.y + 0.2, b.y - 0.2] {
        timber.block(
            Vec3::new(b.x - a.x - 0.5, 0.10, 0.06),
            0.006,
            Vec3::new(mid.x, y - 0.05, z),
            LEVEL,
        );
    }
    timber
}

/// What is on the plaster: stains, and beside the mouth the height of one and the same person in
/// pencil, at all three sizes. Each shows its part of one picture.
pub fn marks() -> MeshData {
    const OFF: f32 = 0.004;
    let mut all = Small::new();
    let whole = (Vec2::ZERO, Vec2::new(0.5, 1.0));
    let stain = |k: f32| (Vec2::new(0.5, k * 0.5), Vec2::new(1.0, 0.5 + k * 0.5));
    let side = MOUTH.x - OFF;
    for (at, right, size, (from, to)) in [
        (
            Vec3::new(side, 1.24, -1.78),
            Vec3::Z,
            Vec2::new(0.62, 2.48),
            whole,
        ),
        (
            Vec3::new(-3.84, 1.42, LOFT_FRONT + OFF),
            Vec3::X,
            Vec2::new(1.15, 1.0),
            stain(0.0),
        ),
        (
            Vec3::new(-1.75, 2.15, LOFT_BACK - OFF),
            Vec3::NEG_X,
            Vec2::new(1.5, 1.7),
            stain(1.0),
        ),
        (
            Vec3::new(side, 2.02, 0.42),
            Vec3::Z,
            Vec2::new(0.9, 0.8),
            stain(0.0),
        ),
    ] {
        all.sheet(1, 1, |u, v| {
            let p = right * ((u - 0.5) * size.x) + Vec3::Y * ((v - 0.5) * size.y);
            let map = from + (to - from) * Vec2::new(u, 1.0 - v);
            (at + p, map.to_array())
        });
    }
    all.mesh()
}

/// The bench under the eaves.
pub fn bench() -> Small {
    let mut timber = Small::new();
    let (at, size) = BENCH;
    let top = at.y + size.y * 0.5;
    timber.block(
        Vec3::new(size.x, 0.05, size.z),
        0.008,
        Vec3::new(at.x, top - 0.025, at.z),
        LEVEL,
    );
    timber.block(
        Vec3::new(size.x - 0.1, 0.03, size.z - 0.1),
        0.006,
        Vec3::new(at.x, 0.22, at.z),
        LEVEL,
    );
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            timber.block(
                Vec3::new(0.06, top - 0.05, 0.06),
                0.005,
                Vec3::new(
                    at.x + x * (size.x * 0.5 - 0.06),
                    (top - 0.05) * 0.5,
                    at.z + z * (size.z * 0.5 - 0.06),
                ),
                LEVEL,
            );
        }
    }
    timber
}
