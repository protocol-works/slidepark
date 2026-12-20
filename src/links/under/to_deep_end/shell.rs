//! The bath's masonry, joinery and glazing, bay by bay, in the bath's own axes.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::to_cistern::stretch::{empty, patch};
use super::bath::{Bath, CEILING, COVE, DADO, DECK, ENDS, GLAZED, HALF, HOLE, POOL, WATER};
use crate::assets::uv::rounded_box_m;
use crate::links::meshkit::Batch;

/// How far the roof's glazing stands over the ceiling.
const LIFT: f32 = 0.36;
/// A window: half its width, its sill, where its arch springs, and how deep it sits.
const WINDOW: (f32, f32, f32, f32) = (0.82, -0.12, 1.3, 0.26);

/// What the bath is built of, by material.
#[derive(Default)]
pub(super) struct Parts {
    pub(super) wall: Batch,
    pub(super) dado: Batch,
    pub(super) deck: Batch,
    pub(super) pool: Batch,
    pub(super) trim: Batch,
    pub(super) navy: Batch,
    pub(super) plaster: Batch,
    pub(super) iron: Batch,
    pub(super) glass: Batch,
}

/// A flat rectangle: `at` gives the place at `(a, b)`, `uv` the texture from the place.
pub(super) fn flat(
    batch: &mut Batch,
    n: Vec3,
    at: impl Fn(f32, f32) -> Vec3,
    uv: impl Fn(Vec3) -> [f32; 2],
) {
    let mut mesh = empty();
    patch(&mut mesh, (1, 1), |a, b| {
        let p = at(a, b);
        (p, n, uv(p))
    });
    batch.append(&mesh, Mat4::IDENTITY);
}

/// A bar of glazed trim from `a` to `b`, one unit of tile every 15 cm of it.
fn bar(batch: &mut Batch, a: Vec3, b: Vec3, size: Vec2) {
    let length = (b - a).length();
    let turn = Quat::from_rotation_arc(Vec3::X, (b - a) / length);
    let mut mesh = rounded_box_m(Vec3::new(length, size.x, size.y), 0.018, 3);
    for v in &mut mesh.vertices {
        v.uv = [v.pos[0], 0.075 + v.pos[1] * 0.4 + v.pos[2] * 0.4];
    }
    batch.append(&mesh, Mat4::from_rotation_translation(turn, (a + b) * 0.5));
}

/// One bay of a side wall, between the piers at `x0` and `x1`, with its window.
pub(super) fn bay(out: &mut Parts, (x0, x1): (f32, f32), side: f32) {
    let n = Vec3::NEG_Z * side;
    let wall = |x: f32, y: f32, off: f32| Vec3::new(x, y, side * (HALF + off));
    let uv = |p: Vec3| [p.x, -p.y];
    let (half, sill, spring, deep) = WINDOW;
    let top = CEILING - COVE;
    let middle = (x0 + x1) * 0.5;
    let foot = DECK + DADO;
    flat(
        &mut out.dado,
        n,
        |a, b| wall(x0 + (x1 - x0) * a, DECK + DADO * b, 0.0),
        uv,
    );
    for (from, to, low, high) in [
        (x0, middle - half, foot, top),
        (middle + half, x1, foot, top),
        (middle - half, middle + half, foot, sill),
    ] {
        flat(
            &mut out.wall,
            n,
            |a, b| wall(from + (to - from) * a, low + (high - low) * b, 0.0),
            uv,
        );
    }
    let mut round = empty();
    patch(&mut round, (20, 1), |a, b| {
        let angle = PI * (1.0 - a);
        let low = spring + half * angle.sin();
        let p = wall(middle + half * angle.cos(), low + (top - low) * b, 0.0);
        (p, n, uv(p))
    });
    // The reveal: round the arch, down the jambs, and the sill, which slopes.
    patch(&mut round, (20, 1), |a, b| {
        let angle = PI * a;
        let out = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let p = Vec3::new(middle, spring, side * (HALF + deep * b)) + out * half;
        (p, -out, [angle * half, deep * b])
    });
    for way in [-1.0, 1.0] {
        patch(&mut round, (1, 1), |a, b| {
            let p = wall(middle + way * half, sill + (spring - sill) * a, deep * b);
            (p, Vec3::X * -way, [deep * b, -p.y])
        });
    }
    out.wall.append(&round, Mat4::IDENTITY);
    let mut slope = empty();
    patch(&mut slope, (1, 1), |a, b| {
        let p = wall(
            middle + half * (2.0 * a - 1.0),
            sill + 0.07 * b,
            deep * b - 0.01,
        );
        (p, Vec3::new(0.0, 1.0, -side * 0.27), [p.x, 0.15 * b])
    });
    out.trim.append(&slope, Mat4::IDENTITY);
    bar(
        &mut out.trim,
        wall(middle - half - 0.16, sill - 0.035, -0.012),
        wall(middle + half + 0.16, sill - 0.035, -0.012),
        Vec2::new(0.09, 0.07),
    );
    // A glazed band round the opening.
    let mut band = empty();
    const BAND: f32 = 0.15;
    patch(&mut band, (24, 1), |a, b| {
        let angle = PI * a;
        let r = half + BAND * b;
        let p = wall(middle + r * angle.cos(), spring + r * angle.sin(), -0.012);
        (p, n, [angle * 0.9, 0.15 * b])
    });
    for way in [-1.0, 1.0] {
        patch(&mut band, (1, 1), |a, b| {
            let p = wall(
                middle + way * (half + BAND * b),
                sill + (spring - sill) * a,
                -0.012,
            );
            (p, n, [p.y, 0.15 * b])
        });
    }
    out.navy.append(&band, Mat4::IDENTITY);
    // The glass, and the iron it is set in.
    flat(
        &mut out.glass,
        n,
        |a, b| {
            wall(
                middle + half * (2.0 * a - 1.0),
                sill + (spring + half - sill) * b,
                deep - 0.02,
            )
        },
        uv,
    );
    let frame = |x: f32, y: f32| wall(middle + x, y, deep - 0.05);
    let turn = Quat::IDENTITY;
    for x in [-0.5 * half, 0.0, 0.5 * half] {
        let high = spring + (half * half - x * x).sqrt();
        out.iron.cuboid(
            frame(x, (sill + high) * 0.5),
            Vec3::new(0.013, (high - sill) * 0.5, 0.022),
            turn,
        );
    }
    for k in 0..4 {
        let y = sill + 0.07 + k as f32 * (spring - sill - 0.07) / 3.0;
        out.iron.cuboid(
            frame(0.0, y),
            Vec3::new(half, if k % 3 == 0 { 0.03 } else { 0.012 }, 0.022),
            turn,
        );
    }
}

/// The string over the dado, the cove, the ceiling and the glazing from `x0` to `x1`.
pub(super) fn roof(out: &mut Parts, (x0, x1): (f32, f32)) {
    let top = CEILING - COVE;
    for side in [-1.0_f32, 1.0] {
        let line = |x: f32, y: f32, off: f32| Vec3::new(x, y, side * (HALF - off));
        bar(
            &mut out.navy,
            line(x0, DECK + DADO + 0.02, 0.008),
            line(x1, DECK + DADO + 0.02, 0.008),
            Vec2::new(0.1, 0.05),
        );
        bar(
            &mut out.trim,
            line(x0, top, 0.01),
            line(x1, top, 0.01),
            Vec2::new(0.12, 0.08),
        );
        let mut cove = empty();
        patch(&mut cove, (1, 10), |a, b| {
            let (sin, cos) = (b * FRAC_PI_2).sin_cos();
            let p = Vec3::new(
                x0 + (x1 - x0) * a,
                top + COVE * sin,
                side * (HALF - COVE + COVE * cos),
            );
            (
                p,
                Vec3::new(0.0, -sin, -side * cos),
                [p.x, b * FRAC_PI_2 * COVE],
            )
        });
        out.plaster.append(&cove, Mat4::IDENTITY);
        flat(
            &mut out.plaster,
            Vec3::NEG_Y,
            |a, b| {
                Vec3::new(
                    x0 + (x1 - x0) * a,
                    CEILING,
                    side * (GLAZED + (HALF - COVE - GLAZED) * b),
                )
            },
            |p| [p.x, p.z],
        );
        flat(
            &mut out.plaster,
            Vec3::NEG_Z * side,
            |a, b| {
                Vec3::new(
                    x0 + (x1 - x0) * a,
                    CEILING - 0.05 + (LIFT + 0.05) * b,
                    side * GLAZED,
                )
            },
            |p| [p.x, p.y],
        );
        out.iron.cuboid(
            Vec3::new((x0 + x1) * 0.5, CEILING - 0.03, side * (GLAZED + 0.02)),
            Vec3::new((x1 - x0) * 0.5, 0.035, 0.05),
            Quat::IDENTITY,
        );
    }
    flat(
        &mut out.glass,
        Vec3::NEG_Y,
        |a, b| Vec3::new(x0 + (x1 - x0) * a, CEILING + LIFT, GLAZED * (2.0 * b - 1.0)),
        |p| [p.x, p.z],
    );
    let y = CEILING + LIFT - 0.03;
    for z in [-0.9, -0.45, 0.0, 0.45, 0.9] {
        out.iron.cuboid(
            Vec3::new((x0 + x1) * 0.5, y, z),
            Vec3::new((x1 - x0) * 0.5, 0.028, 0.013),
            Quat::IDENTITY,
        );
    }
    for k in 0..6 {
        let x = x0 + (k as f32 + 0.5) * (x1 - x0) / 6.0;
        out.iron.cuboid(
            Vec3::new(x, y, 0.0),
            Vec3::new(0.011, 0.02, GLAZED),
            Quat::IDENTITY,
        );
    }
}

/// A plaster beam across the roof at `x`, coming down the cove on both sides.
pub(super) fn beam(out: &mut Parts, x: f32) {
    let mut mesh = empty();
    const WIDE: f32 = 0.13;
    const PROUD: f32 = 0.2;
    // Its underside, from one wall round to the other.
    let outline = |t: f32| -> (Vec3, Vec3) {
        let reach = HALF - COVE;
        let (arc, run) = (FRAC_PI_2 * COVE, 2.0 * reach);
        let s = t * (2.0 * arc + run);
        let (z, y, n) = if s < arc {
            let (sin, cos) = (s / COVE).sin_cos();
            (
                -reach - COVE * cos,
                CEILING - COVE + COVE * sin,
                Vec3::new(0.0, -sin, cos),
            )
        } else if s < arc + run {
            (s - arc - reach, CEILING, Vec3::NEG_Y)
        } else {
            let (sin, cos) = ((s - arc - run) / COVE + FRAC_PI_2).sin_cos();
            (
                reach - COVE * cos,
                CEILING - COVE + COVE * sin,
                Vec3::new(0.0, -sin, cos),
            )
        };
        (Vec3::new(x, y, z), n)
    };
    const ROUND: u16 = 46;
    patch(&mut mesh, (1, ROUND), |a, b| {
        let (p, n) = outline(b);
        let off = WIDE * (2.0 * a - 1.0);
        (p + n * PROUD + Vec3::X * off, n, [off, b * 10.0])
    });
    for way in [-1.0, 1.0] {
        patch(&mut mesh, (1, ROUND), |a, b| {
            let (p, n) = outline(b);
            (
                p + n * (PROUD * a) + Vec3::X * (way * WIDE),
                Vec3::X * way,
                [a * PROUD + 0.3, b * 10.0],
            )
        });
    }
    out.plaster.append(&mesh, Mat4::IDENTITY);
}

/// The wall the tube comes out of or goes into, at `x`, seen from the side `way`.
pub(super) fn end_wall(out: &mut Parts, x: f32, way: f32) {
    let n = Vec3::X * way;
    let mut mesh = empty();
    patch(&mut mesh, (56, 4), |a, b| {
        let (sin, cos) = (a * TAU).sin_cos();
        let r = HOLE + (7.6 - HOLE) * b * b;
        let p = Vec3::new(x, r * sin, r * cos);
        (p, n, [p.z, -p.y])
    });
    out.wall.append(&mesh, Mat4::IDENTITY);
    let mut low = empty();
    patch(&mut low, (48, 1), |a, b| {
        let z = HALF * (2.0 * a - 1.0);
        let keep = HOLE + 0.2;
        let hole = (keep * keep - z * z).max(0.0).sqrt();
        let top = (DECK + DADO).min(if hole > 0.0 { -hole } else { f32::MAX });
        let p = Vec3::new(x + way * 0.012, DECK + (top - DECK) * b, z);
        (p, n, [p.z, -p.y])
    });
    out.dado.append(&low, Mat4::IDENTITY);
    // A rounded collar of glazed blocks round the hole.
    let mut collar = empty();
    patch(&mut collar, (64, 8), |a, b| {
        let (sin, cos) = (a * TAU).sin_cos();
        let (lift, out) = (b * PI).sin_cos();
        let r = HOLE + 0.11 - 0.11 * out;
        let p = Vec3::new(x + way * (0.075 * lift.max(0.0) + 0.004), r * sin, r * cos);
        (
            p,
            Vec3::new(way * lift * 1.2, -out * sin, -out * cos),
            [a * TAU * 1.15, 0.15 * b],
        )
    });
    patch(&mut collar, (64, 1), |a, b| {
        let (sin, cos) = (a * TAU).sin_cos();
        let p = Vec3::new(x - way * 0.5 * b, HOLE * sin, HOLE * cos);
        (p, Vec3::new(0.0, -sin, -cos), [a * TAU * 1.15, 0.15 * b])
    });
    out.navy.append(&collar, Mat4::IDENTITY);
}

/// The deck and the pool sunk in it.
pub(super) fn pool(out: &mut Parts, bath: &Bath) {
    let (from, to) = bath.pool();
    let deck = |p: Vec3| [p.x, p.z];
    let (start, end) = (ENDS - 0.1, bath.length - ENDS + 0.1);
    for side in [-1.0_f32, 1.0] {
        flat(
            &mut out.deck,
            Vec3::Y,
            |a, b| {
                Vec3::new(
                    start + (end - start) * a,
                    DECK,
                    side * (POOL + (HALF - POOL) * b),
                )
            },
            deck,
        );
        // The gutter's edge is a white kerb with a navy line in front of it.
        bar(
            &mut out.trim,
            Vec3::new(from - 0.1, DECK + 0.005, side * (POOL + 0.06)),
            Vec3::new(to + 0.1, DECK + 0.005, side * (POOL + 0.06)),
            Vec2::new(0.06, 0.2),
        );
        let mut face = empty();
        patch(&mut face, (48, 4), |a, b| {
            let x = from + (to - from) * a;
            let bed = bath.bed(x);
            let p = Vec3::new(x, DECK + (bed - DECK) * b, side * POOL);
            (p, Vec3::NEG_Z * side, [p.x, -p.y])
        });
        out.pool.append(&face, Mat4::IDENTITY);
        flat(
            &mut out.navy,
            Vec3::NEG_Z * side,
            |a, b| {
                Vec3::new(
                    from + (to - from) * a,
                    WATER + 0.12 - 0.15 * b,
                    side * (POOL - 0.008),
                )
            },
            |p| [p.x, p.y - WATER + 0.03],
        );
    }
    for (a, b, way) in [(start, from, 1.0_f32), (to, end, -1.0)] {
        flat(
            &mut out.deck,
            Vec3::Y,
            |u, v| Vec3::new(a + (b - a) * u, DECK, POOL * (2.0 * v - 1.0)),
            deck,
        );
        let x = if way > 0.0 { from } else { to };
        flat(
            &mut out.pool,
            Vec3::X * way,
            |u, v| Vec3::new(x, DECK + (bath.bed(x) - DECK) * v, POOL * (2.0 * u - 1.0)),
            |p| [p.z, -p.y],
        );
        bar(
            &mut out.trim,
            Vec3::new(x - way * 0.06, DECK + 0.005, -POOL - 0.1),
            Vec3::new(x - way * 0.06, DECK + 0.005, POOL + 0.1),
            Vec2::new(0.06, 0.2),
        );
    }
    let mut bed = empty();
    patch(&mut bed, (64, 1), |a, b| {
        let x = from + (to - from) * a;
        let p = Vec3::new(x, bath.bed(x), POOL * (2.0 * b - 1.0));
        (p, Vec3::Y, [p.x, p.z])
    });
    out.pool.append(&bed, Mat4::IDENTITY);
    // The three lanes' lines.
    for z in [-2.13, 0.0, 2.13] {
        let mut line = empty();
        patch(&mut line, (64, 1), |a, b| {
            let x = from + 1.2 + (to - from - 2.4) * a;
            let p = Vec3::new(x, bath.bed(x) + 0.012, z + 0.24 * (b - 0.5));
            (p, Vec3::Y, [p.x, 0.15 * b])
        });
        out.navy.append(&line, Mat4::IDENTITY);
    }
}
