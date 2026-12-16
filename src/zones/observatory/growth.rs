//! What the weather did once the slit was left open: runs, damp and moss on the stone, dead
//! leaves on the floor and ivy coming down the wall.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, Rng};
use super::shell::STAIR;
use super::{ROOM_RADIUS, SLIDE_ANGLE, SLIT_ANGLE, Set, WALL_TOP, dir, wall_point};
use crate::assets::TexKind;
use crate::zone::{BuildResult, Collider};

/// Dirt on the wall: one sheet wrapped round the room just proud of the stone, leaving the
/// slide's portal clear.
fn grime(set: &mut Set<'_, '_>) -> BuildResult<()> {
    const PORTAL: f32 = 0.27;
    let stains = set
        .ctx
        .texture(&mut set.scene, "grime.png", TexKind::Color)?;
    let (a0, a1) = (SLIDE_ANGLE + PORTAL, SLIDE_ANGLE + TAU - PORTAL);
    let mut sheet = Batch::new();
    sheet.at(
        &kit::wall_card(
            ROOM_RADIUS - 0.012,
            (a0, a1),
            (0.0, WALL_TOP),
            [a0 / TAU, 0.0, a1 / TAU, 1.0],
        ),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // Lightmapped like the stone it lies on; it must not shade it.
    sheet.spawn(
        &mut set.scene,
        StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.95)
            .with_albedo_map(stains)
            .transparent(0.999)
            .with_depth_write(false),
        "wall-grime",
        false,
    );
    Ok(())
}

/// Dirt on the floor: mould and litter against the wall, stains, bird lime under the slit.
fn floor_dirt(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let dirt = set
        .ctx
        .texture(&mut set.scene, "floorgrime.png", TexKind::Color)?;
    let mut sheet = Batch::new();
    sheet.at(&kit::card(10.4, 10.4), Vec3::Y * 0.004, Quat::IDENTITY);
    sheet.spawn(
        &mut set.scene,
        StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.95)
            .with_albedo_map(dirt)
            .transparent(0.999)
            .with_depth_write(false),
        "floor-dirt",
        false,
    );
    Ok(())
}

/// What was stacked against the wall and never collected: crates under a tarpaulin, a coil of
/// cable, a broom and a length of pipe.
fn store(set: &mut Set<'_, '_>) {
    const AT: f32 = 1.62;
    let yaw = Quat::from_rotation_y(-AT + 0.12);
    let base = wall_point(AT, 4.35, 0.0);
    let mut wood = Batch::new();
    let mut slats = |centre: Vec3, size: Vec3, turn: Quat| {
        wood.cuboid(size, centre, turn);
        // Battens round the edges, so it reads as a crate and not a block.
        for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            wood.cuboid(
                Vec3::new(0.05, size.y + 0.012, 0.05),
                centre + turn * Vec3::new(sx * size.x * 0.5, 0.0, sz * size.z * 0.5),
                turn,
            );
        }
        for sy in [-1.0_f32, 1.0] {
            wood.cuboid(
                Vec3::new(size.x + 0.02, 0.05, size.z + 0.02),
                centre + Vec3::Y * (sy * (size.y * 0.5 - 0.03)),
                turn,
            );
        }
    };
    slats(base + Vec3::Y * 0.26, Vec3::new(0.5, 0.52, 0.7), yaw);
    slats(
        base + yaw * Vec3::new(0.0, 0.0, 0.78) + Vec3::Y * 0.21,
        Vec3::new(0.5, 0.42, 0.6),
        yaw * Quat::from_rotation_y(0.1),
    );
    slats(
        base + yaw * Vec3::new(0.02, 0.0, 0.1) + Vec3::Y * 0.7,
        Vec3::new(0.44, 0.36, 0.5),
        yaw * Quat::from_rotation_y(-0.22),
    );
    set.solid(wood, set.mats.wood.with_color_hex(0x8f8474), "store-crates");

    // The tarpaulin: a sagging sheet over the low crate, hanging down its open side.
    let mut tarp = Batch::new();
    let over = base + yaw * Vec3::new(0.0, 0.0, 0.78);
    tarp.at(
        &kit::curled(0.78, 0.8, [0.0, 0.0, 1.0, 1.0], -0.5, 0.0),
        over + yaw * Vec3::new(-0.1, 0.0, 0.0) + Vec3::Y * 0.44,
        yaw * Quat::from_rotation_y(std::f32::consts::PI),
    );
    set.solid(
        tarp,
        StandardMaterial::from_hex(0x27322a)
            .with_roughness(0.62)
            .with_double_sided(true),
        "store-tarp",
    );

    // A coil of cable on the floor, a broom and a pipe against the wall.
    let mut dark = Batch::new();
    let coil = base + yaw * Vec3::new(-0.75, 0.0, -0.35);
    for k in 0..5 {
        dark.at(
            &torus_mesh(0.2 + (k % 2) as f32 * 0.012, 0.014, 6, 28),
            coil + Vec3::Y * (0.016 + k as f32 * 0.027),
            Quat::from_rotation_x(FRAC_PI_2 + (k as f32 * 1.7).sin() * 0.04),
        );
    }
    set.detail(
        dark,
        StandardMaterial::from_hex(0x15130f).with_roughness(0.55),
        "store-cable",
    );
    let mut sticks = Batch::new();
    let lean = wall_point(AT - 0.2, ROOM_RADIUS - 0.06, 1.5);
    let foot = wall_point(AT - 0.21, ROOM_RADIUS - 0.5, 0.0);
    sticks.rod(foot, lean, 0.014, 8);
    sticks.cuboid(
        Vec3::new(0.3, 0.07, 0.06),
        foot + Vec3::Y * 0.035,
        Quat::from_rotation_y(-AT),
    );
    sticks.rod(
        wall_point(AT + 0.32, ROOM_RADIUS - 0.42, 0.0),
        wall_point(AT + 0.3, ROOM_RADIUS - 0.07, 1.9),
        0.022,
        10,
    );
    set.detail(
        sticks,
        set.mats.rust.with_color_hex(0xa09484),
        "store-tools",
    );
    set.colliders.push(Collider::cuboid_yaw(
        base + yaw * Vec3::new(0.0, 0.0, 0.38) + Vec3::Y * 0.45,
        Vec3::new(0.6, 0.9, 1.5),
        -AT + 0.12,
    ));
}

/// Dead leaves blown in through the slit, and ivy coming down the wall below it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    grime(set)?;
    floor_dirt(set)?;
    store(set);
    let leaves = set
        .ctx
        .texture(&mut set.scene, "leaves.png", TexKind::Color)?;
    let material = StandardMaterial::from_hex(0xffffff)
        .with_roughness(0.8)
        .with_albedo_map(leaves)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true)
        .with_translucency(0.3, 0xe0b060)
        .with_double_sided(true);
    let mut rng = Rng::new(9);
    let leaf = |rng: &mut Rng, row: f32| {
        let k = (rng.unit() * 3.999).floor();
        let size = rng.range(0.06, 0.12);
        kit::curled(
            size,
            size,
            [k * 0.25, row, k * 0.25 + 0.25, row + 0.5],
            size * rng.range(0.1, 0.45),
            rng.range(0.0, TAU),
        )
    };
    let mut litter = Batch::new();
    let towards = dir(SLIT_ANGLE);
    let across = dir(SLIT_ANGLE + FRAC_PI_2);
    let mut placed = 0;
    while placed < 300 {
        // Thick under the slit and against the wall below it, thinning into the room.
        let p = if placed % 4 == 0 {
            wall_point(rng.range(0.0, TAU), rng.range(4.4, 4.92), 0.0)
        } else {
            let reach = 4.85 - rng.unit().powi(2) * 4.6;
            towards * reach + across * (rng.jitter(1.0) + rng.jitter(1.0)) * (1.2 - reach * 0.1)
        };
        let radius = p.length();
        let behind_desk = (0.28..1.05).contains(&p.z.atan2(p.x)) && radius > 4.1;
        if radius > 4.93 || radius < 0.72 || STAIR.contains(p.x, p.z) || behind_desk {
            continue;
        }
        placed += 1;
        let mesh = leaf(&mut rng, 0.0);
        litter.at(
            &mesh,
            p + Vec3::Y * (0.006 + rng.range(0.0, 0.012)),
            Quat::from_rotation_y(rng.range(0.0, TAU))
                * Quat::from_rotation_x(rng.jitter(0.22))
                * Quat::from_rotation_z(rng.jitter(0.22)),
        );
    }
    set.overlay(litter, material, "leaf-litter");

    let mut ivy = Batch::new();
    let mut stems = Batch::new();
    for strand in 0..15 {
        let mut a = SLIT_ANGLE + (strand as f32 - 7.0) * 0.038 + rng.jitter(0.018);
        let length = rng.range(0.8, 2.8);
        let mut y = 3.95;
        let mut points = Vec::new();
        while y > 3.95 - length {
            // Over the ring girder and cornice, then flat down the wall.
            let r = if y > 3.0 {
                ROOM_RADIUS - 0.2
            } else {
                ROOM_RADIUS - 0.035
            };
            let at = wall_point(a, r, y);
            points.push(at);
            for side in [-1.0_f32, 1.0] {
                if rng.unit() < 0.2 {
                    continue;
                }
                let facing = (-dir(a)
                    + Vec3::new(rng.jitter(0.5), rng.jitter(0.5), rng.jitter(0.5)))
                .normalize();
                let mesh = leaf(&mut rng, 0.5);
                ivy.at(
                    &mesh,
                    at + dir(a + FRAC_PI_2) * (side * rng.range(0.03, 0.07)) - dir(a) * 0.012
                        + Vec3::Y * rng.jitter(0.03),
                    Quat::from_axis_angle(facing, rng.range(0.0, TAU)) * kit::upright(facing),
                );
            }
            a += rng.jitter(0.012);
            y -= 0.075;
        }
        if points.len() > 2 {
            stems.at(
                &kit::pipe(&points, 0.004, 4, false),
                Vec3::ZERO,
                Quat::IDENTITY,
            );
        }
    }
    set.overlay(ivy, material, "ivy");
    set.detail(
        stems,
        StandardMaterial::from_hex(0x2b2418).with_roughness(0.9),
        "ivy-stems",
    );
    Ok(())
}
