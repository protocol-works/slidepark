//! The lifeguard's high chair of 1988, where the painter's tower stands today.

use super::*;
use crate::zones::whale::works::TOWER;

/// Builds it, as wide and as high as the tower, its seat towards the pool.
pub(super) fn lookout(past: &mut Past<'_>) {
    let (foot, size, seat) = TOWER;
    let (hx, hz) = (size.x * 0.5 - 0.05, size.y * 0.5 - 0.05);
    // `out` towards the hall, so that it looks over the river.
    let at = |out: f32, y: f32, z: f32| foot + Vec3::new(-out, y, z);
    let mut wood = Batch::new();
    let mut bar = |a: Vec3, b: Vec3, wide: f32| {
        let way = b - a;
        let turn = Quat::from_rotation_arc(Vec3::X, way.normalize_or(Vec3::X));
        wood.block(
            Vec3::new(way.length(), wide, wide),
            0.006,
            (a + b) * 0.5,
            turn,
        );
    };
    // Four legs that come together a little on their way up.
    for out in [-1.0_f32, 1.0] {
        for z in [-1.0_f32, 1.0] {
            bar(
                at(out * hx, 0.0, z * hz),
                at(out * hx * 0.86, seat, z * 0.42),
                0.075,
            );
        }
        for (y, k) in [(0.55_f32, 0.80_f32), (1.50, 0.42)] {
            let wide = 0.42 + (hz - 0.42) * k;
            bar(
                at(out * hx * 0.94, y, -wide),
                at(out * hx * 0.94, y, wide),
                0.05,
            );
        }
        bar(
            at(out * hx * 0.97, 0.32, -hz * 0.92),
            at(out * hx * 0.88, 1.95, 0.50),
            0.04,
        );
    }
    // Rungs up its left side.
    for k in 0..6 {
        let y = 0.36 + 0.33 * k as f32;
        let z = -(hz + (0.42 - hz) * y / seat) - 0.01;
        bar(at(-hx * 0.9, y, z), at(hx * 0.9, y, z), 0.045);
    }
    // The seat with its arms and its back.
    for k in 0..6 {
        let out = -0.34 + 0.135 * k as f32;
        bar(
            at(out, seat - 0.02, -0.47),
            at(out, seat - 0.02, 0.47),
            0.036,
        );
    }
    for z in [-0.45_f32, 0.45] {
        bar(at(0.36, seat, z), at(0.36, seat + 0.30, z), 0.045);
        bar(at(-0.40, seat + 0.30, z), at(0.42, seat + 0.30, z), 0.045);
        bar(at(-0.36, seat - 0.02, z), at(-0.44, seat + 0.90, z), 0.05);
    }
    for k in 0..4 {
        let y = seat + 0.28 + 0.19 * k as f32;
        bar(
            at(-0.385 - 0.015 * k as f32, y, -0.45),
            at(-0.385 - 0.015 * k as f32, y, 0.45),
            0.04,
        );
    }
    past.coat(wood, 0xf3efe3);
    // A ring buoy on its side to the hall, and his towel over an arm.
    let mut ring = Parts::new();
    ring.ring(at(hx * 0.97 + 0.04, 1.12, 0.0), Vec3::X, 0.27, 0.062);
    past.thin(coat::of(ring), 0xd8452c);
}
