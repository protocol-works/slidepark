//! The well and the facade: walls, floors with their holes, the gallery, the skylight, and the
//! finish of every room by its own up and down.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Kind, Set, Skin, When, quad, room, step, without};
use super::plan::{
    ARCH_BC, ARCH_FE, BACK, CEILING, Cell, DOOR_1, DOOR_2, DOOR_3, EDGE, FLOORS, FRONT, GALLERY,
    GAP, HOLE_BACK, HOLE_CF, HOLE_DA, LIP, RAIL, SOUTH, THICK, WALLS, WIDE,
};
use crate::zone::Collider;

/// Height of the panelling in a room.
const DADO: f32 = 0.92;
/// How far finishes stand off the structure.
const SKIM: f32 = 0.012;
/// Half the size of the skylight, and its middle.
pub const SKYLIGHT: (Vec2, Vec2) = (Vec2::new(4.6, 3.1), Vec2::new(0.0, 0.6));

/// The hole in the side of `cell` towards `way`, along the wall or floor there.
pub fn hole(cell: Cell, way: Vec3) -> Option<(f32, f32)> {
    let (right, up) = (way.x, way.y);
    match cell {
        Cell::Safe if up > 0.5 => Some(DOOR_3),
        Cell::Band if up < -0.5 => Some(DOOR_3),
        Cell::Band if right > 0.5 => Some(ARCH_FE),
        Cell::Parlour if right < -0.5 => Some(ARCH_FE),
        Cell::Parlour if up > 0.5 => Some(HOLE_CF),
        Cell::Loft if up < -0.5 => Some(HOLE_CF),
        Cell::Loft if right < -0.5 => Some(ARCH_BC),
        Cell::Ball if right > 0.5 => Some(ARCH_BC),
        Cell::Ball if right < -0.5 => Some(DOOR_1),
        Cell::Ball if up > 0.5 => Some(DOOR_2),
        Cell::Bed if right > 0.5 => Some(DOOR_1),
        Cell::Bed if up < -0.5 => Some(HOLE_DA),
        Cell::Study if up > 0.5 => Some(HOLE_DA),
        _ => None,
    }
}

/// Builds all of it.
pub fn build(set: &mut Set) {
    structure(set);
    for cell in Cell::ALL {
        finish(set, cell);
    }
    well(set);
    gallery(set);
    ceiling(set);
}

/// The walls and floors between the rooms, with the holes in them.
fn structure(set: &mut Set) {
    let half = THICK * 0.5;
    let floors: [&[(f32, f32)]; 3] = [&[DOOR_3], &[HOLE_DA, HOLE_CF], &[DOOR_2]];
    for (y, holes) in FLOORS[1..].iter().zip(floors) {
        let slab = |set: &mut Set, x: (f32, f32), z: (f32, f32)| {
            set.block(
                Skin::Plaster,
                Vec3::new(x.0, y - half, z.0),
                Vec3::new(x.1, y + half, z.1),
            );
        };
        slab(set, (-WIDE, WIDE), (BACK, HOLE_BACK));
        let mut from = -WIDE;
        for hole in holes {
            slab(set, (from, hole.0), (HOLE_BACK, FRONT));
            from = hole.1;
        }
        slab(set, (from, WIDE), (HOLE_BACK, FRONT));
    }
    let walls: [[Option<(f32, f32)>; 3]; 2] = [
        [None, None, Some(DOOR_1)],
        [None, Some(ARCH_FE), Some(ARCH_BC)],
    ];
    for (x, rows) in WALLS[1..3].iter().zip(walls) {
        for (row, hole) in rows.into_iter().enumerate() {
            let low = if row == 0 { 0.0 } else { FLOORS[row] + half };
            let high = FLOORS[row + 1] - half;
            let hole = hole.map(|(a, b)| (Vec2::new(a, HOLE_BACK), Vec2::new(b, 0.0)));
            for (a, b) in without((Vec2::new(low, BACK), Vec2::new(high, FRONT)), hole) {
                set.block(
                    Skin::Plaster,
                    Vec3::new(x - half, a.x, a.y),
                    Vec3::new(x + half, b.x, b.y),
                );
            }
        }
    }
    // The front of the house: a moulding along every edge, broken where a hole comes through.
    let mut face = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    let strip = |parts: &mut crate::interact::kit::Parts, a: Vec3, b: Vec3| {
        let middle = (a + b) * 0.5;
        let along = (b - a).abs();
        let across = if along.x > along.y { Vec3::Y } else { Vec3::X };
        for (wide, deep) in [(0.34, 0.05), (0.2, 0.09)] {
            let size = along + across * wide + Vec3::Z * deep;
            parts.block(size, 0.014, middle + Vec3::Z * (deep * 0.5), Quat::IDENTITY);
        }
    };
    face.of(Skin::Marble, |parts| {
        for (row, holes) in floors.iter().enumerate() {
            let y = FLOORS[row + 1];
            let mut from = -WIDE;
            for hole in *holes {
                strip(
                    parts,
                    Vec3::new(from, y, FRONT),
                    Vec3::new(hole.0, y, FRONT),
                );
                from = hole.1;
            }
            strip(parts, Vec3::new(from, y, FRONT), Vec3::new(WIDE, y, FRONT));
        }
        for (x, rows) in WALLS[1..3].iter().zip(walls) {
            for (row, hole) in rows.into_iter().enumerate() {
                let low = if row == 0 { 0.0 } else { FLOORS[row] + 0.17 };
                let high = FLOORS[row + 1] - 0.17;
                let mut line = |a: f32, b: f32| {
                    if b - a > 0.05 {
                        strip(parts, Vec3::new(*x, a, FRONT), Vec3::new(*x, b, FRONT));
                    }
                };
                match hole {
                    Some((a, b)) => {
                        line(low, a);
                        line(b, high);
                    }
                    None => line(low, high),
                }
            }
        }
        // A cornice over the top storey.
        for (deep, y, high) in [(0.12, 10.98, 0.1), (0.2, 11.07, 0.08), (0.26, 11.13, 0.05)] {
            for (a, b) in [(-WIDE, DOOR_2.0), (DOOR_2.1, WIDE)] {
                parts.block(
                    Vec3::new(b - a, high, deep),
                    0.012,
                    Vec3::new((a + b) * 0.5, y, FRONT + deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        }
    });
    set.block(
        Skin::Plaster,
        Vec3::new(-WIDE - 0.3, 0.0, BACK - 0.3),
        Vec3::new(-1.0, CEILING, BACK),
    );
    set.block(
        Skin::Plaster,
        Vec3::new(1.0, 0.0, BACK - 0.3),
        Vec3::new(WIDE + 0.3, CEILING, BACK),
    );
    // Over and under the bore of the slide behind the safe.
    set.block(
        Skin::Plaster,
        Vec3::new(-1.0, 2.25, BACK - 0.3),
        Vec3::new(1.0, CEILING, BACK),
    );
}

/// The skin of the inside of `cell`: a floor where its floor is, paper on what are walls to it.
fn finish(set: &mut Set, cell: Cell) {
    let (low, high) = cell.air();
    let (down, up) = (cell.down(), -cell.down());
    let ground = FLOORS[cell.place().1] == 0.0;
    let floor = match cell {
        Cell::Bar | Cell::Safe | Cell::Desk => Skin::Checker,
        Cell::Study | Cell::Bed | Cell::Parlour => Skin::Carpet,
        _ => Skin::Parquet,
    };
    let foot = cell.foot();
    let mut place = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    let height = |at: Vec3| (at - foot).dot(up);
    for way in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        // The well's own walls are those of the end rooms.
        let along = Vec3::new(way.y.abs(), way.x.abs(), 0.0);
        let t = |v: Vec3| v.dot(along);
        let on = if way.x + way.y > 0.0 { high } else { low };
        let level = on * way.abs() - way * SKIM;
        let opening =
            hole(cell, way).map(|(a, b)| (Vec2::new(a, HOLE_BACK), Vec2::new(b, FRONT + 1.0)));
        let whole = (Vec2::new(t(low), BACK), Vec2::new(t(high), FRONT));
        let mut lay = |skin: Skin, whole: (Vec2, Vec2), off: f32| {
            for (a, b) in without(whole, opening) {
                let corner = level - way * off + along * a.x + Vec3::Z * a.y;
                let (mut u, mut v) = (along * (b.x - a.x), Vec3::Z * (b.y - a.y));
                if u.cross(v).dot(way) > 0.0 {
                    std::mem::swap(&mut u, &mut v);
                }
                let uv = |at: Vec3| {
                    if way.dot(down).abs() > 0.5 {
                        [t(at), at.z]
                    } else {
                        [at.z, -height(at)]
                    }
                };
                place.of(skin, |parts| quad(parts, corner, (u, v), uv));
            }
        };
        if way.dot(down) > 0.5 {
            lay(floor, whole, 0.0);
        } else if way.dot(up) > 0.5 {
            lay(Skin::Plaster, whole, 0.0);
        } else {
            lay(Skin::Wallpaper, whole, 0.0);
            // Panelling as high as this room's own dado.
            let base = foot.dot(along);
            let top = base + DADO * up.dot(along);
            let band = (
                Vec2::new(base.min(top), BACK),
                Vec2::new(base.max(top), FRONT),
            );
            lay(Skin::Wood, band, 0.02);
        }
    }
    // The back, which is a wall whichever way is down.
    let size = cell.size();
    let gap = if cell == Cell::Safe { 1.0 } else { 0.0 };
    let depth = FRONT - BACK;
    let mut own = set.at(room(cell), Kind::Shell, When::Both);
    for (skin, from, to, off) in [
        (Skin::Wallpaper, 0.0, size.y, SKIM),
        (Skin::Wood, 0.0, DADO, SKIM + 0.02),
    ] {
        for (a, b) in [(-size.x * 0.5, -gap), (gap, size.x * 0.5)] {
            own.of(skin, |parts| {
                quad(
                    parts,
                    Vec3::new(a, from, -depth + off),
                    (Vec3::X * (b - a), Vec3::Y * (to - from)),
                    |at| [at.x, -at.y],
                );
            });
        }
    }
    if gap > 0.0 {
        own.of(Skin::Wallpaper, |parts| {
            quad(
                parts,
                Vec3::new(-gap, 2.25, -depth + SKIM),
                (Vec3::X * (2.0 * gap), Vec3::Y * (size.y - 2.25)),
                |at| [at.x, -at.y],
            );
        });
    }
    // Mouldings: a rail on the panelling, a skirting and a cornice, along the back.
    let wide = size.x;
    own.of(Skin::Wood, |parts| {
        for (y, high, deep) in [(DADO, 0.05, 0.055), (0.07, 0.14, 0.045)] {
            for (a, b) in [(-wide * 0.5, -gap), (gap, wide * 0.5)] {
                if gap == 0.0 && b > 0.0 && a == 0.0 {
                    continue;
                }
                let (a, b) = if gap == 0.0 {
                    (-wide * 0.5, wide * 0.5)
                } else {
                    (a, b)
                };
                parts.block(
                    Vec3::new(b - a, high, deep),
                    0.012,
                    Vec3::new((a + b) * 0.5, y, -depth + deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        }
        // Stiles, so that the panelling is panels.
        let panels = (wide / 0.62).round().max(1.0);
        for k in 0..=panels as u32 {
            let x = (k as f32 / panels - 0.5) * (wide - 0.09);
            if x.abs() > gap {
                parts.block(
                    Vec3::new(0.09, DADO - 0.12, 0.022),
                    0.006,
                    Vec3::new(x, DADO * 0.5 + 0.05, -depth + SKIM + 0.028),
                    Quat::IDENTITY,
                );
            }
        }
    });
    if !ground {
        own.of(Skin::Plaster, |parts| {
            for (off, deep) in [(0.05, 0.12), (0.12, 0.07)] {
                parts.block(
                    Vec3::new(wide, 0.09, deep),
                    0.02,
                    Vec3::new(0.0, size.y - off, -depth + deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        });
    }
}

/// The four walls round the stairwell and its floor.
fn well(set: &mut Set) {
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
            (FRONT, SOUTH)
        } else {
            (SOUTH, FRONT)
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
                parts.block(
                    Vec3::new(deep, high, SOUTH - FRONT),
                    0.014,
                    Vec3::new(side * (WIDE - deep * 0.5), y, (SOUTH + FRONT) * 0.5),
                    Quat::IDENTITY,
                );
            }
            // Pilasters up the plaster.
            for z in [-4.2_f32, -0.6, 3.0] {
                for (wide, deep) in [(0.5, 0.05), (0.34, 0.08)] {
                    parts.block(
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
                parts.block(
                    Vec3::new(b - a, high, deep),
                    0.014,
                    Vec3::new((a + b) * 0.5, y, SOUTH - deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        }
    });
}

/// The gallery across the south end: slab, columns, balustrade.
fn gallery(set: &mut Set) {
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
            parts.block(
                Vec3::new(2.0 * WIDE, high, 0.12 + out),
                0.016,
                Vec3::new(0.0, y, EDGE + 0.06 - out * 0.5),
                Quat::IDENTITY,
            );
        }
        for x in [-6.55_f32, -2.75, 2.75, 6.55] {
            let foot = Vec3::new(x, 0.0, EDGE + 0.42);
            parts
                .block(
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
                .block(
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
        parts.block(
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
            .block(
                Vec3::new(b - a, 0.09, 0.17),
                0.04,
                Vec3::new(middle, 0.94, 0.0),
                Quat::IDENTITY,
            )
            .block(
                Vec3::new(b - a, 0.03, 0.11),
                0.01,
                Vec3::new(middle, 0.885, 0.0),
                Quat::IDENTITY,
            );
    });
}

/// The ceiling and the skylight in it.
fn ceiling(set: &mut Set) {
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
            parts.cuboid(size, at, Quat::IDENTITY).block(
                Vec3::new(2.74, 0.035, 0.05),
                0.015,
                Vec3::new(0.0, (n + 1.0) * y - 0.016, front + 0.01),
                Quat::IDENTITY,
            );
        });
        place.of(Skin::Carpet, |parts| {
            parts
                .block(
                    Vec3::new(1.4, 0.014, deep + 0.02),
                    0.006,
                    Vec3::new(0.0, (n + 1.0) * y + 0.006, front - deep * 0.5 + 0.03),
                    Quat::IDENTITY,
                )
                .block(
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
            parts.block(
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
