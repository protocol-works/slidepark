//! The waiting room: iron and frosted glass, a lamp, a bench, a clock without hands, the flap board and
//! the ticket machine. From the second visit on there are lamps round the edge as well.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::{MIDDLE, SHELTER, SHELTER_HALF};
use super::set::{Set, Stick, hewn};
use crate::interact::kit::Parts;

/// How high the eaves are, how high the ridge is, and how far the roof reaches over.
pub const EAVES: f32 = 3.05;
const RIDGE: f32 = 4.35;
const OVER: f32 = 0.95;
/// How high what is solid of the roof goes.
const TOP: f32 = 4.3;
/// How high the panels under the glass are.
const DADO: f32 = 0.92;
/// Where the glass goes over into bows.
const BOWS: f32 = 2.25;

/// Where the clock hangs, and how large it is.
pub const CLOCK: Vec3 = Vec3::new(-7.96, 2.46, 7.35);
const CLOCK_RADIUS: f32 = 0.36;
/// The middle of the flap board, which looks along `-Z`, and half its size.
pub const BOARD: Vec3 = Vec3::new(-5.15, 2.60, 7.02);
pub const BOARD_HALF: Vec2 = Vec2::new(0.95, 0.34);

/// The lamp inside.
pub const LAMP: Vec3 = Vec3::new(-5.3, 2.95, 9.5);
/// The ticket machine, which looks along `-Z`: the middle of its foot.
pub const MACHINE: Vec3 = Vec3::new(-3.75, 0.0, 7.98);

/// The corners of the waiting room, and the posts between them.
fn posts() -> [Vec3; 8] {
    let (x, z) = (SHELTER_HALF.x, SHELTER_HALF.y);
    [
        (-x, -z),
        (-x, 0.0),
        (-x, z),
        (0.0, z),
        (x, z),
        (x, 0.0),
        (x, -z),
        (0.55, -z),
    ]
    .map(|(x, z)| SHELTER + Vec3::new(x, 0.0, z))
}

/// Builds it. Returns the case of the flap board.
pub fn build(set: &mut Set<'_>) -> NodeId {
    // What holds it up, and what one only makes out from near by.
    let (mut iron, mut small) = (Parts::new(), Parts::new());
    for post in posts() {
        column(&mut iron, post, EAVES);
        set.solid(post + Vec3::Y * 1.5, Vec3::new(0.2, 3.0, 0.2), 0.0);
    }
    let mut glass = Parts::new();
    let p = posts();
    for (a, b) in [
        (p[0], p[1]),
        (p[1], p[2]),
        (p[2], p[3]),
        (p[3], p[4]),
        (p[4], p[5]),
        (p[5], p[6]),
    ] {
        wall(&mut small, &mut glass, a, b);
        let (mid, off) = ((a + b) * 0.5, b - a);
        let size = Vec3::new(off.x.abs().max(0.14), 3.0, off.z.abs().max(0.14));
        set.solid(mid + Vec3::Y * 1.5, size, 0.0);
    }
    roof(set, &mut iron, &mut glass);
    clock(set, &mut small);
    let case = board(set, &mut small);
    furniture(set, &mut small);
    machine(set);
    let (green, pane) = (set.skins.iron, set.skins.glass);
    set.put(iron, green, "terminus-shelter", 0);
    set.put(small, green, "terminus-mullions", 0);
    set.lit(glass, pane, "terminus-panes", 0);
    lanterns(set);
    case
}

/// A cast column with a foot, a ring at half its height and a capital.
pub fn column(iron: &mut Parts, foot: Vec3, high: f32) {
    iron.turned(
        &[
            (0.0, 0.0),
            (0.135, 0.0),
            (0.135, 0.16),
            (0.115, 0.2),
            (0.12, 0.24),
            (0.078, 0.34),
            (0.068, 0.9),
            (0.085, 0.93),
            (0.085, 0.97),
            (0.062, 1.0),
            (0.055, high - 0.42),
            (0.072, high - 0.40),
            (0.072, high - 0.36),
            (0.056, high - 0.33),
            (0.066, high - 0.22),
            (0.12, high - 0.08),
            (0.125, high),
            (0.0, high),
        ],
        14,
        foot,
        Quat::IDENTITY,
    );
}

/// A bay between two posts: a panelled dado, two panes with bows at the top, and the bars between.
fn wall(iron: &mut Parts, glass: &mut Parts, a: Vec3, b: Vec3) {
    let (long, along) = ((b - a).length(), (b - a).normalize_or(Vec3::X));
    let turn = Quat::from_rotation_arc(Vec3::X, along);
    let mid = (a + b) * 0.5;
    iron.cuboid(
        Vec3::new(long, DADO - 0.1, 0.05),
        mid + Vec3::Y * (DADO * 0.5 + 0.02),
        turn,
    );
    for (y, high, deep) in [
        (0.08, 0.16, 0.11),
        (DADO, 0.07, 0.12),
        (BOWS, 0.05, 0.07),
        (EAVES - 0.06, 0.12, 0.12),
    ] {
        iron.cuboid(Vec3::new(long, high, deep), mid + Vec3::Y * y, turn);
    }
    // The frame that stands proud on the panel.
    for (side, face) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = mid + along * side * long * 0.25 + turn * Vec3::Z * face * 0.03;
        let half = long * 0.25 - 0.12;
        for y in [0.24, DADO - 0.13] {
            iron.cuboid(Vec3::new(half * 2.0, 0.03, 0.02), at + Vec3::Y * y, turn);
        }
        for x in [-half, half] {
            iron.cuboid(
                Vec3::new(0.03, DADO - 0.37, 0.02),
                at + along * x + Vec3::Y * (DADO * 0.5 + 0.055),
                turn,
            );
        }
    }
    iron.cuboid(
        Vec3::new(0.045, EAVES - DADO, 0.06),
        mid + Vec3::Y * (EAVES + DADO) * 0.5,
        turn,
    );
    let quarter = long * 0.25;
    for side in [-1.0, 1.0] {
        let middle = mid + along * side * quarter;
        // The bow.
        let r = quarter - 0.02;
        let bow: Vec<Vec3> = (0..=14)
            .map(|k| {
                let t = k as f32 / 14.0 * std::f32::consts::PI;
                middle
                    + along * (t.cos() * r)
                    + Vec3::Y * (BOWS + 0.04 + t.sin() * r.min(EAVES - BOWS - 0.16))
            })
            .collect();
        super::set::bar(iron, &bow, 0.016, 6);
    }
    let (low, high) = (a + Vec3::Y * DADO, b + Vec3::Y * EAVES);
    let up = Vec3::Y * (EAVES - DADO);
    let out = turn * Vec3::Z * 0.006;
    hewn(
        glass,
        [low, low + (b - a), high, low + up].map(|p| p - out),
        [low, low + (b - a), high, low + up].map(|p| p + out),
    );
}

/// The roof: hipped, of ribbed glass between iron rafters, reaching out over the platform.
fn roof(set: &mut Set<'_>, iron: &mut Parts, glass: &mut Parts) {
    let (x, z) = (SHELTER_HALF.x + OVER, SHELTER_HALF.y + OVER);
    let at = |x: f32, y: f32, z: f32| SHELTER + Vec3::new(x, y, z);
    let low = EAVES + 0.02;
    let ridge = SHELTER_HALF.x * 0.45;
    let corners = [
        at(-x, low, -z),
        at(x, low, -z),
        at(x, low, z),
        at(-x, low, z),
    ];
    let tops = [at(-ridge, RIDGE, 0.0), at(ridge, RIDGE, 0.0)];
    let slopes: [[Vec3; 4]; 4] = [
        [corners[0], corners[1], tops[1], tops[0]],
        [corners[1], corners[2], tops[1], tops[1]],
        [corners[2], corners[3], tops[0], tops[1]],
        [corners[3], corners[0], tops[0], tops[0]],
    ];
    for [a, b, c, d] in slopes {
        let thick = Vec3::Y * 0.012;
        hewn(
            glass,
            [a, b, c, d],
            [a + thick, b + thick, c + thick, d + thick],
        );
        let ribs = ((b - a).length() / 0.55).round() as u32;
        for k in 0..=ribs {
            let t = k as f32 / ribs as f32;
            iron.stick(a.lerp(b, t), d.lerp(c, t), 0.018, 6);
        }
        // Rafters from the wall plate outwards.
        iron.stick(a, b, 0.035, 8);
    }
    iron.stick(tops[0], tops[1], 0.05, 10);
    // Victorian iron ridge cresting along the spine of the roof.
    for k in 1..6 {
        let p = tops[0].lerp(tops[1], k as f32 / 6.0);
        iron.stick(p, p + Vec3::Y * 0.22, 0.011, 5);
        super::set::eyelet(iron, p + Vec3::Y * 0.12, Vec3::Z, 0.055, 0.009);
    }
    for top in tops {
        iron.turned(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.05, 0.08),
                (0.075, 0.14),
                (0.03, 0.2),
                (0.018, 0.42),
                (0.0, 0.6),
            ],
            10,
            top,
            Quat::IDENTITY,
        );
    }
    // A band under the edge, and brackets from the posts out to it.
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let along = (b - a).normalize_or(Vec3::X);
        iron.cuboid(
            Vec3::new((b - a).length(), 0.16, 0.03),
            (a + b) * 0.5 - Vec3::Y * 0.07,
            Quat::from_rotation_arc(Vec3::X, along),
        );
        let teeth = ((b - a).length() / 0.16) as u32;
        for t in 0..teeth {
            let p = a.lerp(b, (t as f32 + 0.5) / teeth as f32);
            iron.cone(p - Vec3::Y * 0.21, p - Vec3::Y * 0.14, 0.008, 0.034, 6);
        }
    }
    for post in posts() {
        let out = post - SHELTER;
        let ways = [
            Vec3::X * out.x.signum() * f32::from(u8::from(out.x.abs() > 2.0)),
            Vec3::Z * out.z.signum() * f32::from(u8::from(out.z.abs() > 1.6)),
        ];
        for way in ways.into_iter().filter(|way| *way != Vec3::ZERO) {
            let curl: Vec<Vec3> = (0..=12)
                .map(|k| {
                    let t = k as f32 / 12.0 * FRAC_PI_2;
                    post + way * (0.08 + 0.78 * (1.0 - t.cos()))
                        + Vec3::Y * (EAVES - 0.88 + 0.82 * t.sin())
                })
                .collect();
            super::set::bar(iron, &curl, 0.02, 7);
            iron.ring(
                post + way * 0.27 + Vec3::Y * (EAVES - 0.24),
                way.cross(Vec3::Y),
                0.13,
                0.013,
            );
        }
    }
    set.solid(
        SHELTER + Vec3::Y * (TOP - 0.6),
        Vec3::new(x * 2.0, 1.2, z * 2.0),
        0.0,
    );
}

/// What lies on that roof, by its middle.
pub fn over() -> (Vec3, Vec3) {
    let half = Vec3::new(SHELTER_HALF.x + OVER, 0.0, SHELTER_HALF.y + OVER) + Vec3::splat(0.1);
    let top = SHELTER + Vec3::Y * TOP;
    (top - half.with_y(0.1), top + half.with_y(0.45))
}

/// The clock on its bracket. It has twelve strokes on either face and no hands.
fn clock(set: &mut Set<'_>, iron: &mut Parts) {
    iron.stick(
        CLOCK + Vec3::Y * CLOCK_RADIUS,
        CLOCK.with_y(EAVES + 0.05),
        0.022,
        8,
    );
    // Collar where the hanger meets the case, and a small finial underneath.
    iron.turned(
        &[(0.055, 0.0), (0.042, 0.05), (0.028, 0.08)],
        10,
        CLOCK + Vec3::Y * (CLOCK_RADIUS + 0.04),
        Quat::IDENTITY,
    );
    iron.turned(
        &[(0.042, 0.0), (0.026, -0.04), (0.032, -0.07), (0.0, -0.11)],
        10,
        CLOCK - Vec3::Y * (CLOCK_RADIUS + 0.05),
        Quat::IDENTITY,
    );
    iron.turned(
        &[
            (0.0, -0.13),
            (CLOCK_RADIUS + 0.03, -0.13),
            (CLOCK_RADIUS + 0.055, -0.08),
            (CLOCK_RADIUS + 0.055, 0.08),
            (CLOCK_RADIUS + 0.03, 0.13),
            (0.0, 0.13),
        ],
        36,
        CLOCK,
        Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
    );
    let (mut face, mut marks) = (Parts::new(), Parts::new());
    for side in [-1.0, 1.0] {
        let at = CLOCK + Vec3::Z * side * 0.134;
        dial(&mut face, &mut marks, at, Vec3::Z * side, CLOCK_RADIUS, 0.0);
    }
    let (white, black) = (set.skins.dial, set.skins.black);
    set.lit(face, white, "terminus-dial", 0);
    set.lit(marks, black, "terminus-strokes", 0);
}

/// A face that looks along `out`, with a stroke for every hour and a dot for every minute.
pub fn dial(face: &mut Parts, marks: &mut Parts, at: Vec3, out: Vec3, radius: f32, hole: f32) {
    let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let hole = (hole / radius).max(0.004);
    face.dial(
        at,
        right * radius,
        Vec3::Y * radius,
        hole,
        [0.0, 0.0, 1.0, 1.0],
    );
    for k in 0..60 {
        let a = k as f32 / 60.0 * TAU;
        let way = right * a.sin() + Vec3::Y * a.cos();
        let turn = Quat::from_axis_angle(out, -a) * Quat::from_rotation_arc(Vec3::Z, out);
        let (wide, long) = match k {
            k if k % 15 == 0 => (0.075, 0.22),
            k if k % 5 == 0 => (0.05, 0.17),
            _ => (0.012, 0.045),
        };
        marks.cuboid(
            Vec3::new(wide, long, 0.012) * Vec3::new(radius, radius, 1.0),
            at + way * radius * (0.93 - long * 0.5) + out * 0.002,
            turn,
        );
    }
}

/// The case of the flap board; what is on it is in `board.rs`.
fn board(set: &mut Set<'_>, iron: &mut Parts) -> NodeId {
    for side in [-0.7, 0.7] {
        iron.stick(
            BOARD + Vec3::new(side, BOARD_HALF.y, 0.06),
            (BOARD + Vec3::new(side, 0.0, 0.06)).with_y(EAVES + 0.1),
            0.016,
            6,
        );
    }
    let mut case = Parts::new();
    let half = BOARD_HALF;
    for side in [-1.0, 1.0] {
        super::set::block(
            &mut case,
            Vec3::new(0.07, half.y * 2.0 + 0.14, 0.2),
            0.012,
            BOARD + Vec3::new(side * (half.x + 0.035), 0.0, 0.06),
            Quat::IDENTITY,
        );
        super::set::block(
            &mut case,
            Vec3::new(half.x * 2.0, 0.07, 0.2),
            0.012,
            BOARD + Vec3::new(0.0, side * (half.y + 0.035), 0.06),
            Quat::IDENTITY,
        );
    }
    case.cuboid(
        Vec3::new(half.x * 2.0, half.y * 2.0, 0.08),
        BOARD + Vec3::Z * 0.032,
        Quat::IDENTITY,
    );
    let black = set.skins.black;
    set.put(case, black, "terminus-board", 0)
}

/// A bench along the back, and the lamp.
fn furniture(set: &mut Set<'_>, iron: &mut Parts) {
    let mut slats = Parts::new();
    let seat = SHELTER + Vec3::new(-0.35, 0.0, SHELTER_HALF.y - 0.42);
    bench(&mut slats, iron, seat, Vec3::NEG_Z, 2.6);
    set.solid(seat + Vec3::Y * 0.24, Vec3::new(2.6, 0.48, 0.5), 0.0);
    let wood = set.skins.slats;
    set.put(slats, wood, "terminus-bench", 0);
    iron.stick(LAMP + Vec3::Y * 0.1, LAMP.with_y(RIDGE - 0.1), 0.012, 6);
    iron.turned(
        &[
            (0.02, 0.12),
            (0.05, 0.1),
            (0.07, 0.05),
            (0.21, -0.02),
            (0.215, -0.035),
            (0.0, -0.02),
        ],
        24,
        LAMP,
        Quat::IDENTITY,
    );
    let mut globe = Parts::new();
    globe.egg(Vec3::splat(0.085), LAMP - Vec3::Y * 0.09, Quat::IDENTITY);
    let burns = StandardMaterial::from_hex(0xffc47a)
        .with_emissive(4.5)
        .with_rim(0.0);
    set.lit(globe, burns, "terminus-lamp", 0);
}

/// A bench over `at`, `long` metres long, whose sitters look along `out`.
pub fn bench(slats: &mut Parts, iron: &mut Parts, at: Vec3, out: Vec3, long: f32) {
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, out);
    let place = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    for k in 0..5 {
        let z = -0.2 + 0.095 * k as f32;
        let y = 0.413 + 0.012 * ((k as f32 - 2.0) * 0.5).powi(2);
        super::set::block(
            slats,
            Vec3::new(long, 0.026, 0.078),
            0.006,
            place(0.0, y, z),
            turn,
        );
    }
    for k in 0..4 {
        let y = 0.56 + 0.105 * k as f32;
        super::set::block(
            slats,
            Vec3::new(long, 0.078, 0.024),
            0.006,
            place(0.0, y, 0.225 + 0.035 * k as f32),
            turn * Quat::from_rotation_x(0.3),
        );
    }
    let ends = (long / 1.3).ceil().max(1.0) as u32;
    for k in 0..=ends {
        let x = (k as f32 / ends as f32 - 0.5) * (long - 0.16);
        // Flat iron on edge, bent to its curve.
        let mut leg = |points: &[(f32, f32)], thick: f32| {
            let points = points.iter().map(|(z, y)| place(x, *y, *z)).collect();
            let curve = CatmullRomCurve::new(points).spaced_points(14);
            iron.strap(&curve, turn * Vec3::X, 0.045, thick);
        };
        leg(
            &[(-0.24, 0.0), (-0.2, 0.16), (-0.23, 0.3), (-0.2, 0.40)],
            0.014,
        );
        leg(
            &[
                (0.32, 0.0),
                (0.22, 0.2),
                (0.21, 0.43),
                (0.28, 0.7),
                (0.35, 0.95),
            ],
            0.014,
        );
        leg(&[(-0.2, 0.393), (0.21, 0.393)], 0.012);
        leg(
            &[
                (-0.24, 0.40),
                (-0.27, 0.6),
                (-0.2, 0.67),
                (0.0, 0.66),
                (0.26, 0.66),
            ],
            0.012,
        );
    }
}

/// The ticket machine: a cast case with a slot, a drawer and a dial window.
fn machine(set: &mut Set<'_>) {
    let mut case = Parts::new();
    super::set::block(
        &mut case,
        Vec3::new(0.5, 0.12, 0.42),
        0.02,
        MACHINE + Vec3::Y * 0.06,
        Quat::IDENTITY,
    );
    super::set::block(
        &mut case,
        Vec3::new(0.42, 1.2, 0.34),
        0.03,
        MACHINE + Vec3::Y * 0.72,
        Quat::IDENTITY,
    );
    super::set::block(
        &mut case,
        Vec3::new(0.48, 0.06, 0.4),
        0.02,
        MACHINE + Vec3::Y * 1.34,
        Quat::IDENTITY,
    );
    case.turned(
        &[(0.2, 0.0), (0.19, 0.06), (0.13, 0.13), (0.0, 0.16)],
        20,
        MACHINE + Vec3::Y * 1.37,
        Quat::IDENTITY,
    );
    set.solid(MACHINE + Vec3::Y * 0.7, Vec3::new(0.5, 1.4, 0.42), 0.0);
    let mut brass = Parts::new();
    let front = MACHINE - Vec3::Z * 0.172;
    super::set::block(
        &mut brass,
        Vec3::new(0.2, 0.05, 0.03),
        0.008,
        front + Vec3::Y * 0.96,
        Quat::IDENTITY,
    );
    super::set::block(
        &mut brass,
        Vec3::new(0.26, 0.13, 0.06),
        0.012,
        front + Vec3::Y * 0.52,
        Quat::IDENTITY,
    );
    brass.ring(front + Vec3::Y * 1.15, Vec3::Z, 0.09, 0.012);
    // Side crank handle and recessed coin-slot plate.
    let side = MACHINE + Vec3::new(0.215, 0.92, 0.0);
    brass.stick(side, side + Vec3::X * 0.06, 0.012, 6);
    brass.stick(side + Vec3::X * 0.06, side + Vec3::new(0.06, -0.13, -0.04), 0.011, 6);
    brass.stick(side + Vec3::new(0.06, -0.13, -0.04), side + Vec3::new(0.12, -0.13, -0.04), 0.014, 6);
    let red = set
        .skins
        .black
        .with_color_hex(0x9c2f28)
        .with_roughness(0.35);
    set.put(case, red, "terminus-tickets", 0);
    let gilt = set.skins.brass;
    set.lit(brass, gilt, "terminus-tickets-brass", 0);
}

/// Where the lamps round the edge stand: those of the second visit, and those of the third.
pub const LAMPS: [(f32, usize); 6] = [
    (161.2, 1),
    (198.8, 1),
    (113.0, 1),
    (293.0, 1),
    (256.4, 2),
    (48.0, 2),
];

/// The foot of lamp `k`.
pub fn lamp(k: usize) -> Vec3 {
    let (turn, _) = LAMPS[k % LAMPS.len()];
    let a = turn.to_radians();
    MIDDLE + Vec3::new(a.cos(), 0.0, a.sin()) * 11.7
}

/// How high the globes of the lamps are.
pub const GLOBE: f32 = 3.35;

fn lanterns(set: &mut Set<'_>) {
    let burns = StandardMaterial::from_hex(0xffc88a)
        .with_emissive(2.6)
        .with_rim(0.0);
    for (k, (_, since)) in LAMPS.into_iter().enumerate() {
        let foot = lamp(k);
        let mut iron = Parts::new();
        column(&mut iron, foot, 2.9);
        iron.stick(foot + Vec3::Y * 2.9, foot + Vec3::Y * 3.16, 0.03, 8);
        iron.turned(
            &[(0.05, 0.0), (0.12, 0.04), (0.13, 0.07), (0.1, 0.08)],
            16,
            foot + Vec3::Y * (GLOBE - 0.24),
            Quat::IDENTITY,
        );
        iron.turned(
            &[(0.07, 0.0), (0.05, 0.05), (0.015, 0.09), (0.0, 0.17)],
            12,
            foot + Vec3::Y * (GLOBE + 0.16),
            Quat::IDENTITY,
        );
        let mut globe = Parts::new();
        globe.egg(Vec3::splat(0.18), foot + Vec3::Y * GLOBE, Quat::IDENTITY);
        let green = set.skins.iron;
        set.put(iron, green, "terminus-lantern", since);
        set.lit(globe, burns, "terminus-globe", since);
    }
}
