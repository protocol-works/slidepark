//! The rooms over the ground floor, each on its own floor, and the gallery.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::furniture::{
    armchair, books, chair, chest, clock, curtains, lamp, parlour_palm, picture, radiator, sconce,
    window,
};
use super::super::kit::{Kind, Set, Skin, When, hash, room, step};
use super::super::plan::{Cell, GALLERY, SOUTH, WIDE};
use super::super::slab::Slab;
use super::{FLAT, WALL, v};

/// Upside down over the bar: a study, with somebody reading under a lamp that stands up from the
/// ceiling, as we would say.
pub(super) fn study(set: &mut Set) {
    let mut place = set.at(room(Cell::Study), Kind::Prop, When::Both);
    // Upside down, right is left: the hole in the floor is a little left of the middle there. What
    // tells whose floor it is stands right at the edge of it.
    armchair(
        &mut place.moved(step(-1.62, 0.0, -1.0, -0.5)),
        1,
        Skin::Leather,
    );
    lamp(&mut place, v(-2.02, 0.0, -0.45), 1.5);
    place.of(Skin::Velvet, |p| {
        p.block(v(1.0, 0.014, 1.7), 0.006, v(-1.66, 0.008, -1.0), FLAT);
    });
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
    // A globe that one can walk round, on a stand of its own.
    let ball = v(1.64, 0.98, -0.62);
    place.of(Skin::Wood, |p| {
        p.turned(
            &[
                (0.3, 0.0),
                (0.28, 0.04),
                (0.06, 0.1),
                (0.045, 0.3),
                (0.08, 0.38),
                (0.03, 0.48),
                (0.03, 0.56),
            ],
            20,
            ball.with_y(0.0),
            FLAT,
        );
    });
    place.of(Skin::Brass, |p| {
        p.ring(ball, Vec3::X, 0.43, 0.014)
            .ring(ball, Vec3::Y, 0.43, 0.018);
    });
    place.of(Skin::Map, |p| {
        p.sheet(36, 20, |a, b| {
            let (turn, down) = (-a * 2.0 * PI, b * PI);
            let way = v(
                turn.cos() * down.sin(),
                -down.cos(),
                turn.sin() * down.sin(),
            );
            let tilt = Quat::from_rotation_x(0.41);
            (ball + tilt * way * 0.39, [a, 1.0 - b])
        });
    });
}

/// The bandstand and its chairs.
pub(super) fn band(set: &mut Set) {
    let mut place = set.at(room(Cell::Band), Kind::Prop, When::Both);
    // Behind them the shell that every bandstand has, to throw the waltz at the dancers.
    place.of(Skin::Linen, |p| {
        let flutes = 11;
        p.sheet(flutes * 8, 8, |a, b| {
            let turn = PI * (1.0 - a);
            let flute = (a * flutes as f32 * PI).sin().abs();
            let r = 0.16 + (1.86 + 0.14 * flute) * b;
            let deep = 0.05 + 0.75 * b * b - 0.16 * flute * b;
            let at = v(turn.cos() * r, 0.32 + turn.sin() * r * 1.05, WALL + deep);
            (at, [a * 4.0, b * 2.0])
        });
    });
    place.of(Skin::Brass, |p| {
        p.egg(v(0.2, 0.2, 0.12), v(0.0, 0.36, WALL + 0.1), FLAT);
    });
    place.of(Skin::Wood, |p| {
        p.slab(v(4.1, 0.32, 0.5), 0.02, v(0.0, 0.16, WALL + 0.25), FLAT);
    });
    // All of it stands against the back: the floor in front of it is for dancing.
    for (x, z, yaw) in [(-1.75, -2.6, 0.7), (1.72, -2.75, -0.7), (-0.95, -2.72, 0.2)] {
        chair(&mut place.moved(step(x, 0.0, z, yaw)));
    }
    let mut stand = place.moved(step(0.3, 0.0, -2.7, 0.1));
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
    let mut cello = place.moved(step(1.02, 0.0, -2.72, -0.3));
    cello.of(Skin::Wood, |p| {
        let lean = Quat::from_rotation_x(-0.2);
        p.egg(v(0.2, 0.19, 0.07), v(0.0, 0.34, 0.0), lean)
            .egg(v(0.16, 0.17, 0.065), v(0.0, 0.62, -0.06), lean)
            .slab(v(0.045, 0.62, 0.03), 0.01, v(0.0, 1.0, -0.11), lean)
            .egg(v(0.03, 0.05, 0.03), v(0.0, 1.32, -0.18), lean);
    });
}

/// On its side, to the right of the band: the bathroom, with somebody in the bath. The floor has a
/// hole in the middle that is an arch to everybody else; all of it stands behind or beside that.
pub(super) fn bathroom(set: &mut Set) {
    let mut place = set.at(room(Cell::Parlour), Kind::Prop, When::Both);
    let deep = -2.93;
    let mut bath = place.moved(step(0.05, 0.0, deep, PI));
    super::super::fittings::tub(&mut bath);
    // Up to the elbows in foam.
    bath.fine().only(When::Film).of(Skin::Enamel, |p| {
        for k in 0..46_u32 {
            let h = |s: u32| hash(k, 2100 + s);
            let (x, z) = ((h(1) - 0.5) * 1.46, (h(2) - 0.5) * 0.6);
            let heap = 0.62 + 0.13 * h(3) * (1.0 - (z / 0.36).powi(2));
            let size = 0.05 + 0.055 * h(4);
            p.knob(v(size * 1.2, size, size * 1.2), v(x, heap, z), FLAT);
        }
    });
    // The shower: a rail round the end of it and a curtain that hangs the way everything does here.
    let rail = 2.28;
    place.of(Skin::Brass, |p| {
        p.rod(
            v(1.16, 0.0, WALL + 0.1),
            v(1.16, 2.5, WALL + 0.1),
            0.018,
            10,
        )
        .bent(
            &[
                v(1.16, 2.45, WALL + 0.1),
                v(1.12, 2.62, WALL + 0.12),
                v(0.9, 2.6, deep),
                v(0.82, 2.46, deep),
            ],
            0.018,
            10,
        )
        .turned(
            &[(0.02, 0.0), (0.12, -0.05), (0.125, -0.065), (0.001, -0.065)],
            22,
            v(0.82, 2.46, deep),
            FLAT,
        )
        .rod(v(-1.42, rail, -2.5), v(1.42, rail, -2.5), 0.014, 8);
        // A rail for towels at the edge of the floor.
        for y in [0.55_f32, 0.98] {
            p.rod(v(-1.3, y, -0.95), v(-1.3, y, -0.25), 0.012, 8);
        }
        for z in [-0.95_f32, -0.25] {
            p.rod(v(-1.3, 0.0, z), v(-1.3, 1.0, z), 0.014, 8).knob(
                Vec3::splat(0.024),
                v(-1.3, 1.01, z),
                FLAT,
            );
        }
    });
    place.of(Skin::Ticking, |p| {
        p.sheet(48, 6, |a, b| {
            let fold = 0.055 * (a * 44.0).sin() * (0.5 + 0.5 * b);
            let x = 1.4 - 0.72 * a;
            (
                v(x, rail - 0.03 - 1.86 * b, -2.5 + fold),
                [a * 1.6, b * 1.9],
            )
        });
    });
    place.of(Skin::Linen, |p| {
        // Over the towel rail, longer on this side.
        p.sheet(6, 12, |a, b| {
            let z = -0.88 + 0.52 * a;
            let s = b * 1.05;
            let at = if s < 0.62 {
                v(-1.322 - 0.012 * (a * 9.0).sin(), 0.38 + s, z)
            } else {
                v(-1.278, 0.98 - (s - 0.62), z)
            };
            (at, [a, b])
        });
    });
    // A washstand on the other side, with its mirror over it on the wall at the back.
    place.of(Skin::Enamel, |p| {
        p.turned(
            &[
                (0.15, 0.0),
                (0.12, 0.05),
                (0.08, 0.2),
                (0.08, 0.6),
                (0.14, 0.7),
                (0.24, 0.8),
                (0.25, 0.86),
                (0.22, 0.85),
                (0.12, 0.74),
                (0.001, 0.72),
            ],
            28,
            v(1.24, 0.0, -0.5),
            FLAT,
        );
    });
    place.of(Skin::Brass, |p| {
        p.bent(
            &[
                v(1.44, 0.84, -0.5),
                v(1.44, 1.02, -0.5),
                v(1.3, 1.02, -0.5),
                v(1.29, 0.95, -0.5),
            ],
            0.013,
            8,
        );
    });
    window(&mut place, v(-0.35, 2.0, WALL), 0.9, 1.2);
}

/// On its side, to the left of the ballroom. The bed is a door.
pub(super) fn bedroom(set: &mut Set) {
    let mut place = set.at(room(Cell::Bed), Kind::Prop, When::Both);
    window(&mut place, v(0.15, 2.4, WALL), 1.0, 1.4);
    chest(&mut place.moved(step(1.18, 0.0, -2.75, 0.0)), 0.6, 0.85, 3);
    lamp(&mut place, v(1.18, 0.86, -2.8), 0.36);
    picture(&mut place, v(1.1, 2.1, WALL), 0.42, 0.55, Skin::Leather);
    picture(&mut place, v(-1.05, 2.0, WALL), 0.5, 0.65, Skin::Leather);
    radiator(&mut place.moved(step(0.05, 0.0, WALL + 0.14, 0.0)), 7);
    // Slippers.
    place.fine().of(Skin::Velvet, |p| {
        for x in [1.05_f32, 1.18] {
            p.egg(
                v(0.045, 0.035, 0.12),
                v(x, 0.03, -0.85),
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
    radiator(&mut place.moved(step(1.15, 0.0, WALL + 0.14, 0.0)), 8);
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
    // The moon of some operetta, cut out of plywood.
    let moon = v(1.55, 1.95, -0.42);
    for (side, off) in [(1.0_f32, 0.0_f32), (-1.0, -0.012)] {
        place.of(Skin::Linen, |p| {
            p.sheet(40, 2, |a, b| {
                let turn = 0.95 + (2.0 * PI - 1.9) * if side > 0.0 { a } else { 1.0 - a };
                let outer = v(turn.cos(), turn.sin(), 0.0) * 0.66;
                // The inner edge is a circle further to the right through the same two tips.
                let tip = v(0.95_f32.cos(), 0.95_f32.sin(), 0.0) * 0.66;
                let middle = 0.52;
                let r = v(tip.x - middle, tip.y, 0.0).length();
                let from = tip.y.atan2(tip.x - middle);
                let k = (turn - 0.95) / (2.0 * PI - 1.9);
                let way = from + (2.0 * PI - 2.0 * from) * k;
                let inner = v(middle + way.cos() * r, way.sin() * r, 0.0);
                (moon + inner.lerp(outer, b) + Vec3::Z * off, [a, b])
            });
        });
    }
    place.of(Skin::Husk, |p| {
        for x in [-0.38_f32, 0.0] {
            let y = (0.66_f32 * 0.66 - x * x).sqrt();
            p.rod(
                moon + v(x, y - 0.03, -0.006),
                moon + v(x, 0.95, -0.006),
                0.008,
                5,
            );
        }
    });
    clock(&mut place.moved(step(1.8, 0.0, -2.95, -0.35)));
    books(
        &mut place.moved(step(0.35, 0.0, WALL + 0.17, 0.0)),
        1.4,
        1.5,
        700,
    );
    window(&mut place, v(-0.9, 1.75, WALL), 0.9, 1.1);
    radiator(&mut place.moved(step(-0.78, 0.0, WALL + 0.14, 0.0)), 7);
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
            // Knob, escutcheon plate, room-number plaque, and stepped Art Deco lintel bar.
            p.knob(Vec3::splat(0.032), v(x + 0.4, 1.02, 0.1), FLAT)
                .rod(v(x + 0.4, 1.02, 0.04), v(x + 0.4, 1.02, 0.1), 0.012, 10)
                .slab(v(0.055, 0.17, 0.012), 0.004, v(x + 0.4, 0.99, 0.048), FLAT)
                .slab(v(0.18, 0.095, 0.014), 0.004, v(x, 1.72, 0.062), FLAT)
                .slab(v(1.18, 0.024, 0.022), 0.005, v(x, 2.39, 0.095), FLAT);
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
            // Its face is up here, and into the room on the wall.
            let across = z + (0.5 - a) * 2.0 * half;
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
