//! The teal slide the player arrives on: through a breach in the right wall and down onto a
//! crash mat on the stage.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Kit, TubeSkin, bolts, hash, pipe, shash, sheet, tube};
use super::stage::{TUBE_RADIUS, tube_point};
use super::{HW, OPEN, STAGE_Y, Set, Z_APRON, Z_PROS, floor_y, plain};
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

    // A rusted lattice trestle carries the slide over the front aisle. Each leg seats cleanly
    // on whichever surface lies beneath it (stage boards behind `Z_APRON`, stalls floor ahead),
    // and the beam between them slopes as the tube does, right under it: the trestle stands along
    // the slide, not across it.
    let saddle = tube_point(0.5);
    let saddle_tan = (tube_point(0.51) - tube_point(0.49)).normalize();
    let across = Vec3::new(0.55, 0.0, 0.83).normalize();
    let legs = [-1.05_f32, 1.05].map(|off| {
        let over = saddle + across * off;
        let near = |t: f32| (tube_point(t) - over).with_y(0.0).length_squared();
        let t = (0..=60)
            .map(|k| 0.2 + k as f32 / 100.0)
            .min_by(|a, b| near(*a).total_cmp(&near(*b)))
            .unwrap_or(0.5);
        let way = (tube_point(t + 0.01) - tube_point(t - 0.01)).normalize();
        let under = tube_point(t).y - (TUBE_RADIUS + 0.16) / way.with_y(0.0).length();
        over.with_y(under)
    });
    let leg_base = |i: usize| {
        let top = legs[i];
        let x = top.x + across.x * (i as f32 - 0.5) * 0.9;
        let z = top.z + across.z * (i as f32 - 0.5) * 0.9;
        let fy = if z < Z_APRON { STAGE_Y } else { floor_y(z) };
        Vec3::new(x, fy, z)
    };
    for (i, top) in legs.iter().enumerate() {
        let base = leg_base(i);
        steel.rod(base, *top, 0.05, 8);
        steel.cuboid(base + Vec3::Y * 0.02, Vec3::new(0.32, 0.04, 0.32));
        for dx in [-0.11_f32, 0.11] {
            for dz in [-0.11_f32, 0.11] {
                steel.rod(
                    base + Vec3::new(dx, 0.035, dz),
                    base + Vec3::new(dx, 0.065, dz),
                    0.012,
                    6,
                );
            }
        }
    }
    let along_leg = |i: usize, f: f32| leg_base(i).lerp(legs[i], f);
    for k in 0..4 {
        let (f0, f1) = (k as f32 * 0.24 + 0.04, (k + 1) as f32 * 0.24 + 0.04);
        steel.rod(along_leg(0, f0), along_leg(1, f1), 0.022, 6);
        steel.rod(along_leg(1, f0), along_leg(0, f1), 0.022, 6);
        steel.rod(along_leg(0, f1), along_leg(1, f1), 0.022, 6);
    }
    // The beam under the tube, and the hoop that hangs in it by a short post.
    steel.rod(legs[0], legs[1], 0.055, 8);
    let saddle_rot = Quat::from_rotation_arc(Vec3::Z, saddle_tan);
    steel.append(
        &relic::core::torus_mesh(TUBE_RADIUS + 0.04, 0.032, 8, 48),
        Mat4::from_rotation_translation(saddle_rot, saddle),
        true,
    );
    let below = |tan: Vec3| tan * tan.y - Vec3::Y;
    let under = saddle + below(saddle_tan).normalize() * (TUBE_RADIUS + 0.05);
    steel.rod(legs[0].midpoint(legs[1]), under, 0.045, 8);
    // A steel collar band and hanger rod from the lintel hold the lower end.
    let low = tube_point(0.86);
    let low_tan = (tube_point(0.87) - tube_point(0.85)).normalize();
    steel.append(
        &relic::core::torus_mesh(TUBE_RADIUS + 0.035, 0.028, 8, 48),
        Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Z, low_tan), low),
        true,
    );
    steel.rod(
        low - below(low_tan).normalize() * (TUBE_RADIUS + 0.04),
        Vec3::new(low.x + 0.2, OPEN.1 + 0.3, Z_PROS - 0.42),
        0.014,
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
    // Jagged exposed masonry courses embedded tightly around the breach rim (no floating bricks).
    for k in 0..32 {
        let a = (k as f32 + shash(k, 41) * 0.28) / 32.0 * TAU;
        let r = 1.08 + 0.26 * hash(k, 42);
        let size = Vec3::new(0.14 + 0.06 * hash(k, 43), 0.072, 0.21 + 0.05 * hash(k, 44));
        bricks.cuboid_rot(
            centre + Vec3::new(-0.01 - 0.035 * hash(k, 45), a.sin() * r, a.cos() * r * 1.12),
            size,
            Quat::from_euler(
                relic::glam::EulerRot::XYZ,
                shash(k, 46) * 0.14,
                shash(k, 47) * 0.18,
                shash(k, 48) * 0.1,
            ),
        );
    }
    // Knocked-out bricks resting on the floor rubble below the breach.
    for k in 0..18 {
        let x = 5.65 + hash(k, 51) * 1.15;
        let z = -5.5 + hash(k, 52) * 2.1;
        bricks.cuboid_rot(
            Vec3::new(x, floor_y(z) + 0.04 + hash(k, 53) * 0.1, z),
            Vec3::new(0.215, 0.068, 0.105),
            Quat::from_euler(
                relic::glam::EulerRot::YXZ,
                hash(k, 54) * TAU,
                shash(k, 55) * 0.28,
                shash(k, 56) * 0.28,
            ),
        );
    }
    bricks.add(&mut set.scene, set.mats.brick, "breach-bricks");

    // The crash mat the slide ends on: two thick stitched-vinyl gym pads stacked slightly askew,
    // with vertical side walls so the upper mat seats solidly without hovering corners.
    let mut mat = Kit::new();
    let pad = |seed: u32| {
        const H: f32 = 0.155;
        let (hx, hz) = (1.22_f32, 0.88_f32);
        let top_h = move |a: f32, b: f32| {
            let rim = ((1.0 - a * a).max(0.0) * (1.0 - b * b).max(0.0)).powf(0.18);
            let quilt = ((a * 7.8).cos() * (b * 5.2).cos()).abs().powf(0.45);
            let hollow = 0.032 * (-((a * 1.4).powi(2) + (b * 1.4).powi(2))).exp();
            let slump = 0.012 * ((a * 2.3 + seed as f32).sin() + (b * 3.1).cos());
            H * (0.72 + 0.28 * rim) + (0.016 * quilt + slump - hollow) * rim
        };
        let mut p = Kit::new();
        p.append(
            &sheet(24, 18, move |u, v| {
                let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
                (Vec3::new(a * hx, top_h(a, b), -b * hz), [u * 2.4, v * 1.75])
            }),
            Mat4::IDENTITY,
            false,
        );
        // Perimeter stitched side walls down to y = 0.
        p.append(
            &sheet(48, 2, move |u, v| {
                let s = u * 4.0;
                let (a, b) = if s < 1.0 {
                    (-1.0 + 2.0 * s, -1.0)
                } else if s < 2.0 {
                    (1.0, -1.0 + 2.0 * (s - 1.0))
                } else if s < 3.0 {
                    (1.0 - 2.0 * (s - 2.0), 1.0)
                } else {
                    (-1.0, 1.0 - 2.0 * (s - 3.0))
                };
                let bulge = 1.0 + 0.025 * (v * std::f32::consts::PI).sin();
                (
                    Vec3::new(a * hx * bulge, v * top_h(a, b), -b * hz * bulge),
                    [s * 2.0, v * 0.3],
                )
            }),
            Mat4::IDENTITY,
            false,
        );
        p.into_meshes().remove(0)
    };
    mat.append(
        &pad(1),
        Mat4::from_rotation_translation(Quat::from_rotation_y(0.5), Vec3::new(2.1, STAGE_Y, -8.55)),
        false,
    );
    mat.append(
        &pad(2),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.6),
            Vec3::new(2.18, STAGE_Y + 0.145, -8.5),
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
