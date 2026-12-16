//! The teal slide the player arrives on: through a breach in the right wall and down onto a
//! crash mat on the stage.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Kit, TubeSkin, bolts, hash, pipe, shash, sheet, tube};
use super::stage::{TUBE_RADIUS, tube_point};
use super::{HW, OPEN, STAGE_Y, Set, Z_PROS, plain};
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The teal slide: faded plastic sections on steel hoops, through a breach in the right wall
/// and down onto a crash mat on the stage.
pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    const SECTIONS: u32 = 5;
    const TEAL: u32 = 0x5f9e96;
    let skin = TubeSkin::load(&mut set.scene, ctx, "teal")?;
    let length: f32 = (0..40)
        .map(|k| (tube_point((k + 1) as f32 / 40.0) - tube_point(k as f32 / 40.0)).length())
        .sum::<f32>()
        / SECTIONS as f32;
    let mut flanges = Kit::new();
    let mut steel = Kit::new();
    for i in 0..SECTIONS {
        let (t0, t1) = (i as f32 / SECTIONS as f32, (i + 1) as f32 / SECTIONS as f32);
        let points: Vec<Vec3> = (0..=8)
            .map(|k| tube_point(t0 + (t1 - t0) * k as f32 / 8.0))
            .collect();
        set.add_probe_lit(
            Mesh::new(
                Geometry::custom(pipe(&points, TUBE_RADIUS, 48)),
                skin.wall(0xa8d4cc, i, length, 0.95),
            )
            .with_name("teal-slide"),
        );
        // A pair of bolted flanges at each joint, and a stiffening rib mid-section.
        for (t, fat) in [(t1, 0.05), (t1 - 0.012, 0.05), ((t0 + t1) * 0.5, 0.028)] {
            let at = tube_point(t);
            let tangent = (tube_point((t + 0.01).min(1.0)) - tube_point(t - 0.01)).normalize();
            flanges.append(
                &relic::core::torus_mesh(TUBE_RADIUS + fat * 0.8, fat, 10, 72),
                Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, tangent), at),
                true,
            );
        }
        let at = tube_point(t1 - 0.006);
        let tangent = (tube_point((t1 + 0.01).min(1.0)) - tube_point(t1 - 0.02)).normalize();
        bolts(
            &mut steel,
            at,
            Quat::from_rotation_arc(Vec3::Z, tangent),
            TUBE_RADIUS + 0.075,
            18,
        );
    }
    for node in flanges.add(&mut set.scene, skin.painted(TEAL), "slide-flanges") {
        set.probe_lit.push(node);
    }
    // The riveted steel sleeve the tube comes through the wall in.
    let collar: Vec<Vec3> = (0..=5)
        .map(|k| tube_point(0.17 + 0.13 * k as f32 / 5.0))
        .collect();
    set.add_probe_lit(
        Mesh::new(
            Geometry::custom(tube(&collar, TUBE_RADIUS + 0.03, 48)),
            set.mats.rust.with_double_sided(true),
        )
        .with_name("slide-sleeve"),
    );
    // The dark inside, a little way up from the open end.
    let plug_at = tube_point(0.45);
    let plug_dir = (tube_point(0.46) - tube_point(0.44)).normalize();
    set.add_probe_lit(
        Mesh::new(
            CylinderGeometry::new(TUBE_RADIUS - 0.01, TUBE_RADIUS - 0.01, 0.04, 28),
            plain(0x000000, 1.0),
        )
        .with_name("slide-dark")
        .with_position(plug_at)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, plug_dir))
        .with_cast_shadow(false),
    );

    // A rusted lattice trestle carries the slide over the front aisle.
    let saddle = tube_point(0.5);
    let foot_y = 0.0;
    let across = Vec3::new(0.55, 0.0, 0.83);
    let legs = [saddle - across * 1.05, saddle + across * 1.05];
    for (i, leg) in legs.iter().enumerate() {
        let top = *leg - Vec3::Y * 0.2;
        let foot = Vec3::new(
            leg.x + across.x * (i as f32 - 0.5) * 0.9,
            foot_y,
            leg.z + across.z * (i as f32 - 0.5) * 0.9,
        );
        steel.rod(foot, top, 0.05, 8);
        steel.cuboid(foot + Vec3::Y * 0.02, Vec3::new(0.3, 0.04, 0.3));
    }
    let foot = |i: usize, f: f32| {
        let leg = legs[i];
        let base = Vec3::new(
            leg.x + across.x * (i as f32 - 0.5) * 0.9,
            foot_y,
            leg.z + across.z * (i as f32 - 0.5) * 0.9,
        );
        base.lerp(leg - Vec3::Y * 0.2, f)
    };
    for k in 0..4 {
        let (f0, f1) = (k as f32 * 0.24 + 0.04, (k + 1) as f32 * 0.24 + 0.04);
        steel.rod(foot(0, f0), foot(1, f1), 0.022, 6);
        steel.rod(foot(1, f0), foot(0, f1), 0.022, 6);
        steel.rod(foot(0, f1), foot(1, f1), 0.022, 6);
    }
    steel.rod(legs[0] - Vec3::Y * 0.2, legs[1] - Vec3::Y * 0.2, 0.05, 8);
    // A strap from the lintel holds the lower end.
    let low = tube_point(0.86);
    steel.rod(
        low + Vec3::Y * 0.9,
        Vec3::new(low.x + 0.2, OPEN.1 + 0.3, Z_PROS - 0.42),
        0.012,
        6,
    );
    let nodes = steel.add(
        &mut set.scene,
        set.mats.rust.with_color_hex(0xb0a8a0),
        "slide-steel",
    );
    set.probe_lit.extend(nodes);

    // The breach: a dark hole in the wall, ringed by broken brick.
    let wall_at = tube_point(0.2);
    let centre = Vec3::new(HW, wall_at.y + 0.05, wall_at.z - 0.15);
    let mut hole = Kit::new();
    let mut ring = Vec::new();
    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        let r = 1.25 + 0.3 * hash(k, 31);
        ring.push(centre + Vec3::new(-0.012, a.sin() * r, a.cos() * r * 1.15));
    }
    for k in 0..20 {
        let (a, b) = (ring[k], ring[(k + 1) % 20]);
        hole.quad([centre - Vec3::X * 0.012, a, b, b], Vec3::NEG_X);
    }
    for node in hole.add(&mut set.scene, plain(0x020202, 1.0), "breach") {
        set.probe_lit.push(node);
    }
    let mut bricks = Kit::new();
    for k in 0..46 {
        let a = hash(k, 41) * TAU;
        let r = 1.2 + 0.55 * hash(k, 42);
        let size = Vec3::new(0.12 + 0.1 * hash(k, 43), 0.07, 0.2 + 0.05 * hash(k, 44));
        bricks.cuboid_rot(
            centre + Vec3::new(-0.02 - 0.1 * hash(k, 45), a.sin() * r, a.cos() * r * 1.15),
            size,
            Quat::from_euler(
                relic::glam::EulerRot::XYZ,
                a + shash(k, 46) * 0.5,
                shash(k, 47) * 0.4,
                shash(k, 48) * 0.3,
            ),
        );
    }
    bricks.add(&mut set.scene, set.mats.brick, "breach-bricks");

    // The crash mat the slide ends on, two thick and knocked askew.
    let mut mat = Kit::new();
    let pad = |seed: u32| {
        sheet(28, 20, move |u, v| {
            let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            // A stuffed vinyl pad: soft pillowed edges, gentle quilting, and a landing hollow.
            let edge = ((1.0 - a * a).max(0.0) * (1.0 - b * b).max(0.0)).powf(0.38);
            let quilt = ((a * 7.8).cos() * (b * 5.2).cos()).abs().powf(0.45);
            let hollow = 0.045 * (-((a * 1.4).powi(2) + (b * 1.4).powi(2))).exp();
            let slump = 0.022 * ((a * 2.3 + seed as f32).sin() + (b * 3.1).cos());
            (
                Vec3::new(
                    a * 1.25,
                    edge * (0.165 + 0.025 * quilt + slump - hollow),
                    -b * 0.9,
                ),
                [u * 2.5, v * 1.8],
            )
        })
    };
    mat.append(
        &pad(1),
        Mat4::from_rotation_translation(Quat::from_rotation_y(0.5), Vec3::new(2.1, STAGE_Y, -8.55)),
        false,
    );
    mat.append(
        &pad(2),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.62) * Quat::from_rotation_z(0.03),
            Vec3::new(2.2, STAGE_Y + 0.17, -8.5),
        ),
        false,
    );
    mat.add(&mut set.scene, set.mats.mat, "crash-mat");
    set.colliders.push(Collider::cuboid_yaw(
        Vec3::new(2.15, STAGE_Y + 0.18, -8.52),
        Vec3::new(2.45, 0.36, 1.75),
        0.56,
    ));
    // The low end of the tube is solid; higher up it is out of reach.
    for t in [0.78_f32, 0.9, 1.0] {
        let p = tube_point(t);
        set.colliders
            .push(Collider::cuboid_yaw(p, Vec3::new(1.5, 1.7, 1.0), 0.75));
    }
    // The slide carries a little of the evening in with it.
    set.baked.points.push(PointLight::new(
        centre + Vec3::new(-0.9, -0.3, 0.2),
        0xd8d4c8,
        0.9,
        6.0,
    ));
    Ok(())
}
