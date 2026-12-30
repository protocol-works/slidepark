//! What stands in the nine rooms, each on its own floor.

mod paper;
mod upper;

use std::f32::consts::PI;

use relic::prelude::*;

use super::furniture::{bottle, ivy, lamp, litter, picture, sconce};
use super::kit::{Kind, Set, Skin, When, hash, room, step};
use super::plan::{BACK, BELL, Cell, FLOORS, FRONT, GALLERY, HOLE_BACK};
use super::shell::hole;
use super::slab::Slab;
use crate::interact::kit::Parts;

const FLAT: Quat = Quat::IDENTITY;
/// The wall at the back of a room, in the room's own space.
const WALL: f32 = BACK - FRONT + 0.05;
/// Where the grey coconuts are: one hangs in the air before the bar, at the height of a hand, as what
/// weighs nothing does, on the way to the pot; and one lies on the counter.
pub const NUTS: [Vec3; 2] = [Vec3::new(-3.0, 1.15, -2.75), Vec3::new(-4.42, 1.19, -5.46)];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Furnishes the house.
pub fn build(set: &mut Set) {
    bar(set);
    desk(set);
    upper::study(set);
    upper::band(set);
    upper::bathroom(set);
    upper::bedroom(set);
    upper::ballroom(set);
    upper::loft(set);
    upper::gallery(set);
    paper::build(set);
    ruin(set);
}

fn bar(set: &mut Set) {
    let mut place = set.at(room(Cell::Bar), Kind::Prop, When::Both);
    // A counter with a marble top; the front of it is ribbed.
    let (wide, deep) = (3.3, -1.0);
    let x = -0.35;
    place.of(Skin::Wood, |p| {
        p.slab(v(wide, 1.0, 0.5), 0.02, v(x, 0.5, deep - 0.05), FLAT);
        for k in 0..30_u8 {
            let at = x + (f32::from(k) / 29.0 - 0.5) * (wide - 0.12);
            p.rod(
                v(at, 0.16, deep + 0.21),
                v(at, 0.95, deep + 0.21),
                0.032,
                10,
            );
        }
        // The shelves behind.
        for y in [1.15_f32, 1.62, 2.09] {
            p.slab(v(3.4, 0.035, 0.24), 0.008, v(0.0, y, WALL + 0.14), FLAT);
        }
        for side in [-1.0_f32, 1.0] {
            p.slab(
                v(0.09, 1.55, 0.27),
                0.015,
                v(side * 1.72, 1.55, WALL + 0.14),
                FLAT,
            );
        }
        p.slab(v(3.7, 0.16, 0.32), 0.03, v(0.0, 2.4, WALL + 0.16), FLAT);
    });
    place.of(Skin::Marble, |p| {
        p.slab(v(wide + 0.16, 0.05, 0.72), 0.02, v(x, 1.045, deep), FLAT);
    });
    place.of(Skin::Brass, |p| {
        p.rod(
            v(x - 1.6, 0.2, deep + 0.38),
            v(x + 1.6, 0.2, deep + 0.38),
            0.022,
            12,
        );
        for k in [-1.4_f32, 0.0, 1.4] {
            p.rod(
                v(x + k, 0.2, deep + 0.22),
                v(x + k, 0.2, deep + 0.38),
                0.014,
                8,
            );
        }
        // Art Deco brass counter trim strip under the marble lip.
        p.slab(v(wide + 0.08, 0.024, 0.022), 0.005, v(x, 0.995, deep + 0.24), FLAT);
    });
    place.fine().of(Skin::Glass, |p| {
        for k in 0..42_u32 {
            let row = k / 14;
            let at = (k % 14) as f32 / 13.0 * 3.1 - 1.55 + 0.05 * hash(k, 2);
            let y = 1.17 + 0.47 * row as f32;
            if hash(k, 1) > 0.12 {
                bottle(p, v(at, y, WALL + 0.13), 0.25 + 0.09 * hash(k, 3));
            }
        }
    });
    place.of(Skin::Leather, |p| {
        // Two or three of the bottles are not glass, and so are not see-through.
        for (at, row) in [
            (-1.1_f32, 0.0_f32),
            (0.35, 1.0),
            (1.2, 0.0),
            (0.9, 2.0),
            (-0.6, 2.0),
        ] {
            bottle(p, v(at, 1.17 + 0.47 * row, WALL + 0.17), 0.31);
        }
    });
    for at in [-1.95_f32, 1.95] {
        sconce(&mut place, v(at, 1.85, WALL));
    }
    for at in [-1.2_f32, 0.55] {
        let mut stool = place.moved(step(at - 0.2, 0.0, deep + 0.75, 0.0));
        stool.of(Skin::Iron, |p| {
            p.turned(
                &[
                    (0.2, 0.0),
                    (0.2, 0.02),
                    (0.03, 0.05),
                    (0.03, 0.7),
                    (0.1, 0.72),
                ],
                20,
                Vec3::ZERO,
                FLAT,
            );
        });
        stool.of(Skin::Leather, |p| {
            p.turned(
                &[
                    (0.17, 0.71),
                    (0.19, 0.74),
                    (0.18, 0.79),
                    (0.1, 0.81),
                    (0.001, 0.81),
                ],
                24,
                Vec3::ZERO,
                FLAT,
            );
        });
    }
    // The bowl the coconuts lie in front of, and a tray of glasses.
    place.of(Skin::Brass, |p| {
        p.turned(
            &[
                (0.001, 1.075),
                (0.2, 1.075),
                (0.21, 1.09),
                (0.2, 1.085),
                (0.001, 1.08),
            ],
            28,
            v(-1.55, 0.0, deep),
            FLAT,
        );
    });
    place.fine().of(Skin::Glass, |p| {
        for k in 0..6_u8 {
            let a = f32::from(k);
            p.turned(
                &[
                    (0.025, 1.085),
                    (0.004, 1.09),
                    (0.004, 1.15),
                    (0.04, 1.19),
                    (0.037, 1.23),
                ],
                14,
                v(-1.55 + 0.11 * a.cos(), 0.0, deep + 0.11 * a.sin()),
                FLAT,
            );
        }
    });
    place.solid(
        v(x - wide * 0.5, 0.0, deep - 0.36),
        v(x + wide * 0.5, 1.07, deep + 0.3),
    );
    place.solid(v(-2.3, 0.0, WALL), v(2.3, 2.5, WALL + 0.3));
}

fn desk(set: &mut Set) {
    let mut place = set.at(room(Cell::Desk), Kind::Prop, When::Both);
    let foot = Cell::Desk.foot();
    // The desk faces the room; the bell is on the front corner of it.
    let deep = -0.62;
    let x = -0.35;
    place.of(Skin::Wood, |p| {
        p.slab(v(2.7, 1.04, 0.52), 0.02, v(x, 0.52, deep - 0.06), FLAT);
        for k in 0..5_u8 {
            let at = x + (f32::from(k) - 2.0) * 0.53;
            p.slab(v(0.44, 0.7, 0.03), 0.01, v(at, 0.52, deep + 0.21), FLAT);
        }
        p.slab(v(2.84, 0.05, 0.7), 0.018, v(x, 1.07, deep - 0.02), FLAT);
        // Pigeon-holes for the keys, on the wall behind.
        p.slab(v(3.0, 0.05, 0.2), 0.01, v(0.0, 1.12, WALL + 0.12), FLAT)
            .slab(v(3.0, 0.08, 0.24), 0.015, v(0.0, 2.62, WALL + 0.13), FLAT);
        for k in 0..=9_u8 {
            let at = (f32::from(k) / 9.0 - 0.5) * 2.96;
            p.cuboid(v(0.02, 1.48, 0.19), v(at, 1.87, WALL + 0.12), FLAT);
        }
        for k in 1..6_u8 {
            p.cuboid(
                v(2.96, 0.018, 0.19),
                v(0.0, 1.12 + 0.25 * f32::from(k), WALL + 0.12),
                FLAT,
            );
        }
    });
    place.of(Skin::Brass, |p| {
        // Art Deco brass trim along the reception desk front lip and key-rack cornice.
        p.slab(v(2.74, 0.022, 0.02), 0.004, v(x, 1.025, deep + 0.23), FLAT)
            .slab(v(3.02, 0.02, 0.02), 0.004, v(0.0, 2.665, WALL + 0.24), FLAT);
    });
    place.fine().of(Skin::Brass, |p| {
        for k in 0..54_u32 {
            let at = ((k % 9) as f32 + 0.5) / 9.0 * 2.96 - 1.48;
            let y = 1.16 + 0.25 * ((k / 9) as f32) + 0.15;
            if hash(k, 71) > 0.35 {
                p.rod(
                    v(at, y, WALL + 0.215),
                    v(at, y - 0.08, WALL + 0.215),
                    0.006,
                    6,
                );
                p.link(v(at, y + 0.012, WALL + 0.215), 0.013, 0.003);
            }
        }
    });
    place.fine().of(Skin::Paper, |p| {
        for k in 0..54_u32 {
            let at = ((k % 9) as f32 + 0.5) / 9.0 * 2.96 - 1.48;
            let y = 1.13 + 0.25 * ((k / 9) as f32);
            if hash(k, 72) > 0.6 {
                p.slab(
                    v(0.16, 0.012, 0.12),
                    0.002,
                    v(at, y + 0.02, WALL + 0.14),
                    Quat::from_rotation_y((hash(k, 73) - 0.5) * 0.4),
                );
            }
        }
        // The guest book, open.
        p.sheet(24, 1, |a, b| {
            let side = (a - 0.5) * 2.0;
            let rise = 0.034 * (1.0 - side.abs().powi(3)) * (side.abs() * 5.0).min(1.0);
            let at = v(side * 0.27, 1.098 + rise, (0.5 - b) * 0.36);
            (v(x + 0.45, 0.0, deep) + at, [a, b])
        });
    });
    lamp(&mut place, v(x + 1.1, 1.095, deep), 0.42);
    picture(&mut place, v(0.0, 3.25, WALL), 1.5, 0.75, Skin::Sky);
    sconce(&mut place, v(-1.85, 1.9, WALL));
    sconce(&mut place, v(1.95, 1.9, WALL));
    place.solid(
        v(x - 1.36, 0.0, deep - 0.34),
        v(x + 1.36, 1.09, deep + 0.32),
    );
    debug_assert!((foot + v(x - 1.0, 1.0, deep)).distance(BELL) < 1.0);
    let mut trunk = place.moved(step(1.65, 0.0, 0.7, -0.4));
    trunk.of(Skin::Leather, |p| {
        p.slab(v(0.8, 0.46, 0.44), 0.03, v(0.0, 0.23, 0.0), FLAT)
            .slab(
                v(0.56, 0.18, 0.38),
                0.03,
                v(0.05, 0.56, 0.0),
                Quat::from_rotation_y(0.2),
            );
    });
    trunk.of(Skin::Brass, |p| {
        for (a, y) in [(-0.4_f32, 0.0_f32), (0.4, 0.0), (-0.4, 0.46), (0.4, 0.46)] {
            for z in [-0.22_f32, 0.22] {
                p.knob(Vec3::splat(0.028), v(a, y, z), FLAT);
            }
        }
        p.slab(v(0.1, 0.08, 0.02), 0.006, v(0.0, 0.33, 0.225), FLAT);
    });
    trunk.solid(v(-0.42, 0.0, -0.24), v(0.42, 0.64, 0.24));
}

/// What ninety years did: leaves in the corners, ivy over the edges, ferns where it is damp.
fn ruin(set: &mut Set) {
    for (n, cell) in Cell::ALL.into_iter().enumerate() {
        let salt = 1000 + n as u32 * 50;
        let mut place = set.at(room(cell), Kind::Fine, When::Today);
        place.of(Skin::Plaster, |p| strew(p, cell, 40, salt));
        place.of(Skin::Boards, |p| strew(p, cell, 26, salt + 9));
    }
    for cell in Cell::ALL.into_iter().skip(3) {
        let mut place = set.at(room(cell), Kind::Fine, When::Today);
        // Off the shelves and out of the drawers.
        place
            .moved(Mat4::from_translation(v(0.0, 0.0, -2.95)))
            .of(Skin::Paper, |p| {
                litter(p, 2.4, 0.6, 16, cell as u32 * 11);
            });
    }
    let mut place = set.at(Mat4::IDENTITY, Kind::Prop, When::Today);
    place.of(Skin::Ivy, |p| {
        for (k, (x, row, wide, long)) in [
            (-6.2_f32, 3_usize, 2.0_f32, 2.4_f32),
            (-3.6, 3, 1.3, 1.5),
            (3.0, 3, 1.4, 2.0),
            (6.0, 3, 2.2, 2.7),
            (-2.4, 2, 0.9, 1.6),
            (0.4, 2, 2.6, 1.1),
            (6.7, 2, 0.9, 2.2),
            (-6.0, 1, 1.9, 1.4),
            (3.9, 1, 2.0, 1.2),
        ]
        .into_iter()
        .enumerate()
        {
            let at = v(x, FLOORS[row] + 0.16, FRONT + 0.06);
            ivy(p, at, Vec3::X * wide, Vec3::Z, long, k as u32 + 7);
        }
        for (k, x) in [-5.2_f32, -0.4, 3.2].into_iter().enumerate() {
            let at = v(x, GALLERY - 0.02, 4.12);
            ivy(
                p,
                at,
                Vec3::X * 1.7,
                Vec3::NEG_Z,
                1.2 + 0.4 * k as f32,
                k as u32 + 31,
            );
        }
    });
    place.of(Skin::Frond, |p| {
        for (k, (x, z, long)) in [
            (-6.5_f32, -3.6_f32, 0.8_f32),
            (6.5, -3.4, 0.7),
            (6.6, 3.2, 0.9),
            (-6.7, 0.4, 0.55),
            (2.1, 6.4, 0.6),
        ]
        .into_iter()
        .enumerate()
        {
            super::palm::crown(p, v(x, 0.02, z), 11, long, 600 + k as u32 * 20);
        }
    });
    place.of(Skin::Boards, |p| {
        let mut heap = Parts::new();
        litter(&mut heap, 5.0, 4.0, 60, 77);
        p.add(&heap.mesh(), Mat4::from_translation(v(2.6, 0.0, -1.0)));
        // Laths from somewhere.
        for k in 0..7_u32 {
            let h = |s: u32| hash(k, 800 + s);
            p.cuboid(
                v(0.9 + 0.9 * h(1), 0.02, 0.07),
                v(3.0 + 3.0 * h(2), 0.03 + 0.012 * k as f32, -2.8 + 4.5 * h(3)),
                Quat::from_rotation_y(h(4) * PI),
            );
        }
    });
    place.of(Skin::Plaster, |p| {
        litter(p, 13.0, 10.0, 90, 78);
    });
}

/// Rubble on the floor of `cell`, but not over a hole in it.
fn strew(p: &mut Parts, cell: Cell, count: u32, salt: u32) {
    let gap = hole(cell, cell.down());
    for k in 0..count {
        let h = |s: u32| hash(k, salt + 400 + s);
        let at = v(
            (h(1) - 0.5) * (cell.size().x - 0.4),
            0.0,
            -0.1 - (h(2) * 3.1),
        );
        let there = cell.foot() + cell.turn() * at;
        // Holes run along the wall or floor they are in.
        let along = if cell.down().x.abs() > 0.5 {
            there.y
        } else {
            there.x
        };
        let over = gap.is_some_and(|(a, b)| (a - 0.1..b + 0.1).contains(&along));
        if over && at.z > HOLE_BACK - FRONT - 0.1 {
            continue;
        }
        let mut one = Parts::new();
        litter(&mut one, 0.02, 0.02, 1, salt + k * 9);
        p.add(&one.mesh(), Mat4::from_translation(at));
    }
}

/// The signs over the bar, the desk and the bucket, and the name of the house.
pub fn signs(scene: &mut Scene, material: StandardMaterial) -> NodeId {
    let mut p = Parts::new();
    let z = FRONT + 0.1;
    let mut card = |at: Vec3, size: Vec2, part: [f32; 4], right: Vec3| {
        p.card(at, right * size.x, Vec3::Y * size.y, part);
    };
    card(
        v(-4.75, 4.32, z),
        Vec2::new(0.6, 0.3),
        [0.5, 0.25, 0.75, 0.375],
        Vec3::X,
    );
    card(
        v(4.75, 4.32, z),
        Vec2::new(1.2, 0.3),
        [0.0, 0.25, 0.5, 0.375],
        Vec3::X,
    );
    let hook = super::plan::HOOK;
    card(
        v(hook.x, hook.y + 0.76, hook.z - 0.27 + 0.021),
        Vec2::new(0.4, 0.2),
        [0.75, 0.25, 1.0, 0.375],
        Vec3::X,
    );
    card(
        v(-4.9, 10.8, z),
        Vec2::new(1.9, 0.38),
        [0.0, 0.375, 0.624, 0.5],
        Vec3::X,
    );
    card(
        v(5.2, 10.8, z),
        Vec2::new(0.9, 0.3),
        [0.625, 0.375, 1.0, 0.5],
        Vec3::X,
    );
    // The bathroom's is upright for whoever goes there on foot.
    p.card(
        v(super::plan::WALLS[2] + 0.02, 7.25, z),
        Vec3::NEG_Y * 0.5,
        Vec3::X * 0.24,
        [0.755, 0.88, 0.995, 0.995],
    );
    super::garden::picture(&mut p);
    p.spawn(
        scene,
        material,
        "hotel-signs",
        crate::interact::spec::Pose3::new(Vec3::ZERO, FLAT),
    )
}
