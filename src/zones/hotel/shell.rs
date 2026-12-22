//! The well and the facade: walls, floors with their holes, the gallery, the skylight, and the
//! finish of every room by its own up and down.

mod rail;
mod well;
mod windows;

use relic::prelude::*;

pub use rail::balustrade;
pub use well::stairs;
pub use windows::windows;

use super::kit::{Kind, Set, Skin, When, quad, room, without};
use super::plan::{
    ARCH_BC, ARCH_FE, BACK, CEILING, Cell, DOOR_1, DOOR_2, DOOR_3, FLOORS, FRONT, HOLE_BACK,
    HOLE_CF, HOLE_DA, THICK, WALLS, WIDE,
};
use super::slab::Slab;

/// Height of the panelling in a room.
const DADO: f32 = 0.92;
/// Height of the panelling where the whole room is panelled.
const TALL: f32 = 2.24;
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
    well::well(set);
    well::gallery(set);
    well::ceiling(set);
    well::flats(set);
    well::mark(set);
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
                parts.slab(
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

/// What the walls of `cell` are covered with, and how high its panelling is.
const fn walls(cell: Cell) -> (Skin, f32) {
    match cell {
        Cell::Bar => (Skin::Fans, DADO),
        Cell::Study => (Skin::Wood, TALL),
        Cell::Band => (Skin::Curtain, 0.0),
        Cell::Parlour => (Skin::Tile, 0.0),
        Cell::Bed => (Skin::Stripe, 0.0),
        Cell::Ball => (Skin::Panel, 0.0),
        Cell::Loft => (Skin::Boards, 0.0),
        Cell::Safe | Cell::Desk => (Skin::Wallpaper, DADO),
    }
}

/// The skin of the inside of `cell`: a floor where its floor is, and on what are walls to it a
/// finish that no other room has.
fn finish(set: &mut Set, cell: Cell) {
    let (low, high) = cell.air();
    let (down, up) = (cell.down(), -cell.down());
    let ground = FLOORS[cell.place().1] == 0.0;
    let (paper, dado) = walls(cell);
    let floor = match cell {
        Cell::Bar | Cell::Safe | Cell::Desk | Cell::Parlour => Skin::Checker,
        Cell::Study | Cell::Bed => Skin::Carpet,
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
            lay(paper, whole, 0.0);
            if dado == 0.0 {
                continue;
            }
            // Panelling as high as this room's own dado.
            let base = foot.dot(along);
            let top = base + dado * up.dot(along);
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
        (paper, 0.0, size.y, SKIM),
        (Skin::Wood, 0.0, dado, SKIM + 0.02),
    ] {
        if from == to {
            continue;
        }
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
    if matches!(cell, Cell::Parlour | Cell::Loft) {
        return;
    }
    own.of(Skin::Wood, |parts| {
        for (y, high, deep) in [(dado, 0.05, 0.055), (0.07, 0.14, 0.045)] {
            if y == 0.0 {
                continue;
            }
            for (a, b) in [(-wide * 0.5, -gap), (gap, wide * 0.5)] {
                if gap == 0.0 && b > 0.0 && a == 0.0 {
                    continue;
                }
                let (a, b) = if gap == 0.0 {
                    (-wide * 0.5, wide * 0.5)
                } else {
                    (a, b)
                };
                parts.slab(
                    Vec3::new(b - a, high, deep),
                    0.012,
                    Vec3::new((a + b) * 0.5, y, -depth + deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        }
        // Stiles, so that the panelling is panels.
        let panels = (wide / 0.62).round().max(1.0);
        let many = if dado == 0.0 { 0 } else { panels as u32 + 1 };
        for k in 0..many {
            let x = (k as f32 / panels - 0.5) * (wide - 0.09);
            if x.abs() > gap {
                parts.slab(
                    Vec3::new(0.09, dado - 0.12, 0.022),
                    0.006,
                    Vec3::new(x, dado * 0.5 + 0.05, -depth + SKIM + 0.028),
                    Quat::IDENTITY,
                );
            }
        }
    });
    if !ground {
        own.of(Skin::Plaster, |parts| {
            for (off, deep) in [(0.05, 0.12), (0.12, 0.07)] {
                parts.slab(
                    Vec3::new(wide, 0.09, deep),
                    0.02,
                    Vec3::new(0.0, size.y - off, -depth + deep * 0.5),
                    Quat::IDENTITY,
                );
            }
        });
    }
}
