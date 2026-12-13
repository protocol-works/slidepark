//! The stage end: stepped proscenium with its gilded sunburst, the stage and its steps, the
//! torn screen with the projected image, the curtains, and the teal slide that broke in.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet, tube};
use super::{CEIL, HW, OPEN, SCREEN, STAGE_Y, Set, Z_APRON, Z_PROS, Z_STAGE_BACK, plain};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The plane the house curtains hang in.
const Z_CURTAIN: f32 = -8.32;
/// Half the width and half the height of the screen.
const SCREEN_HALF: (f32, f32) = (3.6, 2.03);
/// Centreline of the teal slide, from outside the right wall down to the stage.
const TUBE: [Vec3; 3] = [
    Vec3::new(8.4, 5.55, -3.7),
    Vec3::new(5.3, 4.5, -5.5),
    Vec3::new(3.15, 2.1, -7.75),
];
/// Radius of the slide tubes, as on the hillside.
pub(super) const TUBE_RADIUS: f32 = 0.85;

/// A point on the teal slide's centreline, `t` in `0..=1` from the wall to the stage.
pub(super) fn tube_point(t: f32) -> Vec3 {
    let (a, b) = (TUBE[0].lerp(TUBE[1], t), TUBE[1].lerp(TUBE[2], t));
    a.lerp(b, t)
}

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    proscenium(set, ctx)?;
    stage_floor(set);
    let image = screen(set, ctx)?;
    curtains(set);
    slide(set);
    Ok(image)
}

fn proscenium(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut plaster = Kit::new();
    let mut gilt = Kit::new();
    let back = Z_PROS - 0.5;
    let (a3, t3) = (OPEN.0 + 1.05, OPEN.1 + 1.05);
    // The wall around the three stepped frames.
    plaster.span(c(-HW, 0.0, back), c(-a3, CEIL, Z_PROS));
    plaster.span(c(a3, 0.0, back), c(HW, CEIL, Z_PROS));
    plaster.span(c(-a3, t3, back), c(a3, CEIL, Z_PROS));
    for k in 0..3 {
        let (a0, a1) = (OPEN.0 + 0.35 * k as f32, OPEN.0 + 0.35 * (k + 1) as f32);
        let (t0, t1) = (OPEN.1 + 0.35 * k as f32, OPEN.1 + 0.35 * (k + 1) as f32);
        let front = Z_PROS - 0.38 + 0.13 * k as f32;
        let kit = if k == 1 { &mut gilt } else { &mut plaster };
        kit.span(c(-a1, 0.0, back), c(-a0, t1, front));
        kit.span(c(a0, 0.0, back), c(a1, t1, front));
        kit.span(c(-a0, t0, back), c(a0, t1, front));
    }
    // A gilded border proud of the wall, and chevron blocks stepping up the piers.
    let (ab, tb) = (a3 + 0.12, t3 + 0.12);
    gilt.span(
        c(-ab - 0.22, STAGE_Y, Z_PROS),
        c(-ab, tb + 0.22, Z_PROS + 0.05),
    );
    gilt.span(
        c(ab, STAGE_Y, Z_PROS),
        c(ab + 0.22, tb + 0.22, Z_PROS + 0.05),
    );
    gilt.span(c(-ab, tb, Z_PROS), c(ab, tb + 0.22, Z_PROS + 0.05));
    for sgn in [-1.0_f32, 1.0] {
        for (k, (w, h)) in [(0.75, 0.5), (0.55, 0.4), (0.35, 0.3)]
            .into_iter()
            .enumerate()
        {
            let y = 7.45 + k as f32 * 0.42;
            plaster.span(
                c(sgn * 6.35 - w * 0.5, y, Z_PROS),
                c(sgn * 6.35 + w * 0.5, y + h, Z_PROS + 0.07 + 0.05 * k as f32),
            );
        }
    }
    plaster.add(&mut set.scene, set.mats.plaster, "proscenium");
    gilt.add(&mut set.scene, set.mats.gilt, "proscenium-gilt");

    // The sunburst over the opening: a relief panel, cut out by its alpha.
    let albedo = ctx.texture(&mut set.scene, "sunburst_albedo.png", TexKind::Color)?;
    let relief = ctx
        .assets
        .normal_from_height("cinema/sunburst_height.jpg", 3.0)?;
    let relief = crate::assets::register(&mut set.scene, &relief);
    let material = StandardMaterial::new([1.0, 1.0, 1.0], 0.25, 0.5)
        .with_rim(0.0)
        .with_albedo_map(albedo)
        .with_normal_map(relief)
        .with_alpha_cutoff(0.5);
    let (w, h) = (3.3, 3.3 / 1.617);
    let mut burst = Kit::new();
    let y0 = t3 + 0.02;
    burst.quad_uv(
        [
            c(-w * 0.5, y0, Z_PROS + 0.09),
            c(w * 0.5, y0, Z_PROS + 0.09),
            c(w * 0.5, y0 + h, Z_PROS + 0.09),
            c(-w * 0.5, y0 + h, Z_PROS + 0.09),
        ],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        Vec3::Z,
    );
    // A stepped plaster backing so the relief does not float.
    let mut backing = Kit::new();
    backing.span(c(-0.9, y0, Z_PROS), c(0.9, y0 + 0.5, Z_PROS + 0.08));
    backing.add(&mut set.scene, set.mats.plaster, "sunburst-back");
    for node in burst.add(&mut set.scene, material, "sunburst") {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }

    set.colliders.extend([
        Collider::aabb(c(-HW, 0.0, back), c(-OPEN.0, CEIL, Z_PROS)),
        Collider::aabb(c(OPEN.0, 0.0, back), c(HW, CEIL, Z_PROS)),
    ]);
    Ok(())
}

fn stage_floor(set: &mut Set) {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut boards = Kit::new();
    boards.span(
        c(-HW, STAGE_Y - 0.06, Z_STAGE_BACK),
        c(HW, STAGE_Y, Z_APRON - 0.06),
    );
    boards.add(&mut set.scene, set.mats.boards, "stage");

    // Panelled stage front with a moulded lip and a row of footlight hoods.
    let mut wood = Kit::new();
    wood.span(c(-HW, 0.0, Z_APRON - 0.1), c(HW, STAGE_Y - 0.06, Z_APRON));
    wood.span(
        c(-HW, STAGE_Y - 0.07, Z_APRON - 0.1),
        c(HW, STAGE_Y + 0.012, Z_APRON + 0.05),
    );
    wood.span(c(-HW, 0.0, Z_APRON), c(HW, 0.16, Z_APRON + 0.03));
    for i in 0..15 {
        let x = -6.3 + i as f32 * 0.9;
        wood.span(
            c(x - 0.03, 0.16, Z_APRON),
            c(x + 0.03, STAGE_Y - 0.07, Z_APRON + 0.022),
        );
    }
    // Steps down to the stalls at both ends of the apron.
    for sx in [-4.2_f32, 4.2] {
        for k in 0..3 {
            let top = 0.275 * (k + 1) as f32;
            let z0 = Z_APRON + 0.3 * (2 - k) as f32;
            wood.span(c(sx - 0.7, 0.0, z0), c(sx + 0.7, top, z0 + 0.3));
            set.colliders.push(Collider::aabb(
                c(sx - 0.7, 0.0, z0),
                c(sx + 0.7, top, z0 + 0.3),
            ));
        }
    }
    wood.add(&mut set.scene, set.mats.wood, "stage-front");

    let mut hoods = Kit::new();
    for i in 0..11 {
        if hash(i, 71) < 0.2 {
            continue;
        }
        let x = -3.0 + i as f32 * 0.6;
        hoods.cuboid_rot(
            c(x, STAGE_Y + 0.09, Z_APRON + 0.12),
            Vec3::new(0.3, 0.17, 0.16),
            Quat::from_rotation_y(shash(i, 72) * 0.15) * Quat::from_rotation_x(shash(i, 73) * 0.1),
        );
    }
    for node in hoods.add(&mut set.scene, set.mats.rust, "footlights") {
        set.probe_lit.push(node);
    }

    // Brick stage house.
    let mut brick = Kit::new();
    brick.quad(
        [
            c(-HW, STAGE_Y, Z_STAGE_BACK),
            c(HW, STAGE_Y, Z_STAGE_BACK),
            c(HW, CEIL, Z_STAGE_BACK),
            c(-HW, CEIL, Z_STAGE_BACK),
        ],
        Vec3::Z,
    );
    for sgn in [-1.0_f32, 1.0] {
        brick.quad(
            [
                c(sgn * HW, STAGE_Y, Z_STAGE_BACK),
                c(sgn * HW, STAGE_Y, Z_PROS - 0.5),
                c(sgn * HW, CEIL, Z_PROS - 0.5),
                c(sgn * HW, CEIL, Z_STAGE_BACK),
            ],
            Vec3::new(-sgn, 0.0, 0.0),
        );
    }
    brick.add(&mut set.scene, set.mats.brick, "stage-house");

    set.colliders.push(Collider::aabb(
        c(-HW, -0.5, Z_STAGE_BACK),
        c(HW, STAGE_Y, Z_APRON),
    ));
}

fn screen(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (hw, hh) = SCREEN_HALF;
    let rect = |z: f32| {
        [
            c(-hw, SCREEN.y - hh, z),
            c(hw, SCREEN.y - hh, z),
            c(hw, SCREEN.y + hh, z),
            c(-hw, SCREEN.y + hh, z),
        ]
    };
    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

    let cloth = ctx.texture(&mut set.scene, "screen_albedo.png", TexKind::Color)?;
    let mut fabric = Kit::new();
    fabric.quad_uv(rect(SCREEN.z), uvs, Vec3::Z);
    fabric.add(
        &mut set.scene,
        StandardMaterial::new([0.34, 0.34, 0.34], 0.0, 0.7)
            .with_rim(0.0)
            .with_albedo_map(cloth)
            .with_alpha_cutoff(0.5)
            .with_double_sided(true),
        "screen",
    );

    // The projected picture: an unlit additive layer whose texture offset steps through the
    // frames of the reel. Its black albedo keeps the room's light out of it.
    let black = ctx.texture(&mut set.scene, "black.png", TexKind::Color)?;
    let reel = ctx.texture(&mut set.scene, "film_atlas.jpg", TexKind::Color)?;
    let mut picture = Kit::new();
    picture.quad_uv(rect(SCREEN.z + 0.012), uvs, Vec3::Z);
    let image = set.add_probe_lit(
        Mesh::new(
            Geometry::custom(picture.into_meshes().remove(0)),
            StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
                .with_rim(0.0)
                .with_albedo_map(black)
                .with_emissive_map(reel)
                .with_emissive(1.5)
                .with_uv_scale(0.25, 0.5)
                .additive(),
        )
        .with_name("projected-image")
        .with_cast_shadow(false),
    );

    // Black masking around the screen and its rusted tube frame on two legs.
    let mut mask = Kit::new();
    let (y0, y1) = (SCREEN.y - hh, SCREEN.y + hh);
    mask.span(
        c(-hw - 0.5, y0 - 0.45, SCREEN.z - 0.05),
        c(hw + 0.5, y0, SCREEN.z - 0.02),
    );
    mask.span(
        c(-hw - 0.5, y1, SCREEN.z - 0.05),
        c(hw + 0.5, y1 + 0.5, SCREEN.z - 0.02),
    );
    mask.span(
        c(-hw - 0.5, y0, SCREEN.z - 0.05),
        c(-hw, y1, SCREEN.z - 0.02),
    );
    mask.span(c(hw, y0, SCREEN.z - 0.05), c(hw + 0.5, y1, SCREEN.z - 0.02));
    mask.add(&mut set.scene, plain(0x0c0b0b, 0.95), "screen-mask");
    let mut frame = Kit::new();
    for x in [-hw - 0.3, hw + 0.3] {
        frame.rod(
            c(x, STAGE_Y, SCREEN.z - 0.12),
            c(x, y1 + 0.4, SCREEN.z - 0.12),
            0.035,
            8,
        );
        frame.rod(
            c(x, STAGE_Y, SCREEN.z - 0.6),
            c(x, y1 - 0.6, SCREEN.z - 0.12),
            0.025,
            8,
        );
    }
    for y in [y0 - 0.3, y1 + 0.4] {
        frame.rod(
            c(-hw - 0.3, y, SCREEN.z - 0.12),
            c(hw + 0.3, y, SCREEN.z - 0.12),
            0.035,
            8,
        );
    }
    for node in frame.add(&mut set.scene, set.mats.rust, "screen-frame") {
        set.probe_lit.push(node);
    }
    set.colliders.push(Collider::aabb(
        c(-hw - 0.6, STAGE_Y, SCREEN.z - 0.7),
        c(hw + 0.6, y1, SCREEN.z + 0.1),
    ));
    Ok(image)
}

/// A hanging curtain between `x.0` and `x.1`. `cloth` is the width of fabric gathered into
/// that span, `top` gives the height of the top edge across it.
fn drape(
    x: (f32, f32),
    bottom: f32,
    cloth: f32,
    folds: f32,
    seed: f32,
    top: impl Fn(f32) -> f32,
) -> MeshData {
    sheet(72, 26, |u, v| {
        let top_y = top(u);
        let y = bottom + (top_y - bottom) * v;
        // Folds deepen towards the hem and wander a little on the way down.
        let phase = u * TAU * folds + seed + 0.5 * (v * 2.6 + seed).sin();
        let depth = 0.075 + 0.05 * (1.0 - v);
        let wobble = 0.03 * (u * 23.0 + seed * 3.0).sin() * (1.0 - v);
        let p = Vec3::new(
            x.0 + (x.1 - x.0) * u + 0.02 * (phase * 2.0).sin(),
            y,
            Z_CURTAIN + depth * phase.sin() + wobble,
        );
        (p, [u * cloth, (1.0 - v) * (top_y - bottom).max(2.0)])
    })
}

fn curtains(set: &mut Set) {
    let top = OPEN.1 + 0.25;
    let mut cloth = Kit::new();
    // The left curtain still hangs, drawn back to the pier.
    cloth.append(
        &drape((-5.6, -3.05), STAGE_Y + 0.01, 5.5, 10.0, 0.7, |_| top),
        Mat4::IDENTITY,
        false,
    );
    // The right one has come off most of its runners and sags to the floor.
    let fallen = |u: f32| {
        let hang = ((u - 0.38) / 0.62).clamp(0.0, 1.0);
        let slack = 1.0 - hang.powf(0.55);
        top - 3.9 * slack - 0.25 * (u * 9.0).sin().abs() * (1.0 - hang)
    };
    cloth.append(
        &drape((2.5, 5.6), STAGE_Y + 0.01, 6.0, 9.0, 2.1, fallen),
        Mat4::IDENTITY,
        false,
    );
    // The pelmet with its swags; its right end has dropped.
    let pelmet = sheet(120, 8, |u, v| {
        let x = -5.5 + 11.0 * u;
        let drop = ((u - 0.74) / 0.26).clamp(0.0, 1.0).powf(1.6) * 1.9;
        let swag = 0.32 * (u * PI * 6.0).sin().abs();
        let y1 = top + 0.15 - drop;
        let y0 = top - 0.62 + swag * 0.7 - drop * 1.15;
        let phase = u * TAU * 22.0;
        (
            Vec3::new(
                x,
                y0 + (y1 - y0) * v,
                Z_CURTAIN + 0.22 + 0.05 * phase.sin() * (1.2 - v),
            ),
            [u * 16.0, (1.0 - v) * 1.2],
        )
    });
    cloth.append(&pelmet, Mat4::IDENTITY, false);
    // The heap of fallen velvet on the boards.
    let heap = sheet(28, 20, |u, v| {
        let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let r = (a * a + b * b).sqrt().min(1.0);
        let lump = 0.5 + 0.5 * ((a * 7.0).sin() * (b * 5.0 + 1.0).cos());
        let y = STAGE_Y + 0.01 + (1.0 - r * r) * (0.16 + 0.24 * lump);
        (
            Vec3::new(3.25 + a * 1.25, y, Z_CURTAIN + 0.35 - b * 0.75),
            [a * 1.6, b * 1.1],
        )
    });
    cloth.append(&heap, Mat4::IDENTITY, false);
    cloth.add(&mut set.scene, set.mats.curtain, "curtains");

    // Black legs beside the screen hide the wings.
    let mut legs = Kit::new();
    for (x0, x1, seed) in [(-HW, -3.9, 4.0), (3.9, HW, 5.5)] {
        let mut leg = sheet(40, 10, |u, v| {
            let phase = u * TAU * 7.0 + seed;
            (
                Vec3::new(
                    x0 + (x1 - x0) * u,
                    STAGE_Y + (CEIL - 0.8 - STAGE_Y) * v,
                    -9.9 + 0.07 * phase.sin(),
                ),
                [u * 5.0, (1.0 - v) * 6.0],
            )
        });
        leg.rebuild_bvh();
        legs.append(&leg, Mat4::IDENTITY, false);
    }
    legs.add(
        &mut set.scene,
        set.mats.curtain.with_color_hex(0x3a3434),
        "stage-legs",
    );
    set.colliders.extend([
        Collider::aabb(Vec3::new(-HW, STAGE_Y, -10.1), Vec3::new(-3.9, 4.0, -9.7)),
        Collider::aabb(Vec3::new(3.9, STAGE_Y, -10.1), Vec3::new(HW, 4.0, -9.7)),
        Collider::aabb(
            Vec3::new(-5.7, STAGE_Y, Z_CURTAIN - 0.2),
            Vec3::new(-3.0, 4.0, Z_CURTAIN + 0.2),
        ),
        Collider::aabb(
            Vec3::new(3.9, STAGE_Y, Z_CURTAIN - 0.3),
            Vec3::new(5.7, 4.0, Z_CURTAIN + 0.3),
        ),
    ]);
}

/// The teal slide: faded plastic sections on steel hoops, through a breach in the right wall
/// and down onto a crash mat on the stage.
fn slide(set: &mut Set) {
    const SECTIONS: u32 = 5;
    let plastic = |hex: u32| {
        StandardMaterial::from_hex(hex)
            .with_rim(0.0)
            .with_roughness(0.42)
            .with_transmission(0.4, 1.45)
            .with_thickness(0.02)
            .with_clearcoat(0.4, 0.3)
            .with_double_sided(true)
    };
    let mut steel = Kit::new();
    for i in 0..SECTIONS {
        let (t0, t1) = (i as f32 / SECTIONS as f32, (i + 1) as f32 / SECTIONS as f32);
        let points: Vec<Vec3> = (0..=8)
            .map(|k| tube_point(t0 + (t1 - t0) * k as f32 / 8.0))
            .collect();
        let color = if i % 2 == 0 { 0x58aea3 } else { 0x7cbdb2 };
        set.add_probe_lit(
            Mesh::new(
                Geometry::custom(tube(&points, TUBE_RADIUS, 28)),
                plastic(color),
            )
            .with_name("teal-slide")
            .with_cast_shadow(false),
        );
        // A hoop at each joint.
        let at = tube_point(t1);
        let tangent = (tube_point((t1 + 0.01).min(1.0)) - tube_point(t1 - 0.01)).normalize();
        steel.append(
            &relic::core::torus_mesh(TUBE_RADIUS + 0.035, 0.045, 8, 32),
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
}
