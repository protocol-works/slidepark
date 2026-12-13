//! The side exit: the doorway and its lobby, the coral slide mouth and the EXIT sign.

use super::meshkit::{Kit, tube};
use super::shell::DOOR;
use super::stage::TUBE_RADIUS;
use super::{DOOR_Z, HW, Set, plain};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};
use relic::prelude::*;

/// The side exit: a doorway through the left wall with the coral slide pushed into it.
pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (z0, z1) = (DOOR_Z - DOOR.0, DOOR_Z + DOOR.0);
    let (depth, back) = (-HW - 0.4, -HW - 2.6);

    // Reveals through the wall, then a small tiled lobby.
    let mut plaster = Kit::new();
    plaster.quad(
        [
            c(-HW, 0.0, z0),
            c(depth, 0.0, z0),
            c(depth, DOOR.1, z0),
            c(-HW, DOOR.1, z0),
        ],
        Vec3::Z,
    );
    plaster.quad(
        [
            c(-HW, 0.0, z1),
            c(depth, 0.0, z1),
            c(depth, DOOR.1, z1),
            c(-HW, DOOR.1, z1),
        ],
        Vec3::NEG_Z,
    );
    plaster.quad(
        [
            c(-HW, DOOR.1, z0),
            c(depth, DOOR.1, z0),
            c(depth, DOOR.1, z1),
            c(-HW, DOOR.1, z1),
        ],
        Vec3::NEG_Y,
    );
    plaster.add(&mut set.scene, set.mats.plaster, "exit-reveal");
    let mut tile = Kit::new();
    let (l0, l1, top) = (z0 - 0.5, z1 + 0.5, 2.7001);
    tile.quad(
        [
            c(-HW, 0.0, l0),
            c(back, 0.0, l0),
            c(back, 0.0, l1),
            c(-HW, 0.0, l1),
        ],
        Vec3::Y,
    );
    tile.quad(
        [
            c(depth, 0.0, l0),
            c(back, 0.0, l0),
            c(back, top, l0),
            c(depth, top, l0),
        ],
        Vec3::Z,
    );
    tile.quad(
        [
            c(depth, 0.0, l1),
            c(back, 0.0, l1),
            c(back, top, l1),
            c(depth, top, l1),
        ],
        Vec3::NEG_Z,
    );
    // The back wall, broken out around the slide that passes through it.
    let bore = Vec3::new(back, 1.0, DOOR_Z);
    let rim = |k: u32| {
        let a = k as f32 / 32.0 * std::f32::consts::TAU;
        let (sin, cos) = a.sin_cos();
        let reach = 1.0 / sin.abs().max(cos.abs());
        let ragged = 0.9 + 0.05 * super::meshkit::hash(k, 240);
        (
            bore + Vec3::new(0.0, sin * ragged, cos * ragged),
            Vec3::new(
                back,
                (1.0 + sin * reach * 1.7).clamp(0.0, top),
                (DOOR_Z + cos * reach * 1.45).clamp(l0, l1),
            ),
        )
    };
    for k in 0..32 {
        let ((i0, o0), (i1, o1)) = (rim(k), rim(k + 1));
        tile.quad([i1, i0, o0, o1], Vec3::X);
    }
    tile.quad(
        [
            c(back, 2.7, l0),
            c(back, 2.7, l1),
            c(back, top, l1),
            c(back, top, l0),
        ],
        Vec3::X,
    );
    tile.quad(
        [
            c(depth, top, l0),
            c(back, top, l0),
            c(back, top, l1),
            c(depth, top, l1),
        ],
        Vec3::NEG_Y,
    );
    // The back of the auditorium wall, beside and above the opening.
    tile.quad(
        [
            c(depth, 0.0, l0),
            c(depth, 0.0, z0),
            c(depth, top, z0),
            c(depth, top, l0),
        ],
        Vec3::NEG_X,
    );
    tile.quad(
        [
            c(depth, 0.0, z1),
            c(depth, 0.0, l1),
            c(depth, top, l1),
            c(depth, top, z1),
        ],
        Vec3::NEG_X,
    );
    tile.quad(
        [
            c(depth, DOOR.1, z0),
            c(depth, DOOR.1, z1),
            c(depth, top, z1),
            c(depth, top, z0),
        ],
        Vec3::NEG_X,
    );
    tile.add(&mut set.scene, set.mats.tile, "exit-lobby");

    // Architrave, one leaf swung back against the wall, the other leaning where it fell.
    let mut wood = Kit::new();
    wood.span(c(-HW, 0.0, z0 - 0.14), c(-HW + 0.06, DOOR.1 + 0.14, z0));
    wood.span(c(-HW, 0.0, z1), c(-HW + 0.06, DOOR.1 + 0.14, z1 + 0.14));
    wood.span(c(-HW, DOOR.1, z0), c(-HW + 0.06, DOOR.1 + 0.14, z1));
    let leaf = Vec3::new(0.05, 2.08, 0.92);
    wood.cuboid_rot(
        c(-HW + 0.16, 1.05, z1 + 0.6),
        leaf,
        Quat::from_rotation_y(0.13),
    );
    wood.cuboid_rot(
        c(-HW + 0.32, 0.98, z0 - 0.72),
        leaf,
        Quat::from_rotation_z(-0.26) * Quat::from_rotation_y(-0.08),
    );
    for (zc, lean) in [(z1 + 0.6, 0.0_f32), (z0 - 0.72, 0.18)] {
        for (py, ph) in [(0.5, 0.62), (1.5, 0.9)] {
            wood.cuboid_rot(
                c(-HW + 0.2 + lean * (2.0 - py) * 0.9, py, zc),
                Vec3::new(0.03, ph, 0.62),
                Quat::from_rotation_z(-lean * 1.45),
            );
        }
    }
    wood.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0xd0c0b0),
        "exit-door",
    );
    set.colliders.push(Collider::aabb(
        c(-HW, 0.0, z0 - 1.25),
        c(-HW + 0.6, 1.9, z0 - 0.2),
    ));

    // The coral slide: its lip just inside the doorway, then away through the lobby wall and
    // down the hill. Out there the low sun is on it, so the far sections glow through their
    // dirt while the near ones are lit only by the room.
    let mouth = c(-HW - 0.25, 1.0, DOOR_Z);
    let skin = ctx.texture(&mut set.scene, "tube_coral_albedo.jpg", TexKind::Color)?;
    let wear = ctx.texture(&mut set.scene, "tube_roughness.jpg", TexKind::Data)?;
    let shine = ctx.texture(&mut set.scene, "tube_coral_glow.jpg", TexKind::Color)?;
    let around = 1.0 / (std::f32::consts::TAU * TUBE_RADIUS);
    let run = |s: f32| {
        let d = (s - 2.3).max(0.0);
        mouth + Vec3::new(-s, -0.09 * d * d, -0.07 * d * d)
    };
    let glows = [0.0_f32, 0.02, 0.08, 0.2, 0.36, 0.5, 0.6, 0.6];
    let mut steel = Kit::new();
    let mut seams = Kit::new();
    for (i, glow) in glows.into_iter().enumerate() {
        let s0 = i as f32;
        let points: Vec<Vec3> = (0..=6).map(|k| run(s0 + k as f32 / 6.0)).collect();
        let shade = if i % 2 == 0 { 0.9 } else { 0.74 };
        let node = set.add_probe_lit(
            Mesh::new(
                Geometry::custom(tube(&points, TUBE_RADIUS, 48)),
                StandardMaterial::new([shade, shade, shade], 0.0, 1.0)
                    .with_rim(0.0)
                    .with_albedo_map(skin)
                    .with_roughness_map(wear)
                    .with_emissive_map(shine)
                    .with_uv_scale(around, around)
                    .with_uv_offset(0.0, i as f32 * 0.29)
                    .with_clearcoat(0.15, 0.5)
                    .with_double_sided(true),
            )
            .with_name("coral-slide")
            .with_cast_shadow(false),
        );
        set.glow([node], glow);
        let at = run(s0);
        let facing = Quat::from_rotation_arc(Vec3::Z, (run(s0 + 0.05) - at).normalize());
        steel.append(
            &relic::core::torus_mesh(TUBE_RADIUS + 0.035, 0.045, 10, 64),
            Mat4::from_rotation_translation(facing, at),
            true,
        );
        // The joint between two sections shows inside as a dark gasket.
        seams.append(
            &relic::core::torus_mesh(TUBE_RADIUS - 0.006, 0.012, 6, 64),
            Mat4::from_rotation_translation(facing, at + facing * Vec3::Z * 0.012),
            true,
        );
    }
    for node in seams.add(&mut set.scene, plain(0x2a1c16, 0.8), "coral-seams") {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
    // A cradle under the lip.
    steel.span(
        c(mouth.x - 0.25, 0.0, DOOR_Z - 0.7),
        c(mouth.x - 0.15, 0.13, DOOR_Z + 0.7),
    );
    let nodes = steel.add(
        &mut set.scene,
        set.mats.rust.with_color_hex(0xb0a8a0),
        "coral-steel",
    );
    set.probe_lit.extend(nodes);
    // The glow from the lit far end spills back into the lobby.
    set.baked
        .points
        .push(PointLight::new(run(1.6), 0xff9068, 1.3, 4.5));
    set.baked.points.push(PointLight::new(
        mouth + Vec3::new(0.55, 0.5, 0.0),
        0xff8c62,
        1.6,
        6.0,
    ));
    set.colliders.extend([
        Collider::aabb(c(back - 2.0, -0.5, l0), c(-HW - 1.3, 3.0, l1)),
        Collider::aabb(c(back, -0.5, l0 - 0.5), c(-HW, 3.0, z0)),
        Collider::aabb(c(back, -0.5, z1), c(-HW, 3.0, l1 + 0.5)),
    ]);

    // The exit sign over the door, still lit.
    let black = ctx.texture(&mut set.scene, "black.png", TexKind::Color)?;
    let sign = ctx.texture(&mut set.scene, "exitsign.jpg", TexKind::Color)?;
    let mut housing = Kit::new();
    housing.span(
        c(-HW, 2.36, DOOR_Z - 0.34),
        c(-HW + 0.13, 2.74, DOOR_Z + 0.34),
    );
    let nodes = housing.add(&mut set.scene, plain(0x14120f, 0.6), "exit-sign-box");
    set.probe_lit.extend(nodes);
    let mut face = Kit::new();
    let x = -HW + 0.134;
    face.quad_uv(
        [
            c(x, 2.39, DOOR_Z + 0.31),
            c(x, 2.39, DOOR_Z - 0.31),
            c(x, 2.71, DOOR_Z - 0.31),
            c(x, 2.71, DOOR_Z + 0.31),
        ],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        Vec3::X,
    );
    let nodes = face.add(
        &mut set.scene,
        StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.4)
            .with_rim(0.0)
            .with_albedo_map(black)
            .with_emissive_map(sign),
        "exit-sign",
    );
    set.glow(nodes.iter().copied(), 2.6);
    set.probe_lit.extend(nodes);
    set.baked.points.push(PointLight::new(
        c(-HW + 0.5, 2.5, DOOR_Z),
        0xff4a30,
        0.5,
        3.5,
    ));
    Ok(())
}
