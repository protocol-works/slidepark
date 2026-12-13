//! The tram depot: a long red-brick shed with round-headed windows down both sides, glazed
//! lights in a rusted roof and three arched doorways in the east gable. It is built hollow,
//! with real openings, because the ride starts inside it: the low sun comes in through the
//! south windows and the car rolls out through the middle doorway.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, tint};
use super::glass::{OldGlass, add_glass, old_glass};
use super::shapes::{Opening, arched_opening, indoors, ivy_run};
use super::weather::Weather;
use super::{DEPOT, Hour};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// Half the length (along X) and half the width (along Z) of the depot.
pub(in super::super) const DEPOT_HALF: (f32, f32) = (20.0, 7.0);
const EAVES: f32 = 6.2;
const RIDGE: f32 = 9.6;
const THICK: f32 = 0.55;
/// Where the cross wall that closes off the west bays stands, from the centre.
const CROSS_WALL: f32 = -9.0;

/// Geometry by material.
#[derive(Default)]
struct Parts {
    brick: Batch,
    inside: Batch,
    stone: Batch,
    roof: Batch,
    under: Batch,
    iron: Batch,
    doors: Batch,
    glass: Batch,
    floor: Batch,
}

/// The long walls: eight windowed bays a side between piers.
fn long_walls(p: &mut Parts) {
    let (hx, hz) = DEPOT_HALF;
    let window = Opening {
        centre: 0.0,
        half: 1.1,
        sill: 1.4,
        spring: 3.5,
    };
    for side in [-1.0_f32, 1.0] {
        let normal = Vec3::Z * side;
        for bay in 0..8 {
            let at = DEPOT + Vec3::new(-hx + 2.5 + 5.0 * bay as f32, 0.0, side * hz);
            arched_opening(
                &mut p.brick,
                &mut p.inside,
                at,
                Vec3::X,
                normal,
                (5.0, EAVES),
                window,
                THICK,
            );
            p.stone.cuboid(
                at + Vec3::Y * (window.sill - 0.05) + normal * 0.07,
                Vec3::new(window.half + 0.18, 0.07, 0.17),
                Quat::IDENTITY,
            );
            // Iron glazing bars, and the glass behind them.
            let pane = at - normal * (THICK * 0.45);
            for x in [-0.55_f32, 0.0, 0.55] {
                let top = window.spring + (window.half * window.half - x * x).sqrt();
                p.iron.beam(
                    pane + Vec3::new(x, window.sill, 0.0),
                    pane + Vec3::new(x, top, 0.0),
                    0.05,
                    0.05,
                );
            }
            for k in 1..=4 {
                let y = window.sill + 0.62 * k as f32;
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
            }
            let (lo, hi) = (
                pane + Vec3::new(-window.half - 0.1, window.sill - 0.1, 0.0),
                pane + Vec3::new(window.half + 0.1, window.spring + window.half + 0.1, 0.0),
            );
            p.glass.quad(
                [
                    lo,
                    Vec3::new(hi.x, lo.y, lo.z),
                    hi,
                    Vec3::new(lo.x, hi.y, lo.z),
                ],
                [[0.0, 1.5], [1.0, 1.5], [1.0, 0.0], [0.0, 0.0]],
                normal,
            );
        }
        for i in 0..=8 {
            let x = -hx + 5.0 * i as f32;
            p.brick.cuboid(
                DEPOT + Vec3::new(x, EAVES * 0.5 - 0.25, side * (hz + 0.14)),
                Vec3::new(0.45, EAVES * 0.5 - 0.25, 0.15),
                Quat::IDENTITY,
            );
        }
        // Plinth and a corbelled course under the eaves.
        p.brick.cuboid(
            DEPOT + Vec3::new(0.0, 0.4, side * (hz + 0.07)),
            Vec3::new(hx + 0.1, 0.4, 0.09),
            Quat::IDENTITY,
        );
        for (y, out) in [(EAVES - 0.16, 0.16), (EAVES - 0.46, 0.09)] {
            p.brick.cuboid(
                DEPOT + Vec3::new(0.0, y, side * (hz + out * 0.5)),
                Vec3::new(hx + 0.1, 0.15, out * 0.5 + 0.02),
                Quat::IDENTITY,
            );
        }
    }
}

/// The gable ends: three doorways in the east one, the middle one open with its leaves folded
/// back; a blank wall to the west.
fn gables(p: &mut Parts) {
    let (hx, hz) = DEPOT_HALF;
    for side in [-1.0_f32, 1.0] {
        let at = DEPOT + Vec3::X * (side * hx);
        let normal = Vec3::X * side;
        if side > 0.0 {
            for (centre, width, half, spring) in [
                (-4.75, 4.5, 1.55, 2.7),
                (0.0, 5.0, 2.2, 3.1),
                (4.75, 4.5, 1.55, 2.7),
            ] {
                arched_opening(
                    &mut p.brick,
                    &mut p.inside,
                    at + Vec3::Z * centre,
                    Vec3::Z,
                    normal,
                    (width, EAVES),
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
                    let a = std::f32::consts::PI * (i as f32 + 0.5) / 9.0;
                    let out = Vec3::new(0.0, a.sin(), -a.cos());
                    p.stone.cuboid(
                        at + Vec3::Z * centre
                            + Vec3::Y * spring
                            + out * (half + 0.2)
                            + normal * 0.03,
                        Vec3::new(0.06, 0.2, half * 0.17),
                        Quat::from_rotation_x(a - std::f32::consts::FRAC_PI_2),
                    );
                }
                if centre != 0.0 {
                    // The side roads are shut: boarded doors set back in the arch.
                    p.doors.cuboid(
                        at + Vec3::new(-0.36, (spring + half) * 0.5, centre),
                        Vec3::new(0.05, (spring + half) * 0.5, half + 0.1),
                        Quat::IDENTITY,
                    );
                } else {
                    for leaf in [-1.0_f32, 1.0] {
                        let hinge = at + Vec3::new(0.08, 0.0, leaf * (half + 0.05));
                        let swing = Quat::from_rotation_y(-leaf * 0.32);
                        p.doors.cuboid(
                            hinge + swing * Vec3::new(1.05, 2.35, 0.0),
                            Vec3::new(1.05, 2.35, 0.05),
                            swing,
                        );
                    }
                }
            }
        } else {
            p.brick.cuboid(
                at + Vec3::new(THICK * 0.5, EAVES * 0.5, 0.0),
                Vec3::new(THICK * 0.5, EAVES * 0.5, hz),
                Quat::IDENTITY,
            );
        }
        // The gable triangle, a stone coping up its rake and a blind roundel.
        for (offset, n, far) in [(0.0, side, false), (-THICK * side, -side, true)] {
            let batch = if far { &mut p.inside } else { &mut p.brick };
            for z_side in [-1.0_f32, 1.0] {
                let q = |z: f32, y: f32| at + Vec3::new(offset, EAVES + y, z_side * z);
                batch.quad(
                    [
                        q(0.0, 0.0),
                        q(hz, 0.0),
                        q(0.0, RIDGE - EAVES),
                        q(0.0, RIDGE - EAVES),
                    ],
                    [
                        [hz, RIDGE - EAVES],
                        [0.0, RIDGE - EAVES],
                        [hz, 0.0],
                        [hz, 0.0],
                    ],
                    Vec3::X * n,
                );
            }
        }
        for z_side in [-1.0_f32, 1.0] {
            let (a, b) = (
                at + Vec3::new(-side * THICK * 0.5, EAVES + 0.1, z_side * (hz + 0.3)),
                at + Vec3::new(-side * THICK * 0.5, RIDGE + 0.35, 0.0),
            );
            p.stone.beam(a, b, THICK + 0.2, 0.22);
        }
        let mut ring =
            crate::assets::uv::cylinder_m(0.95, 0.16, 24, (0.0, std::f32::consts::TAU), false);
        crate::assets::uv::box_project(&mut ring, Vec3::ONE);
        p.stone.append(
            &ring,
            Mat4::from_rotation_translation(
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                at + Vec3::new(side * 0.04, EAVES + 1.3, 0.0),
            ),
        );
    }
    // The wall across the shed behind the car.
    p.inside.cuboid(
        DEPOT + Vec3::new(CROSS_WALL, RIDGE * 0.5, 0.0),
        Vec3::new(0.3, RIDGE * 0.5, hz - THICK),
        Quat::IDENTITY,
    );
}

/// The roof: two rusted pitches with three glazed lights in each, on iron trusses.
fn roof(p: &mut Parts) {
    let (hx, hz) = DEPOT_HALF;
    const LIGHTS: [f32; 3] = [-13.0, 0.0, 13.0];
    const LIGHT_HALF: f32 = 3.8;
    for side in [-1.0_f32, 1.0] {
        let eave = DEPOT + Vec3::new(0.0, EAVES - 0.12, side * (hz + 0.55));
        let ridge = DEPOT + Vec3::Y * (RIDGE + 0.12);
        let length = (ridge - eave).length();
        let up = (ridge - eave) / length;
        let mut normal = Vec3::X.cross(up).normalize();
        if normal.y < 0.0 {
            normal = -normal;
        }
        let at = |x: f32, s: f32| eave + Vec3::X * x + up * s;
        let sheet = |p: &mut Parts, x0: f32, x1: f32, s0: f32, s1: f32| {
            p.roof.quad(
                [at(x0, s0), at(x1, s0), at(x1, s1), at(x0, s1)],
                [[x0, s0], [x1, s0], [x1, s1], [x0, s1]],
                normal,
            );
            let below = -normal * 0.09;
            p.under.quad(
                [
                    at(x0, s0) + below,
                    at(x1, s0) + below,
                    at(x1, s1) + below,
                    at(x0, s1) + below,
                ],
                [[x0, s0], [x1, s0], [x1, s1], [x0, s1]],
                -normal,
            );
        };
        let (s0, s1) = (length * 0.4, length * 0.84);
        let reach = hx + 0.6;
        sheet(p, -reach, reach, 0.0, s0);
        sheet(p, -reach, reach, s1, length);
        let mut x = -reach;
        for centre in LIGHTS {
            sheet(p, x, centre - LIGHT_HALF, s0, s1);
            x = centre + LIGHT_HALF;
            p.glass.quad(
                [
                    at(centre - LIGHT_HALF, s0),
                    at(centre + LIGHT_HALF, s0),
                    at(centre + LIGHT_HALF, s1),
                    at(centre - LIGHT_HALF, s1),
                ],
                [[0.0, 2.0], [5.0, 2.0], [5.0, 0.0], [0.0, 0.0]],
                normal,
            );
            let mut bar = -LIGHT_HALF;
            while bar <= LIGHT_HALF + 0.01 {
                p.iron
                    .beam(at(centre + bar, s0), at(centre + bar, s1), 0.06, 0.08);
                bar += LIGHT_HALF / 4.0;
            }
            for s in [s0, s1] {
                p.iron.beam(
                    at(centre - LIGHT_HALF, s),
                    at(centre + LIGHT_HALF, s),
                    0.1,
                    0.1,
                );
            }
        }
        sheet(p, x, reach, s0, s1);
    }
    // Trusses over every pier: tie, rafters, king post and struts, a lamp shade under each.
    for i in 1..8 {
        let x = -hx + 5.0 * i as f32;
        if x < CROSS_WALL {
            continue;
        }
        let q = |z: f32, y: f32| DEPOT + Vec3::new(x, y, z);
        let span = hz - THICK;
        p.iron
            .beam(q(-span, EAVES - 0.3), q(span, EAVES - 0.3), 0.1, 0.16);
        p.iron
            .beam(q(0.0, EAVES - 0.3), q(0.0, RIDGE - 0.15), 0.08, 0.08);
        for side in [-1.0_f32, 1.0] {
            p.iron.beam(
                q(side * span, EAVES - 0.25),
                q(0.0, RIDGE - 0.2),
                0.09,
                0.14,
            );
            p.iron.beam(
                q(0.0, EAVES - 0.3),
                q(side * span * 0.5, (EAVES + RIDGE) * 0.5 - 0.3),
                0.06,
                0.06,
            );
        }
        for z in [-3.2_f32, 3.2] {
            p.iron.rod(q(z, EAVES - 0.3), q(z, EAVES - 1.25), 0.012, 6);
            p.iron
                .cone(q(z, EAVES - 1.25), q(z, EAVES - 1.45), 0.05, 0.24, 14);
        }
    }
}

/// Adds the depot.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    ivy: &mut Batch,
    weather: &mut Weather,
) -> BuildResult<()> {
    let (hx, hz) = DEPOT_HALF;
    for side in [-1.0_f32, 1.0] {
        let foot = DEPOT + Vec3::new(0.0, 0.0, side * (hz + 0.3));
        weather.wall(
            foot - Vec3::X * (side * hx),
            foot + Vec3::X * (side * hx),
            EAVES,
            Vec3::Z * side,
        );
    }
    let mut p = Parts::default();
    long_walls(&mut p);
    gables(&mut p);
    roof(&mut p);
    // The floor: oil-dark concrete from wall to wall.
    p.floor.append(
        &crate::assets::uv::plane_m(2.0 * hx - 1.0, 2.0 * hz - 1.0),
        Mat4::from_translation(DEPOT + Vec3::Y * 0.04),
    );

    let brick = ctx.material(scene, "brick", 2.0)?;
    let rust = ctx.material(scene, "roof_rust", 3.0)?.with_metallic(0.4);
    let concrete = ctx.material(scene, "concrete", 2.0)?;
    let mut iron = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.4);
    iron.color = tint(0x55504a, 1.0);
    let mut doors = ctx.material(scene, "wood_planks", 1.6)?;
    doors.color = tint(0x6f8a78, 1.0);
    let mut floor = indoors(scene, concrete, 0.22);
    floor.color = tint(0x6a645c, 1.0);
    let inside = indoors(scene, brick, 0.16);
    let under = indoors(scene, rust, 0.1);
    let iron_inside = indoors(scene, iron, 0.3);
    add_batch(scene, p.brick, brick, "depot-walls", true);
    add_batch(scene, p.inside, inside, "depot-inside", true);
    add_batch(scene, p.stone, concrete, "depot-stone", false);
    add_batch(scene, p.roof, rust, "depot-roof", true);
    add_batch(scene, p.under, under, "depot-roof-inside", false);
    add_batch(scene, p.iron, iron_inside, "depot-iron", true);
    add_batch(scene, p.doors, doors, "depot-doors", true);
    add_batch(scene, p.floor, floor, "depot-floor", false);
    let grime = ctx.texture(scene, "tram_glass_albedo.png", TexKind::Color)?;
    let glass = old_glass(
        hour,
        grime,
        OldGlass {
            dirt: 1.5,
            film: 0.16,
            glint: 1.0,
            tint: [0.8, 0.86, 0.8],
            ..OldGlass::default()
        },
    );
    for mesh in p.glass.finish() {
        add_glass(scene, None, mesh, &glass, "depot-glass");
    }

    let top = DEPOT + Vec3::new(0.0, EAVES - 0.2, hz + 0.34);
    ivy_run(
        ivy,
        top - Vec3::X * 18.0,
        top + Vec3::X * 2.0,
        Vec3::Z,
        6,
        400,
    );
    let top = DEPOT + Vec3::new(0.0, EAVES - 0.6, -hz - 0.34);
    ivy_run(
        ivy,
        top + Vec3::X * 18.0,
        top - Vec3::X * 2.0,
        Vec3::NEG_Z,
        5,
        410,
    );
    Ok(())
}
