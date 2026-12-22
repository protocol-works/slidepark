//! The rooms over the ground floor, each on its own floor, and the gallery.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::furniture::{
    armchair, books, chair, chest, clock, curtains, lamp, parlour_palm, picture, sconce, table,
    window,
};
use super::super::kit::{Kind, Set, Skin, When, room, step};
use super::super::plan::{Cell, GALLERY, SOUTH, WIDE};
use super::super::slab::Slab;
use super::{FLAT, WALL, v};

/// Upside down over the bar: a study, with somebody reading under a lamp that stands up from the
/// ceiling, as we would say.
pub(super) fn study(set: &mut Set) {
    let mut place = set.at(room(Cell::Study), Kind::Prop, When::Both);
    // Upside down, right is left: the hole in the floor is a little left of the middle there.
    armchair(
        &mut place.moved(step(-1.62, 0.0, -1.9, -0.6)),
        1,
        Skin::Leather,
    );
    lamp(&mut place, v(-2.02, 0.0, -1.35), 1.5);
    books(
        &mut place.moved(step(1.15, 0.0, WALL + 0.17, 0.0)),
        1.9,
        2.15,
        100,
    );
    books(
        &mut place.moved(step(-1.05, 0.0, WALL + 0.17, 0.0)),
        1.9,
        2.15,
        300,
    );
    chest(
        &mut place.moved(step(1.98, 0.0, -0.8, -FRAC_PI_2)),
        0.8,
        0.8,
        3,
    );
    place.of(Skin::Brass, |p| {
        // A globe on the chest.
        p.turned(
            &[(0.1, 0.82), (0.02, 0.85), (0.015, 0.92)],
            16,
            v(1.98, 0.0, -0.8),
            FLAT,
        )
        .ring(v(1.98, 1.07, -0.8), Vec3::X, 0.17, 0.008);
    });
    place.of(Skin::Leather, |p| {
        p.egg(Vec3::splat(0.15), v(1.98, 1.07, -0.8), FLAT);
    });
}

/// The bandstand and its chairs.
pub(super) fn band(set: &mut Set) {
    let mut place = set.at(room(Cell::Band), Kind::Prop, When::Both);
    curtains(
        &mut place.moved(step(0.0, 0.0, WALL + 0.05, 0.0)),
        4.1,
        2.72,
    );
    window(&mut place, v(0.0, 1.7, WALL), 1.5, 1.3);
    for (x, z, yaw) in [(-1.75, -2.6, 0.7), (1.72, -2.75, -0.7), (-1.85, -0.8, 1.2)] {
        chair(&mut place.moved(step(x, 0.0, z, yaw)));
    }
    let mut stand = place.moved(step(1.35, 0.0, -0.95, 2.2));
    stand.of(Skin::Iron, |p| {
        for k in 0..3_u8 {
            let a = f32::from(k) / 3.0 * 2.0 * PI;
            p.rod(
                v(0.0, 0.25, 0.0),
                v(a.cos() * 0.24, 0.0, a.sin() * 0.24),
                0.008,
                6,
            );
        }
        p.rod(v(0.0, 0.2, 0.0), v(0.0, 1.05, 0.0), 0.01, 8);
        p.slab(
            v(0.46, 0.32, 0.01),
            0.004,
            v(0.0, 1.16, 0.0),
            Quat::from_rotation_x(-0.45),
        );
    });
    stand.fine().of(Skin::Paper, |p| {
        p.slab(
            v(0.4, 0.27, 0.006),
            0.002,
            v(0.0, 1.165, 0.01),
            Quat::from_rotation_x(-0.45),
        );
    });
    // A cello that waits for its player.
    let mut cello = place.moved(step(-1.9, 0.0, -1.75, 0.9));
    cello.of(Skin::Wood, |p| {
        let lean = Quat::from_rotation_x(-0.2);
        p.egg(v(0.2, 0.19, 0.07), v(0.0, 0.34, 0.0), lean)
            .egg(v(0.16, 0.17, 0.065), v(0.0, 0.62, -0.06), lean)
            .slab(v(0.045, 0.62, 0.03), 0.01, v(0.0, 1.0, -0.11), lean)
            .egg(v(0.03, 0.05, 0.03), v(0.0, 1.32, -0.18), lean);
    });
}

/// On its side, to the right of the band: somebody's parlour.
pub(super) fn parlour(set: &mut Set) {
    let mut place = set.at(room(Cell::Parlour), Kind::Prop, When::Both);
    armchair(
        &mut place.moved(step(-0.75, 0.0, -1.75, -0.35)),
        1,
        Skin::Velvet,
    );
    armchair(
        &mut place.moved(step(0.55, 0.0, -2.85, 0.0)),
        2,
        Skin::Velvet,
    );
    lamp(&mut place, v(-1.28, 0.0, -2.6), 1.45);
    window(&mut place, v(0.0, 2.35, WALL), 1.1, 1.5);
    picture(&mut place, v(1.05, 2.0, WALL), 0.5, 0.65, Skin::Leather);
    picture(&mut place, v(-1.05, 2.1, WALL), 0.42, 0.5, Skin::Leather);
    let mut tea = place.moved(step(0.72, 0.0, -1.35, 0.3));
    table(&mut tea, 0.55, 0.45, 0.5);
    tea.of(Skin::Brass, |p| {
        // A gramophone.
        p.sheet(24, 8, |a, b| {
            let turn = a * 2.0 * PI;
            let r = 0.02 + 0.17 * b * b;
            let way = v(0.35, 0.62, 0.7).normalize();
            let side = way.cross(Vec3::Y).normalize();
            let up = side.cross(way);
            let at = v(0.0, 0.66, -0.05) + way * (0.36 * b);
            (at + (side * turn.cos() + up * turn.sin()) * r, [a, b])
        });
    });
    tea.of(Skin::Wood, |p| {
        p.slab(v(0.34, 0.14, 0.32), 0.015, v(0.0, 0.575, 0.0), FLAT);
    });
}

/// On its side, to the left of the ballroom. The bed is a door.
pub(super) fn bedroom(set: &mut Set) {
    let mut place = set.at(room(Cell::Bed), Kind::Prop, When::Both);
    window(&mut place, v(0.15, 2.4, WALL), 1.0, 1.4);
    chest(&mut place.moved(step(1.18, 0.0, -2.75, 0.0)), 0.6, 0.85, 3);
    lamp(&mut place, v(1.18, 0.86, -2.8), 0.36);
    picture(&mut place, v(1.1, 2.1, WALL), 0.42, 0.55, Skin::Leather);
    picture(&mut place, v(-1.05, 2.0, WALL), 0.5, 0.65, Skin::Leather);
    // Slippers.
    place.fine().of(Skin::Velvet, |p| {
        for x in [1.05_f32, 1.18] {
            p.egg(
                v(0.045, 0.035, 0.12),
                v(x, 0.03, -0.7),
                Quat::from_rotation_y(0.2),
            );
        }
    });
}

/// Upside down under the roof, with mirrors.
pub(super) fn ballroom(set: &mut Set) {
    let mut place = set.at(room(Cell::Ball), Kind::Prop, When::Both);
    for x in [-1.35_f32, 1.35] {
        window(&mut place, v(x, 1.65, WALL), 0.9, 1.7);
    }
    curtains(&mut place.moved(step(0.0, 0.0, WALL + 0.04, 0.0)), 1.3, 2.5);
    for (x, yaw) in [(-1.7_f32, 0.3_f32), (-1.1, -0.2), (1.8, -0.4)] {
        chair(&mut place.moved(step(x, 0.0, -2.95, yaw)));
    }
    parlour_palm(&mut place.moved(step(-1.95, 0.0, -0.75, 0.0)), 1.7, 500);
    sconce(&mut place, v(0.0, 1.9, WALL));
}

/// The loft, where what is left over stands about: the only room up there that has our down.
pub(super) fn loft(set: &mut Set) {
    let mut place = set.at(room(Cell::Loft), Kind::Prop, When::Both);
    let mut fall = place.moved(step(-1.6, 0.0, -2.75, 0.4));
    fall.of(Skin::Boards, |p| {
        p.slab(v(0.9, 0.7, 0.6), 0.01, v(0.0, 0.35, 0.0), FLAT)
            .slab(
                v(0.6, 0.45, 0.5),
                0.01,
                v(0.1, 0.93, 0.0),
                Quat::from_rotation_y(0.3),
            );
    });
    clock(&mut place.moved(step(1.8, 0.0, -2.95, -0.35)));
    books(
        &mut place.moved(step(0.35, 0.0, WALL + 0.17, 0.0)),
        1.4,
        1.5,
        700,
    );
    window(&mut place, v(-0.9, 1.75, WALL), 0.9, 1.1);
    armchair(
        &mut place.moved(step(1.75, 0.0, -1.1, -1.1)),
        1,
        Skin::Leather,
    );
}

/// The gallery: doors that lead nowhere, and lamps between them.
pub(super) fn gallery(set: &mut Set) {
    let world = step(0.0, GALLERY, SOUTH - 0.03, PI);
    let mut place = set.at(world, Kind::Prop, When::Both);
    for x in [-4.6_f32, -1.6, 1.6, 4.6] {
        place.of(Skin::Wood, |p| {
            for side in [-1.0_f32, 1.0] {
                p.slab(
                    v(0.13, 2.25, 0.09),
                    0.015,
                    v(x + side * 0.56, 1.125, 0.03),
                    FLAT,
                );
            }
            p.slab(v(1.34, 0.17, 0.11), 0.02, v(x, 2.3, 0.04), FLAT)
                .slab(v(1.0, 2.18, 0.045), 0.006, v(x, 1.09, 0.02), FLAT);
            for (y, high) in [(0.52_f32, 0.72_f32), (1.47, 0.92)] {
                p.slab(v(0.72, high, 0.025), 0.012, v(x, y, 0.045), FLAT);
            }
        });
        place.of(Skin::Brass, |p| {
            p.bead(Vec3::splat(0.032), v(x + 0.4, 1.02, 0.1), FLAT).rod(
                v(x + 0.4, 1.02, 0.04),
                v(x + 0.4, 1.02, 0.1),
                0.012,
                10,
            );
        });
    }
    for x in [-6.2_f32, -3.1, 0.0, 3.1, 6.2] {
        sconce(&mut place, v(x, 1.95, 0.02));
    }
    // A runner along it, and up the wall at its west end, over the edge and on: it is the carpet of
    // the study's floor further up.
    let mut runner = set.at(Mat4::IDENTITY, Kind::Shell, When::Both);
    let half = 0.7;
    let z = 5.55;
    let y = GALLERY + 0.026;
    let bend = 0.55;
    let quarter = bend * FRAC_PI_2;
    let flat = 11.3;
    let up = 3.4;
    let total = flat + quarter + up;
    runner.of(Skin::Carpet, |p| {
        p.sheet(1, 60, |a, b| {
            let s = b * total;
            let across = z + (a - 0.5) * 2.0 * half;
            let corner = -WIDE + 0.03;
            let at = if s < flat {
                v(corner + bend + flat - s, y, across)
            } else if s < flat + quarter {
                let turn = (s - flat) / bend;
                v(
                    corner + bend - bend * turn.sin(),
                    y + bend * (1.0 - turn.cos()),
                    across,
                )
            } else {
                v(corner, y + bend + s - flat - quarter, across)
            };
            (at, [s, a * 2.0 * half])
        });
    });
}
