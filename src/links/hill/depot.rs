//! The tram depot: a tall red-brick car shed with round-headed windows between buttressed
//! piers, a corbelled eaves course, glazed lights and two raised lanterns in a rusted roof and
//! three arched doorways under a lettered gable, with a lower workshop wing at its west end
//! where the last slide comes in through the roof. It is built hollow, with real openings,
//! because the tram ride starts inside it: the low sun comes in through the south windows and
//! the car rolls out through the middle doorway. The roof is in `depot_roof.rs`; what stands
//! inside and in the yard in `depot_yard.rs`.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hoop, tint};
use super::buildings::Shared;
use super::glass::{OldGlass, add_glass, old_glass};
use super::shapes::{Opening, arched_opening, indoors};
use super::{DEPOT, Hour, atlas, depot_roof, depot_yard};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the building (along Z); it runs along X.
pub(super) const HALF_Z: f32 = 7.0;
pub(super) const THICK: f32 = 0.55;

/// One of the building's two parts: its ends along X, and the heights of eaves and ridge.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shed {
    pub x0: f32,
    pub x1: f32,
    pub eaves: f32,
    pub ridge: f32,
}

/// The car shed, and the workshop wing behind the wall across its west end.
pub(super) const MAIN: Shed = Shed {
    x0: -9.0,
    x1: 20.0,
    eaves: 8.0,
    ridge: 11.2,
};
pub(super) const ANNEX: Shed = Shed {
    x0: -20.0,
    x1: -9.0,
    eaves: 6.2,
    ridge: 9.6,
};

/// Geometry by material.
#[derive(Default)]
pub(super) struct Parts {
    pub inside: Batch,
    pub roof: Batch,
    pub under: Batch,
    pub iron: Batch,
    pub doors: Batch,
    pub wood: Batch,
    pub glass: Batch,
    pub floor: Batch,
}

/// The long walls of one part: windowed bays between piers, plinth, corbels and gutters.
fn long_walls(p: &mut Parts, shared: &mut Shared, shed: Shed, bays: u32, window: Opening) {
    let bay = (shed.x1 - shed.x0) / bays as f32;
    let top = window.spring + window.half;
    for side in [-1.0_f32, 1.0] {
        let normal = Vec3::Z * side;
        for i in 0..bays {
            let at = DEPOT + Vec3::new(shed.x0 + bay * (i as f32 + 0.5), 0.0, side * HALF_Z);
            arched_opening(
                &mut shared.brick,
                &mut p.inside,
                at,
                Vec3::X,
                normal,
                (bay, shed.eaves),
                window,
                THICK,
            );
            // Stone sill, imposts and keystone.
            shared.stone.cuboid(
                at + Vec3::Y * (window.sill - 0.07) + normal * 0.08,
                Vec3::new(window.half + 0.2, 0.08, 0.18),
                Quat::IDENTITY,
            );
            for dx in [-1.0_f32, 1.0] {
                shared.stone.cuboid(
                    at + Vec3::new(dx * (window.half + 0.2), window.spring, 0.0) + normal * 0.03,
                    Vec3::new(0.22, 0.1, 0.06),
                    Quat::IDENTITY,
                );
            }
            shared.stone.cuboid(
                at + Vec3::Y * (top + 0.2) + normal * 0.03,
                Vec3::new(0.16, 0.26, 0.07),
                Quat::IDENTITY,
            );
            // Iron glazing bars, and the glass behind them.
            let pane = at - normal * (THICK * 0.45);
            for x in [-0.6_f32, 0.0, 0.6] {
                let rise = window.spring + (window.half * window.half - x * x).sqrt();
                p.iron.beam(
                    pane + Vec3::new(x, window.sill, 0.0),
                    pane + Vec3::new(x, rise, 0.0),
                    0.05,
                    0.05,
                );
            }
            let mut y = window.sill + 0.62;
            while y < top - 0.2 {
                let reach = if y > window.spring {
                    (window.half * window.half - (y - window.spring).powi(2)).sqrt()
                } else {
                    window.half
                };
                p.iron.beam(
                    pane + Vec3::new(-reach, y, 0.0),
                    pane + Vec3::new(reach, y, 0.0),
                    0.05,
                    0.05,
                );
                y += 0.62;
            }
            let (lo, hi) = (
                pane + Vec3::new(-window.half - 0.1, window.sill - 0.1, 0.0),
                pane + Vec3::new(window.half + 0.1, top + 0.1, 0.0),
            );
            // Each window shows its own part of the glazing picture.
            let (u, v) = (at.x * 1.37 + side * 3.0, side * 2.0);
            p.glass.quad(
                [
                    lo,
                    Vec3::new(hi.x, lo.y, lo.z),
                    hi,
                    Vec3::new(lo.x, hi.y, lo.z),
                ],
                [
                    [u, v + hi.y - lo.y],
                    [u + hi.x - lo.x, v + hi.y - lo.y],
                    [u + hi.x - lo.x, v],
                    [u, v],
                ],
                normal,
            );
        }
        // Piers with two weathered offsets, and a downpipe down every other one.
        for i in 0..=bays {
            let x = shed.x0 + bay * i as f32;
            // Where the two parts meet, the taller one's pier serves both.
            if i == bays && shed.x1 == MAIN.x0 {
                continue;
            }
            let foot = DEPOT + Vec3::new(x, 0.0, side * HALF_Z);
            let height = shed.eaves - 1.1;
            shared.brick.cuboid(
                foot + Vec3::Y * (height * 0.5) + normal * 0.16,
                Vec3::new(0.5, height * 0.5, 0.17),
                Quat::IDENTITY,
            );
            shared.brick.cuboid(
                foot + Vec3::Y * (height * 0.3) + normal * 0.36,
                Vec3::new(0.5, height * 0.3, 0.12),
                Quat::IDENTITY,
            );
            for (y, out) in [(height, 0.16), (height * 0.6, 0.36)] {
                shared.stone.cuboid(
                    foot + Vec3::Y * (y + 0.06) + normal * out,
                    Vec3::new(0.55, 0.08, 0.2),
                    Quat::IDENTITY,
                );
            }
            if i % 2 == 1 {
                let pipe = foot + normal * 0.62 + Vec3::X * 0.7;
                shared.steel.rod(
                    pipe + Vec3::Y * 0.2,
                    pipe + Vec3::Y * (shed.eaves - 0.3),
                    0.06,
                    6,
                );
                shared.steel.cuboid(
                    pipe + Vec3::Y * (shed.eaves - 0.45),
                    Vec3::new(0.13, 0.16, 0.13),
                    Quat::IDENTITY,
                );
            }
        }
        // Plinth with a stone band, two corbelled courses with dentils between, the gutter.
        let mid = DEPOT + Vec3::new((shed.x0 + shed.x1) * 0.5, 0.0, side * HALF_Z);
        let half = (shed.x1 - shed.x0) * 0.5;
        shared.brick.cuboid(
            mid + Vec3::Y * 0.45 + normal * 0.07,
            Vec3::new(half + 0.1, 0.45, 0.09),
            Quat::IDENTITY,
        );
        shared.stone.cuboid(
            mid + Vec3::Y * 0.95 + normal * 0.08,
            Vec3::new(half + 0.1, 0.06, 0.11),
            Quat::IDENTITY,
        );
        for (y, out) in [(shed.eaves - 0.14, 0.2), (shed.eaves - 0.62, 0.08)] {
            shared.brick.cuboid(
                mid + Vec3::Y * y + normal * (out * 0.5),
                Vec3::new(half + 0.1, 0.13, out * 0.5 + 0.02),
                Quat::IDENTITY,
            );
        }
        let mut x = shed.x0 + 0.3;
        while x < shed.x1 {
            shared.brick.cuboid(
                DEPOT + Vec3::new(x, shed.eaves - 0.38, side * (HALF_Z + 0.07)),
                Vec3::new(0.11, 0.12, 0.09),
                Quat::IDENTITY,
            );
            x += 0.56;
        }
        shared.steel.cuboid(
            mid + Vec3::Y * (shed.eaves - 0.2) + normal * 0.66,
            Vec3::new(half + 0.5, 0.09, 0.1),
            Quat::IDENTITY,
        );
        let foot = DEPOT + Vec3::new(0.0, 0.0, side * (HALF_Z + 0.03));
        shared.weather.wall(
            foot + Vec3::X * (if side > 0.0 { shed.x0 } else { shed.x1 }),
            foot + Vec3::X * (if side > 0.0 { shed.x1 } else { shed.x0 }),
            shed.eaves - 0.7,
            normal,
        );
    }
}

/// The triangle of a gable at `x` facing `side` along X, with its coping and kneelers.
fn gable_top(p: &mut Parts, shared: &mut Shared, x: f32, side: f32, shed: Shed, lined: bool) {
    let at = DEPOT + Vec3::X * x;
    let rise = shed.ridge - shed.eaves;
    for (offset, n, far) in [(0.0, side, false), (-THICK * side, -side, true)] {
        if far && !lined {
            continue;
        }
        let batch = if far {
            &mut p.inside
        } else {
            &mut shared.brick
        };
        for z_side in [-1.0_f32, 1.0] {
            let q = |z: f32, y: f32| at + Vec3::new(offset, shed.eaves + y, z_side * z);
            batch.quad(
                [q(0.0, 0.0), q(HALF_Z, 0.0), q(0.0, rise), q(0.0, rise)],
                [[HALF_Z, rise], [0.0, rise], [HALF_Z, 0.0], [HALF_Z, 0.0]],
                Vec3::X * n,
            );
        }
    }
    for z_side in [-1.0_f32, 1.0] {
        let (a, b) = (
            at + Vec3::new(
                -side * THICK * 0.5,
                shed.eaves + 0.1,
                z_side * (HALF_Z + 0.3),
            ),
            at + Vec3::new(-side * THICK * 0.5, shed.ridge + 0.38, 0.0),
        );
        shared.stone.beam(a, b, THICK + 0.24, 0.24);
        shared.stone.cuboid(
            at + Vec3::new(
                -side * THICK * 0.5,
                shed.eaves + 0.05,
                z_side * (HALF_Z + 0.25),
            ),
            Vec3::new(THICK * 0.5 + 0.2, 0.28, 0.4),
            Quat::IDENTITY,
        );
    }
    shared.stone.cuboid(
        at + Vec3::new(-side * THICK * 0.5, shed.ridge + 0.55, 0.0),
        Vec3::new(THICK * 0.5 + 0.16, 0.3, 0.3),
        Quat::IDENTITY,
    );
}

/// The east gable: three doorways, the middle one open with its leaves folded back, a round
/// window and the company's name painted across the brick.
fn front(p: &mut Parts, shared: &mut Shared) {
    let at = DEPOT + Vec3::X * MAIN.x1;
    let normal = Vec3::X;
    for (centre, width, half, spring) in [
        (-4.75, 4.5, 1.7, 3.3),
        (0.0, 5.0, 2.1, 3.7),
        (4.75, 4.5, 1.7, 3.3),
    ] {
        arched_opening(
            &mut shared.brick,
            &mut p.inside,
            at + Vec3::Z * centre,
            Vec3::Z,
            normal,
            (width, MAIN.eaves),
            Opening {
                centre: 0.0,
                half,
                sill: 0.0,
                spring,
            },
            THICK,
        );
        // A ring of stone voussoirs round each arch, standing a little proud.
        for i in 0..9 {
            let a = PI * (i as f32 + 0.5) / 9.0;
            let out = Vec3::new(0.0, a.sin(), -a.cos());
            shared.stone.cuboid(
                at + Vec3::Z * centre + Vec3::Y * spring + out * (half + 0.22) + normal * 0.03,
                Vec3::new(0.07, 0.22, half * 0.17),
                Quat::from_rotation_x(a - FRAC_PI_2),
            );
        }
        if centre != 0.0 {
            // The side roads are shut: boarded doors set back in the arch.
            p.doors.cuboid(
                at + Vec3::new(-0.36, (spring + half) * 0.5, centre),
                Vec3::new(0.05, (spring + half) * 0.5, half + 0.1),
                Quat::IDENTITY,
            );
            for y in [1.2_f32, 2.9] {
                p.iron.cuboid(
                    at + Vec3::new(-0.29, y, centre),
                    Vec3::new(0.02, 0.07, half),
                    Quat::IDENTITY,
                );
            }
        } else {
            for leaf in [-1.0_f32, 1.0] {
                let hinge = at + Vec3::new(0.08, 0.0, leaf * (half + 0.05));
                let swing = Quat::from_rotation_y(-leaf * 0.32);
                p.doors.cuboid(
                    hinge + swing * Vec3::new(1.05, 2.9, 0.0),
                    Vec3::new(1.05, 2.9, 0.05),
                    swing,
                );
                // Strap hinges and a brace across each leaf, on both faces.
                for y in [0.9_f32, 2.9, 4.9] {
                    p.iron.cuboid(
                        hinge + swing * Vec3::new(0.95, y, 0.0),
                        Vec3::new(0.95, 0.06, 0.07),
                        swing,
                    );
                }
                let brace = swing * Quat::from_rotation_z(leaf * 0.76);
                p.doors.cuboid(
                    hinge + swing * Vec3::new(1.05, 1.9, 0.0),
                    Vec3::new(1.38, 0.09, 0.075),
                    brace,
                );
            }
        }
    }
    gable_top(p, shared, MAIN.x1, 1.0, MAIN, true);
    // The round window, and the lettering between it and the doors.
    let eye = at + Vec3::new(0.05, MAIN.eaves + 1.35, 0.0);
    atlas::panel(
        &mut shared.details,
        atlas::PORTHOLE,
        eye,
        Vec3::Z * -0.95,
        Vec3::Y * 0.95,
    );
    hoop(
        &mut shared.stone,
        eye,
        Vec3::X,
        Vec3::Z,
        Vec3::Y,
        (0.9, 1.14),
        0.1,
        PI,
        20,
    );
    atlas::panel(
        &mut shared.details,
        atlas::LETTERING,
        at + Vec3::new(0.03, 7.05, 0.0),
        Vec3::Z * -3.3,
        Vec3::Y * 0.82,
    );
    // Split the weathering stain skin around the open middle tram doorway (`z ∈ [-2.15, 2.15]`,
    // `y < 5.8`) so no translucent stain wall stretches across the open portal.
    shared.weather.wall(
        at + Vec3::new(0.02, 0.0, HALF_Z),
        at + Vec3::new(0.02, 0.0, 2.15),
        MAIN.eaves,
        normal,
    );
    shared.weather.wall(
        at + Vec3::new(0.02, 0.0, -2.15),
        at + Vec3::new(0.02, 0.0, -HALF_Z),
        MAIN.eaves,
        normal,
    );
    shared.weather.wall(
        at + Vec3::new(0.02, 5.8, 2.15),
        at + Vec3::new(0.02, 5.8, -2.15),
        MAIN.eaves - 5.8,
        normal,
    );
}

/// The other end walls: the tall one between the shed and the workshop, which shows above
/// the workshop's roof, and the workshop's own gable with two bricked-up arches.
fn back_walls(p: &mut Parts, shared: &mut Shared) {
    let wall = DEPOT + Vec3::X * MAIN.x0;
    // Cut a clear breach opening in the partition wall between the annex and main shed where the
    // cinema-to-depot slide passes through (`z ≈ -2.23, y ≈ 5.82`), so brick never blocks the bore.
    let (bz0, bz1, by0, by1) = (-3.6_f32, -0.8_f32, 4.4_f32, 7.3_f32);
    let q = |z: f32, y: f32| wall + Vec3::new(THICK + 0.01, y, z);
    for (z0, z1, y0, y1) in [
        (-HALF_Z, HALF_Z, 0.0, by0),
        (-HALF_Z, HALF_Z, by1, MAIN.eaves),
        (-HALF_Z, bz0, by0, by1),
        (bz1, HALF_Z, by0, by1),
    ] {
        let (zm, zh) = ((z0 + z1) * 0.5, (z1 - z0) * 0.5);
        let (ym, yh) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5);
        shared.brick.cuboid(
            wall + Vec3::new(THICK * 0.5, ym, zm),
            Vec3::new(THICK * 0.5, yh, zh),
            Quat::IDENTITY,
        );
        p.inside.quad(
            [q(z0, y0), q(z1, y0), q(z1, y1), q(z0, y1)],
            [
                [z0 + HALF_Z, MAIN.eaves - y0],
                [z1 + HALF_Z, MAIN.eaves - y0],
                [z1 + HALF_Z, MAIN.eaves - y1],
                [z0 + HALF_Z, MAIN.eaves - y1],
            ],
            Vec3::X,
        );
    }
    gable_top(p, shared, MAIN.x0 + THICK, -1.0, MAIN, false);
    for z_side in [-1.0_f32, 1.0] {
        let rise = MAIN.ridge - MAIN.eaves;
        let q = |z: f32, y: f32| wall + Vec3::new(THICK + 0.01, MAIN.eaves + y, z_side * z);
        p.inside.quad(
            [q(0.0, 0.0), q(HALF_Z, 0.0), q(0.0, rise), q(0.0, rise)],
            [[HALF_Z, rise], [0.0, rise], [HALF_Z, 0.0], [HALF_Z, 0.0]],
            Vec3::X,
        );
    }
    let end = DEPOT + Vec3::X * ANNEX.x0;
    for centre in [-3.5_f32, 3.5] {
        let arch = Opening {
            centre: 0.0,
            half: 1.6,
            sill: 0.0,
            spring: 2.6,
        };
        arched_opening(
            &mut shared.brick,
            &mut p.inside,
            end + Vec3::Z * centre,
            Vec3::Z,
            Vec3::NEG_X,
            (7.0, ANNEX.eaves),
            arch,
            THICK,
        );
        // Bricked up long ago, a little behind the face; one has a boarded hatch.
        shared.brick.cuboid(
            end + Vec3::new(0.3, 2.1, centre),
            Vec3::new(0.05, 2.1, 1.65),
            Quat::IDENTITY,
        );
        if centre > 0.0 {
            atlas::panel(
                &mut shared.details,
                atlas::BOARDED,
                end + Vec3::new(0.24, 1.3, centre),
                Vec3::Z * 0.9,
                Vec3::Y * 0.9,
            );
        }
        shared.stone.cuboid(
            end + Vec3::new(-0.03, 4.45, centre),
            Vec3::new(0.07, 0.26, 0.17),
            Quat::IDENTITY,
        );
    }
    gable_top(p, shared, ANNEX.x0, -1.0, ANNEX, false);
    shared.weather.wall(
        end + Vec3::new(-0.02, 0.0, -HALF_Z),
        end + Vec3::new(-0.02, 0.0, HALF_Z),
        ANNEX.eaves,
        Vec3::NEG_X,
    );
    // The smithy's chimney in the corner of the workshop.
    let stack = DEPOT + Vec3::new(ANNEX.x0 + 1.3, 0.0, HALF_Z - 1.2);
    shared.brick.cuboid(
        stack + Vec3::Y * 6.4,
        Vec3::new(0.62, 6.4, 0.62),
        Quat::IDENTITY,
    );
    for (y, half, tall) in [(12.8, 0.72, 0.12), (13.05, 0.82, 0.13), (13.3, 0.7, 0.12)] {
        shared.stone.cuboid(
            stack + Vec3::Y * y,
            Vec3::new(half, tall, half),
            Quat::IDENTITY,
        );
    }
    for dx in [-0.25_f32, 0.25] {
        shared.steel.rod(
            stack + Vec3::new(dx, 13.4, 0.0),
            stack + Vec3::new(dx, 14.1, 0.0),
            0.16,
            8,
        );
    }
}

/// Adds the depot.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    shared: &mut Shared,
) -> BuildResult<()> {
    let mut p = Parts::default();
    long_walls(
        &mut p,
        shared,
        MAIN,
        5,
        Opening {
            centre: 0.0,
            half: 1.2,
            sill: 2.0,
            spring: 4.7,
        },
    );
    long_walls(
        &mut p,
        shared,
        ANNEX,
        2,
        Opening {
            centre: 0.0,
            half: 1.1,
            sill: 1.5,
            spring: 3.4,
        },
    );
    front(&mut p, shared);
    back_walls(&mut p, shared);
    depot_roof::add(&mut p, shared);
    // The floor: oil-dark concrete from wall to wall.
    p.floor.append(
        &crate::assets::uv::plane_m(
            ANNEX.x1 - ANNEX.x0 + MAIN.x1 - MAIN.x0 - 1.0,
            2.0 * HALF_Z - 1.0,
        ),
        Mat4::from_translation(DEPOT + Vec3::Y * 0.04),
    );
    depot_yard::contents(&mut p, shared);
    depot_yard::yard(scene, ctx, shared)?;

    let brick = ctx.material(scene, "brick", 2.0)?;
    let rust = ctx.material(scene, "roof_rust", 3.0)?.with_metallic(0.4);
    let concrete = ctx.material(scene, "concrete", 2.0)?;
    let mut iron = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.4);
    iron.color = tint(0x55504a, 1.0);
    let mut doors = ctx.material(scene, "wood_planks", 1.6)?;
    doors.color = tint(0x6f8a78, 1.0);
    let mut wood = ctx.material(scene, "wood_planks", 1.6)?;
    wood.color = tint(0x8a7a62, 1.0);
    let wood = indoors(scene, wood, 0.3);
    let mut floor = indoors(scene, concrete, 0.22);
    floor.color = tint(0x6a645c, 1.0);
    let inside = indoors(scene, brick, 0.16);
    let under = indoors(scene, rust, 0.1);
    let iron_inside = indoors(scene, iron, 0.3);
    add_batch(scene, p.inside, inside, "depot-inside", false);
    add_batch(scene, p.roof, rust, "depot-roof", true);
    add_batch(scene, p.under, under, "depot-roof-inside", false);
    add_batch(scene, p.iron, iron_inside, "depot-iron", false);
    add_batch(scene, p.doors, doors, "depot-doors", false);
    add_batch(scene, p.wood, wood, "depot-wood", false);
    add_batch(scene, p.floor, floor, "depot-floor", false);
    let panes = ctx.texture(scene, "ext_glazing_albedo.png", TexKind::Color)?;
    let glass = old_glass(
        hour,
        panes,
        OldGlass {
            tile: [1.0 / 7.5, 1.0 / 7.5],
            dirt: 1.3,
            glint: 1.0,
            tint: [0.72, 0.78, 0.72],
            glow: 0.8,
            ..OldGlass::default()
        },
    );
    for mesh in p.glass.finish() {
        add_glass(scene, None, mesh, &glass, "depot-glass");
    }

    let top = DEPOT + Vec3::new(0.0, MAIN.eaves - 0.3, HALF_Z + 0.5);
    shared.hang_ivy(
        top + Vec3::X * (MAIN.x0 + 1.0),
        top + Vec3::X * 6.0,
        Vec3::Z,
        400,
    );
    let top = DEPOT + Vec3::new(0.0, ANNEX.eaves - 0.3, HALF_Z + 0.5);
    shared.hang_ivy(
        top + Vec3::X * ANNEX.x0,
        top + Vec3::X * (ANNEX.x1 - 1.0),
        Vec3::Z,
        405,
    );
    let top = DEPOT + Vec3::new(0.0, MAIN.eaves - 0.6, -HALF_Z - 0.5);
    shared.hang_ivy(top + Vec3::X * 18.0, top + Vec3::X * 4.0, Vec3::NEG_Z, 410);
    let top = DEPOT + Vec3::new(ANNEX.x0 - 0.1, ANNEX.eaves + 0.6, 0.0);
    shared.hang_ivy(top - Vec3::Z * 6.0, top + Vec3::Z * 1.0, Vec3::NEG_X, 415);
    Ok(())
}
