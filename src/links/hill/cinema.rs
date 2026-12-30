//! The cinema from outside: a rendered brick auditorium between a low stage house and a tall
//! foyer block whose stepped, finned tower carries the blade sign over the canopy (the front
//! is in `cinema_front.rs`). The render is stained and has let go of its brick in patches,
//! part of the flat roof has fallen in, and both slides pass through the side walls in holes
//! knocked out of the brickwork.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::buildings::Shared;
use super::{CINEMA, atlas, cinema_front, collar};
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the auditorium; its back wall, the wall between it and the foyer block,
/// and the front of that block (all along `Z` from the middle of the site).
pub(super) const HALF_X: f32 = 7.0;
pub(super) const BACK: f32 = -11.0;
pub(super) const FOYER: f32 = 7.0;
pub(super) const FRONT: f32 = 11.0;
/// Height of the auditorium roof and of the stage house behind it.
pub(super) const ROOF: f32 = 9.0;
const STAGE: (f32, f32) = (-6.5, 10.6);
/// Where the roof fell in, as `(x, z)`: the hole the sun comes through inside.
const HOLE: (f32, f32) = (-2.8, -0.6);
/// Pilasters down each side wall: bays are left clear for the two slides.
const PILASTERS: [f32; 5] = [-9.6, -6.2, -3.0, 0.2, 6.2];

/// A box between two corners given in site coordinates.
pub(super) fn bx(batch: &mut Batch, min: [f32; 3], max: [f32; 3]) {
    let (min, max) = (Vec3::from(min), Vec3::from(max));
    batch.cuboid(
        CINEMA + (min + max) * 0.5,
        (max - min) * 0.5,
        Quat::IDENTITY,
    );
}

/// The auditorium and stage house: walls, pilasters, parapets and the trim on them.
fn shell(walls: &mut Batch, shared: &mut Shared) {
    let t = 0.4;
    for side in [-1.0_f32, 1.0] {
        let (x0, x1) = if side < 0.0 {
            (-HALF_X, -HALF_X + t)
        } else {
            (HALF_X - t, HALF_X)
        };
        bx(walls, [x0, 0.0, BACK], [x1, ROOF + 0.6, FOYER]);
        bx(walls, [x0, ROOF, BACK], [x1, STAGE.1 + 0.5, STAGE.0]);
        let face = side * HALF_X;
        let proud = |d: f32| {
            if side < 0.0 {
                (face - d, face)
            } else {
                (face, face + d)
            }
        };
        for z in PILASTERS {
            let top = if z < STAGE.0 {
                STAGE.1 + 0.5
            } else {
                ROOF + 0.6
            };
            let (a, b) = proud(0.28);
            bx(walls, [a, 0.0, z - 0.45], [b, top + 0.3, z + 0.45]);
            // A stepped cap, and three reeds up the face.
            let (a, b) = proud(0.36);
            bx(
                &mut shared.stone,
                [a, top + 0.3, z - 0.53],
                [b, top + 0.5, z + 0.53],
            );
            bx(
                &mut shared.stone,
                [a, top - 0.9, z - 0.5],
                [b, top - 0.72, z + 0.5],
            );
            for reed in [-0.22_f32, 0.0, 0.22] {
                let (a, b) = proud(0.33);
                bx(
                    walls,
                    [a.min(b), 1.2, z + reed - 0.06],
                    [a.max(b), top - 1.0, z + reed + 0.06],
                );
            }
        }
        // Plinth, a band at door-head height, the cornice and the coping of the parapet.
        let (a, b) = proud(0.1);
        bx(&mut shared.stone, [a, 0.0, BACK - 0.1], [b, 0.8, FOYER]);
        let (a, b) = proud(0.07);
        bx(&mut shared.stone, [a, 2.95, BACK], [b, 3.13, FOYER]);
        let (a, b) = proud(0.16);
        bx(
            &mut shared.stone,
            [a, ROOF - 0.95, STAGE.0],
            [b, ROOF - 0.65, FOYER],
        );
        bx(
            &mut shared.stone,
            [a, STAGE.1 - 0.6, BACK - 0.16],
            [b, STAGE.1 - 0.3, STAGE.0],
        );
        let (x0, x1) = if side < 0.0 {
            (-HALF_X - 0.08, -HALF_X + t + 0.08)
        } else {
            (HALF_X - t - 0.08, HALF_X + 0.08)
        };
        bx(
            &mut shared.stone,
            [x0, ROOF + 0.6, STAGE.0],
            [x1, ROOF + 0.72, FOYER],
        );
        bx(
            &mut shared.stone,
            [x0, STAGE.1 + 0.5, BACK - 0.08],
            [x1, STAGE.1 + 0.62, STAGE.0 + 0.08],
        );
        // Two emergency exits a side: a stone surround, a step, and the door shut for good.
        for z in [-7.9_f32, -1.4] {
            let (a, b) = proud(0.14);
            for dz in [-0.72_f32, 0.72] {
                bx(
                    &mut shared.stone,
                    [a, 0.8, z + dz - 0.12],
                    [b, 2.95, z + dz + 0.12],
                );
            }
            let (a, b) = proud(0.5);
            bx(&mut shared.stone, [a, 0.0, z - 0.9], [b, 0.62, z + 0.9]);
            atlas::panel(
                &mut shared.details,
                atlas::EXIT_DOOR,
                CINEMA + Vec3::new(face + side * 0.03, 1.78, z),
                Vec3::Z * (-side * 0.6),
                Vec3::Y * 1.16,
            );
        }
        // Downpipes with hopper heads; one has come away from the wall.
        for (i, z) in [-4.6_f32, 3.4 - side * 1.6].into_iter().enumerate() {
            let x = face + side * 0.16;
            let lean = if i == 0 && side > 0.0 { 0.5 } else { 0.0 };
            shared.steel.rod(
                CINEMA + Vec3::new(x, 0.3, z),
                CINEMA + Vec3::new(x + side * lean, ROOF - 0.4, z + lean),
                0.06,
                6,
            );
            bx(
                &mut shared.steel,
                [x - 0.14, ROOF - 0.45, z - 0.16],
                [x + 0.14, ROOF - 0.1, z + 0.16],
            );
        }
        let foot = CINEMA + Vec3::new(face + side * 0.02, 0.8, 0.0);
        shared.weather.wall(
            foot + Vec3::Z * (side * FOYER),
            foot + Vec3::Z * (side * BACK),
            ROOF - 0.8,
            Vec3::X * side,
        );
    }
    // The back wall of the stage house, its dock door and the ladder to the roof.
    bx(
        walls,
        [-HALF_X, 0.0, BACK],
        [HALF_X, STAGE.1 + 0.5, BACK + t],
    );
    bx(
        walls,
        [-HALF_X, ROOF, STAGE.0 - t],
        [HALF_X, STAGE.1 + 0.5, STAGE.0],
    );
    bx(
        &mut shared.stone,
        [-HALF_X - 0.1, 0.0, BACK - 0.1],
        [HALF_X + 0.1, 0.8, BACK],
    );
    bx(
        &mut shared.stone,
        [-HALF_X - 0.08, STAGE.1 + 0.5, BACK - 0.08],
        [HALF_X + 0.08, STAGE.1 + 0.62, BACK + t + 0.08],
    );
    bx(
        &mut shared.stone,
        [-HALF_X, STAGE.1 + 0.5, STAGE.0 - t - 0.08],
        [HALF_X, STAGE.1 + 0.62, STAGE.0 + 0.08],
    );
    atlas::panel(
        &mut shared.details,
        atlas::CINEMA_DOORS,
        CINEMA + Vec3::new(2.4, 2.2, BACK - 0.03),
        Vec3::X * -1.3,
        Vec3::Y * 1.4,
    );
    for dx in [-1.5_f32, 1.5] {
        bx(
            &mut shared.stone,
            [2.4 + dx - 0.14, 0.8, BACK - 0.14],
            [2.4 + dx + 0.14, 3.75, BACK],
        );
    }
    bx(&mut shared.stone, [0.7, 3.6, BACK - 0.16], [4.1, 3.9, BACK]);
    let rung = |y: f32| CINEMA + Vec3::new(-4.2, y, BACK - 0.22);
    for dx in [-0.25_f32, 0.25] {
        shared.steel.beam(
            rung(1.6) + Vec3::X * dx,
            rung(STAGE.1 + 1.4) + Vec3::X * dx,
            0.05,
            0.05,
        );
    }
    let mut y = 1.8;
    while y < STAGE.1 + 0.6 {
        shared.steel.beam(
            rung(y) - Vec3::X * 0.25,
            rung(y) + Vec3::X * 0.25,
            0.035,
            0.035,
        );
        y += 0.32;
    }
    shared.weather.wall(
        CINEMA + Vec3::new(HALF_X, 0.8, BACK - 0.02),
        CINEMA + Vec3::new(-HALF_X, 0.8, BACK - 0.02),
        STAGE.1 - 0.8,
        Vec3::NEG_Z,
    );
}

/// How far the hole in the roof reaches from its centre in the direction of `(dx, dz)`.
fn hole_reach(dx: f32, dz: f32) -> f32 {
    let a = dz.atan2(dx);
    2.3 + 0.5 * (a * 3.0 + 0.7).sin() + 0.35 * (a * 5.0 + 2.1).sin()
}

/// The roofs: the auditorium's with its hole, the stage house's, and what stands on them.
fn roofs(felt: &mut Batch, shared: &mut Shared) {
    let c = CINEMA;
    let deck = |x: f32, z: f32, sag: f32| c + Vec3::new(x, ROOF + 0.02 - sag, z);
    let (x0, z0) = (-HALF_X + 0.4, STAGE.0);
    let (nx, nz) = (18_u32, 18_u32);
    let (sx, sz) = (
        (2.0 * HALF_X - 0.8) / nx as f32,
        (FOYER - STAGE.0) / nz as f32,
    );
    for i in 0..nx {
        for k in 0..nz {
            let (xa, za) = (x0 + sx * i as f32, z0 + sz * k as f32);
            let (xm, zm) = (xa + sx * 0.5 - HOLE.0, za + sz * 0.5 - HOLE.1);
            let d = (xm * xm + zm * zm).sqrt();
            let reach = hole_reach(xm, zm);
            if d < reach {
                continue;
            }
            // The deck sags towards the edge of the hole.
            let sag = |x: f32, z: f32| {
                let d = ((x - HOLE.0).powi(2) + (z - HOLE.1).powi(2)).sqrt();
                0.55 * (1.0 - ((d - hole_reach(x - HOLE.0, z - HOLE.1)) / 1.6).clamp(0.0, 1.0))
                    .powi(2)
            };
            let (xb, zb) = (xa + sx, za + sz);
            felt.quad(
                [
                    deck(xa, zb, sag(xa, zb)),
                    deck(xb, zb, sag(xb, zb)),
                    deck(xb, za, sag(xb, za)),
                    deck(xa, za, sag(xa, za)),
                ],
                [[xa, zb], [xb, zb], [xb, za], [xa, za]],
                Vec3::Y,
            );
        }
    }
    // The void under the hole, and the joists left across it.
    let pit = |x: f32, z: f32, y: f32| c + Vec3::new(HOLE.0 + x, y, HOLE.1 + z);
    let (r, deep) = (3.3, ROOF - 3.2);
    atlas::quad(
        &mut shared.details,
        atlas::DARK,
        [
            pit(-r, r, deep),
            pit(r, r, deep),
            pit(r, -r, deep),
            pit(-r, -r, deep),
        ],
        Vec3::Y,
    );
    for (a, b, n) in [
        ((-r, -r), (r, -r), Vec3::Z),
        ((r, -r), (r, r), Vec3::NEG_X),
        ((r, r), (-r, r), Vec3::NEG_Z),
        ((-r, r), (-r, -r), Vec3::X),
    ] {
        atlas::quad(
            &mut shared.details,
            atlas::DARK,
            [
                pit(a.0, a.1, deep),
                pit(b.0, b.1, deep),
                pit(b.0, b.1, ROOF - 0.5),
                pit(a.0, a.1, ROOF - 0.5),
            ],
            n,
        );
    }
    for (i, z) in [-2.0_f32, -0.8, 0.5, 1.8].into_iter().enumerate() {
        let broken = i == 1;
        let (from, to) = if broken { (-3.2, 0.3) } else { (-3.2, 3.2) };
        let droop = if broken { 0.9 } else { 0.0 };
        shared.steel.beam(
            pit(from, z, ROOF - 0.35),
            pit(to, z, ROOF - 0.35 - droop),
            0.22,
            0.1,
        );
    }
    // The stage house roof, a tank on a frame, ventilators and the lantern over the foyer.
    bx(
        felt,
        [-HALF_X + 0.3, STAGE.1 - 0.1, BACK + 0.3],
        [HALF_X - 0.3, STAGE.1, STAGE.0 - 0.3],
    );
    let tank = c + Vec3::new(3.4, STAGE.1, -8.8);
    for (dx, dz) in [(-0.8, -0.8), (0.8, -0.8), (0.8, 0.8), (-0.8, 0.8)] {
        shared.steel.beam(
            tank + Vec3::new(dx, 0.0, dz),
            tank + Vec3::new(dx, 1.1, dz),
            0.1,
            0.1,
        );
    }
    shared
        .steel
        .rod(tank + Vec3::Y * 1.1, tank + Vec3::Y * 2.7, 1.15, 14);
    // Its lid is a shallow dished cap.
    shared.steel.append(
        &super::shapes::dome(2.3, 1.05, std::f32::consts::FRAC_PI_2),
        Mat4::from_translation(tank + Vec3::Y * (2.7 - 2.3 * 1.05_f32.sin())),
    );
    for (x, z) in [(3.6, 3.8), (-4.6, 4.6), (2.2, -3.4)] {
        let at = c + Vec3::new(x, ROOF, z);
        shared.steel.rod(at, at + Vec3::Y * 0.9, 0.3, 8);
        shared
            .steel
            .cone(at + Vec3::Y * 0.95, at + Vec3::Y * 1.3, 0.5, 0.05, 8);
    }
    bx(&mut shared.stone, [-1.2, ROOF, 4.6], [1.6, ROOF + 0.9, 6.4]);
}

/// Render that has fallen off its brick, moss under the ledges, and ivy.
fn decay(shared: &mut Shared) {
    for side in [-1.0_f32, 1.0] {
        let face = CINEMA.x + side * (HALF_X + 0.03);
        for i in 0..7 {
            let seed = i + if side > 0.0 { 20 } else { 0 };
            let z = BACK + 1.4 + (FOYER - BACK - 2.8) * (i as f32 + 0.8 * hash1(seed, 31)) / 7.0;
            // Clear of the pilasters, which stand proud of the patches.
            let nearest = PILASTERS
                .iter()
                .map(|p| (p - z).abs())
                .fold(f32::MAX, f32::min);
            let size = (0.8 + 1.1 * hash1(seed, 32)).min(nearest - 0.5);
            if size < 0.6 {
                continue;
            }
            let low = hash1(seed, 33) < 0.6;
            let y = if low {
                0.8 + size * 0.8
            } else {
                4.0 + 3.4 * hash1(seed, 34)
            };
            atlas::panel(
                &mut shared.details,
                atlas::PEEL[(seed % 2) as usize],
                Vec3::new(face, CINEMA.y + y, CINEMA.z + z),
                Vec3::Z * (-side * size * 1.25),
                Vec3::Y * size,
            );
        }
        for (z, w) in [(-4.6_f32, 1.4_f32), (4.0, 1.6)] {
            atlas::panel(
                &mut shared.details,
                atlas::MOSS,
                Vec3::new(
                    CINEMA.x + side * (HALF_X + 0.035),
                    CINEMA.y + ROOF - 1.75,
                    CINEMA.z + z,
                ),
                Vec3::Z * (-side * w),
                Vec3::Y * 0.8,
            );
        }
    }
    let top = CINEMA + Vec3::new(-HALF_X - 0.36, ROOF + 0.3, 0.0);
    shared.hang_ivy(top + Vec3::Z * BACK, top - Vec3::Z * 3.6, Vec3::NEG_X, 300);
    let top = CINEMA + Vec3::new(HALF_X + 0.36, ROOF - 1.2, 0.0);
    shared.hang_ivy(
        top + Vec3::Z * (BACK + 1.0),
        top - Vec3::Z * 4.0,
        Vec3::X,
        310,
    );
    let top = CINEMA + Vec3::new(0.0, STAGE.1 + 0.2, BACK - 0.1);
    shared.hang_ivy(top + Vec3::X * 6.5, top - Vec3::X * 2.0, Vec3::NEG_Z, 320);
}

/// Adds the cinema.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    shared: &mut Shared,
) -> BuildResult<()> {
    // Faded: the warm apricot-rose plaster has weathered, and the teal faience of the fins has dulled.
    let mut stucco = ctx.material(scene, "stucco", 4.0)?;
    stucco.color = [0.94, 0.89, 0.83];
    let teal = ctx
        .material(scene, "tram_paint", 1.6)?
        .with_color_hex(0x63988b);

    let mut walls = Batch::new();
    let mut accent = Batch::new();
    shell(&mut walls, shared);
    let mut felt = Batch::new();
    roofs(&mut felt, shared);
    cinema_front::add(&mut walls, &mut accent, shared);
    decay(shared);
    add_batch(scene, walls, stucco, "cinema-walls", true);
    add_batch(scene, accent, teal, "cinema-accent", false);
    // Bitumen felt, patched and blistered.
    let mut bitumen = ctx.material(scene, "concrete", 3.0)?;
    bitumen.color = [0.3, 0.29, 0.28];
    add_batch(scene, felt, bitumen, "cinema-roof", false);

    // The slides: in through the west wall, out through the east, each in a ragged hole with
    // the brick showing round a steel collar.
    let inside = |p: Vec3| (p.x - CINEMA.x).abs() < HALF_X;
    for (index, leaving) in [(1, false), (2, true)] {
        let Some(c) = collar::crossing(index, leaving, inside) else {
            continue;
        };
        let normal = Vec3::X * (c.at.x - CINEMA.x).signum();
        atlas::panel(
            &mut shared.details,
            atlas::RING,
            c.at + normal * 0.045,
            Vec3::Y.cross(normal) * 2.3,
            Vec3::Y * 2.3,
        );
        collar::stone_arch(&mut shared.stone, &c, normal);
        collar::flashing(&mut shared.steel, &c, normal, 0.28);
        collar::flange(&mut shared.steel, &c, 0.2, 0.2);
    }
    Ok(())
}
