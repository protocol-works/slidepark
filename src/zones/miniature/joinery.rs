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
        // Diagonal timber knee braces under the long rails.
        for (x, dir) in [(a.x + 0.25, 1.0_f32), (b.x - 0.25, -1.0)] {
            let p0 = Vec3::new(x, y - 0.24, z);
            let p1 = Vec3::new(x + dir * 0.24, y - 0.05, z);
            timber.block(
                Vec3::new(p0.distance(p1), 0.045, 0.045),
                0.004,
                (p0 + p1) * 0.5,
                Quat::from_rotation_arc(Vec3::X, (p1 - p0).normalize()),
            );
        }
    }
    // Central lower stretcher bar tying the two end frames together.
    timber.block(
        Vec3::new(b.x - a.x - 0.5, 0.055, 0.065),
        0.005,
        Vec3::new(mid.x, 0.14, mid.y),
        LEVEL,
    );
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
    // Apron rails under the benchtop for authentic joinery.
    for x in [-1.0, 1.0] {
        timber.block(
            Vec3::new(0.028, 0.075, size.z - 0.16),
            0.004,
            Vec3::new(at.x + x * (size.x * 0.5 - 0.065), top - 0.085, at.z),
            LEVEL,
        );
    }
    for z in [-1.0, 1.0] {
        timber.block(
            Vec3::new(size.x - 0.16, 0.075, 0.028),
            0.004,
            Vec3::new(at.x, top - 0.085, at.z + z * (size.z * 0.5 - 0.065)),
            LEVEL,
        );
    }
    // Grounded wooden T-square resting flat on the benchtop (clear of jug & globe).
    let sq_y = top + 0.004;
    let sq_rot = Quat::from_rotation_y(0.16);
    let sq_at = Vec3::new(at.x - 0.05, sq_y, at.z - 0.04);
    timber.block(Vec3::new(0.042, 0.008, 0.42), 0.002, sq_at, sq_rot);
    timber.block(
        Vec3::new(0.19, 0.014, 0.042),
        0.002,
        sq_at + sq_rot * Vec3::new(0.0, 0.003, -0.20),
        sq_rot,
    );
    timber
}

/// Brass corner brackets on the model trestle, plus a grounded bench vise and modelmaker's brass
/// scale tools on the workshop bench — merged into one static mesh for zero draw-call bloat.
pub fn hardware() -> Small {
    let mut brass = Small::new();
    let (a, b) = (TABLE_MIN, TABLE_MAX);
    let y = 0.46;
    // Brass L-brackets with rivets at the four trestle corners.
    for (x, sx) in [(a.x + 0.25, 1.0_f32), (b.x - 0.25, -1.0)] {
        for (z, sz) in [(a.y + 0.2, 1.0_f32), (b.y - 0.2, -1.0)] {
            brass.block(
                Vec3::new(0.12, 0.11, 0.012),
                0.002,
                Vec3::new(x + sx * 0.02, y - 0.05, z - sz * 0.046),
                LEVEL,
            );
            brass.block(
                Vec3::new(0.012, 0.11, 0.12),
                0.002,
                Vec3::new(x - sx * 0.046, y - 0.05, z + sz * 0.02),
                LEVEL,
            );
            for dy in [-0.028, 0.028] {
                brass.egg(
                    Vec3::splat(0.006),
                    Vec3::new(x + sx * 0.052, y - 0.05 + dy, z - sz * 0.052),
                    LEVEL,
                );
                brass.egg(
                    Vec3::splat(0.006),
                    Vec3::new(x - sx * 0.052, y - 0.05 + dy, z + sz * 0.052),
                    LEVEL,
                );
            }
        }
    }
    // Bench vise mounted on the front (-X) edge of the workshop bench, plus brass ruler & calipers.
    let (at, size) = BENCH;
    let top = at.y + size.y * 0.5;
    let vx = at.x - size.x * 0.5;
    let vz = at.z - 0.56;
    // Fixed jaw, sliding jaw, screw spindle, and tommy bar.
    brass.block(
        Vec3::new(0.04, 0.09, 0.12),
        0.004,
        Vec3::new(vx - 0.015, top - 0.015, vz),
        LEVEL,
    );
    brass.block(
        Vec3::new(0.032, 0.085, 0.12),
        0.004,
        Vec3::new(vx - 0.085, top - 0.015, vz),
        LEVEL,
    );
    brass.rod(
        Vec3::new(vx + 0.04, top - 0.035, vz),
        Vec3::new(vx - 0.13, top - 0.035, vz),
        0.011,
        10,
    );
    brass.rod(
        Vec3::new(vx - 0.125, top - 0.035, vz - 0.075),
        Vec3::new(vx - 0.125, top - 0.035, vz + 0.075),
        0.006,
        8,
    );
    // Brass scale ruler and calipers resting flat on the benchtop between jug and globe.
    let r_rot = Quat::from_rotation_y(-0.22);
    brass.block(
        Vec3::new(0.032, 0.004, 0.32),
        0.001,
        Vec3::new(at.x + 0.08, top + 0.002, at.z - 0.06),
        r_rot,
    );
    let cal = Vec3::new(at.x + 0.06, top + 0.005, at.z + 0.50);
    brass.egg(Vec3::new(0.012, 0.005, 0.012), cal, LEVEL);
    for a in [-0.28_f32, 0.24] {
        let dir = Vec3::new(a.sin(), 0.0, -a.cos());
        brass.rod(cal, cal + dir * 0.12, 0.0035, 6);
    }
    brass
}
