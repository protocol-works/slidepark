//! Park furniture along the old paths: slatted benches on cast-iron ends, and the iron
//! railing that kept people off the steep side, most of it still standing.

use relic::prelude::*;

use super::super::meshkit::{Batch, hash1};
use super::KeepClear;
use super::cover::PATHS;
use super::paths::centreline;
use super::terrain::{self, ground};

/// A bench at `foot` whose sitter looks along `facing`: two iron ends, slats for seat and
/// back, one or two of them gone.
fn bench(timber: &mut Batch, iron: &mut Batch, foot: Vec3, facing: Vec3, seed: u32) {
    let right = Vec3::Y.cross(facing).normalize_or(Vec3::X);
    let sag = Quat::from_axis_angle(facing, (hash1(seed, 1) - 0.5) * 0.14)
        * Quat::from_axis_angle(right, (hash1(seed, 2) - 0.5) * 0.08);
    let p = |x: f32, y: f32, z: f32| foot + sag * (right * x + Vec3::Y * y + facing * z);
    for side in [-0.8_f32, 0.8] {
        // Legs rooted into the actual terrain height at each foot so neither end floats on slopes.
        let front_top = p(side, 0.42, 0.2);
        let back_top = p(side, 0.42, -0.2);
        let front_foot = p(side, 0.0, 0.2);
        let back_foot = p(side, 0.0, -0.22);
        iron.beam(
            Vec3::new(
                front_foot.x,
                ground(front_foot.x, front_foot.z) - 0.22,
                front_foot.z,
            ),
            front_top,
            0.045,
            0.05,
        );
        iron.beam(
            Vec3::new(
                back_foot.x,
                ground(back_foot.x, back_foot.z) - 0.22,
                back_foot.z,
            ),
            back_top,
            0.045,
            0.05,
        );
        iron.beam(p(side, 0.42, 0.24), p(side, 0.42, -0.24), 0.045, 0.05);
        iron.beam(p(side, 0.42, -0.2), p(side, 0.9, -0.33), 0.045, 0.05);
        iron.beam(p(side, 0.62, -0.26), p(side, 0.62, 0.22), 0.04, 0.035);
        iron.beam(p(side, 0.42, 0.2), p(side, 0.62, 0.2), 0.04, 0.035);
    }
    for slat in 0..5_u32 {
        if hash1(seed * 16 + slat, 3) < 0.14 {
            continue;
        }
        let z = 0.19 - slat as f32 * 0.095;
        let droop = if hash1(seed * 16 + slat, 4) < 0.12 {
            -0.1
        } else {
            0.0
        };
        timber.beam(p(-0.92, 0.46, z), p(0.92, 0.46 + droop, z), 0.022, 0.075);
    }
    for slat in 0..3_u32 {
        if hash1(seed * 16 + slat, 5) < 0.2 {
            continue;
        }
        let t = 0.25 + slat as f32 * 0.3;
        let (y, z) = (0.42 + 0.48 * t, -0.2 - 0.13 * t);
        timber.beam(p(-0.92, y, z + 0.02), p(0.92, y, z + 0.02), 0.075, 0.022);
    }
}

/// Adds benches beside the paths and a railing down the valley side of the first of them.
pub(super) fn add_benches_and_railings(
    timber: &mut Batch,
    iron: &mut Batch,
    clear: &KeepClear<'_>,
) {
    for (n, path) in PATHS.iter().enumerate() {
        let line = centreline(path);
        for (i, (at, dir)) in line.iter().enumerate() {
            let seed = (n * 1000 + i) as u32;
            let side = dir.perp();
            // A bench every twenty metres or so, set back on the uphill side, facing the view.
            if i % 19 == 7 {
                let p = *at + side * 2.0;
                if terrain::terrace_weight(p.x, p.y) < 0.9
                    && clear.tube_distance(p.x, p.y, 4.0) > 2.0
                {
                    let facing = Vec3::new(-side.x, 0.0, -side.y);
                    bench(
                        timber,
                        iron,
                        Vec3::new(p.x, ground(p.x, p.y), p.y),
                        facing,
                        seed,
                    );
                }
            }
            // The railing: a post every two metres, two rails, upright bars between; lengths
            // of it are down.
            let standing = hash1(seed / 14, 6) > 0.3;
            if i % 2 != 0 || !standing || i + 2 >= line.len() {
                continue;
            }
            let foot = |q: Vec2, lean: f32| {
                let g = Vec3::new(q.x, ground(q.x, q.y), q.y);
                (
                    g,
                    g + Vec3::new(-side.x * lean, 1.0, -side.y * lean).normalize() * 1.05,
                )
            };
            let lean = (hash1(seed / 14, 7) - 0.5) * 0.5;
            let (a, b) = (
                *at - side * 1.75,
                line[i + 2].0 - line[i + 2].1.perp() * 1.75,
            );
            if terrain::terrace_weight(a.x, a.y) > 0.9 || clear.tube_distance(a.x, a.y, 4.0) < 1.5 {
                continue;
            }
            let ((a0, a1), (b0, b1)) = (foot(a, lean), foot(b, lean));
            iron.beam(a0 - Vec3::Y * 0.2, a1 + (a1 - a0) * 0.08, 0.05, 0.05);
            iron.rod(a0.lerp(a1, 0.96), b0.lerp(b1, 0.96), 0.016, 5);
            iron.rod(a0.lerp(a1, 0.16), b0.lerp(b1, 0.16), 0.014, 5);
            const BARS: u32 = 9;
            for bar in 1..BARS {
                if hash1(seed * 16 + bar, 8) < 0.08 {
                    continue;
                }
                let t = bar as f32 / BARS as f32;
                let (low, high) = (a0.lerp(b0, t), a1.lerp(b1, t));
                iron.rod(low.lerp(high, 0.16), low.lerp(high, 0.96), 0.011, 3);
            }
        }
    }
}
