//! What is under and on top of a tramcar: bogies, wheels, springs, motors, brake rigging,
//! underfloor equipment, and on the roof the pantograph and its fittings.

use std::f32::consts::PI;

use relic::prelude::*;

use super::HALF_GAUGE;
use super::kit::{Local, Rng};
use super::roof::WIRE_Y;
use super::tram::{Car, CarParts, HALF_LEN};

/// Radius of the wheel tread.
const WHEEL: f32 = 0.36;

/// One bogie centred at `z`.
fn bogie(p: &mut CarParts, car: &Car, z: f32, rng: &mut Rng) {
    let m = car.at;
    let v = Vec3::new;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    for axle in [-0.78_f32, 0.78] {
        let za = z + axle;
        on!(iron).rod(v(-0.95, WHEEL, za), v(0.95, WHEEL, za), 0.06, 10);
        for side in [-1.0_f32, 1.0] {
            let inner = side * HALF_GAUGE;
            // Tyre, flange on the inside, recessed disc, hub.
            on!(rust).tube(
                v(inner - side * 0.02, WHEEL, za),
                v(inner + side * 0.11, WHEEL, za),
                WHEEL,
                WHEEL - 0.006,
                28,
                true,
            );
            on!(rust).tube(
                v(inner - side * 0.045, WHEEL, za),
                v(inner - side * 0.02, WHEEL, za),
                WHEEL + 0.03,
                WHEEL + 0.03,
                28,
                true,
            );
            on!(iron).tube(
                v(inner + side * 0.11, WHEEL, za),
                v(inner + side * 0.118, WHEEL, za),
                0.29,
                0.29,
                24,
                true,
            );
            on!(iron).tube(
                v(inner + side * 0.11, WHEEL, za),
                v(inner + side * 0.17, WHEEL, za),
                0.12,
                0.1,
                14,
                true,
            );
            for k in 0..6 {
                let a = k as f32 * PI / 3.0 + 0.3;
                let c = v(
                    inner + side * 0.119,
                    WHEEL + a.sin() * 0.2,
                    za + a.cos() * 0.2,
                );
                on!(black).tube(c, c + Vec3::X * side * 0.003, 0.045, 0.045, 10, true);
            }
            // Axle box in its horn guides, with a leaf spring on top.
            let bx = side * 0.94;
            on!(iron).bx(v(bx, WHEEL, za), v(0.16, 0.24, 0.24));
            on!(iron).tube(
                v(bx + side * 0.08, WHEEL, za),
                v(bx + side * 0.12, WHEEL, za),
                0.09,
                0.08,
                12,
                true,
            );
            for dz in [-0.16_f32, 0.16] {
                on!(iron).bx(v(bx, 0.42, za + dz), v(0.1, 0.5, 0.05));
            }
            for leaf in 0..5 {
                let len = 0.86 - leaf as f32 * 0.13;
                on!(rust).bx(v(bx, 0.515 + leaf as f32 * 0.018, za), v(0.08, 0.016, len));
            }
            on!(iron).bx(v(bx, 0.55, za), v(0.11, 0.1, 0.07));
            // Brake block and its hanger.
            let zb = za + axle.signum() * (WHEEL + 0.05);
            on!(rust).bx(v(inner + side * 0.05, WHEEL, zb), v(0.09, 0.26, 0.07));
            on!(iron).rod(
                v(inner + side * 0.05, WHEEL + 0.13, zb),
                v(inner + side * 0.05, 0.64, zb),
                0.014,
                6,
            );
        }
        // Motor slung beside the axle, with its gear case.
        let zm = z + axle * 0.42;
        on!(iron).tube(v(-0.42, 0.37, zm), v(0.4, 0.37, zm), 0.25, 0.25, 18, true);
        on!(iron).tube(v(0.4, 0.37, zm), v(0.5, 0.37, zm), 0.2, 0.16, 14, true);
        on!(iron).bx(v(0.56, WHEEL, (zm + z + axle) * 0.5), v(0.09, 0.5, 0.62));
        for k in 0..5 {
            on!(iron).torus(
                v(-0.34 + k as f32 * 0.16, 0.37, zm),
                Vec3::X,
                0.25,
                0.012,
                (18, 5),
            );
        }
        // Brake beam across.
        let zb = z + axle + axle.signum() * (WHEEL + 0.05);
        on!(iron).bx(v(0.0, WHEEL + 0.02, zb), v(1.5, 0.05, 0.05));
    }
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.94;
        // Side frame: top bar, bottom tie, and the swing bolster springs between.
        on!(iron).bx(v(x, 0.63, z), v(0.07, 0.1, 2.3));
        on!(iron).bx(v(x, 0.2, z), v(0.05, 0.05, 1.9));
        on!(iron).beam(v(x, 0.58, z - 1.12), v(x, 0.2, z - 0.94), 0.05, 0.05);
        on!(iron).beam(v(x, 0.58, z + 1.12), v(x, 0.2, z + 0.94), 0.05, 0.05);
        for dz in [-0.13_f32, 0.13] {
            for coil in 0..6 {
                on!(rust).torus(
                    v(x, 0.25 + coil as f32 * 0.048, z + dz),
                    Vec3::Y,
                    0.075,
                    0.017,
                    (12, 5),
                );
            }
        }
        on!(iron).bx(v(x, 0.53, z), v(0.14, 0.06, 0.5));
        // Sand pipe ahead of the outer wheel.
        let zs = z + z.signum() * 1.2;
        on!(iron).pipe(
            &[
                v(side * 0.76, 0.7, zs - z.signum() * 0.1),
                v(side * 0.76, 0.3, zs),
                v(side * 0.74, 0.06, zs - z.signum() * 0.06),
            ],
            0.018,
            6,
        );
    }
    // Bolster and centre pivot.
    on!(iron).bx(v(0.0, 0.52, z), v(1.9, 0.14, 0.3));
    on!(iron).tube(v(0.0, 0.59, z), v(0.0, 0.66, z), 0.2, 0.2, 14, true);
    let _ = rng;
}

/// Bogies and everything hung under the floor.
pub(super) fn running_gear(p: &mut CarParts, car: &Car, rng: &mut Rng) {
    bogie(p, car, -3.0, rng);
    bogie(p, car, 3.0, rng);
    let m = car.at;
    let v = Vec3::new;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    // Between the bogies: resistance grids, a compressor with its reservoir, a battery box.
    on!(iron).bx(v(-0.62, 0.42, 0.3), v(0.6, 0.34, 1.3));
    for k in 0..12 {
        on!(rust).bx(v(-0.62, 0.42, -0.3 + k as f32 * 0.11), v(0.64, 0.3, 0.025));
    }
    on!(iron).tube(
        v(0.62, 0.42, -0.9),
        v(0.62, 0.42, 0.7),
        0.17,
        0.17,
        16,
        true,
    );
    for z in [-0.6_f32, 0.4] {
        on!(iron).torus(v(0.62, 0.42, z), Vec3::Z, 0.172, 0.012, (16, 5));
        on!(iron).bx(v(0.62, 0.6, z), v(0.05, 0.08, 0.04));
    }
    on!(wood).bx(v(0.55, 0.4, 1.25), v(0.7, 0.3, 0.5));
    // Queen-post truss rods under each solebar.
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.98;
        on!(iron).pipe(
            &[
                v(x, 0.6, -2.0),
                v(x, 0.3, -0.7),
                v(x, 0.3, 0.7),
                v(x, 0.6, 2.0),
            ],
            0.016,
            6,
        );
        for z in [-0.7_f32, 0.7] {
            on!(iron).bx(v(x, 0.44, z), v(0.04, 0.28, 0.04));
        }
        // Air pipe along the frame.
        on!(iron).rod(v(side * 0.8, 0.6, -4.9), v(side * 0.8, 0.6, 4.9), 0.014, 6);
    }
    // A loose cable or two under the wreck.
    if car.wreck {
        on!(wire).pipe(
            &[
                v(-0.3, 0.6, 1.6),
                v(-0.36, 0.22, 1.8),
                v(-0.5, 0.04, 2.3),
                v(-0.9, 0.03, 2.5),
            ],
            0.012,
            5,
        );
        on!(wire).pipe(
            &[v(0.2, 0.6, -1.3), v(0.24, 0.3, -1.4), v(0.2, 0.5, -1.7)],
            0.012,
            5,
        );
    }
    // Lifeguard trays under both platforms: slats on a frame.
    for end in [-1.0_f32, 1.0] {
        let hang = if car.wreck && end < 0.0 { 0.09 } else { 0.0 };
        for k in 0..7 {
            let x = -0.9 + k as f32 * 0.3;
            on!(wood).bx(
                v(x, 0.2 - hang * (k as f32 / 6.0), end * 4.72),
                v(0.05, 0.03, 0.9),
            );
        }
        on!(iron).bx(v(0.0, 0.18 - hang * 0.5, end * 5.15), v(1.9, 0.04, 0.04));
        // Slatted lifeguard cowcatcher gate hanging ahead of the tray under the front apron.
        for row in 0..3 {
            let fy = 0.14 + row as f32 * 0.075 - hang * 0.4;
            on!(wood).bx(v(0.0, fy, end * 5.24), v(1.78, 0.042, 0.024));
        }
        for side in [-1.0_f32, 1.0] {
            on!(iron).rod(
                v(side * 0.9, 0.58, end * 4.4),
                v(side * 0.9, 0.2, end * 4.4),
                0.012,
                5,
            );
            on!(iron).rod(
                v(side * 0.72, 0.56, end * 5.21),
                v(side * 0.72, 0.12, end * 5.23),
                0.014,
                6,
            );
        }
    }
    let _ = (rng, HALF_LEN);
}

/// The pantograph and the fittings on the roof.
pub(super) fn roof_gear(p: &mut CarParts, car: &Car, rng: &mut Rng) {
    let m = car.at;
    let v = Vec3::new;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    const BASE: f32 = 3.36;
    // Walkway planks along the crown, on bearers.
    for dx in [-0.22_f32, 0.0, 0.22] {
        if car.wreck && dx > 0.1 {
            continue;
        }
        on!(wood).bx(v(dx, 3.27, 2.2), v(0.2, 0.025, 3.6));
        on!(wood).bx(v(dx, 3.27, -2.3), v(0.2, 0.025, 3.2));
    }
    for z in [-3.6_f32, -2.6, -1.4, 1.0, 2.2, 3.4] {
        on!(wood).bx(v(0.0, 3.235, z), v(0.8, 0.05, 0.06));
    }
    // Ventilators.
    for z in [-3.4_f32, -1.6, 1.6, 3.4] {
        for side in [-1.0_f32, 1.0] {
            let at = v(side * 0.68, 3.13, z);
            on!(roof).tube(at, at + Vec3::Y * 0.1, 0.07, 0.06, 10, false);
            on!(roof).tube(
                at + Vec3::Y * 0.1,
                at + Vec3::Y * 0.15,
                0.13,
                0.04,
                10,
                true,
            );
        }
    }
    // Pantograph base on four multi-shed petticoat porcelain insulators with iron flanges.
    let head_height = if car.wreck {
        0.52
    } else {
        WIRE_Y - BASE - 0.03
    };
    let skew = if car.wreck { 0.11 } else { 0.0 };
    for side in [-1.0_f32, 1.0] {
        for z in [-0.75_f32, 0.75] {
            let foot = v(side * 0.5, 3.21 - (side * 0.5_f32).abs() * 0.1, z);
            on!(iron).tube(foot, foot + Vec3::Y * 0.022, 0.078, 0.072, 12, true);
            on!(porcelain).tube(
                foot + Vec3::Y * 0.02,
                v(side * 0.5, BASE - 0.03, z),
                0.056,
                0.042,
                10,
                true,
            );
            for shed in [0.045_f32, 0.09, 0.135] {
                on!(porcelain).torus(foot + Vec3::Y * shed, Vec3::Y, 0.058, 0.014, (12, 5));
            }
            on!(brass).tube(
                v(side * 0.5, BASE - 0.038, z),
                v(side * 0.5, BASE - 0.016, z),
                0.036,
                0.034,
                10,
                true,
            );
        }
        on!(iron).bx(v(side * 0.5, BASE, 0.0), v(0.06, 0.05, 1.7));
    }
    for z in [-0.75_f32, 0.75] {
        on!(iron).bx(v(0.0, BASE, z), v(1.06, 0.05, 0.06));
    }
    // High-voltage roof busbar on ceramic stand-off insulators + trolley-pole catch hook.
    for z in [-2.0_f32, -1.25, 1.25, 2.2] {
        let post = v(-0.42, 3.19, z);
        on!(porcelain).tube(post, post + Vec3::Y * 0.12, 0.032, 0.024, 8, true);
        on!(porcelain).torus(post + Vec3::Y * 0.06, Vec3::Y, 0.036, 0.01, (8, 4));
    }
    on!(wire).rod(v(-0.42, 3.32, -2.0), v(-0.42, 3.32, 2.2), 0.012, 6);
    // Cast-iron trolley-pole rest hook at the rear roof end.
    on!(iron).rod(v(0.0, 3.24, 3.85), v(0.0, 3.44, 3.85), 0.016, 6);
    on!(iron).pipe(
        &[
            v(-0.11, 3.52, 3.85),
            v(-0.07, 3.44, 3.85),
            v(0.07, 3.44, 3.85),
            v(0.11, 3.52, 3.85),
        ],
        0.014,
        6,
    );
    // Cast-brass tramway warning gong (bell) mounted under the front/rear canopy fascia.
    for end in [-1.0_f32, 1.0] {
        let bell = v(0.36 * end, 2.74, end * (HALF_LEN - 0.14));
        on!(iron).rod(
            bell + Vec3::Y * 0.12,
            bell + Vec3::Y * 0.02,
            0.012,
            6,
        );
        on!(brass).tube(
            bell + Vec3::Y * 0.035,
            bell - Vec3::Y * 0.045,
            0.045,
            0.095,
            16,
            true,
        );
        on!(brass).torus(bell - Vec3::Y * 0.045, Vec3::Y, 0.094, 0.01, (16, 5));
        on!(iron).rod(
            bell + Vec3::new(-0.04 * end, 0.02, 0.0),
            bell + Vec3::new(-0.09 * end, -0.055, 0.0),
            0.008,
            5,
        );
        on!(brass).ball(bell + Vec3::new(-0.095 * end, -0.058, 0.0), 0.016, 6);
    }
    // Diamond frame: lower arms out to the knuckles, upper arms in to the head.
    const ARM: f32 = 1.3;
    let half = head_height * 0.5;
    let reach = (ARM * ARM - half * half).max(0.01).sqrt();
    let head = v(skew, BASE + head_height, skew * 0.6);
    for end in [-1.0_f32, 1.0] {
        let kz = end * (0.1 + reach);
        for side in [-1.0_f32, 1.0] {
            let pivot = v(side * 0.46, BASE + 0.04, end * 0.1);
            let knuckle = v(side * 0.46 + skew * 0.5, BASE + half, kz);
            on!(iron).rod(pivot, knuckle, 0.02, 7);
            on!(iron).rod(knuckle, head + v(side * 0.3, 0.0, end * 0.12), 0.017, 7);
            on!(iron).ball(knuckle, 0.03, 7);
        }
        let k0 = v(-0.46 + skew * 0.5, BASE + half, kz);
        let k1 = v(0.46 + skew * 0.5, BASE + half, kz);
        on!(iron).rod(k0, k1, 0.014, 6);
    }
    // Head: two contact strips with down-turned horns.
    let tilt = if car.wreck { 0.18 } else { 0.0 };
    for dz in [-0.14_f32, 0.14] {
        let c = head + v(0.0, 0.03, dz);
        let a = c + v(-0.55, -0.55 * tilt, 0.0);
        let b = c + v(0.55, 0.55 * tilt, 0.0);
        on!(brass).rod(a, b, 0.016, 7);
        on!(iron).pipe(
            &[a, a + v(-0.16, -0.05, 0.0), a + v(-0.26, -0.18, 0.0)],
            0.013,
            6,
        );
        on!(iron).pipe(
            &[b, b + v(0.16, -0.05, 0.0), b + v(0.26, -0.18, 0.0)],
            0.013,
            6,
        );
    }
    on!(iron).bx(head, v(0.62, 0.03, 0.36));
    // Springs along the base, a fuse box and a lightning arrester with its lead.
    for side in [-1.0_f32, 1.0] {
        for coil in 0..9 {
            on!(rust).torus(
                v(side * 0.32, BASE + 0.05, -0.3 + coil as f32 * 0.07),
                Vec3::Z,
                0.035,
                0.008,
                (8, 4),
            );
        }
    }
    on!(iron).bx(v(0.55, 3.24, 1.55), v(0.34, 0.2, 0.5));
    on!(porcelain).tube(
        v(-0.55, 3.15, 1.5),
        v(-0.55, 3.42, 1.5),
        0.05,
        0.035,
        10,
        true,
    );
    on!(wire).pipe(
        &[
            v(-0.55, 3.42, 1.5),
            v(-0.52, 3.46, 1.0),
            v(-0.5, BASE + 0.03, 0.7),
        ],
        0.012,
        5,
    );
    on!(wire).pipe(
        &[
            v(0.5, BASE + 0.02, 0.75),
            v(0.55, 3.38, 1.1),
            v(0.55, 3.35, 1.3),
        ],
        0.012,
        5,
    );
    let _ = rng;
}
