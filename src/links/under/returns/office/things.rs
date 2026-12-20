//! What was left on the desks and about the floor of the office. Each thing is modelled round
//! the middle of its foot and looks towards `+z`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::stock::{
    ADDER, CARDS, DIAL, LEDGER, MEMO, QUEUE, Set, Stuff, Swatch, TYPEWRITER, spine,
};
use crate::links::meshkit::hash1;

/// A telephone off its hook: the handset hangs at `down`, as seen from the telephone.
pub(super) fn telephone(down: Vec3) -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Cream, |p| {
        // The body rises to the cradle.
        for (size, at) in [
            (Vec3::new(0.21, 0.045, 0.20), Vec3::new(0.0, 0.028, 0.0)),
            (Vec3::new(0.19, 0.045, 0.14), Vec3::new(0.0, 0.066, -0.025)),
            (Vec3::new(0.17, 0.030, 0.075), Vec3::new(0.0, 0.098, -0.045)),
        ] {
            p.block(size, 0.014, at, Quat::IDENTITY);
        }
        for side in [-1.0_f32, 1.0] {
            for z in [-0.075, -0.015] {
                p.block(
                    Vec3::new(0.022, 0.026, 0.014),
                    0.005,
                    Vec3::new(side * 0.066, 0.122, z),
                    Quat::IDENTITY,
                );
            }
        }
    });
    let tilt = Quat::from_rotation_x(-FRAC_PI_2 + 0.62);
    let dial = Vec3::new(0.0, 0.078, 0.062);
    set.dab(Swatch::Cream, |p| {
        p.cone(dial - tilt * Vec3::Z * 0.03, dial, 0.062, 0.056, 24);
    });
    let face = dial + tilt * Vec3::Z * 0.0012;
    let (right, up) = (Vec3::X * 0.053, tilt * Vec3::Y * 0.053);
    set.of(Stuff::Props).dial(face, right, up, 0.0, DIAL);

    // The handset on its side, and the cord it swings on.
    let lie = Quat::from_rotation_z(1.18) * Quat::from_rotation_y(0.5);
    set.dab(Swatch::Cream, |p| {
        let spots = [-0.095, -0.06, 0.0, 0.06, 0.095]
            .map(|x: f32| down + lie * Vec3::new(x, 0.022 - 3.2 * x * x, 0.0));
        p.bent(&spots, 0.014, 10);
        for side in [-1.0_f32, 1.0] {
            let cup = down + lie * Vec3::new(side * 0.095, -0.008, 0.0);
            p.cone(
                cup + lie * Vec3::Y * 0.014,
                cup - lie * Vec3::Y * 0.020,
                0.018,
                0.029,
                16,
            );
        }
    });
    let from = Vec3::new(-0.10, 0.03, 0.03);
    let to = down + lie * Vec3::new(-0.10, 0.004, 0.0);
    let curls = 46;
    let spots: Vec<Vec3> = (0..=curls * 4)
        .map(|k| {
            let t = k as f32 / (curls * 4) as f32;
            let turn = k as f32 / 4.0 * TAU;
            let edge = Vec3::new(from.x - 0.05, from.y - 0.02, from.z);
            let middle = from
                .lerp(edge, (t * 6.0).min(1.0))
                .lerp(to, ((t - 0.12) / 0.88).max(0.0));
            let sag = Vec3::NEG_Y * (0.16 * (t * PI).sin() * t);
            middle + sag + Vec3::new(turn.cos(), 0.35 * turn.sin(), turn.sin()) * 0.008
        })
        .collect();
    set.dab(Swatch::Cream, |p| {
        // In lengths: a pipe through so many points is cut up no finer than it has corners.
        for run in spots.chunks(20).zip(1..) {
            let next = (run.1 * 20).min(spots.len() - 1);
            let mut points = run.0.to_vec();
            points.push(spots[next]);
            p.bent(&points, 0.0022, 4);
        }
    });
    set
}

/// A typewriter with a sheet still in it.
pub(super) fn typewriter() -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Green, |p| {
        p.block(
            Vec3::new(0.38, 0.055, 0.36),
            0.018,
            Vec3::new(0.0, 0.040, 0.0),
            Quat::IDENTITY,
        );
        p.block(
            Vec3::new(0.37, 0.085, 0.17),
            0.026,
            Vec3::new(0.0, 0.092, -0.085),
            Quat::IDENTITY,
        );
        p.block(
            Vec3::new(0.30, 0.016, 0.06),
            0.006,
            Vec3::new(0.0, 0.130, -0.010),
            Quat::from_rotation_x(0.7),
        );
    });
    // Four rows of keys up a slope.
    let slope = Quat::from_rotation_x(-FRAC_PI_2 + 0.36);
    let middle = Vec3::new(0.0, 0.086, 0.088);
    let (right, up) = (Vec3::X * 0.30, slope * Vec3::Y * 0.135);
    set.picture(middle, right, up, TYPEWRITER);
    set.dab(Swatch::Black, |p| {
        for j in 0..4 {
            for i in 0..11 {
                let across = (i as f32 + 0.5) / 11.6 - 0.5 + 0.02 * (j % 3) as f32;
                let key = middle + right * across + up * (0.375 - 0.25 * j as f32);
                p.cone(key, key + slope * Vec3::Z * 0.007, 0.0105, 0.0088, 8);
            }
        }
        let bar = middle - up * 0.60 + Vec3::Y * 0.004;
        p.block(Vec3::new(0.17, 0.012, 0.016), 0.004, bar, slope);
        // The roller, its knobs and the ribbon's two spools.
        p.rod(
            Vec3::new(-0.20, 0.155, -0.10),
            Vec3::new(0.20, 0.155, -0.10),
            0.021,
            14,
        );
        for side in [-1.0_f32, 1.0] {
            let x = side * 0.205;
            p.rod(
                Vec3::new(x, 0.155, -0.10),
                Vec3::new(x + side * 0.024, 0.155, -0.10),
                0.017,
                12,
            );
            p.rod(
                Vec3::new(side * 0.10, 0.134, -0.045),
                Vec3::new(side * 0.10, 0.142, -0.045),
                0.026,
                14,
            );
        }
    });
    let metal = set.of(Stuff::Metal);
    metal.rod(
        Vec3::new(-0.165, 0.181, -0.088),
        Vec3::new(0.165, 0.181, -0.088),
        0.003,
        6,
    );
    metal.bent(
        &[
            Vec3::new(-0.205, 0.165, -0.09),
            Vec3::new(-0.235, 0.185, -0.06),
            Vec3::new(-0.245, 0.200, -0.015),
        ],
        0.004,
        6,
    );
    // The sheet stands up behind the roller and falls back.
    let [x0, y0, x1, y1] = MEMO;
    set.of(Stuff::Props).sheet(4, 8, |u, v| {
        let rise = 0.165 + 0.24 * v;
        let z = -0.122 - 0.07 * v * v - 0.05 * (v - 0.55).max(0.0);
        let p = Vec3::new(0.21 * (u - 0.5), rise - 0.07 * (v - 0.6).max(0.0), z);
        (p, [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v])
    });
    set
}

/// An adding machine whose paper has run out over the edge at `edge` and down to `floor`.
pub(super) fn adding_machine(edge: f32, floor: f32) -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Green, |p| {
        p.block(
            Vec3::new(0.23, 0.065, 0.31),
            0.018,
            Vec3::new(0.0, 0.040, 0.0),
            Quat::IDENTITY,
        );
        p.block(
            Vec3::new(0.22, 0.070, 0.13),
            0.022,
            Vec3::new(0.0, 0.092, -0.085),
            Quat::IDENTITY,
        );
    });
    let slope = Quat::from_rotation_x(-FRAC_PI_2 + 0.16);
    let middle = Vec3::new(0.0, 0.080, 0.065);
    let (right, up) = (Vec3::X * 0.17, slope * Vec3::Y * 0.15);
    set.picture(middle, right, up, ADDER);
    set.dab(Swatch::Cream, |p| {
        for j in 0..5 {
            for i in 0..5 {
                let key =
                    middle + right * ((i as f32 + 0.55) / 5.7 - 0.5) + up * (0.4 - 0.2 * j as f32);
                p.cone(key, key + slope * Vec3::Z * 0.009, 0.0115, 0.0095, 8);
            }
        }
    });
    let metal = set.of(Stuff::Metal);
    metal.bent(
        &[
            Vec3::new(0.115, 0.06, -0.02),
            Vec3::new(0.150, 0.07, -0.02),
            Vec3::new(0.158, 0.13, 0.03),
            Vec3::new(0.158, 0.17, 0.075),
        ],
        0.006,
        8,
    );
    set.dab(Swatch::Black, |p| {
        p.egg(
            Vec3::splat(0.016),
            Vec3::new(0.158, 0.178, 0.084),
            Quat::IDENTITY,
        );
    });
    set.dab(Swatch::White, |p| {
        p.rod(
            Vec3::new(-0.03, 0.155, -0.12),
            Vec3::new(0.03, 0.155, -0.12),
            0.030,
            16,
        );
        // Out of the top, over the front and down in slow curls.
        let spots: Vec<Vec3> = [
            (0.140, -0.070),
            (0.185, -0.020),
            (0.165, 0.060),
            (0.100, 0.150),
            (0.030, 0.210),
            (0.006, edge - 0.03),
            (-0.02, edge + 0.02),
            (-0.16, edge + 0.055),
            (-0.34, edge + 0.020),
            (-0.52, edge + 0.060),
            (floor + 0.02, edge + 0.05),
            (floor + 0.004, edge + 0.16),
            (floor + 0.05, edge + 0.22),
            (floor + 0.09, edge + 0.16),
            (floor + 0.04, edge + 0.12),
            (floor + 0.006, edge + 0.24),
            (floor + 0.004, edge + 0.38),
        ]
        .map(|(y, z)| Vec3::new(0.02 * (z * 9.0).sin(), y, z))
        .to_vec();
        let curve = CatmullRomCurve::new(spots);
        let fine: Vec<Vec3> = (0..=90).map(|k| curve.point(k as f32 / 90.0)).collect();
        p.strap(&fine, Vec3::X, 0.057, 0.0006);
    });
    set
}

/// A desk fan, looking a little to one side.
pub(super) fn fan() -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Teal, |p| {
        p.turned(
            &[
                (0.0, 0.0),
                (0.085, 0.0),
                (0.088, 0.012),
                (0.060, 0.030),
                (0.022, 0.046),
                (0.016, 0.16),
                (0.0, 0.17),
            ],
            22,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        p.turned(
            &[
                (0.0, 0.0),
                (0.030, 0.004),
                (0.046, 0.03),
                (0.046, 0.09),
                (0.030, 0.125),
                (0.0, 0.130),
            ],
            20,
            Vec3::new(0.0, 0.235, -0.115),
            Quat::from_rotation_x(FRAC_PI_2),
        );
        p.rod(
            Vec3::new(0.0, 0.15, 0.0),
            Vec3::new(0.0, 0.205, -0.03),
            0.014,
            10,
        );
        // Three blades.
        for k in 0..3 {
            let turn = Quat::from_rotation_z(k as f32 / 3.0 * TAU + 0.3);
            p.sheet(5, 5, |u, v| {
                let r = 0.022 + 0.108 * v;
                let a = (u - 0.5) * (1.25 - 0.25 * v);
                let q = Vec3::new(a.sin() * r, a.cos() * r, 0.036 + 0.030 * (u - 0.5));
                (Vec3::new(0.0, 0.235, 0.0) + turn * q, [u * 0.1, v * 0.1])
            });
        }
    });
    let hub = Vec3::new(0.0, 0.235, 0.0);
    let metal = set.of(Stuff::Metal);
    for (z, r) in [(0.002, 0.150), (0.036, 0.158), (0.070, 0.150)] {
        metal.ring(hub + Vec3::Z * z, Vec3::Z, r, 0.0026);
    }
    metal.ring(hub + Vec3::Z * 0.086, Vec3::Z, 0.045, 0.0022);
    metal.rod(hub + Vec3::Z * 0.080, hub + Vec3::Z * 0.090, 0.022, 14);
    for k in 0..26 {
        let a = k as f32 / 26.0 * TAU;
        let way = Vec3::new(a.sin(), a.cos(), 0.0);
        metal.bent(
            &[
                hub + way * 0.020 + Vec3::Z * 0.088,
                hub + way * 0.10 + Vec3::Z * 0.084,
                hub + way * 0.150 + Vec3::Z * 0.060,
                hub + way * 0.158 + Vec3::Z * 0.036,
                hub + way * 0.146 + Vec3::Z * 0.004,
            ],
            0.0013,
            3,
        );
    }
    set
}

/// Box files in a row, from the `first` of the sheet's spines on; every last one leans.
pub(super) fn files(first: usize, many: usize) -> Set {
    let mut set = Set::new();
    let wide = 0.076;
    for k in 0..many {
        let size = Vec3::new(wide, 0.36, 0.26);
        let last = k + 1 == many;
        let turn = Quat::from_rotation_z(if last { 0.22 } else { 0.0 });
        let x = wide * 1.03 * (k as f32 + 0.5) + if last { -0.074 } else { 0.0 };
        let at = Vec3::new(
            x,
            size.y * 0.5 + if last { 0.008 } else { 0.0 },
            -0.004 * hash1(k as u32, first as u32),
        );
        let swatch = [
            Swatch::Navy,
            Swatch::Red,
            Swatch::Teal,
            Swatch::Navy,
            Swatch::Green,
            Swatch::Red,
        ][(first + k) % 6];
        let last_at = if last { at - Vec3::X * 0.0 } else { at };
        set.dab(swatch, |p| {
            p.cuboid(size, last_at, turn);
        });
        let face = last_at + Vec3::Z * (size.z * 0.5 + 0.0012);
        set.picture(
            face,
            turn * Vec3::X * wide * 0.98,
            turn * Vec3::Y * size.y,
            spine(first + k),
        );
    }
    set
}

/// Paper lying about within `spread`, its middle at the origin.
pub(super) fn papers(many: u32, spread: Vec2, seed: u32) -> Set {
    let mut set = Set::new();
    for k in 0..many {
        let r = |n: u32| hash1(k * 4 + n, seed) - 0.5;
        let turn = Quat::from_rotation_y(2.4 * r(0));
        let at = Vec3::new(spread.x * r(1), 0.0015 + 0.0012 * k as f32, spread.y * r(2));
        let (part, size) = match k % 4 {
            0 => (LEDGER, Vec2::new(0.21, 0.30)),
            3 => (CARDS[(k / 4 % 2) as usize], Vec2::new(0.14, 0.10)),
            _ => (MEMO, Vec2::new(0.21, 0.30)),
        };
        let [x0, y0, x1, y1] = part;
        let curl = 0.02 * (r(3) + 0.5);
        set.of(Stuff::Props).sheet(4, 5, |u, v| {
            let up = curl * ((u + v - 1.0).max(0.0)).powi(2);
            let p = Vec3::new(size.x * (u - 0.5), up, size.y * (0.5 - v));
            (at + turn * p, [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v])
        });
    }
    set
}

/// A mug.
pub(super) fn mug() -> Set {
    let mut set = Set::new();
    set.dab(Swatch::White, |p| {
        p.turned(
            &[
                (0.0, 0.0),
                (0.036, 0.0),
                (0.040, 0.006),
                (0.040, 0.092),
                (0.036, 0.092),
                (0.035, 0.060),
                (0.0, 0.060),
            ],
            20,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        p.bent(
            &[
                Vec3::new(0.038, 0.076, 0.0),
                Vec3::new(0.064, 0.072, 0.0),
                Vec3::new(0.066, 0.036, 0.0),
                Vec3::new(0.038, 0.022, 0.0),
            ],
            0.0055,
            8,
        );
    });
    set.dab(Swatch::Umber, |p| {
        p.rod(Vec3::Y * 0.058, Vec3::Y * 0.063, 0.0345, 18);
    });
    set
}

/// A cardboard box with its flaps open and files in it.
pub(super) fn carton(seed: u32) -> Set {
    let mut set = Set::new();
    let size = Vec3::new(0.42, 0.30, 0.32);
    set.dab(Swatch::Card, |p| {
        for side in [-1.0_f32, 1.0] {
            let x = Vec3::X * (side * (size.x * 0.5));
            let z = Vec3::Z * (side * (size.z * 0.5));
            let up = Vec3::Y * (size.y * 0.5);
            p.cuboid(Vec3::new(0.005, size.y, size.z), up + x, Quat::IDENTITY);
            p.cuboid(Vec3::new(size.x, size.y, 0.005), up + z, Quat::IDENTITY);
            let flap = side * (1.0 + 0.7 * hash1(seed, 4));
            p.cuboid(
                Vec3::new(size.x, 0.15, 0.004),
                Vec3::Y * (size.y + 0.07 * flap.cos().abs()) + z * (1.0 + 0.42 * flap.abs().sin()),
                Quat::from_rotation_x(flap),
            );
        }
        p.cuboid(
            Vec3::new(size.x, 0.005, size.z),
            Vec3::Y * 0.003,
            Quat::IDENTITY,
        );
    });
    for k in 0..9 {
        let swatch = [Swatch::Manila, Swatch::White, Swatch::Teal, Swatch::Manila][k as usize % 4];
        let tall = 0.26 + 0.06 * hash1(k, seed);
        let z = -0.12 + 0.028 * k as f32;
        set.dab(swatch, |p| {
            p.cuboid(
                Vec3::new(0.34, tall, 0.012),
                Vec3::new(0.01 * hash1(k, seed + 1), tall * 0.5 + 0.01, z),
                Quat::from_rotation_x(-0.10),
            );
        });
    }
    set
}

/// A bin of wire and tin with paper in it.
pub(super) fn bin() -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Charcoal, |p| {
        p.turned(
            &[
                (0.0, 0.0),
                (0.115, 0.0),
                (0.118, 0.006),
                (0.145, 0.30),
                (0.149, 0.304),
                (0.140, 0.302),
                (0.112, 0.012),
                (0.0, 0.012),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    set.dab(Swatch::White, |p| {
        for k in 0..7 {
            let a = k as f32 * 2.4;
            let r = 0.07 * hash1(k, 12);
            let at = Vec3::new(a.cos() * r, 0.25 + 0.06 * hash1(k, 13), a.sin() * r);
            let mut ball = relic::core::sphere_mesh(0.045, 5, 7);
            for (n, v) in ball.vertices.iter_mut().enumerate() {
                let crush = 0.78 + 0.4 * hash1(n as u32, 14 + k);
                v.pos = v.pos.map(|c| c * crush);
            }
            p.add(&ball, Mat4::from_translation(at));
        }
    });
    set
}

/// A post with a notice on it, for people to stand behind.
pub(super) fn queue_post() -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Black, |p| {
        p.turned(
            &[
                (0.0, 0.0),
                (0.155, 0.0),
                (0.155, 0.010),
                (0.140, 0.022),
                (0.030, 0.040),
                (0.0, 0.042),
            ],
            28,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    let metal = set.of(Stuff::Metal);
    metal.rod(Vec3::Y * 0.03, Vec3::Y * 1.05, 0.019, 16);
    metal.egg(
        Vec3::new(0.026, 0.020, 0.026),
        Vec3::Y * 1.06,
        Quat::IDENTITY,
    );
    let lean = Quat::from_rotation_x(-0.12);
    let middle = Vec3::new(0.0, 1.22, 0.0);
    set.dab(Swatch::Charcoal, |p| {
        p.block(Vec3::new(0.335, 0.395, 0.012), 0.004, middle, lean);
    });
    let face = middle + lean * Vec3::Z * 0.0072;
    set.picture(face, Vec3::X * 0.315, lean * Vec3::Y * 0.372, QUEUE);
    set
}
