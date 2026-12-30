//! The drum of the reel: its floor, its wall, the gate, and the brass that holds the film.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::mats::{Works, slab};
use super::plan::{ARRIVAL, GATE, HIGH, MIDDLE, SEAMS, WIDE};
use crate::interact::kit::Parts;
use crate::neon::Shape;
use crate::zone::Collider;

const LEVEL: Quat = Quat::IDENTITY;
/// Ribs up the wall, and where the first stands round from the middle of the gate.
pub const RIBS: usize = 10;
/// Half the way round that the gate takes up.
fn gap() -> f32 {
    ((GATE.1 - GATE.0) * 0.5 / WIDE).asin()
}

/// The way out from the middle of the drum, `round` radians from the middle of the gate.
pub fn out(round: f32) -> Vec3 {
    let (s, c) = (round - FRAC_PI_2).sin_cos();
    Vec3::new(c, 0.0, s)
}

/// How far round rib `index` stands.
pub fn rib(index: usize) -> f32 {
    TAU * (index as f32 + 0.5) / RIBS as f32
}

/// A part of the wall seen from inside, from `from` to `to` round and from `low` to `high`.
fn wall(parts: &mut Parts, radius: f32, (from, to): (f32, f32), (low, high): (f32, f32)) {
    let across = ((to - from).abs() / TAU * 120.0).ceil().max(2.0) as u32;
    parts.sheet(across, 4, |u, v| {
        let a = from + (to - from) * u;
        let y = low + (high - low) * v;
        (MIDDLE + out(a) * radius + Vec3::Y * y, [a * radius, -y])
    });
}

/// Builds it. Returns the lines along the ribs that will glow.
pub fn build(works: &mut Works<'_>) -> Shape {
    let m = works.m;
    let gap = gap();
    // The floor: a disc of parquet, and brass let into it.
    let mut floor = Parts::new();
    floor.sheet(96, 10, |u, v| {
        let at = MIDDLE + out(-u * TAU) * ((WIDE + 0.3) * (1.0 - v));
        // Not into the picture, which has a floor of its own.
        let at = at.with_z(at.z.max(0.0));
        (at, [at.x, at.z])
    });
    works.fix(floor, m.parquet, "cutting-floor");
    works.solid(
        Vec3::new(MIDDLE.x - WIDE - 0.5, -0.5, -0.02),
        Vec3::new(MIDDLE.x + WIDE + 0.5, 0.0, MIDDLE.z + WIDE + 0.5),
    );
    let mut inlay = Parts::new();
    for (r, wide) in [(4.0, 0.22), (10.6, 0.24), (13.6, 0.30)] {
        inlay.sheet(120, 1, |u, v| {
            let at = MIDDLE + out(-u * TAU) * (r + wide * (0.5 - v));
            let at = at.with_z(at.z.max(0.0));
            (at + Vec3::Y * 0.004, [u * TAU * r, v * wide])
        });
    }
    // A mark for every second of the take, longer at every fifth, as on the edge of a dial.
    for k in 0..60 {
        let a = TAU * k as f32 / 60.0;
        let long = if k % 5 == 0 { 0.95 } else { 0.42 };
        let at = MIDDLE + out(a) * (13.43 - long * 0.5) + Vec3::Y * 0.001;
        inlay.cuboid(Vec3::new(0.05, 0.007, long), at, Quat::from_rotation_y(-a));
    }
    // The edge of the picture, and its seams.
    slab(
        &mut inlay,
        Vec3::new(GATE.0, -0.02, -0.06),
        Vec3::new(GATE.1, 0.006, 0.06),
    );
    slab(
        &mut inlay,
        Vec3::new(SEAMS[1] - 0.035, -0.02, -8.2),
        Vec3::new(SEAMS[1] + 0.035, 0.006, -0.05),
    );
    works.trinket(inlay, m.brass, "cutting-inlay");

    // Panels up to the height of the gate, dark boards behind the film above it.
    let round = (gap + 0.045, TAU - gap - 0.045);
    let mut panels = Parts::new();
    wall(&mut panels, WIDE, round, (0.0, 2.35));
    wall(&mut panels, WIDE, round, (4.0, 6.35));
    works.fix(panels, m.panel, "cutting-panels");
    let mut cloth = Parts::new();
    wall(&mut cloth, WIDE + 0.02, round, (2.35, 4.0));
    works.fix(cloth, m.velvet, "cutting-cloth");
    let mut boards = Parts::new();
    wall(&mut boards, WIDE + 0.05, round, (6.35, 8.15));
    for k in 0..4 {
        let (from, to) = (8.15 + 8.0 * k as f32, 8.15 + 8.0 * (k + 1) as f32);
        wall(&mut boards, WIDE + 0.05, (0.0, TAU), (from, to));
    }
    works.trinket(boards, m.dark, "cutting-boards");
    let mut ceiling = Parts::new();
    ceiling.sheet(48, 3, |u, v| {
        let at = MIDDLE + out(u * TAU) * ((WIDE + 0.1) * (1.0 - v)) + Vec3::Y * HIGH;
        (at, [at.x, at.z])
    });
    works.trinket(ceiling, m.dark, "cutting-ceiling");
    // Mouldings that go all the way round, and the skirting.
    let mut rails = Parts::new();
    for (y, high, deep) in [
        (0.0, 0.28, 0.07),
        (2.32, 0.09, 0.10),
        (3.96, 0.09, 0.10),
        (6.3, 0.16, 0.16),
    ] {
        for k in 0..3 {
            rails.sheet(110, 1, |u, v| {
                let a = round.0 + (round.1 - round.0) * u;
                let (r, y) = match k {
                    0 => (WIDE - deep, y + high * v),
                    1 => (WIDE - deep * (1.0 - v), y + high),
                    _ => (WIDE - deep * v, y),
                };
                (MIDDLE + out(a) * r + Vec3::Y * y, [a * WIDE, v * high])
            });
        }
    }
    works.fix(rails, m.panel.with_color_hex(0x8a6a50), "cutting-moulding");

    // Brass ribs with a groove for the light, and rollers where the film passes them.
    let mut ribs = Parts::new();
    let mut lines = Shape::default();
    for index in 0..RIBS {
        let a = rib(index);
        let foot = if (a > gap + 0.1) && (a < TAU - gap - 0.1) {
            0.0
        } else {
            GATE.2 + 0.7
        };
        let turn = Quat::from_rotation_y(-a);
        let at =
            |r: f32, side: f32, y: f32| MIDDLE + out(a) * r + turn * Vec3::X * side + Vec3::Y * y;
        for side in [-0.13, 0.13] {
            let size = Vec3::new(0.10, HIGH - foot, 0.55);
            ribs.cuboid(size, at(WIDE - 0.55, side, (HIGH + foot) * 0.5), turn);
        }
        ribs.cuboid(
            Vec3::new(0.18, HIGH - foot, 0.30),
            at(WIDE - 0.5, 0.0, (HIGH + foot) * 0.5),
            turn,
        );
        if foot == 0.0 {
            ribs.block(
                Vec3::new(0.52, 0.42, 0.72),
                0.03,
                at(WIDE - 0.55, 0.0, 0.21),
                turn,
            );
            works.solids.push(Collider::cuboid_yaw(
                at(WIDE - 0.5, 0.0, 3.0),
                Vec3::new(0.52, 6.0, 0.72),
                -a,
            ));
        }
        let points: Vec<Vec3> = (0..=10)
            .map(|k| {
                at(
                    WIDE - 0.72,
                    0.0,
                    foot + 0.5 + (HIGH - foot - 1.5) * k as f32 / 10.0,
                )
            })
            .collect();
        lines.tube(&points, 0.075, 0.11);
    }
    works.trinket(ribs, m.brass, "cutting-ribs");

    gate(works);

    // What holds people in: the wall in flat pieces.
    const PIECES: usize = 40;
    for k in 0..PIECES {
        let a = TAU * (k as f32 + 0.5) / PIECES as f32;
        if a < gap + 0.02 || a > TAU - gap - 0.02 {
            continue;
        }
        let long = TAU * (WIDE + 0.5) / PIECES as f32 + 0.1;
        works.solids.push(Collider::cuboid_yaw(
            MIDDLE + out(a) * (WIDE + 0.45) + Vec3::Y * 5.0,
            Vec3::new(long, 10.0, 1.0),
            -a,
        ));
    }
    // The way in: a round hole in the panels, with a brass lip, from which one has slid.
    let mut lip = Parts::new();
    let at = ARRIVAL - Vec3::NEG_Z * 1.25 + Vec3::Y;
    lip.ring(at, Vec3::Z, 0.93, 0.10);
    lip.ring(at + Vec3::Z * 0.1, Vec3::Z, 1.04, 0.05);
    works.fix(lip, m.brass, "cutting-lip");
    let mut tube = Parts::new();
    for (r, side) in [(0.90_f32, -1.0_f32), (0.99, 1.0)] {
        tube.sheet(40, 4, |u, v| {
            let (s, c) = (u * TAU * side).sin_cos();
            (
                at + Vec3::new(s * r, c * r, 3.6 * v),
                [u * TAU * r, v * 3.6],
            )
        });
    }
    works.fix(tube, m.teal, "cutting-way-in");
    lines
}

/// The gate that the film runs through: stepped brass jambs, a lintel with sprockets, black inside.
fn gate(works: &mut Works<'_>) {
    let m = works.m;
    let mut brass = Parts::new();
    let mut gilt = Parts::new();
    let mut black = Parts::new();
    // What the sun falls on along the way in: the edge of a film again, but of black iron, or it would outshine
    // the picture, with holes in it between two strips of gilt.
    let (mut edge, mut holes, mut strips) = (Parts::new(), Parts::new(), Parts::new());
    for (x, side) in [(GATE.0, -1.0_f32), (GATE.1, 1.0)] {
        for (step, (wide, deep)) in [(0.16, 0.95), (0.18, 0.75), (0.22, 0.55)]
            .into_iter()
            .enumerate()
        {
            let from = [0.0, 0.16, 0.34][step];
            let top = GATE.2 + [0.0, 0.16, 0.34][step];
            let near = x + side * (from + wide * 0.5);
            let parts = if step == 1 { &mut gilt } else { &mut brass };
            parts.block(
                Vec3::new(wide, top + 0.02, deep),
                0.012,
                Vec3::new(near, top * 0.5, 0.18),
                LEVEL,
            );
        }
        edge.cuboid(
            Vec3::new(0.012, GATE.2, 0.975),
            Vec3::new(x, GATE.2 * 0.5, 0.18),
            LEVEL,
        );
        for off in [-0.40, 0.40] {
            strips.cuboid(
                Vec3::new(0.020, GATE.2, 0.03),
                Vec3::new(x, GATE.2 * 0.5, 0.18 + off),
                LEVEL,
            );
        }
        for k in 0..24 {
            let y = 0.24 + 0.30 * k as f32;
            for off in [-0.27, 0.27] {
                holes.block(
                    Vec3::new(0.018, 0.14, 0.10),
                    0.008,
                    Vec3::new(x, y, 0.18 + off),
                    LEVEL,
                );
            }
        }
        let (a, b) = (x, x + side * 0.8);
        works.solid(
            Vec3::new(a.min(b), 0.0, -0.3),
            Vec3::new(a.max(b), GATE.2, 0.75),
        );
    }
    let wide = GATE.1 - GATE.0;
    let middle = (GATE.0 + GATE.1) * 0.5;
    for (step, (high, deep)) in [(0.16, 0.95), (0.18, 0.75), (0.30, 0.55)]
        .into_iter()
        .enumerate()
    {
        let from = [0.0, 0.16, 0.34][step];
        let long = wide + 2.0 * from + 0.3;
        let parts = if step == 1 { &mut gilt } else { &mut brass };
        parts.block(
            Vec3::new(long, high, deep),
            0.012,
            Vec3::new(middle, GATE.2 + from + high * 0.5, 0.18),
            LEVEL,
        );
    }
    // Teeth along the lintel, as on what draws a film through a projector.
    for k in 0..34 {
        let x = GATE.0 + wide * (k as f32 + 0.5) / 34.0;
        brass.block(
            Vec3::new(0.16, 0.13, 0.20),
            0.04,
            Vec3::new(x, GATE.2 - 0.03, 0.42),
            LEVEL,
        );
    }
    // A pillar thin as a blade on every seam, but only up in the gate: one walks from one time to the
    // next.
    for x in SEAMS {
        brass.block(
            Vec3::new(0.05, 1.5, 0.30),
            0.012,
            Vec3::new(x, GATE.2 - 0.72, 0.1),
            LEVEL,
        );
        brass.egg(
            Vec3::new(0.05, 0.12, 0.09),
            Vec3::new(x, GATE.2 - 1.52, 0.1),
            LEVEL,
        );
    }
    slab(
        &mut black,
        Vec3::new(GATE.0 - 0.75, GATE.2 + 0.62, -0.2),
        Vec3::new(GATE.1 + 0.75, GATE.2 + 0.8, 0.6),
    );
    works.fix(brass, m.brass, "cutting-gate");
    works.fix(gilt, m.gilt, "cutting-gate-gilt");
    works.fix(black, m.iron, "cutting-gate-iron");
    // Whoever stands in the picture sees it from its dark side, and it is no hole in that: there is a little light in
    // it, and more in its holes, as behind every film.
    let iron = m.iron.with_color_hex(0x4a413a).with_emissive(0.16);
    works.fix(edge, iron, "cutting-gate-edge");
    for (parts, look, name) in [
        (strips, m.gilt, "cutting-gate-strips"),
        (
            holes,
            StandardMaterial::from_hex(0xffc58a).with_emissive(0.42),
            "cutting-gate-holes",
        ),
    ] {
        let node = works.trinket(parts, look, name);
        works.unshaded(node);
    }
}
