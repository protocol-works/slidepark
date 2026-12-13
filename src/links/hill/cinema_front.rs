//! The cinema's front: the foyer block with its stepped parapet, speed bands and portholes;
//! the tower stepping up in three stages between five teal fins; the recessed entrance with
//! its boarded doors, pay box and poster cases; the canopy with its letter boards and dead
//! neon; and the blade sign standing out over it all.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::meshkit::{Batch, hoop};
use super::buildings::Shared;
use super::cinema::{FOYER, FRONT, bx};
use super::{CINEMA, atlas};

/// Half the width of the foyer block and its height.
const HALF: f32 = 7.3;
const TOP: f32 = 10.4;
/// The face of the tower, the back of the entrance recess and the recess's half width and
/// height.
const FACE: f32 = FRONT + 0.35;
const RECESS: (f32, f32, f32) = (10.15, 2.6, 2.9);
/// The canopy: half its width, how far it reaches, its underside and its top.
const CANOPY: (f32, f32, f32, f32) = (4.6, 14.2, 3.15, 4.1);

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    CINEMA + Vec3::new(x, y, z)
}

/// The masonry: foyer block, tower, parapets and the stone trim on them.
fn masonry(walls: &mut Batch, accent: &mut Batch, shared: &mut Shared) {
    let (back, half, head) = RECESS;
    bx(walls, [-HALF, 0.0, FOYER], [HALF, TOP, back]);
    bx(walls, [-HALF, 0.0, back], [-half, TOP, FRONT]);
    bx(walls, [half, 0.0, back], [HALF, TOP, FRONT]);
    bx(walls, [-half, head, back], [half, TOP, FRONT]);
    bx(walls, [-3.0, 0.0, FRONT], [-half, head, FACE]);
    bx(walls, [half, 0.0, FRONT], [3.0, head, FACE]);
    // The tower's three stages, each with a coping.
    for (half_x, z0, y0, y1) in [
        (3.0, 8.2, head, 12.2),
        (2.0, 8.8, 12.2, 13.4),
        (1.0, 9.4, 13.4, 14.4),
    ] {
        bx(walls, [-half_x, y0, z0], [half_x, y1, FACE]);
        bx(
            &mut shared.stone,
            [-half_x - 0.08, y1, z0 - 0.08],
            [half_x + 0.08, y1 + 0.12, FACE + 0.08],
        );
    }
    bx(
        &mut shared.stone,
        [-HALF - 0.08, TOP, FOYER - 0.08],
        [HALF + 0.08, TOP + 0.12, FRONT + 0.08],
    );
    for side in [-1.0_f32, 1.0] {
        let span = |a: f32, b: f32| if side < 0.0 { (-b, -a) } else { (a, b) };
        // The parapet steps down from the tower to the corner.
        for (a, b, rise, depth) in [(3.0, 4.5, 0.9, 9.0), (4.5, 5.9, 0.45, 9.6)] {
            let (x0, x1) = span(a, b);
            bx(walls, [x0, TOP, depth], [x1, TOP + rise, FRONT]);
            bx(
                &mut shared.stone,
                [x0 - 0.06, TOP + rise, depth - 0.06],
                [x1 + 0.06, TOP + rise + 0.1, FRONT + 0.06],
            );
        }
        // Three speed bands round the shoulder and down the side.
        for y in [5.6_f32, 6.2, 6.8] {
            let (x0, x1) = span(3.0, HALF + 0.09);
            bx(accent, [x0, y, FRONT], [x1, y + 0.17, FRONT + 0.09]);
            let (x0, x1) = span(HALF, HALF + 0.09);
            bx(accent, [x0, y, FOYER], [x1, y + 0.17, FRONT + 0.09]);
        }
        // A reeded pilaster on the corner.
        let (x0, x1) = span(HALF - 0.3, HALF + 0.12);
        bx(walls, [x0, 0.0, FRONT - 0.7], [x1, TOP + 0.3, FRONT + 0.13]);
        bx(
            &mut shared.stone,
            [x0 - 0.05, TOP + 0.3, FRONT - 0.75],
            [x1 + 0.05, TOP + 0.5, FRONT + 0.18],
        );
        for reed in [0.0_f32, 0.12, 0.24] {
            let (x0, x1) = span(HALF - 0.21 + reed, HALF - 0.15 + reed);
            bx(accent, [x0, 1.0, FRONT + 0.13], [x1, TOP, FRONT + 0.17]);
        }
        // Plinth and a porthole with a stone ring.
        let (x0, x1) = span(half, HALF + 0.14);
        bx(&mut shared.stone, [x0, 0.0, FRONT], [x1, 0.9, FRONT + 0.1]);
        let (x0, x1) = span(HALF, HALF + 0.1);
        bx(&mut shared.stone, [x0, 0.0, FOYER], [x1, 0.9, FRONT]);
        let centre = at(side * 5.15, 8.55, FRONT + 0.03);
        atlas::panel(
            &mut shared.details,
            atlas::PORTHOLE,
            centre,
            Vec3::X * 0.78,
            Vec3::Y * 0.78,
        );
        hoop(
            &mut shared.stone,
            centre,
            Vec3::Z,
            Vec3::X,
            Vec3::Y,
            (0.74, 0.93),
            0.07,
            PI,
            20,
        );
        // A poster case on the front and one in the cheek of the entrance.
        let case = at(side * 4.5, 2.1, FRONT + 0.04);
        let picture = if side < 0.0 { 0 } else { 1 };
        atlas::panel(
            &mut shared.details,
            atlas::POSTERS[picture],
            case,
            Vec3::X * 0.55,
            Vec3::Y * 1.1,
        );
        for dx in [-0.62_f32, 0.62] {
            bx(
                &mut shared.stone,
                [side * 4.5 + dx - 0.07, 0.93, FRONT],
                [side * 4.5 + dx + 0.07, 3.27, FRONT + 0.12],
            );
        }
        bx(
            &mut shared.stone,
            [side * 4.5 - 0.69, 3.2, FRONT],
            [side * 4.5 + 0.69, 3.34, FRONT + 0.14],
        );
        if side < 0.0 {
            atlas::panel(
                &mut shared.details,
                atlas::POSTERS[2],
                at(-half + 0.02, 1.55, (back + FACE) * 0.5),
                Vec3::Z * -0.42,
                Vec3::Y * 0.84,
            );
        }
        shared.weather.wall(
            at(side * 3.0, 0.9, FRONT + 0.01),
            at(side * HALF, 0.9, FRONT + 0.01),
            TOP - 0.9,
            Vec3::Z,
        );
        shared.weather.wall(
            at(side * (HALF + 0.01), 0.9, FRONT),
            at(side * (HALF + 0.01), 0.9, FOYER),
            TOP - 0.9,
            Vec3::X * side,
        );
        atlas::panel(
            &mut shared.details,
            atlas::MOSS,
            at(side * 5.2, TOP - 0.85, FRONT + 0.035),
            Vec3::X * 1.5,
            Vec3::Y * 0.8,
        );
    }
}

/// Fins up the tower with the tall windows between them, and the flagpole.
fn tower(accent: &mut Batch, shared: &mut Shared) {
    for (x, top) in [
        (-2.4_f32, 12.7_f32),
        (-1.2, 13.9),
        (0.0, 15.3),
        (1.2, 13.9),
        (2.4, 12.7),
    ] {
        bx(
            accent,
            [x - 0.17, CANOPY.3 + 0.1, FACE],
            [x + 0.17, top, FACE + 0.44],
        );
        // Each fin ends in a small step back.
        bx(
            accent,
            [x - 0.17, top, FACE],
            [x + 0.17, top + 0.3, FACE + 0.2],
        );
    }
    for x in [-1.8_f32, -0.6, 0.6, 1.8] {
        for y in [6.2_f32, 9.7] {
            atlas::panel(
                &mut shared.details,
                atlas::SLOT,
                at(x, y, FACE + 0.02),
                Vec3::X * 0.38,
                Vec3::Y * 1.75,
            );
        }
    }
    shared.steel.rod(
        at(0.0, 14.4, FACE - 0.3),
        at(0.0, 19.6, FACE - 0.3),
        0.04,
        6,
    );
    shared.steel.cone(
        at(0.0, 19.6, FACE - 0.3),
        at(0.0, 19.9, FACE - 0.3),
        0.09,
        0.0,
        6,
    );
}

/// The entrance: boarded doors at the back of the recess, the pay box and a step.
fn entrance(accent: &mut Batch, shared: &mut Shared) {
    let (back, half, _) = RECESS;
    for x in [-1.5_f32, 1.5] {
        atlas::panel(
            &mut shared.details,
            atlas::CINEMA_DOORS,
            at(x, 1.38, back + 0.02),
            Vec3::X * 1.05,
            Vec3::Y * 1.32,
        );
    }
    bx(
        &mut shared.stone,
        [-half, 2.7, back],
        [half, 2.9, back + 0.1],
    );
    bx(accent, [-0.5, 0.0, back + 0.3], [0.5, 2.25, back + 1.0]);
    bx(
        &mut shared.stone,
        [-0.58, 2.25, back + 0.22],
        [0.58, 2.37, back + 1.08],
    );
    atlas::panel(
        &mut shared.details,
        atlas::KIOSK,
        at(0.0, 1.45, back + 1.01),
        Vec3::X * 0.45,
        Vec3::Y * 0.6,
    );
    bx(
        &mut shared.stone,
        [-3.5, 0.0, back],
        [3.5, 0.16, FACE + 1.0],
    );
    bx(
        &mut shared.stone,
        [-3.9, 0.0, FACE + 0.6],
        [3.9, 0.07, FACE + 1.5],
    );
}

/// The canopy: a steel box with letter boards round it, bulbs under it and neon along it.
fn canopy(accent: &mut Batch, shared: &mut Shared) {
    let (half, reach, low, high) = CANOPY;
    bx(
        &mut shared.steel,
        [-half + 0.06, low + 0.08, FACE],
        [half - 0.06, high - 0.08, reach - 0.06],
    );
    for (y0, y1) in [(low, low + 0.1), (high - 0.1, high + 0.06)] {
        bx(
            accent,
            [-half - 0.05, y0, FACE],
            [half + 0.05, y1, reach + 0.05],
        );
    }
    let mid = (low + high) * 0.5;
    let board = (high - low) * 0.5 - 0.1;
    for x in [-half * 0.5, half * 0.5] {
        atlas::panel(
            &mut shared.details,
            atlas::MARQUEE,
            at(x, mid, reach + 0.01),
            Vec3::X * (half * 0.5),
            Vec3::Y * board,
        );
        atlas::quad(
            &mut shared.details,
            atlas::SOFFIT,
            [
                at(x - half * 0.5, low - 0.01, FACE),
                at(x + half * 0.5, low - 0.01, FACE),
                at(x + half * 0.5, low - 0.01, reach),
                at(x - half * 0.5, low - 0.01, reach),
            ],
            Vec3::NEG_Y,
        );
    }
    let depth = (reach - FACE) * 0.5;
    for side in [-1.0_f32, 1.0] {
        atlas::panel(
            &mut shared.details,
            atlas::MARQUEE,
            at(side * (half + 0.01), mid, FACE + depth),
            Vec3::Z * (-side * depth),
            Vec3::Y * board,
        );
        // Tie rods back to the tower.
        shared.steel.beam(
            at(side * 3.6, high, reach - 0.5),
            at(side * 3.6, 7.6, FACE + 0.05),
            0.05,
            0.05,
        );
        // Neon along the top of the cheeks.
        for y in [high + 0.2, high + 0.34] {
            atlas::bar(
                &mut shared.details,
                atlas::NEON,
                at(side * (half + 0.02), y, FACE + 0.1),
                at(side * (half + 0.02), y, reach),
                0.045,
            );
        }
    }
    // Two tubes along the front; the upper one is broken and one end hangs.
    atlas::bar(
        &mut shared.details,
        atlas::NEON,
        at(-half, high + 0.2, reach + 0.02),
        at(half, high + 0.2, reach + 0.02),
        0.045,
    );
    atlas::bar(
        &mut shared.details,
        atlas::NEON,
        at(-half, high + 0.34, reach + 0.02),
        at(0.8, high + 0.34, reach + 0.02),
        0.045,
    );
    atlas::bar(
        &mut shared.details,
        atlas::NEON,
        at(1.5, high + 0.34, reach + 0.02),
        at(2.5, low + 0.2, reach + 0.12),
        0.045,
    );
    atlas::bar(
        &mut shared.details,
        atlas::NEON,
        at(3.1, high + 0.34, reach + 0.02),
        at(half, high + 0.34, reach + 0.02),
        0.045,
    );
}

/// The blade sign: a steel fin on the middle of the tower, lettered down both faces.
fn blade(accent: &mut Batch, shared: &mut Shared) {
    let (z0, z1, y0, y1) = (FACE + 0.44, FACE + 1.9, 5.3, 11.1);
    bx(&mut shared.steel, [-0.12, y0, z0], [0.12, y1, z1]);
    bx(accent, [-0.14, y1, z0], [0.14, y1 + 0.4, z1 - 0.35]);
    bx(accent, [-0.14, y1 + 0.4, z0], [0.14, y1 + 0.75, z1 - 0.75]);
    bx(accent, [-0.14, y0 - 0.3, z0], [0.14, y0, z1 - 0.4]);
    let (mid_z, mid_y) = ((z0 + z1) * 0.5, (y0 + y1) * 0.5);
    for side in [-1.0_f32, 1.0] {
        atlas::panel(
            &mut shared.details,
            atlas::SIGN,
            at(side * 0.13, mid_y, mid_z),
            Vec3::Z * (-side * (z1 - z0) * 0.5),
            Vec3::Y * ((y1 - y0) * 0.5),
        );
        // Neon up both edges of each face; on one the outer tube has dropped.
        let x = side * 0.17;
        atlas::bar(
            &mut shared.details,
            atlas::NEON,
            at(x, y0 + 0.1, z0 + 0.08),
            at(x, y1 - 0.1, z0 + 0.08),
            0.04,
        );
        if side < 0.0 {
            atlas::bar(
                &mut shared.details,
                atlas::NEON,
                at(x, y0 + 0.1, z1 - 0.08),
                at(x, y1 - 0.1, z1 - 0.08),
                0.04,
            );
        } else {
            atlas::bar(
                &mut shared.details,
                atlas::NEON,
                at(x, y0 + 2.6, z1 - 0.08),
                at(x, y1 - 0.1, z1 - 0.08),
                0.04,
            );
            atlas::bar(
                &mut shared.details,
                atlas::NEON,
                at(x, y0 + 2.5, z1 - 0.08),
                at(x + 0.5, y0 + 0.3, z1 + 0.25),
                0.04,
            );
        }
    }
    // Stays from the outer edge back to the shoulders of the tower.
    for side in [-1.0_f32, 1.0] {
        shared.steel.beam(
            at(0.0, y1 - 0.4, z1 - 0.1),
            at(side * 2.4, y1 + 0.6, FACE + 0.3),
            0.03,
            0.03,
        );
    }
}

/// Adds the front of the cinema.
pub(super) fn add(walls: &mut Batch, accent: &mut Batch, shared: &mut Shared) {
    masonry(walls, accent, shared);
    tower(accent, shared);
    entrance(accent, shared);
    canopy(accent, shared);
    blade(accent, shared);
    let top = at(HALF + 0.14, TOP - 0.2, 0.0);
    shared.hang_ivy(top + Vec3::Z * FOYER, top + Vec3::Z * FRONT, Vec3::X, 330);
    let top = at(0.0, TOP + 0.3, FRONT + 0.16);
    shared.hang_ivy(top + Vec3::X * 3.4, top + Vec3::X * HALF, Vec3::Z, 340);
}
