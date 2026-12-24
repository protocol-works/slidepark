//! Tram 14 at its last stop, as the player gets off it: what of it is solid.

use relic::prelude::*;

use super::set::Set;
use crate::links::station::RAILS;

/// How high its floor is over the setts, how wide and how long it is.
const FLOOR: f32 = 0.55 + RAILS;
const HALF: f32 = 1.12;
const BULKHEAD: f32 = 3.9;
const END: f32 = 5.33;
/// How high its walls go, and the top of its roof.
const CEILING: f32 = 2.62 + RAILS;
const TOP: f32 = CEILING + 0.52;

pub fn solids(set: &mut Set<'_>) {
    let mut wall = |low: Vec3, high: Vec3| {
        set.solids.push(crate::zone::Collider::aabb(low, high));
    };
    let v = Vec3::new;
    wall(
        v(-HALF - 0.05, FLOOR - 0.3, -END),
        v(HALF + 0.05, FLOOR, END),
    );
    // From the kerb to the car there is a hand's width of nothing.
    wall(
        v(super::plan::KERB - 0.02, -0.4, -END - 0.1),
        v(-HALF, -0.004, END + 0.2),
    );
    let roof = CEILING;
    for side in [-1.0_f32, 1.0] {
        let x = (side * HALF, side * (HALF + 0.08));
        wall(
            v(x.0.min(x.1), FLOOR, -BULKHEAD),
            v(x.0.max(x.1), roof, BULKHEAD),
        );
        // The benches along the sides.
        let bench = (side * 0.66, side * HALF);
        wall(
            v(bench.0.min(bench.1), FLOOR, -BULKHEAD + 0.1),
            v(bench.0.max(bench.1), FLOOR + 0.46, BULKHEAD - 0.1),
        );
        for end in [-1.0_f32, 1.0] {
            // The bulkheads beside their doorways, and what the driver stands at.
            let x = (side * 0.42, side * (HALF + 0.05));
            wall(
                v(x.0.min(x.1), FLOOR, end * BULKHEAD - 0.05),
                v(x.0.max(x.1), roof, end * BULKHEAD + 0.05),
            );
            let at = v(-end * 0.55, FLOOR + 0.5, end * (5.3 - 0.3));
            wall(at - v(0.16, 0.5, 0.15), at + v(0.16, 0.5, 0.15));
        }
    }
    for end in [-1.0_f32, 1.0] {
        wall(
            v(
                -HALF - 0.05,
                FLOOR - 0.4,
                (end * END).min(end * (END + 0.1)),
            ),
            v(HALF + 0.05, roof, (end * END).max(end * (END + 0.1))),
        );
        // Nobody gets off on the far side.
        wall(
            v(HALF, FLOOR, (end * BULKHEAD).min(end * END)),
            v(HALF + 0.1, roof, (end * BULKHEAD).max(end * END)),
        );
    }
    wall(
        v(-HALF - 0.1, roof, -END - 0.1),
        v(HALF + 0.1, TOP, END + 0.1),
    );
}

/// What lies on the roof, by its middle: thin enough for whatever floats over it to be left alone.
pub fn roof() -> (Vec3, Vec3) {
    (
        Vec3::new(-HALF - 0.2, TOP - 0.1, -END - 0.2),
        Vec3::new(HALF + 0.2, TOP + 0.45, END + 0.2),
    )
}
