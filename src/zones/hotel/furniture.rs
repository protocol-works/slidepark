//! Furniture, everything standing on its own floor at the origin with its front towards `+Z`.

mod china;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

pub use china::{POT, cup, teapot};

use super::kit::{Place, Skin, hash};
use super::slab::Slab;
use crate::interact::kit::Parts;

const FLAT: Quat = Quat::IDENTITY;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A turned leg from the floor to `top`.
fn leg(parts: &mut Parts, at: Vec3, top: f32, thick: f32) {
    let r = |k: f32, y: f32| (thick * k, top * y);
    parts.turned(
        &[
            r(0.6, 0.0),
            r(0.75, 0.04),
            r(0.55, 0.1),
            r(0.7, 0.4),
            r(1.0, 0.72),
            r(0.7, 0.78),
            r(1.05, 0.84),
            r(1.05, 1.0),
        ],
        12,
        at,
        FLAT,
    );
}

/// A square table with a cloth that hangs over it.
pub fn table(place: &mut Place<'_>, wide: f32, deep: f32, high: f32) {
    place.of(Skin::Wood, |p| {
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            leg(
                p,
                v(x * (wide * 0.5 - 0.06), 0.0, z * (deep * 0.5 - 0.06)),
                high - 0.03,
                0.03,
            );
        }
        p.slab(v(wide, 0.035, deep), 0.01, v(0.0, high - 0.018, 0.0), FLAT);
    });
}

/// A cloth over a round table that reaches almost to the floor, in folds.
pub fn round_table(place: &mut Place<'_>, radius: f32, high: f32) {
    place.of(Skin::Linen, |p| {
        p.sheet(72, 14, |u, w| {
            let a = -u * TAU;
            let over = ((w - 0.35) / 0.65).max(0.0);
            let flat = (w / 0.35).clamp(0.05, 1.0);
            let fold = 0.055 * over * (a * 11.0).sin() + 0.02 * over * (a * 5.0 + 1.0).sin();
            let r = radius * flat + 0.02 * over + fold;
            let y = high - (high - 0.1) * over;
            (v(a.cos() * r, y, a.sin() * r), [a * radius, w])
        });
        // A second cloth over it, with points, and a cord along its edge.
        let hem = |a: f32| 0.17 + 0.05 * (a * 8.0).sin().abs();
        let skirt = |a: f32, w: f32| {
            let r = radius * w.min(0.5) * 2.0 + 0.012 + 0.03 * (w - 0.5).max(0.0) * 2.0;
            let r = r + 0.012 * (a * 16.0).sin() * (w - 0.5).max(0.0) * 2.0;
            let y = high + 0.004 - hem(a) * ((w - 0.5).max(0.0) * 2.0);
            v(a.cos() * r, y, a.sin() * r)
        };
        p.sheet(96, 10, |u, w| {
            let a = -u * TAU;
            (skirt(a, w.max(0.02)), [a * radius, w])
        });
        let edge: Vec<Vec3> = (0..=96_u8)
            .map(|k| skirt(f32::from(k) / 96.0 * TAU, 1.0))
            .collect();
        p.bent(&edge, 0.005, 5);
    });
    place.of(Skin::Wood, |p| {
        p.turned(
            &[(0.2, 0.0), (0.2, 0.03), (0.04, 0.1), (0.04, high - 0.05)],
            14,
            Vec3::ZERO,
            FLAT,
        );
    });
}

/// A dining chair with a padded seat 45 cm up.
pub fn chair(place: &mut Place<'_>) {
    place.of(Skin::Wood, |p| {
        for x in [-0.19_f32, 0.19] {
            leg(p, v(x, 0.0, 0.19), 0.42, 0.022);
            p.bent(
                &[
                    v(x, 0.0, -0.24),
                    v(x, 0.42, -0.19),
                    v(x, 0.7, -0.21),
                    v(x * 0.92, 0.98, -0.27),
                ],
                0.018,
                8,
            );
        }
        p.slab(v(0.42, 0.05, 0.42), 0.012, v(0.0, 0.405, 0.0), FLAT);
        for (y, z, high) in [(0.95, -0.265, 0.09), (0.68, -0.21, 0.045)] {
            p.slab(
                v(0.36, high, 0.022),
                0.008,
                v(0.0, y, z),
                Quat::from_rotation_x(-0.18),
            );
        }
    });
    place.of(Skin::Velvet, |p| {
        p.slab(v(0.41, 0.07, 0.41), 0.03, v(0.0, 0.445, 0.0), FLAT);
    });
}

/// A club chair, or with `seats` more than one a sofa.
pub fn armchair(place: &mut Place<'_>, seats: u32, skin: Skin) {
    let wide = 0.56 * seats as f32;
    place.of(skin, |p| {
        p.slab(v(wide + 0.3, 0.26, 0.74), 0.05, v(0.0, 0.2, 0.0), FLAT);
        for k in 0..seats {
            let x = (k as f32 + 0.5) * 0.56 - wide * 0.5;
            p.slab(v(0.54, 0.16, 0.6), 0.06, v(x, 0.38, 0.05), FLAT);
            p.slab(
                v(0.54, 0.5, 0.17),
                0.07,
                v(x, 0.68, -0.24),
                Quat::from_rotation_x(-0.16),
            );
        }
        p.slab(
            v(wide + 0.26, 0.62, 0.16),
            0.07,
            v(0.0, 0.52, -0.34),
            Quat::from_rotation_x(-0.16),
        );
        for side in [-1.0_f32, 1.0] {
            let x = side * (wide * 0.5 + 0.08);
            p.slab(v(0.17, 0.42, 0.72), 0.05, v(x, 0.36, 0.0), FLAT);
            p.rod(v(x, 0.57, -0.33), v(x, 0.57, 0.37), 0.095, 18);
        }
    });
    place.of(Skin::Wood, |p| {
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            p.cone(
                v(x * wide * 0.5, 0.0, z * 0.3),
                v(x * wide * 0.5, 0.08, z * 0.3),
                0.02,
                0.032,
                10,
            );
        }
    });
}

/// A chest with `rows` drawers.
pub fn chest(place: &mut Place<'_>, wide: f32, high: f32, rows: u32) {
    place.of(Skin::Wood, |p| {
        p.slab(
            v(wide, high - 0.1, 0.44),
            0.012,
            v(0.0, high * 0.5 + 0.03, 0.0),
            FLAT,
        )
        .slab(v(wide + 0.05, 0.03, 0.49), 0.01, v(0.0, high, 0.0), FLAT);
        let row = (high - 0.16) / rows as f32;
        for k in 0..rows {
            let y = 0.12 + (k as f32 + 0.5) * row;
            p.slab(
                v(wide - 0.08, row - 0.03, 0.02),
                0.006,
                v(0.0, y, 0.225),
                FLAT,
            );
        }
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            leg(p, v(x * (wide * 0.5 - 0.05), 0.0, z * 0.17), 0.09, 0.03);
        }
    });
    place.of(Skin::Brass, |p| {
        let row = (high - 0.16) / rows as f32;
        for k in 0..rows {
            let y = 0.12 + (k as f32 + 0.5) * row;
            for x in [-wide * 0.25, wide * 0.25] {
                p.knob(Vec3::splat(0.014), v(x, y, 0.245), FLAT);
            }
        }
    });
}

/// Shelves full of books, some of them leaning.
pub fn books(place: &mut Place<'_>, wide: f32, high: f32, salt: u32) {
    let rows = (high / 0.36) as u32;
    let row = high / rows as f32;
    place.of(Skin::Wood, |p| {
        for x in [-wide * 0.5, wide * 0.5] {
            p.slab(v(0.035, high, 0.28), 0.006, v(x, high * 0.5, 0.0), FLAT);
        }
        for k in 0..=rows {
            p.slab(
                v(wide, 0.028, 0.28),
                0.006,
                v(0.0, k as f32 * row + 0.014, 0.0),
                FLAT,
            );
        }
        p.cuboid(v(wide, high, 0.012), v(0.0, high * 0.5, -0.134), FLAT);
        p.slab(
            v(wide + 0.08, 0.05, 0.32),
            0.015,
            v(0.0, high + 0.03, 0.0),
            FLAT,
        );
    });
    for (n, skin) in [Skin::Leather, Skin::Paper, Skin::Velvet, Skin::Wood]
        .into_iter()
        .enumerate()
    {
        place.of(skin, |p| {
            for k in 0..rows {
                let mut x = -wide * 0.5 + 0.03;
                let mut i = 0;
                while x < wide * 0.5 - 0.09 {
                    let id = salt + k * 97 + i * 7;
                    let thick = 0.018 + 0.032 * hash(id, 1);
                    let tall = (0.17 + 0.09 * hash(id, 2)).min(row - 0.05);
                    let gap = hash(id, 3) > 0.93;
                    if !gap && (hash(id, 4) * 4.0) as usize % 4 == n {
                        let lean = if hash(id, 5) > 0.9 { 0.16 } else { 0.0 };
                        p.slab(
                            v(thick, tall, 0.16 + 0.04 * hash(id, 6)),
                            0.004,
                            v(x + thick * 0.5, k as f32 * row + 0.03 + tall * 0.5, 0.02),
                            Quat::from_rotation_z(lean),
                        );
                    }
                    x += thick + if gap { 0.1 } else { 0.002 };
                    i += 1;
                }
            }
        });
    }
}

/// A picture in a gilt frame on the wall behind.
pub fn picture(place: &mut Place<'_>, at: Vec3, wide: f32, high: f32, skin: Skin) {
    place.of(Skin::Brass, |p| {
        for (size, dx, dy) in [
            (v(wide + 0.1, 0.055, 0.035), 0.0, high * 0.5 + 0.02),
            (v(wide + 0.1, 0.055, 0.035), 0.0, -high * 0.5 - 0.02),
            (v(0.055, high + 0.1, 0.035), wide * 0.5 + 0.02, 0.0),
            (v(0.055, high + 0.1, 0.035), -wide * 0.5 - 0.02, 0.0),
        ] {
            p.slab(size, 0.012, at + v(dx, dy, 0.02), FLAT);
        }
    });
    place.of(skin, |p| {
        p.sheet(1, 1, |a, b| {
            let from = at + v((a - 0.5) * wide, (b - 0.5) * high, 0.012);
            (from, [0.18 + 0.45 * a, 0.7 - 0.35 * b])
        });
    });
}

/// A curtain on a rod at `high`, drawn to both sides of an opening `wide` across.
pub fn curtains(place: &mut Place<'_>, wide: f32, high: f32) {
    place.of(Skin::Curtain, |p| {
        for side in [-1.0_f32, 1.0] {
            p.sheet(36, 10, |a, b| {
                // Tied back at the height of a hand.
                let tie = (-((b - 0.36) / 0.13).powi(2)).exp();
                let full = 0.44 * (1.0 - 0.55 * tie);
                let x = side * (wide * 0.5 - a * full);
                let fold = 0.045 * (a * 34.0).sin() * (1.0 - 0.5 * tie);
                (
                    v(x, 0.02 + b * (high - 0.02), 0.05 + fold),
                    [a * 1.1, -b * high],
                )
            });
        }
    });
    place.of(Skin::Brass, |p| {
        p.rod(
            v(-wide * 0.5 - 0.1, high, 0.05),
            v(wide * 0.5 + 0.1, high, 0.05),
            0.018,
            12,
        );
        for side in [-1.0_f32, 1.0] {
            p.knob(
                Vec3::splat(0.036),
                v(side * (wide * 0.5 + 0.12), high, 0.05),
                FLAT,
            );
            p.ring(
                v(side * (wide * 0.5 - 0.1), 0.38 * high, 0.05),
                Vec3::Y,
                0.11,
                0.012,
            );
        }
    });
}

/// A window with nothing behind it but a lamp, in 1936, and the sky today.
pub fn window(place: &mut Place<'_>, at: Vec3, wide: f32, high: f32) {
    place.of(Skin::Marble, |p| {
        for (size, dx, dy) in [
            (v(wide + 0.24, 0.1, 0.09), 0.0, high * 0.5 + 0.05),
            (v(wide + 0.3, 0.07, 0.15), 0.0, -high * 0.5 - 0.035),
            (v(0.1, high, 0.08), wide * 0.5 + 0.05, 0.0),
            (v(0.1, high, 0.08), -wide * 0.5 - 0.05, 0.0),
        ] {
            p.slab(size, 0.014, at + v(dx, dy, 0.03), FLAT);
        }
    });
    place.of(Skin::Wood, |p| {
        p.cuboid(v(0.035, high, 0.03), at + v(0.0, 0.0, 0.025), FLAT);
        for k in [-1.0_f32, 1.0] {
            p.cuboid(
                v(wide, 0.03, 0.03),
                at + v(0.0, k * high / 6.0, 0.025),
                FLAT,
            );
        }
    });
    place.of(Skin::Sky, |p| {
        p.sheet(1, 1, |a, b| {
            let to = at + v((a - 0.5) * wide, (b - 0.5) * high, 0.008);
            (to, [0.3 + 0.2 * a, 0.55 - 0.3 * b])
        });
    });
}

/// A sconce on the wall behind: stepped Art Deco brass backplate, arm, collar, and fluted globe.
pub fn sconce(place: &mut Place<'_>, at: Vec3) {
    place.of(Skin::Brass, |p| {
        // Stepped Art Deco backplate + escutcheon + curved arm + shade collar.
        p.slab(v(0.088, 0.155, 0.014), 0.004, at + Vec3::Z * 0.007, FLAT)
            .slab(v(0.056, 0.115, 0.012), 0.004, at + Vec3::Z * 0.018, FLAT)
            .bent(
                &[at + Vec3::Z * 0.02, at + v(0.0, -0.045, 0.09), at + v(0.0, 0.045, 0.13)],
                0.009,
                8,
            )
            .turned(
                &[(0.016, 0.0), (0.042, 0.015), (0.044, 0.032), (0.036, 0.04)],
                16,
                at + v(0.0, 0.015, 0.13),
                FLAT,
            );
    });
    place.of(Skin::Lamp, |p| {
        // Stepped Art Deco ribbed glass shade.
        p.turned(
            &[
                (0.034, 0.0),
                (0.068, 0.055),
                (0.062, 0.065),
                (0.082, 0.115),
                (0.076, 0.125),
                (0.088, 0.155),
            ],
            20,
            at + v(0.0, 0.04, 0.13),
            FLAT,
        );
    });
}

/// A lamp on a table or, `high`, on the floor.
pub fn lamp(place: &mut Place<'_>, at: Vec3, high: f32) {
    lamp_of(place, Skin::Brass, at, high);
}

/// A lamp with a foot of `skin`, stepped Art Deco base, and brass finial.
pub fn lamp_of(place: &mut Place<'_>, skin: Skin, at: Vec3, high: f32) {
    let wide = 0.10 + 0.05 * high;
    place.of(skin, |p| {
        p.turned(
            &[
                (0.10, 0.0),
                (0.096, 0.018),
                (0.072, 0.024),
                (0.066, 0.042),
                (0.030, 0.058),
                (0.020, 0.10),
                (0.014, high - 0.04),
            ],
            16,
            at,
            FLAT,
        );
    });
    place.of(Skin::Brass, |p| {
        // Finial cap over the pleated shade.
        p.turned(
            &[(0.016, 0.0), (0.008, 0.016), (0.013, 0.03), (0.001, 0.046)],
            12,
            at + Vec3::Y * (high + wide * 0.84),
            FLAT,
        );
    });
    place.of(Skin::Lamp, |p| {
        p.turned(
            &[(wide, 0.0), (wide * 0.55, wide * 1.25)],
            26,
            at + Vec3::Y * (high - wide * 0.4),
            FLAT,
        );
    });
}

/// A cast-iron 1930s hotel steam radiator with ribbed columns and a brass valve wheel.
pub fn radiator(place: &mut Place<'_>, ribs: u32) {
    let pitch = 0.068;
    let span = (ribs.saturating_sub(1) as f32) * pitch;
    place.of(Skin::Iron, |p| {
        for k in 0..ribs {
            let x = k as f32 * pitch - span * 0.5;
            p.slab(v(0.038, 0.62, 0.14), 0.014, v(x, 0.37, 0.0), FLAT);
            if k == 0 || k + 1 == ribs {
                p.rod(v(x, 0.0, 0.0), v(x, 0.08, 0.0), 0.018, 8);
            }
        }
        for y in [0.13_f32, 0.60] {
            p.rod(
                v(-span * 0.5 - 0.02, y, 0.0),
                v(span * 0.5 + 0.02, y, 0.0),
                0.02,
                10,
            );
        }
    });
    place.of(Skin::Brass, |p| {
        let vx = span * 0.5 + 0.065;
        p.rod(v(span * 0.5 + 0.01, 0.13, 0.0), v(vx, 0.13, 0.0), 0.012, 8)
            .rod(v(vx, 0.0, 0.0), v(vx, 0.20, 0.0), 0.011, 8)
            .ring(v(vx, 0.21, 0.0), Vec3::Y, 0.032, 0.007);
    });
}

/// A bottle.
pub fn bottle(p: &mut Parts, at: Vec3, high: f32) {
    p.turned(
        &[
            (0.001, 0.0),
            (0.036, 0.0),
            (0.038, 0.01),
            (0.038, high * 0.58),
            (0.014, high * 0.76),
            (0.013, high * 0.96),
            (0.017, high * 0.965),
            (0.017, high),
            (0.001, high),
        ],
        14,
        at,
        FLAT,
    );
}

/// A clock in a tall case.
pub fn clock(place: &mut Place<'_>) {
    place.of(Skin::Wood, |p| {
        p.slab(v(0.5, 0.42, 0.32), 0.015, v(0.0, 0.21, 0.0), FLAT)
            .slab(v(0.36, 0.95, 0.24), 0.012, v(0.0, 0.88, 0.0), FLAT)
            .slab(v(0.5, 0.5, 0.3), 0.015, v(0.0, 1.6, 0.0), FLAT)
            .slab(v(0.56, 0.05, 0.35), 0.015, v(0.0, 1.87, 0.0), FLAT);
    });
    place.of(Skin::Paper, |p| {
        p.dial(
            v(0.0, 1.6, 0.153),
            Vec3::X * 0.19,
            Vec3::Y * 0.19,
            0.0,
            [0.0, 0.0, 0.2, 0.2],
        );
    });
    place.of(Skin::Black, |p| {
        for k in 0..12_u8 {
            let a = f32::from(k) / 12.0 * TAU;
            let way = v(a.sin(), a.cos(), 0.0);
            p.rod(
                v(0.0, 1.6, 0.156) + way * 0.145,
                v(0.0, 1.6, 0.156) + way * 0.17,
                0.005,
                6,
            );
        }
        p.rod(v(0.0, 1.6, 0.16), v(0.07, 1.67, 0.16), 0.006, 6).rod(
            v(0.0, 1.6, 0.16),
            v(-0.04, 1.74, 0.16),
            0.004,
            6,
        );
    });
    place.of(Skin::Brass, |p| {
        p.ring(v(0.0, 1.6, 0.156), Vec3::Z, 0.195, 0.01)
            .rod(v(0.0, 1.2, 0.125), v(0.0, 0.62, 0.125), 0.005, 6)
            .turned(
                &[(0.001, -0.01), (0.07, -0.006), (0.07, 0.006), (0.001, 0.01)],
                24,
                v(0.0, 0.6, 0.13),
                Quat::from_rotation_x(FRAC_PI_2),
            );
    });
}

/// A palm in a brass pot, such as every hotel has.
pub fn parlour_palm(place: &mut Place<'_>, high: f32, salt: u32) {
    place.of(Skin::Brass, |p| {
        p.turned(
            &[
                (0.13, 0.0),
                (0.17, 0.04),
                (0.19, 0.2),
                (0.165, 0.3),
                (0.185, 0.32),
                (0.16, 0.3),
            ],
            24,
            Vec3::ZERO,
            FLAT,
        );
    });
    place.of(Skin::Husk, |p| {
        p.turned(&[(0.16, 0.28), (0.001, 0.29)], 16, Vec3::ZERO, FLAT);
        p.rod(Vec3::Y * 0.25, Vec3::Y * (high * 0.45), 0.02, 8);
    });
    place.of(Skin::Frond, |p| {
        super::palm::crown(p, Vec3::Y * (high * 0.45), 9, high * 0.55, salt);
    });
}

/// Leaves and plaster that ninety autumns blew into a corner.
pub fn litter(p: &mut Parts, wide: f32, deep: f32, count: u32, salt: u32) {
    for k in 0..count {
        let h = |s: u32| hash(k, salt + s);
        let at = v(
            (h(1) - 0.5) * wide,
            0.006 + 0.012 * h(2),
            (h(3) - 0.5) * deep,
        );
        let size = 0.03 + 0.09 * h(4) * h(4);
        p.cuboid(
            v(size, 0.004 + 0.02 * h(5), size * (0.5 + 0.6 * h(6))),
            at,
            Quat::from_rotation_y(h(7) * PI) * Quat::from_rotation_x((h(8) - 0.5) * 0.5),
        );
    }
}

/// Ivy hanging `long` metres from an edge `wide` across.
pub fn ivy(p: &mut Parts, at: Vec3, along: Vec3, out: Vec3, long: f32, salt: u32) {
    let shift = hash(salt, 3);
    let wide = along.length();
    // Strands of their own length each, that hang apart and draw together below.
    let many = (wide / 0.42).ceil().max(2.0) as u32;
    for k in 0..many {
        let h = |s: u32| hash(k, salt * 7 + s);
        let middle = (k as f32 + 0.5 + 0.5 * (h(1) - 0.5)) / many as f32 - 0.5;
        let own = long * (0.35 + 0.75 * h(2));
        let half = 0.17 + 0.13 * h(3);
        p.sheet(2, 5, |a, b| {
            let side = (a - 0.5) * 2.0;
            let narrow = half * (1.0 - 0.55 * b);
            let sway = 0.07 * (b * 5.0 + h(4) * 6.0).sin() * b;
            let bulge = 0.09 * (b * PI).sin() + 0.05 * h(5) + 0.03 * (1.0 - side * side);
            let to = at + along * middle + along / wide * (side * narrow + sway)
                - Vec3::Y * (own * b)
                + out * (0.03 + bulge);
            // As much of the picture as there is of it, so that no leaf is longer than it is wide.
            let u = shift + h(6) + side * narrow / 2.4;
            (to, [u, 0.02 + (h(7) * 0.3 + b * own / 2.4).min(0.95)])
        });
    }
}
