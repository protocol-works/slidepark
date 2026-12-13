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
    let (l0, l1, top) = (z0 - 0.5, z1 + 0.5, 2.7);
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
    tile.quad(
        [
            c(back, 0.0, l0),
            c(back, 0.0, l1),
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

    // The coral slide: lip just inside the doorway, glowing with the evening beyond.
    let mouth = c(-HW - 0.25, 1.0, DOOR_Z);
    let coral = |hex: u32| {
        StandardMaterial::from_hex(hex)
            .with_rim(0.0)
            .with_roughness(0.42)
            .with_clearcoat(0.4, 0.3)
            .with_double_sided(true)
    };
    let mut steel = Kit::new();
    for (i, (x0, x1)) in [(0.0_f32, -0.8_f32), (-0.8, -1.6), (-1.6, -2.32)]
        .into_iter()
        .enumerate()
    {
        let points: Vec<Vec3> = (0..=4)
            .map(|k| mouth + Vec3::X * (x0 + (x1 - x0) * k as f32 / 4.0))
            .collect();
        let (hex, glow) = [(0xc8705a, 0.0), (0xd98068, 0.04), (0xe08a70, 0.12)][i];
        let node = set.add_probe_lit(
            Mesh::new(Geometry::custom(tube(&points, TUBE_RADIUS, 28)), coral(hex))
                .with_name("coral-slide")
                .with_cast_shadow(false),
        );
        set.glow([node], glow);
        steel.append(
            &relic::core::torus_mesh(TUBE_RADIUS + 0.035, 0.045, 8, 32),
            Mat4::from_rotation_translation(
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                mouth + Vec3::X * x0,
            ),
            true,
        );
    }
    // A cradle under the lip.
    steel.span(
        c(mouth.x - 0.25, 0.0, DOOR_Z - 0.7),
        c(mouth.x - 0.15, 0.22, DOOR_Z + 0.7),
    );
    let nodes = steel.add(
        &mut set.scene,
        set.mats.rust.with_color_hex(0xb0a8a0),
        "coral-steel",
    );
    set.probe_lit.extend(nodes);
    set.add_probe_lit(
        Mesh::new(
            CylinderGeometry::new(TUBE_RADIUS, TUBE_RADIUS, 0.04, 28),
            plain(0x1a0c08, 1.0),
        )
        .with_name("coral-end")
        .with_position(mouth - Vec3::X * 2.3)
        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
        .with_cast_shadow(false),
    );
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
