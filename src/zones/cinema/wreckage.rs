//! What came down and what was left behind: the sheet of ceiling under the roof hole and the
//! projectionist's film cans.

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet};
use super::{FALL, Set, floor_y, plain};

pub(super) fn build(set: &mut Set) {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let floor = floor_y(FALL.y);

    // Sheets of ceiling plaster resting on the rubble mound where the roof gave way,
    // seated cleanly over the cleared seat footprint so upright seats never pierce them.
    let mut plaster = Kit::new();
    let mut laths = Kit::new();
    let slabs = [
        (
            c(FALL.x - 0.2, floor + 0.56, FALL.y + 0.2),
            Vec2::new(1.65, 1.2),
            (0.24, 0.3, 0.1),
        ),
        (
            c(FALL.x + 1.2, floor + 0.42, FALL.y + 0.72),
            Vec2::new(1.1, 0.88),
            (-0.18, 1.05, 0.48),
        ),
        (
            c(FALL.x - 1.25, floor + 0.48, FALL.y - 0.65),
            Vec2::new(0.88, 0.96),
            (0.42, -0.6, -0.16),
        ),
        (
            c(FALL.x + 0.45, floor + 0.54, FALL.y - 0.75),
            Vec2::new(0.78, 0.58),
            (-0.24, 1.9, 0.08),
        ),
        (
            c(-0.35, floor_y(1.9) + 0.04, 1.9),
            Vec2::new(0.7, 0.5),
            (0.03, 0.7, 0.02),
        ),
    ];
    for (k, (at, size, (pitch, yaw, roll))) in slabs.into_iter().enumerate() {
        let k = k as u32;
        let rot =
            Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
        plaster.cuboid_rot(at, Vec3::new(size.x, 0.05, size.y), rot);
        // A broken corner lying beside it, clamped above the floor.
        let mut corner_at = at + rot * Vec3::new(size.x * 0.58, -0.02, size.y * 0.28);
        corner_at.y = corner_at.y.max(floor_y(corner_at.z) + 0.04);
        plaster.cuboid_rot(
            corner_at,
            Vec3::new(size.x * 0.22, 0.05, size.y * 0.35),
            rot * Quat::from_rotation_y(0.5 + hash(k, 300)) * Quat::from_rotation_x(0.16),
        );
        let count = (size.y / 0.085) as u32;
        for i in 0..count {
            if hash(k * 32 + i, 301) < 0.25 {
                continue;
            }
            let z = -size.y * 0.5 + (i as f32 + 0.5) * size.y / count as f32;
            let over = 0.08 + 0.32 * hash(k * 32 + i, 302).powi(3);
            laths.cuboid_rot(
                at + rot * Vec3::new(over * 0.5 * shash(k * 32 + i, 303).signum(), 0.031, z),
                Vec3::new(size.x + over, 0.009, 0.036),
                rot * Quat::from_rotation_y(shash(k * 32 + i, 304) * 0.03),
            );
        }
    }
    plaster.add(&mut set.scene, set.mats.plaster, "fallen-ceiling");
    // A joist came with it and lies from the rubble mound down into the aisle.
    let (a, b) = (
        c(FALL.x - 0.85, floor + 0.72, FALL.y - 0.55),
        c(-0.72, floor_y(2.0) + 0.11, 2.0),
    );
    let along = (b - a).normalize();
    laths.cuboid_rot(
        (a + b) * 0.5,
        Vec3::new(0.075, 0.19, (b - a).length()),
        Quat::from_rotation_arc(Vec3::Z, along) * Quat::from_rotation_z(0.5),
    );
    laths.add(
        &mut set.scene,
        set.mats.boards.with_color_hex(0xa89880),
        "fallen-laths",
    );

    // Film cans by the stage steps, one sprung open with its reel run out across the floor.
    let mut cans = Kit::new();
    let base = c(-1.9, 0.0, -5.35);
    for (k, (dx, dz, y)) in [
        (0.0_f32, 0.0_f32, 0.0_f32),
        (0.03, -0.02, 0.046),
        (-0.02, 0.03, 0.092),
        (0.47, 0.12, 0.0),
        (0.5, 0.1, 0.046),
        (-0.3, 0.42, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        let r = if k == 5 { 0.185 } else { 0.19 };
        cans.drum(base + c(dx, y, dz), r, r, 0.042, 28);
        cans.drum(base + c(dx, y + 0.042, dz), r * 0.985, r * 0.94, 0.003, 28);
    }
    let nodes = cans.add(
        &mut set.scene,
        set.mats.rust.with_color_hex(0xc0beb8),
        "film-cans",
    );
    set.probe_lit.extend(nodes);
    let ribbon = sheet(90, 1, |u, v| {
        let s = u * 2.6;
        let p = base
            + c(
                -0.3 + s * 0.9 + 0.25 * (s * 4.2).sin(),
                0.006 + 0.035 * (s * 9.0).sin().abs() * (1.0 - u * 0.5),
                0.42 + 0.3 * (s * 2.6).sin() + 0.14 * (s * 7.0).cos(),
            );
        (
            p + Vec3::new(0.0, 0.012 * (s * 6.0).sin(), 0.035) * (v - 0.5),
            [u * 20.0, v],
        )
    });
    let mut film = Kit::new();
    film.append(&ribbon, Mat4::IDENTITY, false);
    let nodes = film.add(
        &mut set.scene,
        plain(0x16100c, 0.22).with_double_sided(true),
        "film-ribbon",
    );
    set.probe_lit.extend(nodes);
}
