//! Set dressing: wall sconces, the side exit with the coral slide, posters, fallen plaster and
//! rot on the floor, grime on the walls, hanging cables, the projector lens and dust in the
//! two beams.

use super::meshkit::{Kit, hash, shash, sheet};
use super::{
    CEIL, FALL, HOLE, HW, LENS, RISE, SCREEN, SUN_TARGET, Set, Z_APRON, Z_BACK, Z_PROS, Z_RAKE,
    floor_y, plain,
};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};
use relic::prelude::*;
use std::f32::consts::TAU;

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    super::lamps::sconces(set, ctx)?;
    super::exitway::build(set, ctx)?;
    let playbill_map = posters(set, ctx)?;
    rubble(set);
    playbills(set, playbill_map);
    decals(set, ctx)?;
    hangings(set);
    super::lamps::aisle_lights(set);
    let lens = projector(set);
    dust(set);
    Ok(lens)
}

fn posters(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<TextureId> {
    let mut frames = Kit::new();
    let mut trim = Kit::new();
    let mut first_map = None;
    for (i, (x, file)) in [(-5.7_f32, "poster1.jpg"), (5.7, "poster2.jpg")]
        .into_iter()
        .enumerate()
    {
        let map = ctx.texture(&mut set.scene, file, TexKind::Color)?;
        if first_map.is_none() {
            first_map = Some(map);
        }
        let (w, h, y) = (0.7, 1.05, RISE + 2.0);
        let tilt = if i == 0 { -0.035 } else { 0.02 };
        let rot = Quat::from_rotation_z(tilt);
        let at = Vec3::new(x, y, Z_BACK - 0.03);
        frames.cuboid_rot(at, Vec3::new(w + 0.14, h + 0.14, 0.05), rot);
        // Art Deco stepped brass corner brackets & top crest on each display case.
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                trim.cuboid_rot(
                    at + rot * Vec3::new(sx * (w * 0.5 + 0.055), sy * (h * 0.5 + 0.055), -0.028),
                    Vec3::new(0.08, 0.08, 0.022),
                    rot,
                );
            }
        }
        trim.cuboid_rot(
            at + rot * Vec3::new(0.0, h * 0.5 + 0.085, -0.022),
            Vec3::new(0.32, 0.04, 0.03),
            rot,
        );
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
    let nodes = trim.add(&mut set.scene, set.mats.brass, "poster-brass");
    set.probe_lit.extend(nodes);
    first_map.ok_or_else(|| "missing cinema poster texture".into())
}

/// Scattered vintage playbills & torn ticket stubs lying along the stalls aisles and exit.
fn playbills(set: &mut Set, poster_map: TextureId) {
    let mut bills = Kit::new();
    let mut stubs = Kit::new();
    let add_curled = |kit: &mut Kit, x: f32, z: f32, w: f32, h: f32, yaw: f32, curl: f32, lift: f32| {
        let rot = Quat::from_rotation_y(yaw);
        let pt = |lx: f32, ly: f32, lz: f32| {
            let p = Vec3::new(x, 0.0, z) + rot * Vec3::new(lx, 0.0, lz);
            Vec3::new(p.x, floor_y(p.z) + lift + ly, p.z)
        };
        let (hw, hh) = (w * 0.5, h * 0.5);
        // Two-panel bent paper sheet so edges curl subtly off the carpet.
        kit.quad_uv(
            [pt(-hw, curl, hh), pt(0.0, 0.0, hh), pt(0.0, 0.0, -hh), pt(-hw, curl * 0.6, -hh)],
            [[0.0, 1.0], [0.5, 1.0], [0.5, 0.0], [0.0, 0.0]],
            Vec3::Y,
        );
        kit.quad_uv(
            [pt(0.0, 0.0, hh), pt(hw, curl * 0.4, hh), pt(hw, curl * 1.1, -hh), pt(0.0, 0.0, -hh)],
            [[0.5, 1.0], [1.0, 1.0], [1.0, 0.0], [0.5, 0.0]],
            Vec3::Y,
        );
    };
    for k in 0..26_u32 {
        let (x, z) = match k % 4 {
            0 => (shash(k, 410) * 0.65, -3.8 + hash(k, 411) * 11.8),
            1 => (-5.9 + shash(k, 410) * 0.6, -5.6 + hash(k, 411) * 9.5),
            2 => (shash(k, 410) * 4.4, -5.6 + hash(k, 411) * 1.2),
            _ => (FALL.x + shash(k, 410) * 2.1, FALL.y + shash(k, 411) * 2.0),
        };
        add_curled(
            &mut bills,
            x,
            z,
            0.15 + 0.04 * hash(k, 412),
            0.22 + 0.05 * hash(k, 413),
            hash(k, 414) * TAU,
            0.008 + 0.014 * hash(k, 415),
            0.019 + 0.0003 * k as f32,
        );
    }
    for k in 0..28_u32 {
        let (x, z) = match k % 3 {
            0 => (shash(k, 430) * 0.7, -4.6 + hash(k, 431) * 12.6),
            1 => (-5.8 + shash(k, 430) * 0.9, -5.7 + hash(k, 431) * 4.2),
            _ => (shash(k, 430) * 3.8, -5.4 + hash(k, 431) * 1.1),
        };
        add_curled(
            &mut stubs,
            x,
            z,
            0.058,
            0.032,
            hash(k, 432) * TAU,
            0.005 + 0.006 * hash(k, 433),
            0.021 + 0.0002 * k as f32,
        );
    }
    for node in bills.add(
        &mut set.scene,
        StandardMaterial::from_hex(0xd6cbb8)
            .with_roughness(0.88)
            .with_rim(0.0)
            .with_albedo_map(poster_map)
            .with_double_sided(true),
        "playbills",
    ) {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
    for node in stubs.add(
        &mut set.scene,
        plain(0xc28a6c, 0.9).with_double_sided(true),
        "ticket-stubs",
    ) {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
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

    // Laths and a length of joist that came down with the ceiling, seated on the rubble mound.
    let mut timber = Kit::new();
    for k in 0..16 {
        let (x, z) = (FALL.x + shash(k, 20) * 1.45, FALL.y + shash(k, 21) * 1.25);
        let len = 0.55 + hash(k, 22) * 0.9;
        let rx = (x - FALL.x) / 1.7;
        let rz = (z - FALL.y) / 1.5;
        let r2 = (rx * rx + rz * rz).min(1.0);
        let mound_y = 0.38 * (1.0 - r2).powf(0.8);
        timber.cuboid_rot(
            Vec3::new(x, floor_y(z) + mound_y + 0.03, z),
            Vec3::new(len, 0.012, 0.04),
            Quat::from_euler(
                relic::glam::EulerRot::YXZ,
                hash(k, 24) * TAU,
                shash(k, 25) * 0.16,
                shash(k, 26) * 0.18,
            ),
        );
    }
    timber.cuboid_rot(
        Vec3::new(FALL.x + 0.35, floor_y(0.2) + 0.34, 0.2),
        Vec3::new(2.1, 0.18, 0.075),
        Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.14),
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
    let cutout = |map: TextureId, hex: u32, cutoff: f32| {
        StandardMaterial::from_hex(hex)
            .with_roughness(0.96)
            .with_rim(0.0)
            .with_albedo_map(map)
            .with_alpha_cutoff(cutoff)
            .with_alpha_to_coverage(true)
    };
    // Rot: bare concrete floor showing through the threadbare carpet.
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
    for node in rot.add(&mut set.scene, cutout(rot_map, 0x6c665e, 0.62), "carpet-rot") {
        // A few millimetres over the carpet: the bake would leave a black patch under it, which is
        // there for good in the years that have no rot.
        if let Some(mut rot) = set.scene.node_mut_by_id(node) {
            rot.set_cast_shadow(false);
        }
    }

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
    let nodes = dark.add(&mut set.scene, plain(0x15130f, 0.7), "cables");
    set.probe_lit.extend(nodes);
}

/// A ring from `base` along `axis`, as wide inside and outside as `radii` say.
fn hood(kit: &mut Kit, base: Vec3, axis: Vec3, (inner, outer): (f32, f32)) {
    let out = axis.normalize();
    let side = out.cross(Vec3::X).normalize_or(Vec3::Z);
    let up = side.cross(out);
    let around = |k: u32| {
        let a = k as f32 / 20.0 * TAU;
        side * a.cos() + up * a.sin()
    };
    for k in 0..20 {
        let (a, b) = (around(k), around(k + 1));
        let facing = (a + b).normalize();
        for (radius, normal) in [(inner, -facing), (outer, facing)] {
            let (a, b) = (base + a * radius, base + b * radius);
            kit.quad([a, b, b + axis, a + axis], normal);
        }
        let front = base + axis;
        kit.quad(
            [
                front + a * inner,
                front + b * inner,
                front + b * outer,
                front + a * outer,
            ],
            out,
        );
    }
}

/// The vintage 35mm cinema projector in its booth port: stepped brass lens barrel, upper
/// and lower circular film magazines, cylindrical lamphouse drum with chimney vent, and base.
/// Returns the glowing lens node.
fn projector(set: &mut Set) -> NodeId {
    let aim = (SCREEN - LENS).normalize();
    let rot = Quat::from_rotation_arc(Vec3::NEG_Z, aim);
    let mut body = Kit::new();
    let mut brass_kit = Kit::new();
    // Stepped brass projection lens barrel & flared dust-catching hood protruding into the port.
    // The hood is a ring: the glowing glass lies in it, and the light comes out of it.
    hood(&mut brass_kit, LENS + aim * 0.01, aim * 0.045, (0.08, 0.098));
    brass_kit.rod(LENS + aim * 0.03, LENS - aim * 0.14, 0.088, 20);
    brass_kit.rod(LENS - aim * 0.03, LENS - aim * 0.08, 0.104, 20);
    brass_kit.rod(LENS - aim * 0.14, LENS - aim * 0.3, 0.112, 20);
    // Mechanism head behind the lens.
    let head = LENS - aim * 0.42;
    body.cuboid_rot(head, Vec3::new(0.28, 0.42, 0.34), rot);
    // Cylindrical lamphouse drum with top chimney vent & cooling ribs.
    let lamp_rear = LENS - aim * 0.96;
    body.rod(LENS - aim * 0.56, lamp_rear, 0.17, 20);
    body.rod(
        LENS - aim * 0.78 + Vec3::Y * 0.14,
        LENS - aim * 0.78 + Vec3::Y * 0.28,
        0.065,
        14,
    );
    // Upper and lower circular 35mm film magazines (axis along X).
    for (dy, dz) in [(0.44_f32, 0.42_f32), (-0.42, 0.42)] {
        let mag = LENS - aim * dz + Vec3::Y * dy;
        body.rod(mag - Vec3::X * 0.05, mag + Vec3::X * 0.05, 0.23, 24);
        brass_kit.rod(mag - Vec3::X * 0.062, mag + Vec3::X * 0.062, 0.055, 14);
        // Magazine arm tying cleanly into the mechanism head.
        body.rod(head, mag, 0.032, 8);
    }
    // Cast-iron pedestal base under the mechanism.
    body.rod(head - Vec3::Y * 0.2, head - Vec3::Y * 0.72, 0.08, 12);
    body.rod(head - Vec3::Y * 0.72, head - Vec3::Y * 0.78, 0.24, 16);
    let nodes = body.add(
        &mut set.scene,
        plain(0x141413, 0.45).with_metallic(0.55),
        "projector",
    );
    set.probe_lit.extend(nodes);
    let bnodes = brass_kit.add(&mut set.scene, set.mats.brass, "projector-brass");
    set.probe_lit.extend(bnodes);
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
                    PointsMaterial::new(color, 0.0072)
                        .with_opacity(0.72)
                        .additive(),
                )
                .with_sizes(sizes)
                .with_name("dust"),
            );
        };
    motes(HOLE, SUN_TARGET, 0.6, 1.25, 620, [1.0, 0.78, 0.46], 200);
    motes(LENS, SCREEN, 0.05, 2.4, 950, [0.76, 0.78, 0.90], 300);
    // Concentrated near-lens glint motes catching the hot cone right out of the brass port.
    motes(LENS + (SCREEN - LENS).normalize() * 0.08, LENS.lerp(SCREEN, 0.22), 0.04, 0.48, 220, [1.0, 0.94, 0.84], 350);
    let _ = Z_APRON;
}
