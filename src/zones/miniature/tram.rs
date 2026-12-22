//! The tram as it stands on the set: as long and as wide as the one on the table, but with sashes
//! in its windows, seats and a light behind them, and a name to go to. It is built in metres and
//! hung in the board like the small one: it drives along `-Z`, and its origin is on the rails.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::park::{Kind, Pile};
use super::scale::TIMES;
use super::small::{Small, Swatch};
use super::state::FLOOR;

const LEVEL: Quat = Quat::IDENTITY;
/// A metre of the set, on the table.
const M: f32 = 1.0 / TIMES;
/// Half its width and its length, and half the bay in its middle.
const HALF: f32 = 0.68;
const LONG: f32 = 2.10;
const BAY: f32 = 0.80;
/// How high over the floor the windows begin and end, and the roof.
const RAIL: f32 = 0.72;
const HEAD: f32 = 1.42;
const ROOF: f32 = 1.72;
/// Where it goes, on both ends, and along its side.
const GOES: &str = "LOFT";
const LINE: &str = "VALLEY-LOFT";

/// Something in metres over the floor of the bay.
fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y + FLOOR, z) * M
}

fn m(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z) * M
}

/// Everything but what glows, by what it is made of.
pub fn fine() -> Vec<(Option<Kind>, MeshData)> {
    let mut pile = Pile::new();
    chassis(&mut pile);
    for end in [-1.0, 1.0] {
        cab(&mut pile, end);
    }
    bay(&mut pile);
    roof(&mut pile);
    // One stands right beside it; and what is yellow on it is brass.
    pile.finish_as(5.0, |kind| match kind {
        Kind::Yellow => Some(Swatch::Oil),
        kind => kind.swatch(),
    })
}

/// Its frame, its wheels in their boxes, and the boards of its floor.
fn chassis(pile: &mut Pile) {
    for x in [-0.45, 0.45] {
        pile.of(Kind::Iron)
            .block(m(0.09, 0.16, 3.9), 0.001, m(x, 0.31, 0.0), LEVEL);
    }
    for z in [-1.24, -0.88, 0.88, 1.24] {
        for side in [-1.0, 1.0] {
            let hub = m(side * 0.42, 0.17, z);
            let out = Vec3::X * side * M;
            let iron = pile.of(Kind::Iron);
            iron.rod(hub - out * 0.05, hub + out * 0.03, 0.17 * M, 22);
            iron.rod(hub - out * 0.07, hub - out * 0.045, 0.195 * M, 22);
            iron.rod(hub, hub + out * 0.15, 0.045 * M, 10);
            // The box of its axle, on its spring.
            iron.block(m(0.10, 0.15, 0.17), 0.0005, hub + out * 0.13, LEVEL);
            for k in 0..3 {
                let long = 0.40 - 0.10 * k as f32;
                let leaf = hub + out * 0.14 + m(0.0, 0.095 + 0.018 * k as f32, 0.0);
                iron.cuboid(m(0.05, 0.014, long), leaf, LEVEL);
            }
        }
    }
    for k in 0..9 {
        let x = -HALF + (k as f32 + 0.5) * HALF * 2.0 / 9.0;
        pile.of(Kind::Timber).block(
            m(HALF * 2.0 / 9.0 - 0.006, 0.05, LONG * 2.0),
            0.0004,
            at(x, -0.026 - 0.002 * (k % 2) as f32, 0.0),
            LEVEL,
        );
    }
    // A step along both sides of the bay, and the buffer beams.
    for side in [-1.0, 1.0] {
        pile.of(Kind::Iron).block(
            m(0.05, 0.10, LONG * 2.0),
            0.0005,
            at(side * (HALF + 0.005), -0.05, 0.0),
            LEVEL,
        );
        pile.of(Kind::Iron).block(
            m(1.16, 0.15, 0.10),
            0.001,
            m(0.0, 0.30, side * (LONG + 0.07)),
            LEVEL,
        );
        for x in [-0.42, 0.42] {
            let from = m(x, 0.30, side * (LONG + 0.10));
            let iron = pile.of(Kind::Iron);
            iron.rod(from, from + Vec3::Z * side * 0.12 * M, 0.035 * M, 10);
            let face = from + Vec3::Z * side * 0.12 * M;
            iron.rod(face, face + Vec3::Z * side * 0.025 * M, 0.10 * M, 18);
        }
    }
}

/// One wall of a cab: panels with gold lines up to the rail, sashes between posts, and a strip
/// over them. It runs from `a` to `b` with its outside along `out`, and has `lights` windows.
fn wall(pile: &mut Pile, a: Vec3, b: Vec3, out: Vec3, lights: usize) {
    let way = (b - a).normalize_or(Vec3::X);
    let long = a.distance(b);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(
        way,
        Vec3::Y,
        way.cross(Vec3::Y),
    ));
    let mid = (a + b) * 0.5;
    let place = |k: f32, y: f32, off: f32| (a + way * (long * k) + out * off + Vec3::Y * y) * M;
    let size = |wide: f32, high: f32, deep: f32| m(wide, high, deep);
    let centre = |y: f32, off: f32| (mid + out * off + Vec3::Y * y) * M;
    let floor = FLOOR;
    // Coachwork outside, matchboard within.
    pile.of(Kind::Plush).block(
        size(long, RAIL - 0.02, 0.03),
        0.0004,
        centre(floor + RAIL * 0.5, 0.0),
        turn,
    );
    pile.of(Kind::Timber).cuboid(
        size(long - 0.04, RAIL, 0.02),
        centre(floor + RAIL * 0.5, -0.026),
        turn,
    );
    // A strake along the foot, the rail under the windows, and the strip over them.
    let white = pile.of(Kind::White);
    white.block(
        size(long + 0.03, 0.055, 0.075),
        0.0006,
        centre(floor + RAIL, 0.012),
        turn,
    );
    white.block(
        size(long, 0.05, 0.05),
        0.0005,
        centre(floor + 0.05, 0.012),
        turn,
    );
    let strip = ROOF - 0.05 - HEAD;
    white.block(
        size(long, strip, 0.045),
        0.0005,
        centre(floor + HEAD + strip * 0.5, 0.0),
        turn,
    );
    let wide = long / lights as f32;
    for k in 0..=lights {
        let x = k as f32 / lights as f32;
        let post = if k == 0 || k == lights { 0.085 } else { 0.060 };
        let inset = ((k == 0) as u8 as f32 - (k == lights) as u8 as f32) * post * 0.5 / long;
        pile.of(Kind::White).block(
            size(post, HEAD - RAIL, 0.070),
            0.0006,
            place(x + inset, floor + (RAIL + HEAD) * 0.5, 0.0),
            turn,
        );
    }
    for k in 0..lights {
        let x = (k as f32 + 0.5) / lights as f32;
        // A panel with a line of gold round it, and round that another.
        let panel = Vec2::new(wide - 0.12, RAIL - 0.25);
        for (grow, thick) in [(0.0, 0.012), (-0.05, 0.005)] {
            let half = (panel + grow) * 0.5;
            for side in [-1.0, 1.0] {
                let gold = pile.of(Kind::Yellow);
                gold.cuboid(
                    size(half.x * 2.0, thick, 0.006),
                    place(x, floor + 0.38 + side * half.y, 0.0165),
                    turn,
                );
                gold.cuboid(
                    size(thick, half.y * 2.0, 0.006),
                    place(x + side * half.x / long, floor + 0.38, 0.0165),
                    turn,
                );
            }
        }
        // A sash of dark wood, well back in the opening, with a pane in it.
        let (w, h) = (wide - 0.075, HEAD - RAIL - 0.05);
        let y = floor + (RAIL + HEAD) * 0.5;
        for side in [-1.0, 1.0] {
            let wood = pile.of(Kind::Timber);
            wood.cuboid(
                size(w, 0.035, 0.028),
                place(x, y + side * (h * 0.5 - 0.012), -0.012),
                turn,
            );
            wood.cuboid(
                size(0.030, h, 0.028),
                place(x + side * (w * 0.5 - 0.012) / long, y, -0.012),
                turn,
            );
        }
        pile.of(Kind::Timber)
            .cuboid(size(w, 0.018, 0.024), place(x, y + h * 0.24, -0.012), turn);
        pile.of(Kind::Glass)
            .cuboid(size(w, h, 0.004), place(x, y, -0.014), turn);
    }
}

/// The cab at `end`: four walls, two benches, a lever for whoever drives, and the lamp.
fn cab(pile: &mut Pile, end: f32) {
    let (z0, z1) = (end * BAY, end * LONG);
    let x = HALF - 0.02;
    for side in [-1.0, 1.0] {
        let (a, b) = (Vec3::new(side * x, 0.0, z0), Vec3::new(side * x, 0.0, z1));
        wall(pile, a, b, Vec3::X * side, 3);
    }
    let across = |z: f32| (Vec3::new(-x, 0.0, z), Vec3::new(x, 0.0, z));
    let (a, b) = across(z1 - end * 0.02);
    wall(pile, a, b, Vec3::Z * end, 3);
    let (a, b) = across(z0 + end * 0.02);
    wall(pile, a, b, Vec3::Z * -end, 2);
    // Benches of slats, back to back with the walls, with red cushions.
    for side in [-1.0, 1.0] {
        for k in 0..4 {
            pile.of(Kind::Timber).block(
                m(0.075, 0.022, LONG - BAY - 0.20),
                0.0003,
                at(side * (0.30 + 0.09 * k as f32), 0.43, (z0 + z1) * 0.5),
                LEVEL,
            );
        }
        pile.of(Kind::Plush).block(
            m(0.34, 0.06, LONG - BAY - 0.26),
            0.0012,
            at(side * 0.44, 0.47, (z0 + z1) * 0.5),
            LEVEL,
        );
    }
    // The controller with its brass handle.
    let stand = at(0.0, 0.0, z1 - end * 0.26);
    pile.of(Kind::Dark).block(
        m(0.24, 0.98, 0.20),
        0.0008,
        stand + m(0.0, 0.49, 0.0),
        LEVEL,
    );
    let top = stand + m(0.0, 1.02, 0.0);
    let brass = pile.of(Kind::Yellow);
    brass.rod(stand + m(0.0, 0.96, 0.0), top, 0.035 * M, 12);
    brass.rod(top, top + m(0.17, 0.0, -end * 0.05), 0.014 * M, 8);
    brass.egg(
        Vec3::splat(0.028 * M),
        top + m(0.17, 0.02, -end * 0.05),
        LEVEL,
    );
    // Where it goes.
    let face = z1 + end * 0.045;
    board(pile, at(0.0, HEAD + 0.13, face), end, 1.02, 0.25, GOES);
    // The drum of the lamp, with a rim of brass.
    let lamp = at(0.0, 0.42, z1);
    let out = Vec3::Z * end * M;
    pile.of(Kind::Dark)
        .rod(lamp, lamp + out * 0.12, 0.145 * M, 24);
    let brass = pile.of(Kind::Yellow);
    brass.ring(lamp + out * 0.12, Vec3::Z, 0.140 * M, 0.014 * M);
    brass.ring(lamp + out * 0.04, Vec3::Z, 0.146 * M, 0.008 * M);
}

/// A dark board in a frame, with `text` on it in raised white letters. It faces `end` along `Z`,
/// or along `-X` where that is `0.0`.
fn board(pile: &mut Pile, mid: Vec3, end: f32, wide: f32, high: f32, text: &str) {
    let turn = Quat::from_rotation_y(match end {
        e if e > 0.0 => 0.0,
        e if e < 0.0 => PI,
        _ => -PI * 0.5,
    });
    pile.of(Kind::Dark).cuboid(m(wide, high, 0.03), mid, turn);
    for side in [-1.0, 1.0] {
        let gold = pile.of(Kind::Yellow);
        let up = Vec3::Y * side * high * 0.5 * M;
        gold.cuboid(m(wide + 0.03, 0.018, 0.045), mid + up, turn);
        let along = turn * Vec3::X * side * wide * 0.5 * M;
        gold.cuboid(m(0.018, high, 0.045), mid + along, turn);
    }
    let tall = high * 0.60;
    let step = tall * 0.86;
    let first = -(text.len() as f32 - 1.0) * 0.5 * step;
    for (k, letter) in text.chars().enumerate() {
        let corner = Vec2::new(first + k as f32 * step - tall * 0.29, -tall * 0.5);
        for &(a, b) in strokes(letter) {
            let p = |p: (f32, f32)| corner + Vec2::new(p.0 * 0.58, p.1) * tall;
            let (a, b) = (p(a), p(b));
            let thick = tall * 0.13;
            let lean = Quat::from_rotation_z((b - a).y.atan2((b - a).x));
            pile.of(Kind::White).cuboid(
                m(a.distance(b) + thick * 0.8, thick, 0.012),
                mid + turn * (((a + b) * 0.5).extend(0.018) * M),
                turn * lean,
            );
        }
    }
}

type Point = (f32, f32);

/// The strokes of a capital in a field one wide and one high.
fn strokes(letter: char) -> &'static [(Point, Point)] {
    const LEFT: (Point, Point) = ((0.0, 0.0), (0.0, 1.0));
    const FOOT: (Point, Point) = ((0.0, 0.0), (1.0, 0.0));
    const TOP: (Point, Point) = ((0.0, 1.0), (1.0, 1.0));
    match letter {
        'A' => &[
            ((0.0, 0.0), (0.5, 1.0)),
            ((0.5, 1.0), (1.0, 0.0)),
            ((0.2, 0.36), (0.8, 0.36)),
        ],
        'E' => &[LEFT, FOOT, TOP, ((0.0, 0.5), (0.8, 0.5))],
        'F' => &[LEFT, TOP, ((0.0, 0.5), (0.8, 0.5))],
        'L' => &[LEFT, FOOT],
        'O' => &[
            ((0.0, 0.25), (0.0, 0.75)),
            ((0.0, 0.75), (0.25, 1.0)),
            ((0.25, 1.0), (0.75, 1.0)),
            ((0.75, 1.0), (1.0, 0.75)),
            ((1.0, 0.75), (1.0, 0.25)),
            ((1.0, 0.25), (0.75, 0.0)),
            ((0.75, 0.0), (0.25, 0.0)),
            ((0.25, 0.0), (0.0, 0.25)),
        ],
        'T' => &[TOP, ((0.5, 0.0), (0.5, 1.0))],
        'V' => &[((0.0, 1.0), (0.5, 0.0)), ((0.5, 0.0), (1.0, 1.0))],
        'Y' => &[
            ((0.0, 1.0), (0.5, 0.5)),
            ((1.0, 1.0), (0.5, 0.5)),
            ((0.5, 0.5), (0.5, 0.0)),
        ],
        '-' => &[((0.15, 0.5), (0.85, 0.5))],
        _ => &[],
    }
}

/// What is in the middle: brass poles, a rail with a net on the far side, and a board over it.
fn bay(pile: &mut Pile) {
    for x in [-1.0, 1.0] {
        for z in [-BAY + 0.03, BAY - 0.03] {
            pile.of(Kind::Yellow).rod(
                at(x * HALF * 0.95, 0.0, z),
                at(x * HALF * 0.95, ROOF - 0.05, z),
                0.022 * M,
                12,
            );
        }
    }
    let far = HALF * 0.95;
    for y in [0.32, 0.92] {
        (pile.of(Kind::Yellow)).rod(at(far, y, -BAY), at(far, y, BAY), 0.018 * M, 10);
    }
    for k in 0..14 {
        let z = -BAY + (k as f32 + 0.5) / 14.0 * BAY * 2.0;
        (pile.of(Kind::Iron)).rod(at(far, 0.0, z), at(far, 0.92, z), 0.008 * M, 5);
    }
    for side in [-1.0, 1.0] {
        pile.of(Kind::White).block(
            m(0.05, 0.27, BAY * 2.0),
            0.0005,
            at(side * (HALF - 0.02), ROOF - 0.185, 0.0),
            LEVEL,
        );
    }
    board(
        pile,
        at(-HALF - 0.012, ROOF - 0.19, 0.0),
        0.0,
        1.42,
        0.20,
        LINE,
    );
    // A bell with its cord, that hangs along under the roof.
    let bell = at(-0.30, ROOF - 0.12, -BAY + 0.16);
    pile.of(Kind::Yellow).turned(
        &[
            (0.075, 0.0),
            (0.070, 0.012),
            (0.045, 0.055),
            (0.018, 0.078),
            (0.001, 0.080),
        ]
        .map(|(r, y)| (r * M, y * M)),
        18,
        bell,
        LEVEL,
    );
    let cord: Vec<Vec3> = (0..=8)
        .map(|k| {
            let u = k as f32 / 8.0;
            at(
                -0.30,
                ROOF - 0.15 - 0.05 * (u * PI).sin(),
                -BAY + 0.2 + u * 1.3,
            )
        })
        .collect();
    pile.of(Kind::Dark).through(&cord, 0.006 * M, 5);
}

/// The roof with its overhang and its ribs, and the pole to the wire.
fn roof(pile: &mut Pile) {
    let high = |a: f32| at(0.0, ROOF - 0.03, 0.0).y / M + 0.24 * a.sin();
    let long = LONG + 0.14;
    pile.of(Kind::Slate).sheet(18, 6, |u, v| {
        let a = (1.0 - u) * PI;
        let z = (0.5 - v) * 2.0 * long;
        (m((HALF + 0.08) * a.cos(), high(a), z), [u * 0.08, z * M])
    });
    for k in 0..=6 {
        let z = -long + k as f32 / 6.0 * long * 2.0;
        let rib: Vec<Vec3> = (0..=12)
            .map(|i| {
                let a = i as f32 / 12.0 * PI;
                m((HALF + 0.085) * a.cos(), high(a) + 0.006, z)
            })
            .collect();
        pile.of(Kind::Slate).through(&rib, 0.014 * M, 5);
    }
    let white = pile.of(Kind::White);
    for side in [-1.0, 1.0] {
        white.block(
            m(0.06, 0.07, long * 2.0),
            0.0006,
            at(side * (HALF + 0.07), ROOF - 0.035, 0.0),
            LEVEL,
        );
        // The ends of the roof are boards cut to its curve.
        white.sheet(12, 1, |u, v| {
            let a = if side > 0.0 { 1.0 - u } else { u } * PI;
            let low = high(0.0) - 0.05;
            let y = low + (high(a) - low) * v;
            (
                m((HALF + 0.08) * a.cos(), y, side * (long - 0.01)),
                [u * 0.07, v * 0.012],
            )
        });
    }
    let foot = at(0.0, ROOF + 0.22, 0.4);
    let iron = pile.of(Kind::Iron);
    iron.block(m(0.34, 0.10, 0.5), 0.0006, foot, LEVEL);
    let tip = foot + m(0.0, 0.70, 1.50);
    iron.rod(foot, tip, 0.020 * M, 8);
    iron.rod(
        tip - m(0.02, 0.0, 0.0),
        tip + m(0.02, 0.0, 0.0),
        0.055 * M,
        14,
    );
}

/// What the light in its cabs falls on, and the globes it comes from: the ceiling and the strip of
/// lining under it.
pub fn cabin() -> MeshData {
    let mut lit = Small::new();
    for end in [-1.0, 1.0] {
        let mid = end * (BAY + LONG) * 0.5;
        let long = LONG - BAY - 0.08;
        lit.cuboid(
            m(HALF * 2.0 - 0.10, 0.02, long),
            at(0.0, ROOF - 0.07, mid),
            LEVEL,
        );
        for side in [-1.0, 1.0] {
            let x = side * (HALF - 0.055);
            lit.cuboid(m(0.012, 0.20, long), at(x, HEAD + 0.13, mid), LEVEL);
        }
    }
    // Blinds, half drawn on the side away from the loft: the light falls on them.
    for z in [-1.0, 1.0] {
        for k in 0..3 {
            let wide = (LONG - BAY) / 3.0;
            let mid = z * (BAY + wide * (k as f32 + 0.5));
            let drawn = [0.52, 0.36, 0.44][(k + usize::from(z > 0.0)) % 3];
            let blind = at(HALF - 0.075, HEAD - drawn * 0.5, mid);
            lit.cuboid(m(0.006, drawn, wide - 0.09), blind, LEVEL);
        }
    }
    lit.mesh()
}

/// The globes of its cabs and of its bay.
pub fn globes() -> MeshData {
    let mut glass = Small::new();
    for z in [-1.45, 0.0, 1.45] {
        glass.egg(
            Vec3::new(0.075, 0.065, 0.075) * M,
            at(0.0, ROOF - 0.13, z),
            LEVEL,
        );
    }
    glass.mesh()
}

/// The glass of its lamps.
pub fn headlamps() -> MeshData {
    let mut glass = Small::new();
    for end in [-1.0, 1.0] {
        // A lens, a little domed.
        let lamp = at(0.0, 0.42, end * (LONG + 0.095));
        let rings = [(0.132, 0.0), (0.110, 0.018), (0.060, 0.030), (0.001, 0.034)];
        let turn = Quat::from_rotation_x(end * PI * 0.5);
        glass.turned(&rings.map(|(r, y)| (r * M, y * M)), 24, lamp, turn);
    }
    glass.mesh()
}

/// What holds up the set where the camera is not to look: braces with a sandbag on each foot, along
/// the cinema and the shed.
pub fn braces(pile: &mut Pile) {
    use super::ground::{CINEMA, CINEMA_HALF, DEPOT, DEPOT_HALF, on};
    let mut brace = |foot: Vec2, head: Vec3, along: Vec3| {
        let foot = on(foot);
        let wood = pile.of(Kind::Timber);
        let thick = 0.05 * M;
        for off in [-0.35, 0.35] {
            let off = along * off * M;
            wood.rod(foot + off, head + off, thick, 4);
        }
        for k in [0.12, 0.40, 0.70] {
            let mid = foot.lerp(head, k);
            wood.rod(
                mid - along * 0.38 * M,
                mid + along * 0.38 * M,
                thick * 0.8,
                4,
            );
        }
        // From the middle of it back to the foot of the wall.
        let back = Vec3::new(head.x, foot.y + 0.02, head.z);
        wood.rod(foot.lerp(head, 0.55), back, thick * 0.8, 4);
        for (k, off) in [(0, -0.3), (1, 0.28)] {
            let bag = foot + along * off * M + Vec3::Y * 0.12 * M;
            let turn = Quat::from_rotation_y(0.7 * k as f32 + foot.x * TAU);
            pile.of(Kind::White)
                .egg(Vec3::new(0.30, 0.14, 0.20) * M, bag, turn);
        }
    };
    for z in [-0.125, 0.04] {
        let x = CINEMA.x + CINEMA_HALF.x;
        let head = on(CINEMA + Vec2::new(CINEMA_HALF.x + 0.012, z)) + Vec3::Y * 0.115;
        brace(Vec2::new(x + 0.105, CINEMA.y + z), head, Vec3::Z);
    }
    for z in [-0.20, 0.10] {
        let x = DEPOT.x - DEPOT_HALF.x;
        let head = on(DEPOT + Vec2::new(-DEPOT_HALF.x - 0.004, z)) + Vec3::Y * 0.080;
        brace(Vec2::new(x - 0.080, DEPOT.y + z), head, Vec3::Z);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_big_as_the_small_one_and_every_letter_can_be_written() {
        let size = |meshes: Vec<(Option<Kind>, MeshData)>| {
            meshes.iter().flat_map(|(_, mesh)| &mesh.vertices).fold(
                (Vec3::MAX, Vec3::MIN),
                |(low, high), v| {
                    let p = Vec3::from(v.pos);
                    (low.min(p), high.max(p))
                },
            )
        };
        let (small, large) = (size(super::super::movers::tram()), size(fine()));
        assert!(small.0.distance(large.0) < 0.02 && small.1.distance(large.1) < 0.03);
        let count: usize = fine().iter().map(|(_, mesh)| mesh.indices.len() / 3).sum();
        assert!(count < 16_000, "{count} triangles");
        assert!((GOES.chars().chain(LINE.chars())).all(|c| !strokes(c).is_empty()));
    }
}
