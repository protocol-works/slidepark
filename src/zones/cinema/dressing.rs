//! Set dressing: wall sconces, the side exit with the coral slide, posters, fallen plaster and
//! rot on the floor, grime on the walls, hanging cables, the projector lens and dust in the
//! two beams.

use super::meshkit::{Kit, hash, shash, sheet};
use super::{
    CEIL, FALL, HOLE, HW, LENS, RISE, SCREEN, STAGE_Y, SUN_TARGET, Set, Z_APRON, Z_BACK, Z_PROS,
    Z_RAKE, floor_y, plain,
};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};
use relic::prelude::*;
use std::f32::consts::TAU;

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    super::lamps::sconces(set, ctx)?;
    super::exitway::build(set, ctx)?;
    posters(set, ctx)?;
    rubble(set);
    decals(set, ctx)?;
    hangings(set);
    super::lamps::aisle_lights(set);
    let lens = projector(set);
    dust(set);
    Ok(lens)
}

fn posters(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let mut frames = Kit::new();
    for (i, (x, file)) in [(-5.7_f32, "poster1.jpg"), (5.7, "poster2.jpg")]
        .into_iter()
        .enumerate()
    {
        let map = ctx.texture(&mut set.scene, file, TexKind::Color)?;
        let (w, h, y) = (0.7, 1.05, RISE + 2.0);
        let tilt = if i == 0 { -0.035 } else { 0.02 };
        let rot = Quat::from_rotation_z(tilt);
        let at = Vec3::new(x, y, Z_BACK - 0.03);
        frames.cuboid_rot(at, Vec3::new(w + 0.14, h + 0.14, 0.05), rot);
        let mut sheet_kit = Kit::new();
        let p = |sx: f32, sy: f32| at + rot * Vec3::new(sx * w * 0.5, sy * h * 0.5, -0.03);
        sheet_kit.quad_uv(
            [p(1.0, -1.0), p(-1.0, -1.0), p(-1.0, 1.0), p(1.0, 1.0)],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            Vec3::NEG_Z,
        );
        sheet_kit.add(
            &mut set.scene,
            StandardMaterial::new([0.85, 0.85, 0.85], 0.0, 0.75)
                .with_rim(0.0)
                .with_albedo_map(map),
            "poster",
        );
    }
    frames.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0x70604e),
        "poster-frames",
    );
    Ok(())
}

/// A heap of rubble as a lumpy dome standing on `base(x, z)`.
fn mound(
    centre: Vec2,
    radius: Vec2,
    height: f32,
    seed: u32,
    base: impl Fn(f32, f32) -> f32,
) -> MeshData {
    sheet(26, 26, |u, v| {
        let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let r = (a * a + b * b).sqrt().min(1.0);
        let s = seed as f32;
        let lump = 0.55
            + 0.25 * ((a * 5.3 + s).sin() * (b * 4.1 - s).cos())
            + 0.2 * ((a * 11.0 - s * 2.0).cos() * (b * 9.0 + s).sin());
        let (x, z) = (centre.x + a * radius.x, centre.y - b * radius.y);
        let fall = (1.0 - r * r).max(0.0).powf(0.8);
        (
            Vec3::new(x, base(x, z) - 0.02 + height * fall * lump, z),
            [x, z],
        )
    })
}

fn rubble(set: &mut Set) {
    let on_floor = |_x: f32, z: f32| floor_y(z);
    let mut heaps = Kit::new();
    let piles = [
        (FALL, Vec2::new(1.7, 1.5), 0.62, 1),
        (Vec2::new(-0.5, FALL.y + 0.5), Vec2::new(0.8, 1.1), 0.22, 2),
        (Vec2::new(6.15, -4.5), Vec2::new(0.85, 1.5), 0.6, 3),
        (Vec2::new(-6.3, 5.2), Vec2::new(0.6, 1.0), 0.25, 4),
    ];
    for (centre, radius, height, seed) in piles {
        let mesh = mound(centre, radius, height, seed, on_floor);
        if height > 0.4 {
            set.colliders.push(Collider::Mesh {
                mesh: std::sync::Arc::new(mesh.clone()),
                position: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            });
        }
        heaps.append(&mesh, Mat4::IDENTITY, false);
    }
    heaps.append(
        &mound(
            Vec2::new(-2.6, -9.2),
            Vec2::new(1.1, 0.8),
            0.3,
            5,
            |_, _| STAGE_Y,
        ),
        Mat4::IDENTITY,
        false,
    );
    heaps.add(&mut set.scene, set.mats.rubble, "rubble");

    // Loose chunks of plaster around the heaps and along the aisles.
    let mut chunks = Kit::new();
    for k in 0..170 {
        let (x, z) = match k % 5 {
            0 | 1 => (FALL.x + shash(k, 1) * 2.6, FALL.y + shash(k, 2) * 2.4),
            2 => (6.1 + shash(k, 1) * 0.8, -4.4 + shash(k, 2) * 2.0),
            3 => (shash(k, 1) * 0.7, -4.0 + hash(k, 2) * 14.0),
            _ => (shash(k, 1) * 6.6, -5.9 + hash(k, 2) * 1.6),
        };
        let size = 0.04 + 0.16 * hash(k, 3).powi(2);
        chunks.cuboid_rot(
            Vec3::new(x, floor_y(z) + size * 0.3, z),
            Vec3::new(
                size * (0.8 + hash(k, 4)),
                size * 0.6,
                size * (0.7 + hash(k, 5)),
            ),
            Quat::from_euler(
                relic::glam::EulerRot::XYZ,
                shash(k, 6) * 0.5,
                hash(k, 7) * TAU,
                shash(k, 8) * 0.5,
            ),
        );
    }
    chunks.add(
        &mut set.scene,
        set.mats.plaster.with_color_hex(0xd8d0c4),
        "plaster-chunks",
    );

    // Laths and a length of joist that came down with the ceiling.
    let mut timber = Kit::new();
    for k in 0..16 {
        let (x, z) = (FALL.x + shash(k, 20) * 1.9, FALL.y + shash(k, 21) * 1.7);
        let len = 0.6 + hash(k, 22) * 1.1;
        timber.cuboid_rot(
            Vec3::new(x, floor_y(z) + 0.35 + hash(k, 23) * 0.5, z),
            Vec3::new(len, 0.012, 0.04),
            Quat::from_euler(
                relic::glam::EulerRot::YXZ,
                hash(k, 24) * TAU,
                shash(k, 25) * 0.3,
                shash(k, 26) * 0.5,
            ),
        );
    }
    timber.cuboid_rot(
        Vec3::new(FALL.x + 0.4, floor_y(0.2) + 0.78, 0.2),
        Vec3::new(2.3, 0.2, 0.075),
        Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.24),
    );
    timber.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0x9a8a74),
        "fallen-timber",
    );
}

/// A flat patch lying on the floor, turned by `turn`, lifted by `lift`.
fn patch(
    kit: &mut Kit,
    x: f32,
    z: f32,
    size: f32,
    turn: f32,
    lift: f32,
    base: &dyn Fn(f32) -> f32,
) {
    let rot = Quat::from_rotation_y(turn);
    let corner = |sx: f32, sz: f32| {
        let p = Vec3::new(x, 0.0, z) + rot * Vec3::new(sx * size * 0.5, 0.0, sz * size * 0.5);
        Vec3::new(p.x, base(p.z) + lift, p.z)
    };
    kit.quad_uv(
        [
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
            corner(-1.0, -1.0),
        ],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        Vec3::Y,
    );
}

fn decals(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let cutout = |map: TextureId, cutoff: f32| {
        StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.95)
            .with_rim(0.0)
            .with_albedo_map(map)
            .with_alpha_cutoff(cutoff)
    };
    // Rot: bare floor showing through the carpet.
    let rot_map = ctx.texture(&mut set.scene, "rot_albedo.png", TexKind::Color)?;
    let mut rot = Kit::new();
    let stalls = |z: f32| floor_y(z);
    for k in 0..22 {
        let (x, z) = match k % 4 {
            0 => (shash(k, 80) * 0.55, Z_RAKE.0 + 0.8 + hash(k, 81) * 11.0),
            1 => (
                -6.2 + shash(k, 80) * 0.4,
                Z_RAKE.0 + 0.8 + hash(k, 81) * 11.0,
            ),
            2 => (
                6.2 + shash(k, 80) * 0.4,
                Z_RAKE.0 + 0.8 + hash(k, 81) * 11.0,
            ),
            _ if k % 8 == 3 => (shash(k, 80) * 6.0, -5.2 + shash(k, 81) * 0.3),
            _ => (shash(k, 80) * 6.0, 9.6 + shash(k, 81) * 0.5),
        };
        let size = 0.7 + hash(k, 82) * 1.1;
        patch(
            &mut rot,
            x,
            z,
            size,
            hash(k, 83) * TAU,
            0.018 + 0.0004 * k as f32,
            &stalls,
        );
    }
    rot.add(&mut set.scene, cutout(rot_map, 0.5), "carpet-rot");

    // Fallen plaster flakes and paper everywhere, thickest under the hole.
    let debris_map = ctx.texture(&mut set.scene, "debris_albedo.png", TexKind::Color)?;
    let mut debris = Kit::new();
    for k in 0..34 {
        let (x, z) = match k % 6 {
            0 | 1 => (
                FALL.x + 0.7 + shash(k, 90) * 2.4,
                FALL.y + shash(k, 91) * 2.6,
            ),
            2 => (shash(k, 90) * 0.5, Z_RAKE.0 + hash(k, 91) * 13.5),
            3 => (shash(k, 90) * 6.0, -5.25 + shash(k, 91) * 0.25),
            4 => (
                6.2 * if hash(k, 92) < 0.5 { -1.0 } else { 1.0 },
                -3.0 + hash(k, 91) * 12.0,
            ),
            _ => (shash(k, 90) * 6.0, 9.6 + shash(k, 91) * 0.6),
        };
        let size = 1.0 + hash(k, 93) * 0.9;
        patch(
            &mut debris,
            x,
            z,
            size,
            hash(k, 94) * TAU,
            0.03 + 0.0004 * k as f32,
            &stalls,
        );
    }
    let boards = |_z: f32| STAGE_Y;
    for k in 0..7 {
        let (x, z) = (shash(k, 95) * 5.0, -8.6 + shash(k, 96) * 1.6);
        patch(
            &mut debris,
            x,
            z,
            1.5,
            hash(k, 97) * TAU,
            0.006 + 0.0004 * k as f32,
            &boards,
        );
    }
    debris.add(&mut set.scene, cutout(debris_map, 0.4), "debris");

    // Water stains running down from the cornice.
    let grime_map = ctx.texture(&mut set.scene, "grime_albedo.png", TexKind::Color)?;
    let grime = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
        .with_rim(0.0)
        .with_albedo_map(grime_map)
        .transparent(0.9);
    let mut stains = Kit::new();
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    for sgn in [-1.0_f32, 1.0] {
        for k in 0..6 {
            let id = k + if sgn > 0.0 { 10 } else { 0 };
            let z = -6.0 + k as f32 * 2.7 + shash(id, 100) * 0.8;
            let (w, h) = (1.6 + hash(id, 101) * 1.4, 2.4 + hash(id, 102) * 2.6);
            let x = sgn * (HW - 0.034);
            stains.quad_uv(
                [
                    Vec3::new(x, 7.7 - h, z + sgn * w * 0.5),
                    Vec3::new(x, 7.7 - h, z - sgn * w * 0.5),
                    Vec3::new(x, 7.7, z - sgn * w * 0.5),
                    Vec3::new(x, 7.7, z + sgn * w * 0.5),
                ],
                uvs,
                Vec3::new(-sgn, 0.0, 0.0),
            );
        }
    }
    for (x, w, h) in [
        (-5.9_f32, 1.8_f32, 3.6_f32),
        (2.6, 2.6, 1.3),
        (6.1, 1.6, 4.4),
    ] {
        let top = if x.abs() < 5.5 { CEIL - 0.3 } else { 7.4 };
        stains.quad_uv(
            [
                Vec3::new(x - w * 0.5, top - h, Z_PROS + 0.012),
                Vec3::new(x + w * 0.5, top - h, Z_PROS + 0.012),
                Vec3::new(x + w * 0.5, top, Z_PROS + 0.012),
                Vec3::new(x - w * 0.5, top, Z_PROS + 0.012),
            ],
            uvs,
            Vec3::Z,
        );
    }
    let nodes = stains.add(&mut set.scene, grime, "stains");
    for node in nodes {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
    Ok(())
}

/// Cables hanging out of the ceiling and a dead pendant lamp on its chain.
fn hangings(set: &mut Set) {
    let mut dark = Kit::new();
    for (k, (x, z, drop)) in [
        (HOLE.x - 0.95, HOLE.z + 0.5, 2.6_f32),
        (HOLE.x - 0.7, HOLE.z + 0.75, 1.5),
        (HOLE.x + 0.9, HOLE.z - 0.6, 3.4),
        (-3.3, 4.1, 1.1),
    ]
    .into_iter()
    .enumerate()
    {
        let k = k as u32;
        let mut prev = Vec3::new(x, CEIL + 0.05, z);
        for i in 1..=10 {
            let f = i as f32 / 10.0;
            let next = Vec3::new(
                x + (f * 2.2 + k as f32).sin() * 0.12 * f + shash(k, 110) * 0.25 * f * f,
                CEIL - drop * f,
                z + (f * 1.7 + k as f32 * 2.0).cos() * 0.1 * f,
            );
            dark.rod(prev, next, 0.011, 5);
            prev = next;
        }
    }
    // The pendant: a chain and three stepped drums.
    let hang = Vec3::new(-0.05, CEIL, -3.36);
    dark.rod(hang, hang - Vec3::Y * 2.05, 0.012, 5);
    let nodes = dark.add(&mut set.scene, plain(0x15130f, 0.7), "cables");
    set.probe_lit.extend(nodes);
    let mut lamp = Kit::new();
    let low = hang - Vec3::Y * 2.75;
    lamp.drum(low + Vec3::Y * 0.5, 0.14, 0.1, 0.2, 16);
    lamp.drum(low + Vec3::Y * 0.3, 0.3, 0.3, 0.2, 20);
    lamp.drum(low + Vec3::Y * 0.12, 0.42, 0.42, 0.18, 24);
    lamp.drum(low, 0.24, 0.3, 0.12, 20);
    let nodes = lamp.add(&mut set.scene, set.mats.brass, "pendant");
    set.probe_lit.extend(nodes);
}

/// The projector's lens glaring in its port. Returns the lens node.
fn projector(set: &mut Set) -> NodeId {
    let aim = (SCREEN - LENS).normalize();
    let mut barrel = Kit::new();
    barrel.rod(LENS + aim * 0.02, LENS - aim * 0.7, 0.1, 16);
    barrel.cuboid(LENS + Vec3::new(0.0, -0.05, 0.75), Vec3::new(0.5, 0.7, 0.9));
    let nodes = barrel.add(&mut set.scene, plain(0x0c0c0c, 0.5), "projector");
    set.probe_lit.extend(nodes);
    set.add_probe_lit(
        Mesh::new(
            CylinderGeometry::new(0.075, 0.075, 0.01, 20),
            StandardMaterial::emissive_hex(0xeaf0ff, 0.0).with_rim(0.0),
        )
        .with_name("lens")
        .with_position(LENS + aim * 0.035)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, aim))
        .with_cast_shadow(false),
    )
}

/// Dust hanging in the two beams.
fn dust(set: &mut Set) {
    let mut motes =
        |from: Vec3, to: Vec3, r0: f32, r1: f32, count: u32, color: [f32; 3], seed: u32| {
            let axis = (to - from).normalize();
            let side = axis.cross(Vec3::X).normalize_or(Vec3::Z);
            let up = side.cross(axis);
            let positions: Vec<Vec3> = (0..count)
                .map(|k| {
                    let f = hash(k, seed);
                    let (a, r) = (hash(k, seed + 1) * TAU, hash(k, seed + 2).sqrt());
                    let radius = (r0 + (r1 - r0) * f) * r;
                    from.lerp(to, f) + (side * a.cos() + up * a.sin()) * radius
                })
                .collect();
            let sizes = (0..count).map(|k| 0.5 + hash(k, seed + 3)).collect();
            set.scene.add_points(
                Points::new(
                    positions,
                    PointsMaterial::new(color, 0.006)
                        .with_opacity(0.55)
                        .additive(),
                )
                .with_sizes(sizes)
                .with_name("dust"),
            );
        };
    motes(HOLE, SUN_TARGET, 0.6, 1.2, 420, [1.0, 0.72, 0.4], 200);
    motes(LENS, SCREEN, 0.05, 2.4, 700, [0.6, 0.65, 0.8], 300);
    let _ = Z_APRON;
}
