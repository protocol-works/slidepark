//! What the depot holds and what lies in front of it: the three roads on the shed floor with
//! a pit and a derelict car, the fitters' bench and stores along the walls, and outside the
//! doors a yard of setts with the sidings curving in to the running line under the poles
//! that carried the wire.

use relic::prelude::*;

use super::super::meshkit::{hash1, smooth};
use super::buildings::Shared;
use super::depot::{HALF_Z, MAIN, Parts, THICK};
use super::{DEPOT, atlas};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// The three roads through the doors, as distances from the centre line.
const ROADS: [f32; 3] = [-4.75, 0.0, 4.75];
const HALF_GAUGE: f32 = 0.72;

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    DEPOT + Vec3::new(x, y, z)
}

/// Everything standing on the shed floor.
pub(super) fn contents(p: &mut Parts, shared: &mut Shared) {
    let west = MAIN.x0 + THICK;
    for road in ROADS {
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            p.iron.beam(
                at(west + 0.8, 0.09, road + side),
                at(MAIN.x1, 0.09, road + side),
                0.1,
                0.07,
            );
        }
    }
    // The pit under the south road.
    let (x0, x1, z) = (1.5, 12.5, ROADS[2]);
    atlas::quad(
        &mut shared.details,
        atlas::DARK,
        [
            at(x0, 0.07, z + 0.55),
            at(x1, 0.07, z + 0.55),
            at(x1, 0.07, z - 0.55),
            at(x0, 0.07, z - 0.55),
        ],
        Vec3::Y,
    );
    for dz in [-0.6_f32, 0.6] {
        p.wood.cuboid(
            at((x0 + x1) * 0.5, 0.1, z + dz),
            Vec3::new((x1 - x0) * 0.5, 0.06, 0.06),
            Quat::IDENTITY,
        );
    }
    // A car that never went out again, on the north road: body, roof, underframe, wheels.
    let (a, b, z) = (west + 1.6, west + 10.6, ROADS[0]);
    let mid = (a + b) * 0.5;
    for side in [-1.0_f32, 1.0] {
        atlas::panel(
            &mut shared.details,
            atlas::TRAM,
            at(mid, 2.05, z + side * 1.1),
            Vec3::X * (side * (b - a) * 0.5),
            Vec3::Y * 1.15,
        );
    }
    for (x, n) in [(a, -1.0_f32), (b, 1.0)] {
        atlas::panel(
            &mut shared.details,
            atlas::RUST_PLATE,
            at(x, 2.05, z),
            Vec3::Z * (-n * 1.1),
            Vec3::Y * 1.15,
        );
    }
    p.wood.cuboid(
        at(mid, 3.27, z),
        Vec3::new((b - a) * 0.5 + 0.25, 0.08, 1.22),
        Quat::IDENTITY,
    );
    p.wood.cuboid(
        at(mid, 3.42, z),
        Vec3::new((b - a) * 0.5 - 0.6, 0.09, 0.6),
        Quat::IDENTITY,
    );
    p.iron.cuboid(
        at(mid, 0.76, z),
        Vec3::new((b - a) * 0.5 - 0.2, 0.14, 0.95),
        Quat::IDENTITY,
    );
    for x in [a + 1.4, a + 3.0, b - 3.0, b - 1.4] {
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            p.iron.rod(
                at(x, 0.5, z + side - 0.06),
                at(x, 0.5, z + side + 0.06),
                0.4,
                12,
            );
        }
    }
    // The fitters' bench along the south wall, shelves over it, and the notice by the door.
    let wall = HALF_Z - THICK;
    p.wood.cuboid(
        at(west + 3.4, 0.9, wall - 0.45),
        Vec3::new(2.6, 0.05, 0.42),
        Quat::IDENTITY,
    );
    for x in [west + 1.0, west + 3.4, west + 5.8] {
        p.wood.cuboid(
            at(x, 0.43, wall - 0.45),
            Vec3::new(0.06, 0.43, 0.38),
            Quat::IDENTITY,
        );
    }
    for y in [1.7_f32, 2.2] {
        p.wood.cuboid(
            at(west + 3.4, y, wall - 0.2),
            Vec3::new(2.4, 0.03, 0.18),
            Quat::IDENTITY,
        );
    }
    atlas::panel(
        &mut shared.details,
        atlas::ENAMEL,
        at(west + 0.03, 2.6, 2.4),
        Vec3::Z * -1.0,
        Vec3::Y * 0.5,
    );
    // Crates, drums and a stack of sleepers.
    for i in 0..9 {
        let size = 0.28 + 0.22 * hash1(i, 91);
        let x = west + 1.0 + 16.0 * hash1(i, 92);
        let z = if i % 3 == 0 {
            -wall + 0.6
        } else {
            wall - 0.6 - 1.4 * hash1(i, 93)
        };
        let z = if (x - (west + 3.4)).abs() < 3.0 && z > 0.0 {
            2.6
        } else {
            z
        };
        atlas::block(
            &mut shared.details,
            atlas::CRATE,
            at(x, size + 0.04, z),
            Vec3::splat(size),
            Quat::from_rotation_y(hash1(i, 94)),
        );
    }
    for i in 0..7 {
        let foot = at(
            14.5 + 0.7 * (i % 4) as f32,
            0.05,
            -wall + 0.5 + 0.65 * (i / 4) as f32,
        );
        p.iron.rod(foot, foot + Vec3::Y * 0.88, 0.29, 10);
        p.iron
            .cone(foot + Vec3::Y * 0.88, foot + Vec3::Y * 0.9, 0.29, 0.0, 10);
    }
    for i in 0..8 {
        let layer = i / 3;
        let turn = if layer % 2 == 0 {
            0.0
        } else {
            std::f32::consts::FRAC_PI_2
        };
        let offset = (i % 3) as f32 * 0.3 - 0.3;
        let d = Quat::from_rotation_y(turn) * Vec3::new(0.0, 0.0, offset);
        p.wood.cuboid(
            at(8.2, 0.12 + 0.17 * layer as f32, 2.4) + d,
            Vec3::new(1.1, 0.075, 0.13),
            Quat::from_rotation_y(turn),
        );
    }
    // The wire over the middle road, and a chain hoist left hanging.
    p.iron.beam(
        at(west + 1.0, 5.6, 0.0),
        at(MAIN.x1, 5.6, 0.0),
        0.025,
        0.025,
    );
    p.iron.rod(
        at(10.0, MAIN.eaves - 0.3, 4.75),
        at(10.0, 3.4, 4.75),
        0.02,
        5,
    );
    p.iron
        .cone(at(10.0, 3.4, 4.75), at(10.0, 3.1, 4.75), 0.1, 0.03, 6);
}

/// The yard outside the doors.
pub(super) fn yard(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    shared: &mut Shared,
) -> BuildResult<()> {
    // Setts, laid in a rough fan from the doors and broken away at the edge.
    let setts = ctx
        .assets
        .texture("depot/setts_albedo.jpg", TexKind::Color)?;
    let material = StandardMaterial::new([0.8, 0.78, 0.74], 0.0, 0.92)
        .with_albedo_map(register(scene, &setts))
        .with_uv_scale(1.0 / 3.0, 1.0 / 3.0);
    let mut apron = super::super::meshkit::Batch::new();
    let centre = Vec3::new(MAIN.x1 + 6.5, 0.07, 0.0);
    const SPOKES: u32 = 32;
    let rim = |k: u32| {
        let a = k as f32 / SPOKES as f32 * std::f32::consts::TAU;
        let reach = 0.82 + 0.18 * hash1(k % SPOKES, 95);
        // A rounded rectangle, hard against the gable.
        let (cx, cz) = (a.cos(), a.sin());
        let r = 1.0
            / (cx.abs().powi(4) / 7.0_f32.powi(4) + cz.abs().powi(4) / 9.0_f32.powi(4)).powf(0.25);
        let x = (centre.x + cx * r * reach).max(MAIN.x1 + 0.05);
        Vec3::new(x, centre.y, cz * r * reach)
    };
    for k in 0..SPOKES {
        let (a, b) = (rim(k), rim(k + 1));
        apron.quad(
            [DEPOT + centre, DEPOT + b, DEPOT + a, DEPOT + a],
            [[centre.x, centre.z], [b.x, b.z], [a.x, a.z], [a.x, a.z]],
            Vec3::Y,
        );
    }
    for mesh in apron.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), material)
                .with_name("depot-yard")
                .with_cast_shadow(false),
        );
    }
    // The sidings from the two side doors, curving in to the running line.
    for road in [ROADS[0], ROADS[2]] {
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            let path = |x: f32| {
                let t = smooth(MAIN.x1 + 1.5, MAIN.x1 + 13.0, x);
                at(x, 0.1, road * (1.0 - t) + side * (1.0 - 0.5 * t))
            };
            for i in 0..13 {
                let (x0, x1) = (MAIN.x1 - 0.3 + i as f32, MAIN.x1 + 0.7 + i as f32);
                shared.steel.beam(path(x0), path(x1), 0.07, 0.11);
            }
        }
    }
    // Poles along the south side of the line with bracket arms, and the wire they carried.
    for x in [MAIN.x1 + 3.0, MAIN.x1 + 15.0, MAIN.x1 + 27.0] {
        let foot = at(x, -0.2, 3.3);
        shared.steel.cone(foot, foot + Vec3::Y * 7.2, 0.11, 0.07, 8);
        shared.steel.beam(
            foot + Vec3::Y * 6.5,
            foot + Vec3::new(0.0, 6.5, -3.5),
            0.06,
            0.06,
        );
        shared.steel.beam(
            foot + Vec3::Y * 7.1,
            foot + Vec3::new(0.0, 6.55, -2.4),
            0.035,
            0.035,
        );
        shared.steel.rod(
            foot + Vec3::new(0.0, 6.5, -3.3),
            foot + Vec3::new(0.0, 6.0, -3.3),
            0.05,
            6,
        );
    }
    for i in 0..4 {
        let x = |j: u32| MAIN.x1 - 0.4 + 6.9 * j as f32;
        let sag = |j: u32| if j % 2 == 1 { 5.82 } else { 5.98 };
        shared.steel.beam(
            at(x(i), sag(i), 0.0),
            at(x(i + 1), sag(i + 1), 0.0),
            0.025,
            0.025,
        );
    }
    // A wheelset by the north siding and drums against the wall.
    let axle = at(MAIN.x1 + 4.5, 0.46, -7.4);
    let along = Quat::from_rotation_y(0.5) * Vec3::Z;
    shared
        .steel
        .rod(axle - along * 0.85, axle + along * 0.85, 0.07, 8);
    for side in [-1.0_f32, 1.0] {
        shared.steel.rod(
            axle + along * (side * 0.72),
            axle + along * (side * 0.8),
            0.43,
            14,
        );
    }
    for (i, (x, z)) in [
        (MAIN.x1 + 0.8, 6.3),
        (MAIN.x1 + 1.5, 6.6),
        (MAIN.x1 + 0.9, -6.5),
    ]
    .into_iter()
    .enumerate()
    {
        let foot = at(x, 0.02, z);
        shared.steel.rod(foot, foot + Vec3::Y * 0.88, 0.29, 10);
        shared.steel.cone(
            foot + Vec3::Y * 0.88,
            foot + Vec3::Y * (0.9 + 0.01 * i as f32),
            0.29,
            0.0,
            10,
        );
    }
    // The sand store on the north edge of the yard: a brick hut under a barrel roof of sheet.
    let hut = at(MAIN.x1 + 9.5, 0.0, -8.6);
    let (length, half_span, wall, rise) = (5.0, 1.7, 1.5, 1.1);
    // Mirrored end for end, which turns the sheet's faces outwards.
    shared.steel.append(
        &super::shapes::vault(length + 0.4, half_span + 0.12, rise + 0.08, false),
        Mat4::from_translation(hut + Vec3::Y * wall) * Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
    );
    for end in [-1.0_f32, 1.0] {
        let gable = hut + Vec3::X * (end * length * 0.5);
        let door = (0.0, 0.0);
        super::shapes::lunette(
            &mut shared.brick,
            gable + Vec3::Y * wall,
            half_span,
            rise,
            end,
            door,
        );
        shared.brick.cuboid(
            gable + Vec3::new(-end * 0.11, wall * 0.5, 0.0),
            Vec3::new(0.11, wall * 0.5, half_span),
            Quat::IDENTITY,
        );
        if end > 0.0 {
            atlas::panel(
                &mut shared.details,
                atlas::BOARDED,
                gable + Vec3::new(0.02, 0.95, 0.0),
                Vec3::Z * -0.6,
                Vec3::Y * 0.95,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        shared.brick.cuboid(
            hut + Vec3::new(0.0, wall * 0.5, side * (half_span - 0.11)),
            Vec3::new(length * 0.5, wall * 0.5, 0.11),
            Quat::IDENTITY,
        );
    }
    // Sleepers stacked by the south siding, lifted and never relaid.
    for i in 0..7 {
        let layer = i / 3;
        atlas::block(
            &mut shared.details,
            atlas::PLANKS,
            at(
                MAIN.x1 + 9.0,
                0.13 + 0.2 * layer as f32,
                7.6 + 0.3 * (i % 3) as f32 - 0.3,
            ),
            Vec3::new(1.15, 0.09, 0.13),
            Quat::from_rotation_y(0.2 + 0.04 * layer as f32),
        );
    }
    Ok(())
}
