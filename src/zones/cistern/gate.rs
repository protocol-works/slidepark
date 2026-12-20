//! The gate itself, as the fitters riveted it up.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::geo::{self, hash};
use super::rust::Rust;
use crate::interact::kit::Parts;

/// Half the gate's height and width.
const TALL: f32 = 1.05;
const WIDE: f32 = 1.12;

/// The gate about its own centre, looking along `X`: six plates on two straps and a lap, an angle
/// iron round the edge, and two tee bars from corner to corner.
pub(super) fn leaf() -> (Parts, Rust) {
    let (mut iron, mut rust) = (Parts::new(), Rust::new());
    let up = Quat::IDENTITY;
    let flat = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // A rivet's dome; one in three has bled.
    let mut count = 0_u32;
    let mut rivet = |iron: &mut Parts, rust: &mut Rust, p: Vec3| {
        iron.turned(
            &[
                (0.0155, 0.0),
                (0.0145, 0.005),
                (0.0095, 0.0095),
                (0.0, 0.0115),
            ],
            9,
            p,
            flat,
        );
        count += 1;
        if hash(count * 3 + 8100) < 0.36 {
            rust.bolt(0.0155, 0.0115, p, flat);
            let long = 0.09 + 0.24 * hash(count * 3 + 8101).powi(2);
            rust.run(
                p - Vec3::Y * 0.012,
                Vec3::Z * 0.016,
                Vec3::Y * -long,
                Vec3::X,
            );
        }
    };

    // The plates, none of them quite in line with the next.
    let (w, h) = (WIDE * 2.0 / 3.0, TALL);
    for i in 0..3 {
        for j in 0..2 {
            let k = (i * 2 + j) as u32;
            iron.block(
                at(0.026, h - 0.004, w - 0.004),
                0.004,
                at(
                    geo::between(k + 8000, -0.002, 0.002),
                    (j as f32 - 0.5) * h,
                    (i as f32 - 1.0) * w,
                ),
                Quat::from_rotation_y(geo::between(k + 8010, -0.003, 0.003)),
            );
        }
    }
    // Straps over the joints, a row of rivets on either side of each.
    for z in [-w * 0.5, w * 0.5] {
        iron.block(
            at(0.012, TALL * 2.0 - 0.2, 0.125),
            0.003,
            at(0.019, 0.0, z),
            up,
        );
        for k in 0..17 {
            for s in [-0.038, 0.038] {
                let y = (k as f32 - 8.0) * 0.112 + 0.056;
                if y.abs() < 0.9 && y.abs() > 0.08 {
                    rivet(&mut iron, &mut rust, at(0.025, y, z + s));
                }
            }
        }
    }
    iron.block(
        at(0.012, 0.125, WIDE * 2.0 - 0.2),
        0.003,
        at(0.021, 0.0, 0.0),
        up,
    );
    for k in 0..19 {
        for s in [-0.038, 0.038] {
            let z = (k as f32 - 9.0) * 0.108;
            if z.abs() < 0.98 {
                rivet(&mut iron, &mut rust, at(0.027, s, z));
            }
        }
    }
    rust.edge(
        at(0.027, -0.062, 0.98),
        at(0.027, -0.062, -0.98),
        Vec3::Y * 0.05,
        Vec3::X,
    );

    // The angle iron: one leg on the plate, the other standing out at the edge.
    for s in [-1.0_f32, 1.0] {
        iron.block(
            at(0.013, 0.1, WIDE * 2.0),
            0.003,
            at(0.0195, s * (TALL - 0.05), 0.0),
            up,
        )
        .block(
            at(0.078, 0.014, WIDE * 2.0 - 0.1),
            0.004,
            at(0.05, s * (TALL - 0.009), 0.0),
            up,
        )
        .block(
            at(0.013, TALL * 2.0 - 0.2, 0.1),
            0.003,
            at(0.0195, 0.0, s * (WIDE - 0.05)),
            up,
        )
        .block(
            at(0.06, TALL * 2.0, 0.014),
            0.004,
            at(0.042, 0.0, s * (WIDE - 0.058)),
            up,
        );
        for k in 0..20 {
            let z = (k as f32 - 9.5) * 0.107;
            rivet(&mut iron, &mut rust, at(0.026, s * (TALL - 0.052), z));
            let y = (k as f32 - 9.5) * 0.096;
            rivet(&mut iron, &mut rust, at(0.026, y, s * (WIDE - 0.085)));
        }
    }
    // Rust stands highest along the foot, where the gate sits in the wet.
    let foot = at(0.026, -TALL + 0.016, 0.0);
    rust.edge(foot + Vec3::Z, foot - Vec3::Z, Vec3::Y * 0.084, Vec3::X)
        .edge(
            at(0.0135, -TALL + 0.1, 1.0),
            at(0.0135, -TALL + 0.1, -1.0),
            Vec3::Y * 0.34,
            Vec3::X,
        )
        .edge(
            at(0.089, -TALL + 0.003, 1.05),
            at(0.089, -TALL + 0.003, -1.05),
            Vec3::Y * 0.02,
            Vec3::X,
        )
        .edge(
            at(0.026, TALL - 0.1, 1.0),
            at(0.026, TALL - 0.1, -1.0),
            Vec3::Y * 0.035,
            Vec3::X,
        );

    // The bracing: a flat and a web, corner to corner, the second over the first.
    let (far, high) = (WIDE - 0.1, TALL - 0.1);
    let long = far.hypot(high) * 2.0;
    for (n, s) in [(0, -1.0_f32), (1, 1.0)] {
        let x = 0.031 + n as f32 * 0.012;
        let turn = Quat::from_rotation_x(s * high.atan2(far));
        iron.block(at(0.013, 0.1, long), 0.003, at(x, 0.0, 0.0), turn)
            .block(
                at(0.052, 0.013, long - 0.2),
                0.004,
                at(x + 0.03, 0.0, 0.0),
                turn,
            );
        for k in 0..20 {
            let d = (k as f32 - 9.5) * 0.138;
            if d.abs() < 0.2 {
                continue;
            }
            let side = if k % 2 == 0 { 0.032 } else { -0.032 };
            rivet(
                &mut iron,
                &mut rust,
                at(x + 0.0065, 0.0, 0.0) + turn * at(0.0, side, d),
            );
        }
        // Wet lies along the top of the web, and drips from its foot.
        rust.edge(
            at(x + 0.0065, 0.0, 0.0) + turn * at(0.0, -0.049, long * 0.48),
            at(x + 0.0065, 0.0, 0.0) + turn * at(0.0, -0.049, -long * 0.48),
            turn * (Vec3::Y * 0.04),
            Vec3::X,
        )
        .edge(
            at(x + 0.0565, 0.0, 0.0) + turn * at(0.0, -0.005, long * 0.45),
            at(x + 0.0565, 0.0, 0.0) + turn * at(0.0, -0.005, -long * 0.45),
            turn * (Vec3::Y * 0.012),
            Vec3::X,
        );
    }
    // A plate over the crossing, and one in every corner.
    iron.turned(
        &[
            (0.185, 0.04),
            (0.185, 0.066),
            (0.18, 0.071),
            (0.07, 0.071),
            (0.062, 0.1),
            (0.05, 0.106),
            (0.0, 0.106),
        ],
        40,
        Vec3::ZERO,
        flat,
    );
    rust.round(
        &[(0.185, 0.062), (0.18, 0.072), (0.07, 0.072)],
        0.05,
        Vec3::ZERO,
        flat,
    )
    .round(&[(0.07, 0.0725), (0.18, 0.0725)], 0.03, Vec3::ZERO, flat);
    for k in 0..10 {
        let a = (k as f32 + 0.5) / 10.0 * TAU;
        rivet(
            &mut iron,
            &mut rust,
            at(0.071, a.sin() * 0.14, a.cos() * 0.14),
        );
    }
    for (sy, sz) in [(1.0_f32, 1.0_f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let corner = at(0.056, sy * (TALL - 0.03), sz * (WIDE - 0.075));
        let (a, b) = (Vec3::Y * (-sy * 0.34), Vec3::Z * (-sz * 0.34));
        let mut gusset = geo::empty();
        geo::patch(&mut gusset, (1, 1), |s, t| {
            let p = corner + a * s * (1.0 - t * 0.999) + b * t;
            (p, Vec3::X, [p.z, p.y])
        });
        geo::patch(&mut gusset, (1, 1), |s, t| {
            let p = corner + a * (1.0 - s) + b * s - Vec3::X * (0.013 * t);
            (p, (a + b).normalize(), [s * 0.48, t * 0.013])
        });
        iron.add(&gusset, Mat4::IDENTITY);
        for (f, g) in [
            (0.16, 0.16),
            (0.16, 0.5),
            (0.5, 0.16),
            (0.72, 0.12),
            (0.12, 0.72),
        ] {
            rivet(&mut iron, &mut rust, corner + a * f + b * g);
        }
    }

    // The lug the screw is pinned to.
    iron.block(at(0.1, 0.26, 0.15), 0.02, at(0.03, TALL + 0.06, 0.0), up)
        .rod(
            at(0.0, TALL + 0.1, -0.1),
            at(0.0, TALL + 0.1, 0.1),
            0.018,
            12,
        );
    (iron, rust)
}
