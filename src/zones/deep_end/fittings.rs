//! What is screwed to the tiles: hand rails, lockers, benches and the attendant's chair.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::{Frame, Panel, Sheet, arc, sweep};
use super::pools::{Flight, LONG_STEPS, PLUNGE_STEPS, SPLASH_STEPS, TREAD};
use super::{Baths, HALL_X, ROOM_A, signs};
use crate::interact::kit::Parts;

/// The lockers: where the row starts along the changing room's right wall, and its sizes.
pub(super) const LOCKERS: Row = Row {
    from: 7.5,
    count: 10,
    wide: 0.3,
    deep: 0.48,
    foot: 0.15,
    top: 1.95,
};
/// The ones whose doors still turn on their hinges.
pub(super) const LOOSE_DOORS: [usize; 3] = [2, 3, 7];

/// The doors that no longer shut, and how far they stand open.
const AJAR: [(usize, f32); 2] = [(5, -0.36), (8, -0.17)];

/// A row of lockers.
pub(super) struct Row {
    pub(super) from: f32,
    pub(super) count: usize,
    pub(super) wide: f32,
    pub(super) deep: f32,
    pub(super) foot: f32,
    pub(super) top: f32,
}

/// The wall the lockers stand against; `u` is `z`.
pub(super) fn locker_wall() -> Frame {
    Frame::wall_x(ROOM_A.0, -1.0)
}

/// The attendant's chair.
pub(super) const CHAIR: Vec3 = Vec3::new(4.75, 0.0, -2.3);

pub(super) fn build(baths: &mut Baths<'_, '_>) {
    rails(baths);
    lockers(baths);
    benches(baths);
    chair(baths);
}

/// Bent steel rails from the deck down into each pool.
fn rails(baths: &mut Baths<'_, '_>) {
    let mut steel = Parts::new();
    let mut rail = |flight: &Flight, a: f32| {
        let end = flight.risers as f32 * TREAD + 0.12;
        let at = |d: f32, y: f32| flight.at(a, d, y);
        let floor = flight.floor;
        let slope = |d: f32| 0.93 + (d - 0.05) * (floor + 0.80 - 0.93) / (end - 0.15);
        steel.bent(
            &[
                at(-0.36, 0.0),
                at(-0.36, 0.3),
                at(-0.36, 0.62),
                at(-0.345, 0.80),
                at(-0.26, 0.925),
                at(-0.12, 0.965),
                at(0.06, slope(0.06)),
                at(end * 0.5, slope(end * 0.5)),
                at(end - 0.14, slope(end - 0.14)),
                at(end - 0.02, floor + 0.62),
                at(end, floor + 0.42),
                at(end, floor + 0.2),
                at(end, floor),
            ],
            0.0215,
            12,
        );
        let flange = [
            (0.052, 0.0),
            (0.052, 0.005),
            (0.03, 0.012),
            (0.025, 0.028),
            (0.0, 0.028),
        ];
        for p in [at(-0.36, 0.0), at(end, floor)] {
            steel.turned(&flange, 28, p, Quat::IDENTITY);
            // Four anchor bolt heads securing the flange to the tiles.
            for j in 0..4 {
                let ang = (j as f32 + 0.5) * FRAC_PI_2;
                let bolt_at = p + Vec3::new(ang.cos() * 0.039, 0.005, ang.sin() * 0.039);
                steel.turned(
                    &[(0.0065, 0.0), (0.0065, 0.005), (0.0, 0.0065)],
                    6,
                    bolt_at,
                    Quat::IDENTITY,
                );
            }
        }
    };
    rail(&LONG_STEPS, -1.08);
    rail(&LONG_STEPS, 1.08);
    rail(&SPLASH_STEPS, 0.0);
    rail(&PLUNGE_STEPS, -1.38);
    let chrome = baths.mats.chrome;
    baths.fitting("rails", steel.mesh(), chrome);
    for (flight, a) in [
        (&LONG_STEPS, -1.08),
        (&LONG_STEPS, 1.08),
        (&SPLASH_STEPS, 0.0),
        (&PLUNGE_STEPS, -1.38),
    ] {
        let end = flight.risers as f32 * TREAD + 0.14;
        let side = flight.at(1.0, 0.0, 0.0) - flight.at(0.0, 0.0, 0.0);
        let (p, q) = (flight.at(a, -0.38, flight.floor), flight.at(a, end, 0.85));
        let thin = side.abs() * 0.025;
        baths.solid(p.min(q) - thin, p.max(q) + thin);
    }
}

/// A locker door about its hinge: `x` from the hinge to the lock, `z` out of the locker.
pub(super) fn door(row: &Row, k: usize) -> (Parts, Parts, Parts) {
    let (w, h) = (row.wide - 0.012, row.top - row.foot - 0.03);
    let mut leaf = Parts::new();
    let middle = Vec3::new(w * 0.5, h * 0.5, 0.0);
    // A pressed panel and louvres above and below.
    leaf.block(Vec3::new(w, h, 0.016), 0.004, middle, Quat::IDENTITY);
    leaf.block(
        Vec3::new(w - 0.05, h - 0.62, 0.006),
        0.0025,
        middle + Vec3::new(0.0, -0.02, 0.009),
        Quat::IDENTITY,
    );
    for y in [
        0.1,
        0.13,
        0.16,
        0.19,
        h - 0.19,
        h - 0.16,
        h - 0.13,
        h - 0.10,
    ] {
        leaf.cuboid(
            Vec3::new(w - 0.11, 0.014, 0.012),
            Vec3::new(w * 0.5, y, 0.0085),
            Quat::from_rotation_x(0.65),
        );
    }
    let mut metal = Parts::new();
    let lock = Vec3::new(w - 0.035, h * 0.53, 0.008);
    metal.block(Vec3::new(0.026, 0.10, 0.006), 0.002, lock, Quat::IDENTITY);
    metal.turned(
        &[(0.011, 0.0), (0.011, 0.01), (0.009, 0.013), (0.0, 0.013)],
        20,
        lock + Vec3::new(0.0, 0.026, 0.003),
        Quat::from_rotation_x(FRAC_PI_2),
    );
    metal.bent(
        &[
            lock + Vec3::new(0.0, -0.035, 0.002),
            lock + Vec3::new(0.0, -0.035, 0.022),
            lock + Vec3::new(0.0, -0.028, 0.030),
            lock + Vec3::new(0.0, -0.006, 0.030),
            lock + Vec3::new(0.0, 0.002, 0.022),
            lock + Vec3::new(0.0, 0.002, 0.002),
        ],
        0.0035,
        8,
    );
    for y in [0.16, h * 0.5, h - 0.16] {
        metal.rod(
            Vec3::new(-0.003, y - 0.035, 0.006),
            Vec3::new(-0.003, y + 0.035, 0.006),
            0.006,
            10,
        );
    }
    let mut number = Parts::new();
    number.add(
        &signs::plate(Vec2::new(0.075, 0.05), signs::locker(k), false),
        Mat4::from_translation(Vec3::new(w * 0.5, h - 0.28, 0.012)),
    );
    (worn(leaf, k), metal, number)
}

/// The same door with the wear of its paint somewhere else: shifted, and turned over on every
/// other one.
fn worn(leaf: Parts, k: usize) -> Parts {
    let mut mesh = leaf.mesh();
    let part = |s: f32| ((k as f32 * 12.9898 + s).sin() * 43_758.547).fract().abs();
    let shift = [part(1.0) * 2.0, part(2.0) * 2.0];
    let flip = [
        if k.is_multiple_of(2) { 1.0 } else { -1.0 },
        if part(3.0) < 0.5 { 1.0 } else { -1.0 },
    ];
    for vertex in &mut mesh.vertices {
        // Frame and panel are one sheet: the rust runs on from one to the other.
        if vertex.normal[2].abs() > 0.8 {
            vertex.uv = [vertex.pos[0], -vertex.pos[1]];
        }
        for (uv, (flip, shift)) in vertex.uv.iter_mut().zip(flip.iter().zip(shift)) {
            *uv = *uv * flip + shift;
        }
    }
    let mut parts = Parts::new();
    parts.add(&mesh, Mat4::IDENTITY);
    parts
}

/// The hinge of locker `k`'s door.
pub(super) fn hinge(row: &Row, k: usize) -> Vec3 {
    let u = row.from + k as f32 * row.wide + 0.006;
    locker_wall().at(u, row.foot + 0.015, row.deep + 0.002)
}

fn lockers(baths: &mut Baths<'_, '_>) {
    let row = &LOCKERS;
    let wall = locker_wall();
    let turn = wall.rotation();
    let long = row.count as f32 * row.wide;
    let (u0, u1) = (row.from, row.from + long);
    let mut body = Parts::new();
    let at = |u: f32, v: f32, n: f32| wall.at(u, v, n);
    let tall = row.top - row.foot;
    let mid = (row.top + row.foot) * 0.5;
    body.block(
        Vec3::new(long, tall, 0.012),
        0.003,
        at((u0 + u1) * 0.5, mid, 0.012),
        turn,
    );
    for v in [row.foot + 0.008, row.top - 0.008, row.top - 0.34] {
        let deep = if v > row.top - 0.3 || v < 1.0 {
            row.deep
        } else {
            row.deep - 0.03
        };
        body.block(
            Vec3::new(long, 0.015, deep),
            0.003,
            at((u0 + u1) * 0.5, v, deep * 0.5),
            turn,
        );
    }
    for k in 0..=row.count {
        let u = u0 + k as f32 * row.wide;
        let deep = if k == 0 || k == row.count {
            row.deep + 0.012
        } else {
            row.deep - 0.006
        };
        body.block(
            Vec3::new(0.014, tall, deep),
            0.003,
            at(u, mid, deep * 0.5),
            turn,
        );
    }
    // A sloping top, so that nothing is left on it.
    body.block(
        Vec3::new(long + 0.03, 0.016, row.deep + 0.06),
        0.004,
        at((u0 + u1) * 0.5, row.top + 0.06, row.deep * 0.5 + 0.005),
        turn * Quat::from_rotation_x(0.22),
    );
    let mut hooks = Parts::new();
    for k in 0..row.count {
        let u = u0 + (k as f32 + 0.5) * row.wide;
        let y = row.top - 0.42;
        hooks.bent(
            &[
                at(u, y, 0.02),
                at(u, y, 0.06),
                at(u, y - 0.02, 0.085),
                at(u, y + 0.005, 0.105),
                at(u, y + 0.03, 0.11),
            ],
            0.004,
            8,
        );
    }
    let mut doors = (Parts::new(), Parts::new(), Parts::new());
    for k in (0..row.count).filter(|k| !LOOSE_DOORS.contains(k)) {
        let (leaf, metal, number) = door(row, k);
        // One that hangs open has dropped a little on its hinges.
        let open = AJAR
            .iter()
            .find(|(door, _)| *door == k)
            .map_or(0.0, |(_, a)| *a);
        let turn = Quat::from_rotation_y(open) * turn * Quat::from_rotation_z(open * 0.03);
        let world = Mat4::from_rotation_translation(turn, hinge(row, k));
        doors.0.add(&leaf.mesh(), world);
        doors.1.add(&metal.mesh(), world);
        doors.2.add(&number.mesh(), world);
    }
    let (green, steel, enamel) = (baths.mats.green, baths.mats.steel, baths.mats.signs);
    baths.fitting("lockers", body.mesh(), green);
    baths.fitting("locker-doors", doors.0.mesh(), green);
    baths.fitting("locker-metal", doors.1.mesh(), steel);
    baths.fitting("locker-metal", hooks.mesh(), steel);
    baths.fitting("locker-numbers", doors.2.mesh(), enamel);

    // They stand on a tiled step.
    let mut step = Sheet::new();
    let front = wall.out(row.deep - 0.02);
    Panel {
        frame: front,
        u: (u0, u1),
        v: (0.0, row.foot - 0.05),
        holes: &[],
        vault: None,
    }
    .add_to(&mut step);
    for (u, n) in [(u0, -wall.u), (u1, wall.u)] {
        let frame = Frame::wall(n, wall.at(u, 0.0, 0.0));
        let s = (
            wall.at(u, 0.0, 0.0).dot(frame.u),
            wall.at(u, 0.0, row.deep - 0.02).dot(frame.u),
        );
        // The origin lies in the corner, so along the side it is measured from there.
        let o = frame.o.dot(frame.u);
        let span = ((s.0 - o).min(s.1 - o), (s.0 - o).max(s.1 - o));
        Panel {
            frame,
            u: span,
            v: (0.0, row.foot - 0.05),
            holes: &[],
            vault: None,
        }
        .add_to(&mut step);
    }
    baths.tiled("locker-step", step, baths.mats.dado);
    let mut edge = Sheet::new();
    let path = [
        wall.at(u1 + 0.004, row.foot, 0.0),
        wall.at(u1 + 0.004, row.foot, row.deep - 0.016),
        wall.at(u0 - 0.004, row.foot, row.deep - 0.016),
        wall.at(u0 - 0.004, row.foot, 0.0),
    ];
    let mut section = vec![(0.0, -0.055)];
    section.extend(arc(
        (0.024, -0.024),
        0.024,
        std::f32::consts::PI,
        FRAC_PI_2,
        6,
    ));
    section.push((0.09, 0.0));
    sweep(&mut edge, &path, false, Vec3::Y, &section);
    baths.tiled("locker-edge", edge, baths.mats.trim);
    let (a, b) = (
        at(u0 - 0.01, 0.0, 0.0),
        at(u1 + 0.01, row.top + 0.1, row.deep + 0.01),
    );
    baths.solid(a.min(b), a.max(b));
}

/// A slatted bench against `wall`, `long` metres about `u`.
fn bench(slats: &mut Parts, iron: &mut Parts, wall: &Frame, u: f32, long: f32) {
    let turn = wall.rotation();
    for k in 0..4 {
        let n = 0.13 + 0.095 * k as f32;
        let size = Vec3::new(long, 0.034, 0.078);
        slats.block(size, 0.008, wall.at(u, 0.448, n), turn);
        for s in [-1.0_f32, 1.0] {
            let at = wall.at(u + s * (long * 0.5 - 0.22), 0.4655, n);
            iron.turned(
                &[(0.0085, 0.0), (0.007, 0.002), (0.0, 0.0025)],
                12,
                at,
                Quat::IDENTITY,
            );
        }
    }
    for s in [-1.0_f32, 1.0] {
        let u = u + s * (long * 0.5 - 0.22);
        iron.strap(
            &[
                wall.at(u, 0.004, 0.02),
                wall.at(u, 0.004, 0.10),
                wall.at(u, 0.20, 0.145),
                wall.at(u, 0.40, 0.105),
                wall.at(u, 0.4275, 0.11),
                wall.at(u, 0.4275, 0.43),
                wall.at(u, 0.40, 0.445),
                wall.at(u, 0.20, 0.40),
                wall.at(u, 0.004, 0.43),
                wall.at(u, 0.004, 0.50),
            ],
            wall.u,
            0.045,
            0.008,
        );
    }
}

fn benches(baths: &mut Baths<'_, '_>) {
    let (mut slats, mut iron) = (Parts::new(), Parts::new());
    let left = Frame::wall_x(-ROOM_A.0, 1.0);
    bench(&mut slats, &mut iron, &left, -12.2, 1.9);
    let right = Frame::wall_x(HALL_X, -1.0);
    bench(&mut slats, &mut iron, &right, 3.9, 2.0);
    let (stuff, green) = (baths.stuff, baths.mats.green);
    baths.fitting("bench-slats", slats.mesh(), stuff.timber(0x9a7650));
    baths.fitting("bench-iron", iron.mesh(), green);
    for (wall, u, long) in [(left, -12.2, 1.9), (right, 3.9, 2.0)] {
        let (a, b) = (
            wall.at(u - long * 0.5, 0.0, 0.0),
            wall.at(u + long * 0.5, 0.466, 0.46),
        );
        baths.solid(a.min(b), a.max(b));
    }
}

/// The attendant's chair: a seat a man's height up on four raked legs, facing the pool.
fn chair(baths: &mut Baths<'_, '_>) {
    let at = |x: f32, y: f32, z: f32| CHAIR + Vec3::new(x, y, z);
    const SEAT: f32 = 1.62;
    let (mut tube, mut slats, mut caps) = (Parts::new(), Parts::new(), Parts::new());
    for s in [-1.0_f32, 1.0] {
        let foot = 0.40 * s;
        let top = 0.27 * s;
        // Front leg, arm and back in one bent length; the back leg meets it under the arm.
        tube.bent(
            &[
                at(-0.50, 0.02, foot),
                at(-0.40, 0.8, (foot + top) * 0.5),
                at(-0.31, SEAT - 0.04, top),
                at(-0.295, SEAT + 0.14, top),
                at(-0.255, SEAT + 0.22, top),
                at(-0.16, SEAT + 0.245, top),
                at(0.18, SEAT + 0.245, top),
            ],
            0.0165,
            12,
        );
        tube.bent(
            &[
                at(0.50, 0.02, foot),
                at(0.38, 0.8, (foot + top) * 0.5),
                at(0.23, SEAT - 0.03, top),
                at(0.25, SEAT + 0.3, top),
                at(0.30, SEAT + 0.62, top),
            ],
            0.0165,
            12,
        );
        for x in [-0.50, 0.50] {
            caps.turned(
                &[(0.021, 0.0), (0.023, 0.012), (0.02, 0.05), (0.0165, 0.052)],
                16,
                at(x, 0.0, foot),
                Quat::IDENTITY,
            );
        }
        for (y, x) in [(0.45, 0.44), (1.0, 0.35)] {
            let z = foot + (top - foot) * y / SEAT;
            tube.rod(at(-x, y, z), at(x, y, z), 0.0125, 10);
        }
    }
    for y in [0.32, 0.62, 0.92, 1.22] {
        let k = y / SEAT;
        let (x, z) = (-0.50 + 0.19 * k, 0.40 - 0.13 * k);
        tube.rod(at(x, y, -z), at(x, y, z), 0.0125, 10);
        let back = 0.50 - 0.27 * k;
        if y > 0.9 || y < 0.4 {
            tube.rod(at(back, y, -z), at(back, y, z), 0.0125, 10);
        }
    }
    // A foot board, the seat and the back.
    slats.block(
        Vec3::new(0.16, 0.024, 0.60),
        0.006,
        at(-0.42, 1.14, 0.0),
        Quat::from_rotation_z(0.12),
    );
    for k in 0..5 {
        let x = -0.29 + 0.118 * k as f32;
        slats.block(
            Vec3::new(0.1, 0.022, 0.54),
            0.006,
            at(x, SEAT, 0.0),
            Quat::from_rotation_z(-0.05),
        );
    }
    for k in 0..3 {
        let y = SEAT + 0.24 + 0.14 * k as f32;
        let x = 0.232 + 0.055 * (y - SEAT - 0.2) / 0.4;
        slats.block(
            Vec3::new(0.02, 0.1, 0.56),
            0.006,
            at(x, y, 0.0),
            Quat::from_rotation_z(-0.16),
        );
    }
    for s in [-1.0_f32, 1.0] {
        slats.block(
            Vec3::new(0.38, 0.022, 0.06),
            0.008,
            at(0.0, SEAT + 0.272, 0.27 * s),
            Quat::IDENTITY,
        );
    }
    let (white, stuff) = (baths.mats.white, baths.stuff);
    baths.fitting("chair-frame", tube.mesh(), white);
    baths.fitting("chair-slats", slats.mesh(), stuff.timber(0xa98760));
    baths.fitting("chair-feet", caps.mesh(), stuff.matt(0x20201e));
    baths.solid(at(-0.5, 0.0, -0.4), at(0.5, 1.2, 0.4));
    baths.solid(at(-0.33, 1.2, -0.3), at(0.33, 2.2, 0.3));
}
