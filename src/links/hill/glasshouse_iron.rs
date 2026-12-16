//! The greenhouse's cast iron: arched ribs, posts and purlins, the lantern and its cupola, the
//! porch, the rose and its radiating bars in each gable, gutters and downpipes, and the
//! cresting and finials along every ridge.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, hash1, hoop};
use super::greenhouse::{
    AISLE_EAVES, AISLE_TOP, ARC, BAY, DWARF, Gaps, HALF_X, HALF_Z, LANTERN, LANTERN_ARC,
    LANTERN_EAVES, LANTERN_RIDGE, NAVE, PORCH, RISE, ROSE, SPRING, arc, arc_t, gable_reach,
};

/// Whether `p` (house coordinates) is where the glass and its bars are gone.
fn gone(gaps: &Gaps, g: Vec3, p: Vec3) -> bool {
    gaps.tubes
        .iter()
        .any(|c| c.distance(g + p) < 1.3 && (g + p - c.at).dot(c.out).abs() < 2.5)
        || gaps
            .fallen
            .iter()
            .any(|(c, r)| (p - *c).length() < *r * 0.75)
}

/// The structure: ribs, posts, rafters, purlins, gutters, lantern, cupola, porch and gables.
/// What is stout enough to throw a shadow worth drawing goes in `iron`, the rest in `trim`.
pub(super) fn frame(g: Vec3, gaps: &Gaps, iron: &mut Batch, trim: &mut Batch) {
    let ribs = (2.0 * HALF_X / BAY) as u32;
    for i in 0..=ribs {
        let x = -HALF_X + BAY * i as f32;
        let end = i == 0 || i == ribs;
        for j in (0..ARC).step_by(2) {
            let (a, b) = (arc(x, arc_t(j), 0.05), arc(x, arc_t(j + 2), 0.05));
            if !end && gone(gaps, g, (a + b) * 0.5) {
                continue;
            }
            let size = if end { 0.2 } else { 0.1 };
            iron.beam(g + a, g + b, size, 0.18);
        }
        for side in [-1.0_f32, 1.0] {
            let nave = g + Vec3::new(x, 0.0, side * (NAVE + 0.03));
            let outer = g + Vec3::new(x, 0.0, side * (HALF_Z + 0.03));
            iron.beam(nave + Vec3::Y * 0.2, nave + Vec3::Y * SPRING, 0.13, 0.13);
            // A spike over every post where the vault springs.
            trim.rod(
                nave + Vec3::Y * SPRING,
                nave + Vec3::Y * (SPRING + 0.55),
                0.022,
                4,
            );
            trim.cone(
                nave + Vec3::Y * (SPRING + 0.4),
                nave + Vec3::Y * (SPRING + 0.7),
                0.06,
                0.0,
                4,
            );
            let in_porch = side > 0.0 && x.abs() < PORCH.0 - 0.1;
            if !in_porch {
                trim.beam(
                    outer + Vec3::Y * DWARF,
                    outer + Vec3::Y * AISLE_EAVES,
                    0.1,
                    0.1,
                );
            }
            trim.beam(
                outer + Vec3::Y * (AISLE_EAVES + 0.03),
                nave + Vec3::Y * (AISLE_TOP + 0.03),
                0.08,
                0.1,
            );
            // Downpipes from the gutter at every other rib.
            if i % 2 == 1 && !in_porch {
                let pipe = outer + Vec3::Z * (side * 0.2);
                trim.rod(
                    pipe + Vec3::Y * 0.1,
                    pipe + Vec3::Y * (AISLE_EAVES - 0.1),
                    0.05,
                    5,
                );
                trim.cuboid(
                    pipe + Vec3::Y * (AISLE_EAVES - 0.2),
                    Vec3::new(0.1, 0.12, 0.1),
                    Quat::IDENTITY,
                );
            }
        }
    }
    // Long members: sills, rails, eaves with their gutters, and purlins round the vault.
    let mut long = |y: f32, z: f32, size: f32, reach: f32| {
        iron.beam(
            g + Vec3::new(-reach, y, z),
            g + Vec3::new(reach, y, z),
            size,
            size,
        );
    };
    let reach = HALF_X + 0.08;
    for side in [-1.0_f32, 1.0] {
        long(AISLE_EAVES, side * (HALF_Z + 0.04), 0.14, reach);
        long(
            AISLE_EAVES - 0.04,
            side * (HALF_Z + 0.19),
            0.18,
            reach + 0.1,
        );
        long(DWARF + 0.14, side * (HALF_Z + 0.02), 0.1, reach);
        long(AISLE_TOP, side * (NAVE + 0.04), 0.12, reach);
        long(SPRING, side * (NAVE + 0.05), 0.18, reach);
        long(2.3, side * (HALF_Z + 0.03), 0.05, reach);
    }
    for j in [4, 7, 17, 20] {
        let p = arc(0.0, arc_t(j), 0.04);
        long(p.y, p.z, 0.07, reach);
    }
    // The lantern: a curb on the vault, posts, eaves and a ridge.
    let foot = arc(0.0, arc_t(LANTERN_ARC.0), 0.03);
    for side in [-1.0_f32, 1.0] {
        let z = side * foot.z.abs();
        long(foot.y, z, 0.14, reach);
        long(LANTERN_EAVES, z, 0.1, LANTERN + 0.1);
    }
    long(LANTERN_RIDGE, 0.0, 0.1, LANTERN + 0.1);
    let mut x = -LANTERN;
    while x <= LANTERN + 0.01 {
        for side in [-1.0_f32, 1.0] {
            let at = g + Vec3::new(x, 0.0, side * foot.z.abs());
            trim.beam(
                at + Vec3::Y * foot.y,
                at + Vec3::Y * LANTERN_EAVES,
                0.06,
                0.06,
            );
            trim.beam(
                at + Vec3::Y * LANTERN_EAVES,
                g + Vec3::new(x, LANTERN_RIDGE, 0.0),
                0.05,
                0.06,
            );
        }
        x += BAY * 0.5;
    }
    cupola(g, trim);
    porch(g, trim);
    for side in [-1.0_f32, 1.0] {
        gable(g, side, trim);
    }
}

/// The octagonal cupola astride the lantern, under a ribbed ogee dome with cornice & crown collar.
fn cupola(g: Vec3, iron: &mut Batch) {
    let (low, high) = (LANTERN_EAVES - 0.4, LANTERN_EAVES + 1.5);
    let a = |j: u32| (j as f32 + 0.5) / 8.0 * TAU;
    for k in 0..8 {
        let p = |j: u32, y: f32| g + Vec3::new(a(j).cos() * 1.8, y, a(j).sin() * 1.8);
        iron.beam(p(k, low), p(k, high), 0.1, 0.1);
        for y in [low, high - 0.05, (low + high) * 0.5] {
            iron.beam(p(k, y), p(k + 1, y), 0.09, 0.09);
        }
        // Corner brackets supporting the overhanging eaves cornice.
        let out = Vec3::new(a(k).cos(), 0.0, a(k).sin());
        iron.beam(
            p(k, high - 0.38),
            g + out * 2.08 + Vec3::Y * (high + 0.06),
            0.055,
            0.055,
        );
    }
    let axis = |y: f32| g + Vec3::Y * (high + y);
    let profile = [
        (0.0, 2.05),
        (0.12, 2.1),
        (0.3, 1.9),
        (0.85, 1.5),
        (1.4, 0.85),
        (1.8, 0.32),
        (2.3, 0.1),
    ];
    for pair in profile.windows(2) {
        iron.cone(axis(pair[0].0), axis(pair[1].0), pair[0].1, pair[1].1, 8);
    }
    // Molded octagonal eaves cornice, standing-seam hip ribs along all 8 ridges, and crown collar.
    for k in 0..8 {
        let dir = Vec3::new(a(k).cos(), 0.0, a(k).sin());
        let next = Vec3::new(a(k + 1).cos(), 0.0, a(k + 1).sin());
        // Projecting eaves cornice & mid-band ring.
        iron.beam(
            axis(0.08) + dir * 2.14,
            axis(0.08) + next * 2.14,
            0.09,
            0.11,
        );
        iron.beam(
            axis(2.26) + dir * 0.18,
            axis(2.26) + next * 0.18,
            0.07,
            0.07,
        );
        // Raised standing-seam rib following the ogee curve from cornice to finial base.
        for pair in profile.windows(2) {
            let p0 = axis(pair[0].0) + dir * (pair[0].1 + 0.03);
            let p1 = axis(pair[1].0) + dir * (pair[1].1 + 0.03);
            iron.beam(p0, p1, 0.065, 0.075);
        }
    }
    finial(iron, axis(2.3), 1.5);
}

/// A turned spike: a stem with a ball and a point.
fn finial(iron: &mut Batch, foot: Vec3, height: f32) {
    iron.rod(foot, foot + Vec3::Y * height, 0.035, 6);
    iron.cone(
        foot + Vec3::Y * (height * 0.45),
        foot + Vec3::Y * (height * 0.58),
        0.04,
        0.13,
        8,
    );
    iron.cone(
        foot + Vec3::Y * (height * 0.58),
        foot + Vec3::Y * (height * 0.71),
        0.13,
        0.04,
        8,
    );
    iron.cone(
        foot + Vec3::Y * (height * 0.8),
        foot + Vec3::Y * (height * 1.1),
        0.07,
        0.0,
        6,
    );
}

/// The porch: corner posts, an arched front with a doorway, and a ridge with its finial.
fn porch(g: Vec3, iron: &mut Batch) {
    let (half, out, eaves, rise) = PORCH;
    let front = HALF_Z + out;
    const STEPS: u32 = 10;
    for z in [front, HALF_Z + 0.05] {
        for j in 0..STEPS {
            let t = |j: u32| j as f32 / STEPS as f32 * PI;
            let p = |j: u32| {
                g + Vec3::new(
                    -t(j).cos() * (half + 0.04),
                    eaves + t(j).sin() * (rise + 0.04),
                    z,
                )
            };
            iron.beam(p(j), p(j + 1), 0.12, 0.14);
        }
    }
    for side in [-1.0_f32, 1.0] {
        let corner = g + Vec3::new(side * half, 0.0, front);
        iron.beam(
            corner + Vec3::Y * DWARF,
            corner + Vec3::Y * eaves,
            0.12,
            0.12,
        );
        let jamb = g + Vec3::new(side * 0.95, 0.0, front);
        iron.beam(jamb + Vec3::Y * 0.1, jamb + Vec3::Y * eaves, 0.1, 0.1);
        iron.beam(
            corner + Vec3::Y * eaves,
            corner + Vec3::Y * eaves - Vec3::Z * out,
            0.12,
            0.12,
        );
        iron.beam(
            corner + Vec3::Y * (DWARF + 0.14),
            corner + Vec3::Y * (DWARF + 0.14) - Vec3::Z * out,
            0.1,
            0.1,
        );
    }
    let lintel = g + Vec3::new(0.0, 2.7, front);
    iron.beam(lintel - Vec3::X * 0.95, lintel + Vec3::X * 0.95, 0.1, 0.1);
    let head = g + Vec3::new(0.0, eaves, front);
    iron.beam(head - Vec3::X * half, head + Vec3::X * half, 0.12, 0.12);
    // One leaf of the door still hangs, pushed in.
    let hinge = g + Vec3::new(-0.95, 0.0, front);
    let swing = Quat::from_rotation_y(-1.1);
    for (y, size) in [(0.2, 0.08), (2.6, 0.08), (1.3, 0.05)] {
        iron.beam(
            hinge + Vec3::Y * y,
            hinge + Vec3::Y * y + swing * Vec3::X * 0.9,
            size,
            size,
        );
    }
    iron.beam(
        hinge + swing * Vec3::X * 0.9 + Vec3::Y * 0.2,
        hinge + swing * Vec3::X * 0.9 + Vec3::Y * 2.6,
        0.08,
        0.08,
    );
    let ridge = g + Vec3::new(0.0, eaves + rise + 0.05, 0.0);
    iron.beam(
        ridge + Vec3::Z * (HALF_Z - 1.6),
        ridge + Vec3::Z * front,
        0.1,
        0.1,
    );
    finial(iron, ridge + Vec3::Z * front, 1.1);
}

/// One gable: the rose, the bars radiating from it, a band of rings under the arch, and the
/// uprights and transom of the wall below.
fn gable(g: Vec3, side: f32, iron: &mut Batch) {
    let x = side * (HALF_X + 0.04);
    let centre = g + Vec3::new(x, SPRING + ROSE.0, 0.0);
    hoop(
        iron,
        centre,
        Vec3::X * side,
        Vec3::Z,
        Vec3::Y,
        (ROSE.1 - 0.07, ROSE.1 + 0.1),
        0.07,
        PI,
        24,
    );
    let spoke = |angle: f32, r: f32| centre + Vec3::new(0.0, angle.sin() * r, angle.cos() * r);
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12.0 * TAU;
        iron.beam(
            spoke(a, ROSE.1 + 0.08),
            spoke(a, gable_reach(a)),
            0.07,
            0.07,
        );
    }
    // The east rose keeps its own small wheel; the west one has the slide through it.
    if side > 0.0 {
        for k in 0..4 {
            let a = k as f32 / 4.0 * PI;
            iron.beam(spoke(a, ROSE.1), spoke(a + PI, ROSE.1), 0.05, 0.05);
        }
    }
    for k in 0..11 {
        let t = (k as f32 + 0.5) / 11.0 * PI;
        let at = g + Vec3::new(
            x,
            SPRING + t.sin() * (RISE - 0.36),
            -t.cos() * (NAVE - 0.36),
        );
        hoop(
            iron,
            at,
            Vec3::X * side,
            Vec3::Z,
            Vec3::Y,
            (0.17, 0.24),
            0.035,
            PI,
            10,
        );
    }
    for j in 0..ARC / 2 {
        let p = |j: u32| {
            g + Vec3::new(
                x,
                SPRING + arc_t(j * 2).sin() * (RISE - 0.66),
                -arc_t(j * 2).cos() * (NAVE - 0.66),
            )
        };
        iron.beam(p(j), p(j + 1), 0.07, 0.07);
    }
    let door = if side < 0.0 { 1.3 } else { 2.5 };
    for z in [-NAVE, -door, door, NAVE, -HALF_Z, HALF_Z] {
        let top = if z.abs() > NAVE + 0.1 {
            AISLE_EAVES
        } else {
            SPRING
        };
        let at = g + Vec3::new(x, 0.0, z);
        let foot = if side < 0.0 && z.abs() < 2.0 {
            0.1
        } else {
            DWARF
        };
        iron.beam(at + Vec3::Y * foot, at + Vec3::Y * top, 0.11, 0.11);
    }
    let across = |y: f32, half: f32, size: f32, iron: &mut Batch| {
        let at = g + Vec3::new(x, y, 0.0);
        iron.beam(at - Vec3::Z * half, at + Vec3::Z * half, size, size);
    };
    across(SPRING, NAVE, 0.18, iron);
    across(2.7, if side < 0.0 { 1.3 } else { NAVE }, 0.1, iron);
    across(DWARF + 0.14, HALF_Z, 0.1, iron);
    for z_side in [-1.0_f32, 1.0] {
        let p = |z: f32, y: f32| g + Vec3::new(x, y, z_side * z);
        iron.beam(p(HALF_Z, AISLE_EAVES), p(NAVE, AISLE_TOP), 0.1, 0.12);
    }
    finial(
        iron,
        g + Vec3::new(side * HALF_X, SPRING + RISE + 0.1, 0.0),
        1.5,
    );
}

/// Cresting along the ridges and the bars left bent where bays have fallen in.
pub(super) fn ornament(g: Vec3, iron: &mut Batch) {
    let mut x = -HALF_X + 0.25;
    let mut i = 0;
    while x < HALF_X {
        let on_lantern = x.abs() < LANTERN;
        let in_cupola = x.abs() < 2.0;
        let y = if on_lantern {
            LANTERN_RIDGE + 0.05
        } else {
            SPRING + RISE + 0.1
        };
        if !in_cupola {
            let foot = g + Vec3::new(x, y, 0.0);
            let tall = i % 2 == 0;
            let height = if tall { 0.5 } else { 0.3 };
            iron.rod(foot, foot + Vec3::Y * height, 0.02, 4);
            if tall {
                iron.cone(foot + Vec3::Y * 0.4, foot + Vec3::Y * 0.66, 0.06, 0.0, 4);
            }
            // A scroll between the spikes, as two short bars.
            let next = foot + Vec3::X * 0.5;
            iron.beam(
                foot + Vec3::Y * 0.26,
                (foot + next) * 0.5 + Vec3::Y * 0.1,
                0.03,
                0.03,
            );
            iron.beam(
                (foot + next) * 0.5 + Vec3::Y * 0.1,
                next + Vec3::Y * 0.26,
                0.03,
                0.03,
            );
        }
        x += 0.5;
        i += 1;
    }
    for (from, to, y) in [
        (-HALF_X, -LANTERN, SPRING + RISE + 0.36),
        (LANTERN, HALF_X, SPRING + RISE + 0.36),
        (-LANTERN, -2.0, LANTERN_RIDGE + 0.31),
        (2.0, LANTERN, LANTERN_RIDGE + 0.31),
    ] {
        iron.beam(
            g + Vec3::new(from, y, 0.0),
            g + Vec3::new(to, y, 0.0),
            0.035,
            0.035,
        );
    }
    for side in [-1.0_f32, 1.0] {
        finial(iron, g + Vec3::new(side * LANTERN, LANTERN_RIDGE, 0.0), 1.0);
    }
}

/// Glazing bars left hanging into the gaps.
pub(super) fn wreckage(g: Vec3, gaps: &Gaps, iron: &mut Batch) {
    for (k, (centre, radius)) in gaps.fallen.iter().enumerate() {
        for j in 0..4 {
            let seed = k as u32 * 8 + j;
            let a = hash1(seed, 81) * TAU;
            let from = *centre + Vec3::new(a.cos(), 0.2, a.sin()) * (*radius * 0.8);
            let droop =
                Vec3::new(-a.cos() * 0.7, -0.5 - hash1(seed, 82), -a.sin() * 0.7) * (*radius * 0.8);
            iron.beam(g + from, g + from + droop, 0.04, 0.05);
        }
    }
}

/// The lattice tower inside that carries the slide down from the roof to its pool.
pub(super) fn tower(g: Vec3, steel: &mut Batch) {
    let centre = g + Vec3::new(-3.4, 0.0, -0.4);
    let (half, top, tiers) = (1.15, 6.6, 4);
    let corner = |k: u32, y: f32| {
        let (sx, sz) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k as usize % 4];
        centre + Vec3::new(sx * half, y, sz * half)
    };
    for k in 0..4 {
        steel.beam(corner(k, 0.3), corner(k, top), 0.14, 0.14);
        for tier in 0..tiers {
            let (y0, y1) = (
                0.4 + (top - 0.4) * tier as f32 / tiers as f32,
                0.4 + (top - 0.4) * (tier + 1) as f32 / tiers as f32,
            );
            steel.beam(corner(k, y1), corner(k + 1, y1), 0.09, 0.09);
            let (a, b) = if tier % 2 == 0 {
                (k, k + 1)
            } else {
                (k + 1, k)
            };
            steel.beam(corner(a, y0), corner(b, y1), 0.07, 0.07);
        }
    }
    steel.cuboid(
        centre + Vec3::Y * (top + 0.05),
        Vec3::new(half + 0.5, 0.05, half + 0.5),
        Quat::IDENTITY,
    );
}
