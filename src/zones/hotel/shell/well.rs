//! The well: its walls and columns, the gallery with its balustrade, the skylight, and the stairs
//! that are only a flat.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::kit::{Kind, Set, Skin, When, quad, step, without};
use super::super::plan::{
    BACK, CEILING, EDGE, FLOORS, FRONT, GALLERY, GAP, LIP, RAIL, SOUTH, WIDE,
};
use super::super::slab::Slab;
use crate::interact::kit::Parts;
use super::{SKIM, SKYLIGHT};
use crate::zone::Collider;

/// The four walls round the stairwell and its floor.
pub(super) fn well(set: &mut Set) {
    set.block(
        Skin::Black,
        Vec3::new(-WIDE - 0.3, -0.4, BACK - 0.3),
        Vec3::new(WIDE + 0.3, -0.02, SOUTH + 0.3),
    );
    let flat = |at: Vec3| [at.x, at.z];
    let mut place = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    place.of(Skin::Checker, |parts| {
        quad(
            parts,
            Vec3::new(-WIDE, 0.0, SOUTH),
            (Vec3::X * (WIDE * 2.0), Vec3::Z * (FRONT - SOUTH)),
            flat,
        );
    });
    set.solid.push(Collider::aabb(
        Vec3::new(-WIDE, -0.4, BACK),
        Vec3::new(WIDE, 0.0, SOUTH),
    ));
    // Nobody climbs back into the slide they came by: there is no floor in it.
    set.solid.push(Collider::aabb(
        Vec3::new(LIP.x - 1.0, 0.0, SOUTH + 0.02),
        Vec3::new(LIP.x + 1.0, LIP.y + 1.0, SOUTH + 0.3),
    ));
    for side in [-1.0_f32, 1.0] {
        set.block(
            Skin::Plaster,
            Vec3::new(side * (WIDE + 0.15) - 0.15, 0.0, BACK),
            Vec3::new(side * (WIDE + 0.15) + 0.15, CEILING, SOUTH),
        );
        // Marble to the hip, paper to the height of the gallery, plaster over that.
        let x = side * (WIDE - SKIM);
        let mut place = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
        let uv = |at: Vec3| [at.z, -at.y];
        let (a, b) = if side > 0.0 {
            (SOUTH, FRONT)
        } else {
            (FRONT, SOUTH)
        };
        for (skin, low, high, off) in [
            (Skin::Marble, 0.0, 1.1, 0.02),
            (Skin::Wallpaper, 1.1, 4.4, 0.0),
        ] {
            place.of(skin, |parts| {
                quad(
                    parts,
                    Vec3::new(x - side * off, low, b),
                    (Vec3::Z * (a - b), Vec3::Y * (high - low)),
                    uv,
                );
            });
        }
        place.of(Skin::Marble, |parts| {
            for (y, high, deep) in [
                (0.09, 0.18, 0.05),
                (1.12, 0.07, 0.07),
                (4.42, 0.12, 0.08),
                (4.56, 0.2, 0.05),
                (7.56, 0.16, 0.06),
                (10.98, 0.2, 0.10),
            ] {
                parts.slab(
                    Vec3::new(deep, high, SOUTH - FRONT),
                    0.014,
                    Vec3::new(side * (WIDE - deep * 0.5), y, (SOUTH + FRONT) * 0.5),
                    Quat::IDENTITY,
                );
            }
            // Where the front of the house meets the well.
            parts.slab(
                Vec3::new(0.16, CEILING, 0.3),
                0.02,
                Vec3::new(side * (WIDE - 0.08), CEILING * 0.5, FRONT + 0.05),
                Quat::IDENTITY,
            );
            // Pilasters up the plaster.
            for z in [-4.2_f32, -0.6, 3.0] {
                for (wide, deep) in [(0.5, 0.05), (0.34, 0.08)] {
                    parts.slab(
                        Vec3::new(deep, 6.3, wide),
                        0.012,
                        Vec3::new(side * (WIDE - deep * 0.5), 7.78, z),
                        Quat::IDENTITY,
                    );
                }
            }
        });
    }
    // The wall behind the arrival, round the lip of the slide.
    let (r, y) = (1.02, LIP.y);
    for (a, b) in without(
        (Vec2::new(-WIDE, 0.0), Vec2::new(WIDE, CEILING)),
        Some((Vec2::new(-r, y - r), Vec2::new(r, y + r))),
    ) {
        set.block(
            Skin::Plaster,
            Vec3::new(a.x, a.y, SOUTH),
            Vec3::new(b.x, b.y, SOUTH + 0.3),
        );
    }
    let mut place = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    let uv = |at: Vec3| [at.x, -at.y];
    for (skin, low, high, off) in [
        (Skin::Marble, 0.0, 1.1, 0.02),
        (Skin::Wallpaper, 1.1, 4.4, 0.0),
        (Skin::Wood, GALLERY, GALLERY + 1.0, 0.02),
        (Skin::Wallpaper, GALLERY + 1.0, 9.2, 0.0),
    ] {
        let hole = (low < 4.0).then_some((Vec2::new(-1.1, -1.0), Vec2::new(1.1, 2.3)));
        for (a, b) in without((Vec2::new(-WIDE, low), Vec2::new(WIDE, high)), hole) {
            place.of(skin, |parts| {
                quad(
                    parts,
                    Vec3::new(b.x, a.y, SOUTH - SKIM - off),
                    (Vec3::X * (a.x - b.x), Vec3::Y * (b.y - a.y)),
                    uv,
                );
            });
        }
    }
    place.of(Skin::Marble, |parts| {
        for (y, high, deep) in [
            (0.09, 0.18, 0.05),
            (1.12, 0.07, 0.07),
            (GALLERY + 0.08, 0.16, 0.05),
            (GALLERY + 1.0, 0.06, 0.07),
            (9.24, 0.16, 0.08),
        ] {
            for (a, b) in [(-WIDE, -1.2), (1.2, WIDE)] {
                parts.slab(
                    Vec3::new(b - a, high, deep),
                    0.014,
                    Vec3::new((a + b) * 0.5, y, SOUTH - deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        }
    });
}

/// How the walls over the paper look from behind the set: canvas on frames, with braces, and what
/// the carpenters wrote on it.
pub(super) fn flats(set: &mut Set) {
    let (low, high) = (4.68, CEILING - 0.05);
    let ends = [-4.45_f32, -2.42, -0.6, 1.2, 3.0, 4.35];
    for side in [-1.0_f32, 1.0] {
        let x = side * (WIDE - 0.03);
        let mut place = set.at(Mat4::IDENTITY, Kind::Prop, When::Film);
        place.of(Skin::Boards, |p| {
            for z in ends {
                p.slab(
                    Vec3::new(0.05, high - low, 0.09),
                    0.008,
                    Vec3::new(x, (low + high) * 0.5, z),
                    Quat::IDENTITY,
                );
            }
            for y in [low + 0.05, 7.72, 10.75, high - 0.05] {
                p.slab(
                    Vec3::new(0.05, 0.09, ends[5] - ends[0]),
                    0.008,
                    Vec3::new(x, y, (ends[5] + ends[0]) * 0.5),
                    Quat::IDENTITY,
                );
            }
            for (n, pair) in ends.windows(2).enumerate() {
                for (m, (y0, y1)) in [(7.76_f32, 10.71_f32), (10.79, 13.9)].into_iter().enumerate()
                {
                    // One brace across every frame, but not where something is written.
                    if (n + m) % 2 == 0 {
                        continue;
                    }
                    let (a, b) = (Vec2::new(pair[0], y0), Vec2::new(pair[1], y1));
                    let way = b - a;
                    p.slab(
                        Vec3::new(0.03, way.length() - 0.05, 0.07),
                        0.006,
                        Vec3::new(x, (y0 + y1) * 0.5, (a.x + b.x) * 0.5),
                        Quat::from_rotation_x(way.x.atan2(way.y)),
                    );
                }
            }
        });
        place.of(Skin::Stencil, |p| {
            // `across` is to the right for whoever looks at that wall.
            let across = Vec3::Z * side;
            let x = side * (WIDE - 0.014);
            let numbers = [[0.0, 0.0, 0.33, 0.5], [0.33, 0.0, 0.66, 0.5], [0.69, 0.0, 1.0, 0.5]];
            for (n, z) in [(0_usize, 2.1_f32), (1, -1.5), (2, -3.45)] {
                let part = numbers[(n + usize::from(side < 0.0)) % 3];
                p.card(Vec3::new(x, 9.35, z), across * 1.1, Vec3::Y * 1.65, part);
            }
            p.card(
                Vec3::new(x, 11.6, 0.3),
                across * 1.5,
                Vec3::Y * 0.47,
                [0.0, 0.52, 0.5, 0.78],
            );
            // Which it is not.
            p.card(
                Vec3::new(x, 12.9, -3.45),
                across * -1.7,
                Vec3::Y * -0.42,
                [0.5, 0.52, 1.0, 0.78],
            );
        });
    }
}

/// Where the shadow of the piano falls while nobody is up there: somebody has painted its outline
/// on the floor, as they do on a set, so that it is always put back in the same place.
pub(super) fn mark(set: &mut Set) {
    let at = Vec3::new(-1.95, 0.004, -2.75);
    let world = Mat4::from_rotation_translation(Quat::from_rotation_y(0.4), at);
    let mut place = set.at(world, Kind::Prop, When::Both);
    let shape = super::super::piano::outline(0.75);
    let line = |parts: &mut Parts, a: Vec2, b: Vec2, wide: f32| {
        let way = (b - a).normalize_or(Vec2::X);
        let (a, b) = (a - way * wide * 0.4, b + way * wide * 0.4);
        let out = Vec2::new(-way.y, way.x) * wide * 0.5;
        parts.sheet(1, 1, |u, v| {
            let p = a.lerp(b, u) + out * (1.0 - 2.0 * v);
            // Any part of the stencil that is all paint.
            (Vec3::new(p.x, 0.0, p.y), [0.90 + 0.06 * u, 0.82 + 0.12 * v])
        });
    };
    place.of(Skin::Stencil, |p| {
        for (k, a) in shape.iter().enumerate() {
            line(p, *a, shape[(k + 1) % shape.len()], 0.055);
        }
        for (x, z) in [(-0.58_f32, 0.52_f32), (0.58, 0.52), (-0.38, -0.5)] {
            for turn in [0.7_f32, -0.7] {
                let arm = Vec2::new(turn, 0.7).normalize() * 0.11;
                line(p, Vec2::new(x, z) - arm, Vec2::new(x, z) + arm, 0.04);
            }
        }
        p.card(
            Vec3::new(-0.02, 0.0, 0.18),
            Vec3::X * 1.0,
            Vec3::NEG_Z * 0.33,
            [0.5, 0.78, 0.86, 1.0],
        );
    });
}

/// The gallery across the south end: slab, columns, balustrade.
pub(super) fn gallery(set: &mut Set) {
    glaze(set);
    set.block(
        Skin::Plaster,
        Vec3::new(-WIDE, GALLERY - 0.25, EDGE),
        Vec3::new(WIDE, GALLERY, SOUTH),
    );
    let mut place = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    place.of(Skin::Parquet, |parts| {
        quad(
            parts,
            Vec3::new(-WIDE, GALLERY + SKIM, SOUTH),
            (Vec3::X * (2.0 * WIDE), Vec3::Z * (EDGE - SOUTH)),
            |at| [at.x, at.z],
        );
    });
    place.of(Skin::Marble, |parts| {
        for (y, high, out) in [
            (GALLERY - 0.03, 0.09, 0.10),
            (GALLERY - 0.14, 0.13, 0.05),
            (GALLERY - 0.25, 0.09, 0.08),
        ] {
            parts.slab(
                Vec3::new(2.0 * WIDE, high, 0.12 + out),
                0.016,
                Vec3::new(0.0, y, EDGE + 0.06 - out * 0.5),
                Quat::IDENTITY,
            );
        }
        for x in [-6.55_f32, -2.75, 2.75, 6.55] {
            let foot = Vec3::new(x, 0.0, EDGE + 0.42);
            parts
                .slab(
                    Vec3::new(0.62, 0.16, 0.62),
                    0.02,
                    foot + Vec3::Y * 0.08,
                    Quat::IDENTITY,
                )
                .turned(
                    &[
                        (0.29, 0.16),
                        (0.30, 0.21),
                        (0.26, 0.26),
                        (0.275, 0.31),
                        (0.235, 0.37),
                        (0.23, 1.4),
                        (0.205, 4.18),
                        (0.235, 4.22),
                        (0.215, 4.28),
                        (0.31, 4.42),
                        (0.31, 4.48),
                    ],
                    28,
                    foot,
                    Quat::IDENTITY,
                )
                .slab(
                    Vec3::new(0.7, 0.16, 0.7),
                    0.02,
                    foot + Vec3::Y * 4.56,
                    Quat::IDENTITY,
                );
        }
    });
    for x in [-6.55_f32, -2.75, 2.75, 6.55] {
        let foot = Vec3::new(x, 0.0, EDGE + 0.42);
        set.solid.push(Collider::cylinder(foot, 0.3, 4.65));
    }
    for (a, b) in [(-WIDE, GAP.0), (GAP.1, WIDE)] {
        balustrade(set, When::Both, a, b);
        set.solid.push(Collider::aabb(
            Vec3::new(a, GALLERY, EDGE - 0.07),
            Vec3::new(b, RAIL + 0.03, EDGE + 0.13),
        ));
    }
}

/// A length of balustrade along the edge of the gallery.
pub fn balustrade(set: &mut Set, when: When, a: f32, b: f32) {
    let z = EDGE + 0.03;
    let world = Mat4::from_translation(Vec3::new(0.0, GALLERY, z));
    let mut place = set.at(world, Kind::Prop, when);
    let middle = (a + b) * 0.5;
    place.of(Skin::Marble, |parts| {
        parts.slab(
            Vec3::new(b - a, 0.1, 0.2),
            0.02,
            Vec3::new(middle, 0.05, 0.0),
            Quat::IDENTITY,
        );
        let count = ((b - a) / 0.27).round().max(1.0);
        for k in 0..count as u32 {
            let x = a + (k as f32 + 0.5) * (b - a) / count;
            parts.turned(
                &[
                    (0.055, 0.1),
                    (0.055, 0.15),
                    (0.036, 0.18),
                    (0.05, 0.26),
                    (0.066, 0.38),
                    (0.055, 0.5),
                    (0.03, 0.66),
                    (0.04, 0.72),
                    (0.032, 0.76),
                    (0.055, 0.82),
                    (0.055, 0.88),
                ],
                12,
                Vec3::new(x, 0.0, 0.0),
                Quat::IDENTITY,
            );
        }
    });
    place.of(Skin::Wood, |parts| {
        parts
            .slab(
                Vec3::new(b - a, 0.09, 0.17),
                0.04,
                Vec3::new(middle, 0.94, 0.0),
                Quat::IDENTITY,
            )
            .slab(
                Vec3::new(b - a, 0.03, 0.11),
                0.01,
                Vec3::new(middle, 0.885, 0.0),
                Quat::IDENTITY,
            );
    });
}

/// The ceiling and the skylight in it.
pub(super) fn ceiling(set: &mut Set) {
    let (half, middle) = SKYLIGHT;
    let hole = (middle - half, middle + half);
    let whole = (Vec2::new(-WIDE, BACK), Vec2::new(WIDE, SOUTH));
    for (a, b) in without(whole, Some(hole)) {
        set.block(
            Skin::Plaster,
            Vec3::new(a.x, CEILING, a.y),
            Vec3::new(b.x, CEILING + 0.3, b.y),
        );
    }
    let at = Vec3::new(middle.x, CEILING + 0.1, middle.y);
    let mut frame = set.at(Mat4::from_translation(at), Kind::Prop, When::Both);
    frame.of(Skin::Iron, |parts| {
        for k in 0..=8_u8 {
            let x = (f32::from(k) / 4.0 - 1.0) * half.x;
            parts.cuboid(
                Vec3::new(0.05, 0.1, 2.0 * half.y),
                Vec3::X * x,
                Quat::IDENTITY,
            );
        }
        for k in 0..=4_u8 {
            let z = (f32::from(k) / 2.0 - 1.0) * half.y;
            parts.cuboid(
                Vec3::new(2.0 * half.x, 0.12, 0.06),
                Vec3::Z * z,
                Quat::IDENTITY,
            );
        }
    });
    let mut trim = set.at(Mat4::from_translation(at), Kind::Shell, When::Both);
    trim.of(Skin::Marble, |parts| {
        for (size, x, z) in [
            (
                Vec3::new(2.0 * half.x + 0.5, 0.22, 0.25),
                0.0,
                half.y + 0.12,
            ),
            (
                Vec3::new(2.0 * half.x + 0.5, 0.22, 0.25),
                0.0,
                -half.y - 0.12,
            ),
            (Vec3::new(0.25, 0.22, 2.0 * half.y), half.x + 0.12, 0.0),
            (Vec3::new(0.25, 0.22, 2.0 * half.y), -half.x - 0.12, 0.0),
        ] {
            parts.block(size, 0.03, Vec3::new(x, -0.14, z), Quat::IDENTITY);
        }
    });
    // The sky behind the roof is a painted one.
    let mut sky = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    sky.of(Skin::Sky, |parts| {
        parts.sheet(12, 2, |u, v| {
            // It bends forward at the ends, as a cyclorama does.
            let a = (u - 0.5) * PI * 0.92;
            let x = a.sin() / (0.46 * PI).sin() * (WIDE - 0.03);
            let z = BACK + 0.06 + 1.5 * (1.0 - a.cos()).powi(2);
            let y = FLOORS[3] + 0.12 + v * (CEILING - FLOORS[3] - 0.13);
            (Vec3::new(x, y, z), [u, 0.75 - 0.42 * v])
        });
    });
}

/// The three steps that are real, and the canvas the rest of the stairs are painted on.
pub fn stairs(set: &mut Set) {
    let world = step(-5.75, 0.0, 2.75, FRAC_PI_2);
    for k in 0..3_u8 {
        let n = f32::from(k);
        let mut place = set.at(world, Kind::Shell, When::Both);
        let (deep, y) = (0.34, 0.17);
        let front = 1.02 - n * deep;
        let size = Vec3::new(2.7, y, front);
        let at = Vec3::new(0.0, (n + 0.5) * y, front * 0.5);
        place.of(Skin::Marble, |parts| {
            parts.cuboid(size, at, Quat::IDENTITY).slab(
                Vec3::new(2.74, 0.035, 0.05),
                0.015,
                Vec3::new(0.0, (n + 1.0) * y - 0.016, front + 0.01),
                Quat::IDENTITY,
            );
        });
        place.of(Skin::Carpet, |parts| {
            parts
                .slab(
                    Vec3::new(1.4, 0.014, deep + 0.02),
                    0.006,
                    Vec3::new(0.0, (n + 1.0) * y + 0.006, front - deep * 0.5 + 0.03),
                    Quat::IDENTITY,
                )
                .slab(
                    Vec3::new(1.4, y, 0.014),
                    0.006,
                    Vec3::new(0.0, (n + 0.5) * y, front + 0.035),
                    Quat::IDENTITY,
                );
        });
        place.solid(
            Vec3::new(-1.35, 0.0, 0.0),
            Vec3::new(1.35, (n + 1.0) * y, front),
        );
    }
    // The flat: canvas on battens, braced from behind with a stage weight on the foot.
    let (wide, high) = (3.0, 4.35);
    let mut flat = set.at(world, Kind::Shell, When::Both);
    flat.of(Skin::Canvas, |parts| {
        parts.sheet(6, 10, |u, v| {
            let sag = 0.012 * (u * PI * 3.0).sin() * (v * PI * 2.0).sin();
            let at = Vec3::new((u - 0.5) * wide, 0.02 + v * high, -0.02 + sag);
            (at, [u, 1.0 - v])
        });
    });
    flat.of(Skin::Boards, |parts| {
        for x in [-wide * 0.5 + 0.04, 0.0, wide * 0.5 - 0.04] {
            parts.cuboid(
                Vec3::new(0.08, high, 0.03),
                Vec3::new(x, high * 0.5 + 0.02, -0.06),
                Quat::IDENTITY,
            );
        }
        for y in [0.08, high * 0.5, high - 0.02] {
            parts.cuboid(
                Vec3::new(wide, 0.09, 0.03),
                Vec3::new(0.0, y, -0.062),
                Quat::IDENTITY,
            );
        }
        for x in [-0.9_f32, 0.9] {
            parts.rod(
                Vec3::new(x, 2.6, -0.08),
                Vec3::new(x, 0.05, -1.25),
                0.025,
                8,
            );
        }
    });
    flat.of(Skin::Iron, |parts| {
        for x in [-0.9_f32, 0.9] {
            parts.slab(
                Vec3::new(0.26, 0.12, 0.2),
                0.02,
                Vec3::new(x, 0.06, -1.2),
                Quat::IDENTITY,
            );
        }
    });
    flat.solid(
        Vec3::new(-wide * 0.5, 0.0, -0.12),
        Vec3::new(wide * 0.5, high, 0.0),
    );
}

/// The three windows in the wall behind the gallery: the middle of each, and half its size.
pub fn windows() -> [(Vec3, Vec2); 3] {
    [-4.3_f32, 0.0, 4.3].map(|x| (Vec3::new(x, 8.3, SOUTH - 0.03), Vec2::new(0.85, 1.6)))
}

/// Their frames and panes, with an arch over each.
fn glaze(set: &mut Set) {
    for (at, half) in windows() {
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(PI), at);
        let mut place = set.at(world, Kind::Prop, When::Both);
        // The line of an arched opening, from the foot on the one side round to the other.
        let r = half.x + 0.07;
        let foot = Vec3::new(-r, -half.y - 0.07, 0.0);
        let mut line = vec![foot];
        line.extend((0..=16_u8).map(|k| {
            let a = PI * (1.0 - f32::from(k) / 16.0);
            Vec3::new(a.cos() * r, half.y + a.sin() * r, 0.0)
        }));
        line.push(foot * Vec3::new(-1.0, 1.0, 1.0));
        place.of(Skin::Marble, |parts| {
            for pair in line.windows(2) {
                let way = pair[1] - pair[0];
                let turn = Quat::from_rotation_z(way.y.atan2(way.x));
                let size = Vec3::new(way.length() + 0.02, 0.15, 0.12);
                parts.slab(size, 0.02, pair[0].lerp(pair[1], 0.5), turn);
            }
            let sill = Vec3::new(half.x * 2.0 + 0.5, 0.1, 0.24);
            parts.slab(sill, 0.02, Vec3::NEG_Y * (half.y + 0.1), Quat::IDENTITY);
        });
        place.of(Skin::Iron, |parts| {
            for k in -2..=2_i8 {
                let x = f32::from(k) / 3.0 * half.x;
                let top = half.y + (half.x * half.x - x * x).sqrt();
                parts.cuboid(
                    Vec3::new(0.03, top + half.y, 0.03),
                    Vec3::new(x, (top - half.y) * 0.5, 0.02),
                    Quat::IDENTITY,
                );
            }
            for k in 1..=6_u8 {
                let y = -half.y + f32::from(k) * half.y / 3.0;
                parts.cuboid(
                    Vec3::new(half.x * 2.0, 0.03, 0.03),
                    Vec3::new(0.0, y, 0.02),
                    Quat::IDENTITY,
                );
            }
        });
        place.of(Skin::Pane, |parts| {
            parts.sheet(16, 1, |u, v| {
                let x = (u * 2.0 - 1.0) * half.x;
                let top = half.y + (half.x * half.x - x * x).max(0.0).sqrt();
                (Vec3::new(x, -half.y + v * (top + half.y), 0.0), [u, v])
            });
        });
    }
}
