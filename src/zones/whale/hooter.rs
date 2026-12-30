//! The site hooter high on the back wall: a big yellow board with a horn, a beacon and a plate to
//! strike, wired down to a switch box. Made to be read, and hit, from right across the hall.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::{self, Batch};
use super::shell::towards;
use super::{Set, WALL_Z, ground};
use crate::interact::kit::Parts;
use crate::zone::BuildResult;

/// The middle of the strike plate, and how much round it counts as hit.
pub const HOOTER: Vec3 = Vec3::new(0.9, 3.52, -WALL_Z + 0.46);
pub const REACH: f32 = 0.42;

/// The board: its middle and its size.
const BOARD: (f32, Vec2) = (3.9, Vec2::new(1.72, 2.02));

/// The upper left corner of the board: the first thing that a ladder falling this way meets.
pub fn corner() -> (f32, f32) {
    (HOOTER.x - BOARD.1.x * 0.5, 4.45)
}

/// Builds it. Returns the plate, which swings, and the beacon.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<(NodeId, NodeId)> {
    // Stood off the pier on two battens.
    let face = -WALL_Z + 0.30;
    let on = |x: f32, y: f32, z: f32| Vec3::new(HOOTER.x + x, BOARD.0 + y, face + z);
    let mut battens = Batch::new();
    for y in [-0.70_f32, 0.70] {
        battens.block(
            Vec3::new(1.86, 0.10, 0.06),
            0.005,
            on(0.0, y, -0.054),
            Quat::IDENTITY,
        );
    }
    set.detail(battens, set.mats.timber, "hooter-battens");
    let mut board = Batch::new();
    board.block(
        Vec3::new(BOARD.1.x, BOARD.1.y, 0.024),
        0.006,
        on(0.0, 0.0, -0.012),
        Quat::IDENTITY,
    );
    set.detail(
        board,
        set.mats
            .fibre
            .with_color_hex(0xe0aa17)
            .with_normal_scale(0.2)
            .with_clearcoat(0.0, 0.5),
        "hooter-board",
    );

    // Black bars round its edge and its name, off the sheet of marks.
    let mut paint = Batch::new();
    let mut decal = |rect: [f32; 4], at: (f32, f32), size: (f32, f32), turn: f32| {
        let r = ground::cell(rect);
        let turn = Quat::from_rotation_z(turn);
        let point = |u: f32, v: f32| {
            let p = turn * Vec3::new((u - 0.5) * size.0, (0.5 - v) * size.1, 0.0);
            (
                on(at.0, at.1, 0.0025) + p,
                [r[0] + (r[2] - r[0]) * u, r[1] + (r[3] - r[1]) * v],
            )
        };
        paint.add(&towards(kit::sheet(1, 1, point), Vec3::Z), Mat4::IDENTITY);
    };
    const BARS: [f32; 4] = [769.0, 331.0, 254.0, 62.0];
    let half = BOARD.1 * 0.5;
    for k in 0..4 {
        let x = (k as f32 - 1.5) * (BOARD.1.x / 4.0);
        for y in [-1.0_f32, 1.0] {
            decal(
                BARS,
                (x, y * (half.y - 0.055)),
                (BOARD.1.x / 4.0, 0.11),
                0.0,
            );
        }
        let y = (k as f32 - 1.5) * ((BOARD.1.y - 0.22) / 4.0);
        for x in [-1.0_f32, 1.0] {
            decal(
                BARS,
                (x * (half.x - 0.055), y),
                ((BOARD.1.y - 0.22) / 4.0, 0.11),
                FRAC_PI_2,
            );
        }
    }
    decal(
        [768.0, 256.0, 256.0, 60.0],
        (0.0, -0.80),
        (1.06, 0.248),
        0.0,
    );
    let look = ground::layer(set, ground::MARKS)?;
    set.trim(paint, look, "hooter-paint");

    // The horn on its motor, the beacon's foot, and a switch box at the end of the conduit.
    let mut grey = Batch::new();
    grey.block(
        Vec3::new(0.30, 0.34, 0.16),
        0.018,
        on(-0.36, 0.48, 0.08),
        Quat::IDENTITY,
    );
    grey.block(
        Vec3::new(0.17, 0.25, 0.10),
        0.010,
        Vec3::new(HOOTER.x + 0.36, 1.72, -WALL_Z + 0.06),
        Quat::IDENTITY,
    );
    grey.block(
        Vec3::new(0.13, 0.13, 0.07),
        0.010,
        on(0.40, -0.62, 0.035),
        Quat::IDENTITY,
    );
    set.trim(grey, set.stuff.paint(0x7f858a), "hooter-motor");
    let mouth = kit::lathe(
        &[
            (0.060, 0.0),
            (0.066, 0.08),
            (0.090, 0.17),
            (0.148, 0.26),
            (0.240, 0.325),
            (0.300, 0.350),
            (0.308, 0.357),
            (0.300, 0.365),
            (0.232, 0.336),
            (0.138, 0.266),
            (0.078, 0.17),
            (0.054, 0.08),
            (0.0, 0.07),
        ],
        56,
    );
    let mut horn = Batch::new();
    horn.at(
        &mouth,
        on(-0.36, 0.48, 0.13),
        Quat::from_rotation_x(FRAC_PI_2 + 0.20),
    );
    set.detail(horn, set.stuff.paint(0xb5b9b6), "hooter-horn");
    let mut steel = Batch::new();
    for (x, y) in [
        (-0.62_f32, -0.70_f32),
        (0.62, -0.70),
        (-0.62, 0.70),
        (0.62, 0.70),
    ] {
        steel.rod(on(x, y, 0.0), on(x, y, 0.012), 0.019, 6);
    }
    // The bracket the plate is sprung from.
    let plate_y = HOOTER.y - BOARD.0;
    steel.rod(on(0.0, plate_y, 0.0), on(0.0, plate_y, 0.10), 0.045, 20);
    // Galvanized cable glands where conduit enters the junction box and wall isolator box.
    steel.rod(on(0.40, -0.685, 0.03), on(0.40, -0.715, 0.03), 0.030, 6);
    steel.rod(
        Vec3::new(HOOTER.x + 0.36, 1.845, -WALL_Z + 0.045),
        Vec3::new(HOOTER.x + 0.36, 1.875, -WALL_Z + 0.045),
        0.030,
        6,
    );
    // Corner mounting screws on the wall switch box.
    for (dx, dy) in [
        (-0.068_f32, -0.102_f32),
        (0.068, -0.102),
        (-0.068, 0.102),
        (0.068, 0.102),
    ] {
        let p = Vec3::new(HOOTER.x + 0.36 + dx, 1.72 + dy, -WALL_Z + 0.11);
        steel.rod(p, p + Vec3::Z * 0.008, 0.006, 6);
    }
    set.trim(steel, set.mats.galv, "hooter-steel");
    let mut run = Parts::new();
    let x = HOOTER.x + 0.36;
    run.bent(
        &[
            on(0.40, -0.62, 0.03),
            on(0.40, -1.08, 0.02),
            Vec3::new(x, 2.62, -WALL_Z + 0.14),
            Vec3::new(x, 2.44, -WALL_Z + 0.045),
            Vec3::new(x, 1.80, -WALL_Z + 0.045),
        ],
        0.021,
        10,
    );
    run.bent(
        &[
            on(-0.36, 0.64, 0.05),
            on(-0.36, 1.12, 0.04),
            on(-0.36, 1.9, -0.10),
            Vec3::new(HOOTER.x - 0.36, 8.5, -WALL_Z + 0.05),
        ],
        0.021,
        10,
    );
    let mut conduit = Batch::new();
    conduit.parts(run);
    set.trim(conduit, set.stuff.paint(0xc25a1c), "hooter-conduit");

    // The plate: yellow on white with a red boss, sprung off the board.
    let facing = Mat4::from_quat(Quat::from_rotation_x(FRAC_PI_2));
    let mut plate = Parts::new();
    plate.add(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.319, 0.0),
                (0.334, 0.010),
                (0.334, 0.026),
                (0.319, 0.036),
                (0.235, 0.038),
            ],
            64,
        ),
        facing,
    );
    let origin = HOOTER + Vec3::new(0.0, 0.0, -0.060);
    let add =
        |set: &mut Set<'_, '_>, mesh: MeshData, look: StandardMaterial, name: &str, at: Vec3| {
            let node = set.scene.add(
                Mesh::new(Geometry::custom(mesh), look)
                    .with_name(name)
                    .with_position(at),
            );
            set.probe_lit.push(node);
            node
        };
    let plate = add(
        set,
        plate.mesh(),
        set.stuff.paint(0xece8dc),
        "hooter-plate",
        origin,
    );
    for (profile, colour, name) in [
        (
            &[(0.236, 0.036), (0.232, 0.046), (0.120, 0.048)][..],
            0x1c1d1e,
            "hooter-ring",
        ),
        (
            &[(0.122, 0.046), (0.120, 0.078), (0.092, 0.106), (0.0, 0.118)][..],
            0xc0231a,
            "hooter-boss",
        ),
    ] {
        let mut part = Parts::new();
        part.add(&kit::lathe(profile, 48), facing);
        let part = Mesh::new(Geometry::custom(part.mesh()), set.stuff.paint(colour))
            .with_name(name)
            .with_cast_shadow(false);
        let node = kit::child(&mut set.scene, plate, part);
        set.probe_lit.push(node);
    }

    let at = on(0.42, 0.40, 0.0);
    let mut cap = Batch::new();
    cap.block(
        Vec3::new(0.24, 0.035, 0.24),
        0.008,
        at + Vec3::new(0.0, -0.02, 0.13),
        Quat::IDENTITY,
    );
    cap.block(
        Vec3::new(0.24, 0.20, 0.02),
        0.006,
        at + Vec3::new(0.0, 0.05, 0.012),
        Quat::IDENTITY,
    );
    // Rotary isolator switch dial on the wall switch box.
    let dial = Vec3::new(HOOTER.x + 0.36, 1.72, -WALL_Z + 0.115);
    cap.rod(dial, dial + Vec3::Z * 0.014, 0.038, 16);
    cap.block(
        Vec3::new(0.068, 0.016, 0.020),
        0.004,
        dial + Vec3::Z * 0.020,
        Quat::from_rotation_z(0.45),
    );
    set.trim(cap, set.stuff.matt(0x1b1c1d), "hooter-cap");
    let lens = kit::lathe(
        &[(0.100, 0.0), (0.098, 0.15), (0.080, 0.205), (0.0, 0.232)],
        36,
    );
    let beacon = set.scene.add(
        Mesh::new(
            Geometry::custom(lens),
            StandardMaterial::emissive_hex(0xff2a12, 0.0).with_roughness(0.2),
        )
        .with_name("hooter-beacon")
        .with_position(at + Vec3::new(0.0, 0.0, 0.13))
        .with_cast_shadow(false),
    );
    set.probe_lit.push(beacon);
    Ok((plate, beacon))
}
