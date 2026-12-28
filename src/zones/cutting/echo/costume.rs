//! What the pictures of the diver are of.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::interact::kit::Parts;

/// The picture of a bathing costume, striped all the way round, with nobody in it: from the seams of its
/// short legs to its shoulders, and a strap over each of these.
pub fn costume() -> Parts {
    let mut parts = Parts::new();
    // Rings round a line of middles, so and so wide across and deep, smoothly from one to the next.
    let mut tube = |across: u32, along: u32, stops: &[(Vec3, Vec2)]| {
        parts.sheet(across, along, |u, v| {
            let last = stops.len() - 1;
            let at = v * last as f32;
            let low = (at as usize).min(last - 1);
            let get = |n: usize| stops[n.min(last)];
            let (a, b, c, d) = (
                get(low.saturating_sub(1)),
                get(low),
                get(low + 1),
                get(low + 2),
            );
            let k = at - low as f32;
            let blend = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * k
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k
                    + (3.0 * b - a - 3.0 * c + d) * k * k * k)
            };
            let x = blend(a.0.x, b.0.x, c.0.x, d.0.x);
            let y = blend(a.0.y, b.0.y, c.0.y, d.0.y);
            let wide = blend(a.1.x, b.1.x, c.1.x, d.1.x);
            let deep = blend(a.1.y, b.1.y, c.1.y, d.1.y);
            let (s, c) = (u * TAU).sin_cos();
            // The stripes go round it.
            (Vec3::new(x + s * wide, y, c * deep), [y * 2.6, u * 0.8])
        });
    };
    let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    tube(
        18,
        10,
        &[
            (at(0.0, -0.10), Vec2::new(0.120, 0.080)),
            (at(0.0, 0.00), Vec2::new(0.178, 0.122)),
            (at(0.0, 0.14), Vec2::new(0.156, 0.102)),
            (at(0.0, 0.28), Vec2::new(0.172, 0.112)),
            (at(0.0, 0.42), Vec2::new(0.186, 0.108)),
            (at(0.0, 0.50), Vec2::new(0.160, 0.088)),
        ],
    );
    for side in [-1.0_f32, 1.0] {
        tube(
            12,
            4,
            &[
                (at(side * 0.106, -0.27), Vec2::new(0.092, 0.104)),
                (at(side * 0.096, -0.14), Vec2::new(0.090, 0.108)),
                (at(side * 0.080, 0.00), Vec2::new(0.084, 0.104)),
            ],
        );
    }
    for side in [-1.0_f32, 1.0] {
        // Its strap, a band from the front over the shoulder to the back.
        parts.sheet(2, 10, |u, v| {
            let (s, c) = (PI * v).sin_cos();
            let x = side * (0.105 + 0.045 * (u - 0.5));
            (
                Vec3::new(x, 0.485 + 0.105 * s, 0.092 * c),
                [0.02, 0.1 + 0.1 * u],
            )
        });
    }
    parts
}
