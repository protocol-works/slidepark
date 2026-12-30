//! The side exit: the doorway and its lobby, the coral slide mouth and the EXIT sign.

use super::meshkit::{Kit, TubeSkin, bolts, pipe, tube};
use super::shell::DOOR;
use super::stage::TUBE_RADIUS;
use super::{DOOR_Z, HW, Set, plain};
use crate::assets::TexKind;
use crate::interact::things;
use crate::zone::{BuildCtx, BuildResult, Collider};
use relic::prelude::*;

/// The leaf of the door that is off its hinges: how wide, high and thick it is.
const FALLEN: Vec3 = Vec3::new(0.92, 2.08, 0.05);

/// Where it leans today and how it is turned: on the floor of the stalls, with its back against the
/// edge of the stage.
fn fallen() -> (Vec3, Quat) {
    (
        Vec3::new(-5.95, 1.025, super::Z_APRON + 0.11),
        Quat::from_rotation_y(0.1) * Quat::from_rotation_x(-0.26),
    )
}

/// As solid as it looks, and a little thicker behind, where it leans. It is not among the zone's
/// colliders: in the years the goggles show there is nothing there.
pub fn fallen_leaf() -> Collider {
    let (at, turn) = fallen();
    Collider::Box {
        center: at + turn * Vec3::NEG_Z * 0.035,
        half_extents: Vec3::new(FALLEN.x, FALLEN.y, 0.12) * 0.5,
        rotation: turn,
    }
}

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

    // Architrave, and one leaf swung back against the wall.
    let mut wood = Kit::new();
    wood.span(c(-HW, 0.0, z0 - 0.14), c(-HW + 0.06, DOOR.1 + 0.14, z0));
    wood.span(c(-HW, 0.0, z1), c(-HW + 0.06, DOOR.1 + 0.14, z1 + 0.14));
    wood.span(c(-HW, DOOR.1, z0), c(-HW + 0.06, DOOR.1 + 0.14, z1));
    let leaf = Vec3::new(0.05, 2.08, 0.92);
    // Open leaf hinged near `z1` and swung ~22 deg out into the room (+X) so its free edge
    // rests cleanly in front of the pilaster plinth at `z = -3.4` (`x = -HW + 0.24`).
    let open_yaw = 0.38_f32;
    let open_rot = Quat::from_rotation_y(open_yaw);
    let open_center = c(-HW + 0.25, 1.05, z1 + 0.44);
    wood.cuboid_rot(open_center, leaf, open_rot);
    for (py, ph) in [(0.5, 0.62), (1.5, 0.9)] {
        wood.cuboid_rot(
            open_center + open_rot * Vec3::new(0.03, py - 1.05, 0.0),
            Vec3::new(0.024, ph, 0.62),
            open_rot,
        );
    }
    wood.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0xd0c0b0),
        "exit-door",
    );
    // The other leaf is off its hinges, but only today: it is a mesh of its own.
    let (at, turn) = fallen();
    let mut leaf = Kit::new();
    leaf.cuboid_rot(at, FALLEN, turn);
    for (py, ph) in [(0.5, 0.62), (1.5, 0.9)] {
        leaf.cuboid_rot(
            at + turn * Vec3::new(0.0, py - 1.04, 0.03),
            Vec3::new(0.62, ph, 0.024),
            turn,
        );
    }
    // Without a shadow, or a dark patch would stay on the front of the stage in the years without it.
    for node in leaf.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0xd0c0b0),
        "fallen-leaf",
    ) {
        things::unshadowed(&mut set.scene, node);
    }
    // Brass hardware on the swung-open exit door: three butt hinges along the jamb edge,
    // an Art Deco push plate with lever handle, and a bottom kickplate.
    let mut hardware = Kit::new();
    for hy in [0.32_f32, 1.05, 1.78] {
        hardware.cuboid_rot(
            open_center + open_rot * Vec3::new(0.0, hy - 1.05, -0.45),
            Vec3::new(0.065, 0.11, 0.035),
            open_rot,
        );
    }
    // Kickplate and push plate on the auditorium-facing side (+X).
    hardware.cuboid_rot(
        open_center + open_rot * Vec3::new(0.028, -0.92, 0.0),
        Vec3::new(0.012, 0.2, 0.86),
        open_rot,
    );
    hardware.cuboid_rot(
        open_center + open_rot * Vec3::new(0.032, -0.04, 0.34),
        Vec3::new(0.012, 0.32, 0.1),
        open_rot,
    );
    let grip_base = open_center + open_rot * Vec3::new(0.04, -0.04, 0.34);
    hardware.rod(grip_base, grip_base + open_rot * Vec3::X * 0.065, 0.012, 8);
    hardware.rod(
        grip_base + open_rot * Vec3::X * 0.06,
        grip_base + open_rot * Vec3::new(0.06, 0.0, -0.11),
        0.013,
        8,
    );
    let nodes = hardware.add(&mut set.scene, set.mats.brass, "exit-door-brass");
    for node in nodes.iter().copied() {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }
    set.probe_lit.extend(nodes);

    // The coral slide: its lip just inside the doorway, then away through the lobby wall and
    // down the hill. Nothing lights it but the room, so it goes dark a few metres in.
    let mouth = c(-HW - 0.25, 1.0, DOOR_Z);
    const CORAL: u32 = 0xe07a5f;
    let skin = TubeSkin::load(&mut set.scene, ctx, "coral")?;
    let run = |s: f32| {
        let d = (s - 2.3).max(0.0);
        mouth + Vec3::new(-s, -0.09 * d * d, -0.07 * d * d)
    };
    let facing = |s: f32| Quat::from_rotation_arc(Vec3::Z, (run(s + 0.05) - run(s)).normalize());
    let mut steel = Kit::new();
    let mut flanges = Kit::new();
    for i in 0..8 {
        let s0 = i as f32;
        let points: Vec<Vec3> = (0..=6).map(|k| run(s0 + k as f32 / 6.0)).collect();
        let shade = 0.4 * (-0.4 * s0).exp();
        set.add_probe_lit(
            Mesh::new(
                Geometry::custom(pipe(&points, TUBE_RADIUS, 56)),
                skin.wall(0xd8c0b8, i / 2 + 7, 2.0, shade),
            )
            .with_name("coral-slide"),
        );
        if i % 2 == 1 {
            continue;
        }
        for (s, fat) in [(s0, 0.05), (s0 + 0.06, 0.05), (s0 + 1.0, 0.028)] {
            flanges.append(
                &relic::core::torus_mesh(TUBE_RADIUS + fat * 0.8, fat, 10, 72),
                Mat4::from_rotation_translation(facing(s), run(s)),
                true,
            );
        }
        // Inside, each joint shows as a dark gasket with a line of silt behind it.
        steel.append(
            &relic::core::torus_mesh(TUBE_RADIUS - 0.008, 0.014, 6, 72),
            Mat4::from_rotation_translation(facing(s0), run(s0 + 0.03)),
            true,
        );
        bolts(
            &mut steel,
            run(s0 + 0.03),
            facing(s0),
            TUBE_RADIUS + 0.075,
            18,
        );
    }
    for node in flanges.add(&mut set.scene, skin.painted(CORAL), "coral-flanges") {
        set.probe_lit.push(node);
    }
    // The steel sleeve through the lobby wall, and the start bar riders swung in from.
    let collar: Vec<Vec3> = (0..=4).map(|k| run(2.05 + 0.14 * k as f32)).collect();
    set.add_probe_lit(
        Mesh::new(
            Geometry::custom(tube(&collar, TUBE_RADIUS + 0.03, 56)),
            set.mats.rust.with_double_sided(true),
        )
        .with_name("coral-sleeve"),
    );
    for z in [DOOR_Z - 0.9, DOOR_Z + 0.9] {
        steel.rod(
            c(mouth.x + 0.2, 0.0, z),
            c(mouth.x + 0.2, 2.0, z),
            0.024,
            10,
        );
    }
    steel.rod(
        c(mouth.x + 0.2, 1.98, DOOR_Z - 0.9),
        c(mouth.x + 0.2, 1.98, DOOR_Z + 0.9),
        0.024,
        10,
    );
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
    // One bulkhead lamp in the lobby ceiling still works.
    let lamp = c(depth - 0.9, top - 0.06, DOOR_Z + 0.5);
    let mut bulkhead = Kit::new();
    bulkhead.drum(lamp - Vec3::Y * 0.07, 0.1, 0.13, 0.07, 16);
    let nodes = bulkhead.add(
        &mut set.scene,
        StandardMaterial::emissive_hex(0xffd9a6, 0.0).with_rim(0.0),
        "lobby-lamp",
    );
    for node in nodes.iter().copied() {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }
    set.glow(nodes.iter().copied(), 3.0);
    set.probe_lit.extend(nodes);
    set.baked
        .points
        .push(PointLight::new(lamp - Vec3::Y * 0.3, 0xffd0a0, 1.5, 5.0));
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
    // Its stepped brass frame, and the brackets it hangs on.
    let mut brass = Kit::new();
    let bx = -HW + 0.132;
    brass.span(
        c(bx - 0.016, 2.345, DOOR_Z - 0.355),
        c(bx + 0.012, 2.385, DOOR_Z + 0.355),
    );
    brass.span(
        c(bx - 0.016, 2.715, DOOR_Z - 0.355),
        c(bx + 0.012, 2.755, DOOR_Z + 0.355),
    );
    brass.span(
        c(bx - 0.016, 2.385, DOOR_Z - 0.355),
        c(bx + 0.012, 2.715, DOOR_Z - 0.315),
    );
    brass.span(
        c(bx - 0.016, 2.385, DOOR_Z + 0.315),
        c(bx + 0.012, 2.715, DOOR_Z + 0.355),
    );
    for sz in [-0.24_f32, 0.24] {
        brass.span(
            c(-HW, 2.74, DOOR_Z + sz - 0.025),
            c(-HW + 0.12, 2.79, DOOR_Z + sz + 0.025),
        );
    }
    for node in brass.add(&mut set.scene, set.mats.brass, "exit-sign-brass") {
        things::unshadowed(&mut set.scene, node);
        set.probe_lit.push(node);
    }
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
        0xff8060,
        0.3,
        3.5,
    ));
    Ok(())
}
