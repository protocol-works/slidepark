//! The room itself: vinyl tiles, a dado, a window on to a corridor with its blinds down, and two
//! doors. The ceiling is in `ceiling.rs`.
//!
//! Everything in the office is modelled as it is seen from the slide: `x` metres on along the
//! slide from the middle of the glass, `y` up from the floor, and `d` metres away from the slide,
//! which is `-z`.

use std::f32::consts::PI;

use relic::prelude::*;

use super::stock::{CLOCK, CORRIDOR, KEYS, LAMP, Set, Stuff, Swatch, TEA_MONEY};
use super::{BEND, BORE, FLOOR};
use crate::interact::kit::Parts;
use crate::links::meshkit::{hash1, hash2, noise, smooth};

/// From one end of the room to the other, and from behind the slide to the back wall.
pub(super) const LONG: (f32, f32) = (-5.1, 7.5);
pub(super) const DEEP: (f32, f32) = (-1.4, 7.6);
pub(super) const CEILING: f32 = 2.6;
/// Where the green stops and the cream starts.
const DADO: f32 = 1.06;
/// A floor tile and a ceiling tile, metres along each side.
const TILE: f32 = 0.3;
pub(super) const PANEL: f32 = 0.6;
/// The window on to the corridor and the two doors beside it: from, to, and how high.
pub(super) const WINDOW: (Vec2, Vec2) = (Vec2::new(0.5, 0.96), Vec2::new(3.8, 2.22));
pub(super) const DOOR: (f32, f32) = (5.0, 5.88);
const SIDE_DOOR: (f32, f32) = (4.7, 5.58);
const LINTEL: f32 = 2.06;
/// Where the hole that the slide goes through ends, and how high it is.
const HEAD: (f32, f32) = (5.65, 2.02);
/// How deep the wall is where there is a hole in it.
const REVEAL: f32 = 0.12;
/// Where the board with the keys hangs, and how wide and high it is.
const KEY_BOARD: (Vec3, Vec2) = (Vec3::new(4.40, 1.52, -7.585), Vec2::new(0.62, 0.41));

/// The place `x` along, `y` up and `d` away.
pub(super) const fn at(x: f32, y: f32, d: f32) -> Vec3 {
    Vec3::new(x, y, -d)
}

/// Where a mesh that is flat as a whole reads the lightmap: a point of the floor and the ceiling
/// by its place, and of the walls by its row.
pub(super) fn lightmap_uv(stuff: Stuff, pos: Vec3, uv: [f32; 2]) -> Option<[f32; 2]> {
    let (long, deep) = (LONG.1 - LONG.0, DEEP.1 - DEEP.0);
    let row = |height: f32| {
        let k = (uv[1] / ROW).floor();
        [
            uv[0] / long,
            (k + (uv[1] - k * ROW) / (height + 0.12)) / 4.0,
        ]
    };
    match stuff {
        Stuff::Floor | Stuff::Ceiling => Some([
            ((pos.x - LONG.0) / long).clamp(0.0, 1.0),
            ((-pos.z - DEEP.0) / deep).clamp(0.0, 1.0),
        ]),
        Stuff::Wall => Some(row(CEILING + 0.02 - DADO)),
        Stuff::Dado => Some(row(DADO)),
        _ => None,
    }
}

/// Metres of texture from one wall's row to the next.
const ROW: f32 = 10.0;

/// One wall, `k`th in the lightmap, from `start` along the unit way `along`, with holes in it.
fn wall(set: &mut Set, k: usize, start: Vec3, along: Vec3, length: f32, holes: &[(Vec2, Vec2)]) {
    let mut xs = vec![0.0, length];
    let mut ys = vec![0.0, DADO, CEILING + 0.02];
    for (low, high) in holes {
        xs.extend([low.x, high.x]);
        ys.extend([low.y, high.y]);
    }
    for list in [&mut xs, &mut ys] {
        list.sort_by(f32::total_cmp);
        list.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    }
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            let middle = Vec2::new(x[0] + x[1], y[0] + y[1]) * 0.5;
            let open =
                |(low, high): &(Vec2, Vec2)| middle.cmpgt(*low).all() && middle.cmplt(*high).all();
            if holes.iter().any(open) {
                continue;
            }
            let (stuff, foot) = if middle.y < DADO {
                (Stuff::Dado, 0.0)
            } else {
                (Stuff::Wall, DADO)
            };
            set.of(stuff).sheet(1, 1, |u, v| {
                let (a, b) = (x[0] + (x[1] - x[0]) * u, y[0] + (y[1] - y[0]) * v);
                let uv = [a, k as f32 * ROW + b - foot];
                (start + along * a + Vec3::Y * b, uv)
            });
        }
    }
}

/// A frame round a hole in a wall whose middle is at `at`, seen along `-z`.
fn frame(set: &mut Set, at: Vec3, size: Vec2, wide: f32, sill: bool) {
    let half = size * 0.5;
    for side in [-1.0_f32, 1.0] {
        let x = side * (half.x + wide * 0.5 - 0.012);
        let size = Vec3::new(wide, size.y + wide * 2.0 - 0.024, REVEAL + 0.04);
        set.slab(
            Stuff::Steel,
            size,
            at + Vec3::new(x, 0.0, -REVEAL * 0.5 + 0.02),
        );
    }
    for (side, needed) in [(-1.0_f32, sill), (1.0, true)] {
        if needed {
            let y = side * (half.y + wide * 0.5 - 0.012);
            let size = Vec3::new(size.x, wide, REVEAL + 0.04);
            set.slab(
                Stuff::Steel,
                size,
                at + Vec3::new(0.0, y, -REVEAL * 0.5 + 0.02),
            );
        }
    }
}

/// A door with a wired pane, its frame and what is screwed to it, its middle at the origin's foot
/// and its face towards `+z`.
fn door(width: f32) -> Set {
    let mut set = Set::new();
    let z = -0.05;
    frame(
        &mut set,
        Vec3::new(0.0, LINTEL * 0.5, 0.0),
        Vec2::new(width, LINTEL),
        0.07,
        false,
    );
    // The leaf, in four pieces round its pane.
    let (pane, half) = (Vec2::new(0.0, 1.45), Vec2::new(0.15, 0.34));
    let (w, h) = (width * 0.5 - 0.004, LINTEL - 0.008);
    let mut board = |low: Vec2, high: Vec2| {
        let (size, middle) = (high - low, (low + high) * 0.5);
        set.slab(Stuff::Wood, size.extend(0.044), middle.extend(z));
    };
    board(Vec2::new(-w, 0.008), Vec2::new(pane.x - half.x, h));
    board(Vec2::new(pane.x + half.x, 0.008), Vec2::new(w, h));
    board(
        Vec2::new(pane.x - half.x, 0.008),
        Vec2::new(pane.x + half.x, pane.y - half.y),
    );
    board(
        Vec2::new(pane.x - half.x, pane.y + half.y),
        Vec2::new(pane.x + half.x, h),
    );
    // Beads round the pane, and the frame of a panel under it.
    let face = z + 0.022;
    let mut bead = |low: Vec2, high: Vec2, wide: f32| {
        for x in [low.x, high.x] {
            let size = Vec3::new(wide, high.y - low.y + wide, 0.012);
            set.slab(
                Stuff::Wood,
                size,
                Vec3::new(x, (low.y + high.y) * 0.5, face + 0.004),
            );
        }
        for y in [low.y, high.y] {
            let size = Vec3::new(high.x - low.x, wide, 0.012);
            set.slab(
                Stuff::Wood,
                size,
                Vec3::new((low.x + high.x) * 0.5, y, face + 0.004),
            );
        }
    };
    bead(pane - half, pane + half, 0.022);
    bead(Vec2::new(-w + 0.12, 0.34), Vec2::new(w - 0.12, 0.90), 0.026);
    let plate = |p: &mut Parts, size: Vec2, middle: Vec3| {
        p.block(size.extend(0.003), 0.001, middle, Quat::IDENTITY);
    };
    let metal = set.of(Stuff::Metal);
    plate(
        metal,
        Vec2::new(width - 0.08, 0.20),
        Vec3::new(0.0, 0.125, face + 0.002),
    );
    plate(
        metal,
        Vec2::new(0.075, 0.30),
        Vec3::new(w - 0.085, 1.16, face + 0.002),
    );
    let grip = Vec3::new(w - 0.07, 0.98, face);
    metal.bent(
        &[
            grip,
            grip + Vec3::new(0.0, 0.0, 0.045),
            grip + Vec3::new(-0.03, 0.0, 0.055),
            grip + Vec3::new(-0.12, -0.004, 0.052),
        ],
        0.009,
        8,
    );
    for y in [0.24, 1.02, 1.80] {
        metal.rod(
            Vec3::new(-w - 0.004, y - 0.05, face),
            Vec3::new(-w - 0.004, y + 0.05, face),
            0.008,
            8,
        );
    }
    set
}

/// The blinds in the window: three, and the last has come off at one end.
fn blinds(set: &mut Set) {
    let (low, high) = WINDOW;
    let wide = (high.x - low.x) / 3.0;
    for k in 0..3 {
        let from = low.x + wide * k as f32 + 0.035;
        let long = wide - 0.07;
        let crooked = if k == 2 { 1.0 } else { 0.0 };
        set.slab(
            Stuff::Steel,
            Vec3::new(long, 0.034, 0.034),
            at(from + long * 0.5, high.y - 0.03, 7.62),
        );
        let drop = [1.02, 0.80, 1.10][k];
        let many = 27;
        set.dab(Swatch::Cream, |p| {
            for i in 0..many {
                let hash = hash2(i, k as i32, 71);
                let down = 0.07 + drop * i as f32 / many as f32;
                // A slat here and there has been bent by somebody looking out.
                let bent = if hash > 0.90 { 0.5 } else { 0.0 };
                let turn = 0.55 + 0.10 * (hash - 0.5) + bent;
                p.sheet(6, 1, |u, v| {
                    let fall = crooked * u * (0.16 + 0.34 * i as f32 / many as f32);
                    let sag =
                        0.004 * (u * PI).sin() + bent * 0.03 * (-(u - 0.6).powi(2) * 60.0).exp();
                    let across = (v - 0.5) * 0.030;
                    let x = from + long * u;
                    let y = high.y - down - fall - sag + across * turn.sin();
                    (at(x, y, 7.62 - across * turn.cos()), [u * long, v * 0.03])
                });
            }
        });
        set.dab(Swatch::White, |p| {
            for u in [0.14, 0.5, 0.86] {
                let x = from + long * u;
                let end = high.y - 0.07 - drop - crooked * u * 0.5;
                p.rod(at(x, high.y - 0.04, 7.60), at(x, end, 7.60), 0.0016, 4);
            }
        });
    }
}

/// The board with the keys, all of them back and all alike.
fn key_board(set: &mut Set) {
    let (middle, size) = KEY_BOARD;
    set.slab(Stuff::Wood, (size + 0.05).extend(0.02), middle);
    let face = middle + Vec3::Z * 0.0125;
    set.picture(face, Vec3::X * size.x, Vec3::Y * size.y, KEYS);
    for j in 0..3 {
        for i in 0..3 {
            let x = (90.0 + 166.0 * i as f32) / 512.0 - 0.5;
            let y = 0.5 - (126.0 + 76.0 * j as f32) / 336.0;
            let hook = face + Vec3::new(x * size.x, y * size.y, 0.0);
            let metal = set.of(Stuff::Metal);
            let out = hook + Vec3::new(0.0, -0.004, 0.018);
            metal.rod(hook, out, 0.0022, 6);
            metal.rod(out, out + Vec3::Y * 0.010, 0.0022, 6);
            let ring = hook + Vec3::new(0.0, -0.014, 0.010);
            metal.ring(ring, Vec3::Z, 0.011, 0.0016);
            let hang = 0.10 * (hash2(i, j, 5) - 0.5);
            let down = |far: f32| ring + Vec3::new(hang * far, -far, 0.004);
            metal.rod(down(0.011), down(0.050), 0.0026, 6);
            metal.block(
                Vec3::new(0.012, 0.010, 0.002),
                0.0008,
                down(0.046) + Vec3::X * 0.006,
                Quat::IDENTITY,
            );
            let swatch = Swatch::Teal;
            set.block(
                swatch,
                Vec3::new(0.020, 0.030, 0.003),
                ring + Vec3::new(-0.012, -0.026, 0.006),
            );
        }
    }
}

/// How near to the slide the floor comes at `x`: up to the outside of the tube and no further.
fn brink(x: f32) -> f32 {
    /// How far off the middle of the tube the floor ends.
    const OFF: f32 = 0.92;
    let (over, _) = slide(x);
    if over >= OFF {
        return DEEP.0;
    }
    let reach = BEND + (OFF * OFF - over * over).sqrt();
    (reach * reach - x * x).sqrt() - BEND - BORE
}

/// The middle of the slide at `x`: how high over the floor, and how far from the glass.
pub(super) fn slide(x: f32) -> (f32, f32) {
    (
        FLOOR + 0.0115 * x * x,
        (BEND * BEND - x * x).max(0.0).sqrt() - BEND - BORE,
    )
}

/// The floor: every tile its own piece of the picture, some gone and some with a corner up.
fn floor(set: &mut Set) {
    let across = ((LONG.1 - LONG.0) / TILE).round() as i32;
    let deep = ((DEEP.1 - DEEP.0) / TILE).round() as i32;
    for j in 0..deep {
        for i in 0..across {
            let (x, d) = (LONG.0 + i as f32 * TILE, DEEP.0 + j as f32 * TILE);
            // Where the water stood they have come off.
            let soaked = smooth(1.5, 0.1, d) * smooth(0.45, 0.6, noise(x * 0.9, d * 0.9, 77));
            let edge = brink(x).min(brink(x + TILE));
            if d + TILE < edge || hash2(i, j, 31) < 0.006 + 0.40 * soaked {
                continue;
            }
            let pick = (hash2(i, j, 32) * 36.0) as i32;
            let turn = (hash2(i, j, 33) * 4.0) as i32;
            let up = if hash2(i, j, 34) < 0.012 + 0.16 * soaked {
                0.012 + 0.05 * hash2(i, j, 35)
            } else {
                0.0
            };
            let cuts = if up > 0.0 { 5 } else { 1 };
            let lip = 0.0002 * hash2(i, j, 36);
            set.of(Stuff::Floor).sheet(cuts, cuts, |u, v| {
                let (a, b) = match turn {
                    0 => (u, v),
                    1 => (v, 1.0 - u),
                    2 => (1.0 - u, 1.0 - v),
                    _ => (1.0 - v, u),
                };
                let curl = ((a + b - 1.0) / 1.0).max(0.0);
                let inset = |t: f32| 0.004 + 0.992 * t;
                let uv = [(pick % 6) as f32 + inset(a), (pick / 6) as f32 + inset(b)];
                let x = x + TILE * u;
                (
                    at(x, lip + up * curl * curl, (d + TILE * v).max(brink(x))),
                    uv.map(|c| c / 6.0),
                )
            });
        }
    }
    // A few of those that came off, where somebody stacked them.
    for k in 0..5 {
        let turn = Quat::from_rotation_y(0.4 * hash1(k, 8) + 0.2 * k as f32);
        let tile = Vec3::new(3.95, 0.004 + 0.004 * k as f32, -0.62);
        set.of(Stuff::Floor).sheet(1, 1, |u, v| {
            let p = Vec3::new(TILE * (u - 0.5), 0.0, -TILE * (v - 0.5));
            (tile + turn * p, [(k as f32 + u) / 6.0, v / 6.0])
        });
    }
    let slab = |set: &mut Set, y: f32, up: bool| {
        set.of(Stuff::Slab)
            .sheet(if up { 42 } else { 1 }, 1, |u, v| {
                let x = LONG.0 + (LONG.1 - LONG.0) * u;
                let v = if up { v } else { 1.0 - v };
                let edge = if up { brink(x) } else { DEEP.0 };
                let d = edge + (DEEP.1 - edge) * v;
                (at(x, y, d), [x, d])
            });
    };
    slab(set, -0.003, true);
    slab(set, CEILING + 0.62, false);
}

/// The underside of the wall over the slide, as whoever looks up past the open door sees it: without
/// it there is nothing between the head of that hole and the top of the tube. It climbs away from
/// the room, for the slide comes by under it again.
pub(super) fn soffit() -> Set {
    const FROM: f32 = 1.5;
    let mut set = Set::new();
    set.of(Stuff::Wall).sheet(6, 2, |u, v| {
        let (x, d) = (FROM + (HEAD.0 - FROM) * u, DEEP.0 - 1.4 * v);
        (at(x, HEAD.1 + 0.4 * v, d), [x, d])
    });
    set
}

/// Everything that does not change from one time round to the next.
pub(super) fn build(set: &mut Set) {
    floor(set);
    super::ceiling::build(set);
    let (long, deep) = (LONG.1 - LONG.0, DEEP.1 - DEEP.0);
    let door_hole = |from: f32, to: f32| (Vec2::new(from, -0.01), Vec2::new(to, LINTEL));
    let origin = Vec2::new(LONG.0, 0.0);
    wall(
        set,
        0,
        at(LONG.0, 0.0, DEEP.1),
        Vec3::X,
        long,
        &[
            (WINDOW.0 - origin, WINDOW.1 - origin),
            door_hole(DOOR.0 - LONG.0, DOOR.1 - LONG.0),
        ],
    );
    wall(
        set,
        1,
        at(LONG.1, 0.0, DEEP.1),
        Vec3::Z,
        deep,
        &[door_hole(DEEP.1 - SIDE_DOOR.1, DEEP.1 - SIDE_DOOR.0)],
    );
    wall(set, 2, at(LONG.0, 0.0, DEEP.0), Vec3::NEG_Z, deep, &[]);
    // On this side the slide goes through, and the wall is only over it and beyond.
    wall(
        set,
        3,
        at(LONG.1, 0.0, DEEP.0),
        Vec3::NEG_X,
        long,
        &[(
            Vec2::new(LONG.1 - HEAD.0, -0.01),
            Vec2::new(long - 0.02, HEAD.1),
        )],
    );

    let (low, high) = WINDOW;
    frame(
        set,
        at((low.x + high.x) * 0.5, (low.y + high.y) * 0.5, DEEP.1),
        high - low,
        0.05,
        true,
    );
    for k in 1..3 {
        let x = low.x + (high.x - low.x) * k as f32 / 3.0;
        let size = Vec3::new(0.05, high.y - low.y, 0.06);
        set.slab(
            Stuff::Steel,
            size,
            at(x, (low.y + high.y) * 0.5, DEEP.1 + 0.09),
        );
    }
    blinds(set);
    let middle = |(from, to): (f32, f32)| (from + to) * 0.5;
    let back = Mat4::from_translation(at(middle(DOOR), 0.0, DEEP.1));
    set.place(door(DOOR.1 - DOOR.0), back);
    let side = Mat4::from_rotation_translation(
        Quat::from_rotation_y(-PI * 0.5),
        at(LONG.1, 0.0, middle(SIDE_DOOR)),
    );
    set.place(door(SIDE_DOOR.1 - SIDE_DOOR.0), side);

    key_board(set);
    set.picture(
        at(6.30, 1.50, DEEP.1 - 0.004),
        Vec3::X * 0.21,
        Vec3::Y * 0.30,
        TEA_MONEY,
    );
    // The clock over the door, stopped.
    let clock = at(middle(DOOR), 2.33, DEEP.1 - 0.03);
    set.dab(Swatch::Black, |p| {
        p.ring(clock, Vec3::Z, 0.15, 0.014);
    });
    (set.of(Stuff::Props)).dial(clock, Vec3::X * 0.15, Vec3::Y * 0.15, 0.0, CLOCK);
    set.dab(Swatch::Black, |p| {
        for (turn, long, wide) in [(0.62_f32, 0.115, 0.0035), (-0.94, 0.076, 0.005)] {
            let tip = clock + Vec3::new(turn.sin() * long, turn.cos() * long, 0.008);
            p.rod(clock + Vec3::Z * 0.008, tip, wide, 4);
        }
    });
    // Rail and skirting, in lengths, so that each takes the light of its own piece of wall.
    for k in 0..12 {
        let wide = long / 12.0;
        let x = LONG.0 + wide * (k as f32 + 0.5);
        if !(DOOR.0 - 0.5..DOOR.1 + 0.6).contains(&x) {
            set.slab(
                Stuff::Wood,
                Vec3::new(wide, 0.05, 0.022),
                at(x, DADO, DEEP.1 - 0.01),
            );
            set.block(
                Swatch::Rubber,
                Vec3::new(wide, 0.10, 0.012),
                at(x, 0.05, DEEP.1 - 0.006),
            );
        }
        let wide = deep / 12.0;
        let d = DEEP.0 + wide * (k as f32 + 0.5);
        if !(SIDE_DOOR.0 - 0.4..SIDE_DOOR.1 + 0.4).contains(&d) {
            set.slab(
                Stuff::Wood,
                Vec3::new(0.022, 0.05, wide),
                at(LONG.1 - 0.01, DADO, d),
            );
            set.block(
                Swatch::Rubber,
                Vec3::new(0.012, 0.10, wide),
                at(LONG.1 - 0.006, 0.05, d),
            );
        }
    }
}

/// What gives light behind the panes: the corridor, through the doors and between the slats.
pub(super) fn beyond() -> MeshData {
    let mut glow = Parts::new();
    let (low, high) = WINDOW;
    let [x0, y0, x1, y1] = LAMP;
    glow.sheet(6, 3, |u, v| {
        let p = at(
            low.x + (high.x - low.x) * u,
            low.y + (high.y - low.y) * v,
            DEEP.1 + 0.16,
        );
        // The soft middle of one tube of the lamp: brightest half way up.
        let uv = [
            x0 + (x1 - x0) * (0.2 + 0.6 * u),
            y0 + (y1 - y0) * (0.05 + 0.42 * (1.0 - v)),
        ];
        (p, uv)
    });
    let pane = Vec2::new(0.30, 0.68);
    let x = (DOOR.0 + DOOR.1) * 0.5;
    glow.card(
        at(x, 1.45, DEEP.1 + 0.052),
        Vec3::X * pane.x,
        Vec3::Y * pane.y,
        CORRIDOR,
    );
    let d = (SIDE_DOOR.0 + SIDE_DOOR.1) * 0.5;
    glow.card(
        at(LONG.1 + 0.052, 1.45, d),
        Vec3::Z * pane.x,
        Vec3::Y * pane.y,
        CORRIDOR,
    );
    glow.mesh()
}
