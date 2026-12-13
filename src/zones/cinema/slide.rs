//! The teal slide the player arrives on: through a breach in the right wall and down onto a
//! crash mat on the stage.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, tube};
use super::stage::{TUBE_RADIUS, tube_point};
use super::{HW, OPEN, STAGE_Y, Set, Z_PROS, plain};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The teal slide: faded plastic sections on steel hoops, through a breach in the right wall
/// and down onto a crash mat on the stage.
pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    const SECTIONS: u32 = 5;
    // Decades of dust on top, runs of dirty water down the sides and silt along the bottom.
    let skin = ctx.texture(&mut set.scene, "tube_teal_albedo.jpg", TexKind::Color)?;
    let wear = ctx.texture(&mut set.scene, "tube_roughness.jpg", TexKind::Data)?;
    let around = 1.0 / (TAU * TUBE_RADIUS);
    let plastic = |shade: f32, slip: f32| {
        StandardMaterial::new([shade, shade, shade * 0.97], 0.0, 1.0)
            .with_rim(0.0)
            .with_albedo_map(skin)
            .with_roughness_map(wear)
            .with_uv_scale(around, around)
            .with_uv_offset(0.0, slip)
            .with_clearcoat(0.12, 0.55)
            .with_double_sided(true)
    };
    let mut steel = Kit::new();
    for i in 0..SECTIONS {
        let (t0, t1) = (i as f32 / SECTIONS as f32, (i + 1) as f32 / SECTIONS as f32);
        let points: Vec<Vec3> = (0..=8)
            .map(|k| tube_point(t0 + (t1 - t0) * k as f32 / 8.0))
            .collect();
        let shade = if i % 2 == 0 { 0.6 } else { 0.74 };
        set.add_probe_lit(
            Mesh::new(
                Geometry::custom(tube(&points, TUBE_RADIUS, 44)),
                plastic(shade, i as f32 * 0.37),
            )
            .with_name("teal-slide")
            .with_cast_shadow(false),
        );
        // A hoop at each joint.
        let at = tube_point(t1);
        let tangent = (tube_point((t1 + 0.01).min(1.0)) - tube_point(t1 - 0.01)).normalize();
        steel.append(
            &relic::core::torus_mesh(TUBE_RADIUS + 0.035, 0.045, 10, 48),
            Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, tangent), at),
            true,
        );
    }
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
    mat.cuboid_rot(
        Vec3::new(2.1, STAGE_Y + 0.09, -8.55),
        Vec3::new(2.5, 0.18, 1.8),
        Quat::from_rotation_y(0.5),
    );
    mat.cuboid_rot(
        Vec3::new(2.2, STAGE_Y + 0.27, -8.5),
        Vec3::new(2.4, 0.18, 1.7),
        Quat::from_rotation_y(0.62),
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
        0x7fd8c8,
        1.6,
        6.0,
    ));
    Ok(())
}
