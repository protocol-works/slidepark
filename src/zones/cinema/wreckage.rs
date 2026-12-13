//! What came down and what was left behind: the sheet of ceiling under the roof hole and the
//! projectionist's film cans.

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet};
use super::{FALL, Set, floor_y, plain};

pub(super) fn build(set: &mut Set) {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let floor = floor_y(FALL.y);

    // Sheets of ceiling plaster lying where they landed across the wrecked seats, the laths
    // they were keyed to still nailed to their backs.
    let mut plaster = Kit::new();
    let mut laths = Kit::new();
    let slabs = [
        (
            c(FALL.x - 0.2, floor + 0.93, FALL.y + 0.2),
            Vec2::new(1.7, 1.25),
            (0.42, 0.3, 0.14),
        ),
        (
            c(FALL.x + 1.25, floor + 0.62, FALL.y + 0.75),
            Vec2::new(1.15, 0.9),
            (-0.2, 1.1, 0.95),
        ),
        (
            c(FALL.x - 1.3, floor + 0.75, FALL.y - 0.7),
            Vec2::new(0.9, 1.0),
            (0.75, -0.6, -0.2),
        ),
        (
            c(FALL.x + 0.5, floor + 1.02, FALL.y - 0.85),
            Vec2::new(0.8, 0.6),
            (-0.35, 2.0, 0.1),
        ),
        (
            c(-0.35, floor_y(1.9) + 0.05, 1.9),
            Vec2::new(0.7, 0.5),
            (0.03, 0.7, 0.02),
        ),
    ];
    for (k, (at, size, (pitch, yaw, roll))) in slabs.into_iter().enumerate() {
        let k = k as u32;
        let rot =
            Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
        plaster.cuboid_rot(at, Vec3::new(size.x, 0.05, size.y), rot);
        // A broken corner lying beside it.
        plaster.cuboid_rot(
            at + rot * Vec3::new(size.x * 0.62, -0.02, size.y * 0.3),
            Vec3::new(size.x * 0.22, 0.05, size.y * 0.35),
            rot * Quat::from_rotation_y(0.5 + hash(k, 300)) * Quat::from_rotation_x(0.2),
        );
        let count = (size.y / 0.085) as u32;
        for i in 0..count {
            if hash(k * 32 + i, 301) < 0.25 {
                continue;
            }
            let z = -size.y * 0.5 + (i as f32 + 0.5) * size.y / count as f32;
            let over = 0.1 + 0.5 * hash(k * 32 + i, 302).powi(3);
            laths.cuboid_rot(
                at + rot * Vec3::new(over * 0.5 * shash(k * 32 + i, 303).signum(), 0.031, z),
                Vec3::new(size.x + over, 0.009, 0.036),
                rot * Quat::from_rotation_y(shash(k * 32 + i, 304) * 0.03),
            );
        }
    }
    plaster.add(&mut set.scene, set.mats.plaster, "fallen-ceiling");
    // A joist came with it and lies from the seat backs down into the aisle.
    let (a, b) = (
        c(FALL.x - 1.2, floor + 1.12, FALL.y - 1.3),
        c(-0.75, floor_y(2.0) + 0.14, 2.0),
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
