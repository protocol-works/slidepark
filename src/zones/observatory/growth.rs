//! What the weather did once the slit was left open: runs, damp and moss on the stone, dead
//! leaves on the floor and ivy coming down the wall.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, Rng};
use super::shell::STAIR;
use super::{ROOM_RADIUS, SLIDE_ANGLE, SLIT_ANGLE, Set, WALL_TOP, dir, wall_point};
use crate::assets::TexKind;
use crate::zone::BuildResult;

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

/// Dead leaves blown in through the slit, and ivy coming down the wall below it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    grime(set)?;
    let leaves = set
        .ctx
        .texture(&mut set.scene, "leaves.png", TexKind::Color)?;
    let material = StandardMaterial::from_hex(0xffffff)
        .with_roughness(0.8)
        .with_albedo_map(leaves)
        .with_alpha_cutoff(0.5)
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
    for strand in 0..9 {
        let mut a = SLIT_ANGLE + (strand as f32 - 4.0) * 0.045 + rng.jitter(0.02);
        let length = rng.range(1.0, 2.6);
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
