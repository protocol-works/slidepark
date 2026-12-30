//! The stage end: stepped proscenium with its gilded sunburst, the stage and its steps, the
//! torn screen with the projected image, the curtains, and the teal slide that broke in.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet};
use super::{CEIL, HW, OPEN, SCREEN, STAGE_Y, Set, Z_APRON, Z_PROS, Z_STAGE_BACK, plain};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The plane the house curtains hang in.
const Z_CURTAIN: f32 = -8.32;
/// Half the width and half the height of the screen.
pub(super) const SCREEN_HALF: (f32, f32) = (3.6, 2.03);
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
    wings(set);
    super::slide::build(set, ctx)?;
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
    // Ornate Art Deco pilaster capitals & stepped crown keystone framing the proscenium arch.
    for sgn in [-1.0_f32, 1.0] {
        let px = sgn * (ab + 0.11);
        for (k, (w, h, proj)) in [(0.42_f32, 0.14_f32, 0.09_f32), (0.34, 0.14, 0.12), (0.24, 0.12, 0.15)]
            .into_iter()
            .enumerate()
        {
            let y = tb - 0.18 + k as f32 * 0.15;
            gilt.span(c(px - w * 0.5, y, Z_PROS), c(px + w * 0.5, y + h, Z_PROS + proj));
        }
    }
    for (w, y0, y1, proj) in [(0.92_f32, tb + 0.02, tb + 0.3, 0.085_f32), (0.56, tb + 0.08, tb + 0.38, 0.115)] {
        gilt.span(c(-w * 0.5, y0, Z_PROS), c(w * 0.5, y1, Z_PROS + proj));
    }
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
    let material = StandardMaterial::new([1.0, 0.93, 0.76], 0.52, 0.36)
        .with_rim(0.0)
        .with_albedo_map(albedo)
        .with_normal_map(relief)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true);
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
    // Sculpted 3D Art Deco gilded crest: stepped octagonal central medallion and 11 radiating
    // faceted gilt sunburst rays proud of the relief panel so they catch real specular highlights.
    let mut crest = Kit::new();
    let hub = c(0.0, y0 + 0.38, Z_PROS + 0.12);
    for (r, d) in [(0.34_f32, 0.045_f32), (0.24, 0.075), (0.14, 0.105)] {
        crest.rod(hub - Vec3::Z * 0.02, hub + Vec3::Z * d, r, 8);
    }
    for k in 0..11 {
        let frac = k as f32 / 10.0;
        let angle = (frac - 0.5) * 2.55;
        let len =
            if k % 2 == 1 { 1.38 } else { 1.12 } * (0.72 + 0.28 * (1.0 - (frac - 0.5).abs() * 2.0));
        let dir = Vec3::new(angle.sin(), angle.cos(), 0.0);
        let ray_rot = Quat::from_rotation_z(-angle);
        crest.cuboid_rot(
            hub + dir * (0.28 + len * 0.5) + Vec3::Z * 0.01,
            Vec3::new(0.085, len, 0.048),
            ray_rot,
        );
    }
    for node in crest.add(&mut set.scene, set.mats.brass, "sunburst-crest") {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
        set.probe_lit.push(node);
    }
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
    // Low rusted sheet-metal Art Deco footlight hoods along the apron edge, clear of the bottles.
    let mut hoods = Kit::new();
    for x in [-3.0_f32, -2.2, -1.5, 1.1, 1.9, 2.7] {
        hoods.span(
            c(x - 0.21, STAGE_Y + 0.008, Z_APRON - 0.06),
            c(x + 0.21, STAGE_Y + 0.055, Z_APRON + 0.025),
        );
        hoods.cuboid_rot(
            c(x, STAGE_Y + 0.066, Z_APRON - 0.015),
            Vec3::new(0.43, 0.014, 0.11),
            Quat::from_rotation_x(-0.32),
        );
    }
    let nodes = hoods.add(
        &mut set.scene,
        set.mats.rust.with_color_hex(0x887c6e),
        "stage-footlights",
    );
    set.probe_lit.extend(nodes);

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
    let cloth = ctx.texture(&mut set.scene, "screen_albedo.png", TexKind::Color)?;
    let black = ctx.texture(&mut set.scene, "black.png", TexKind::Color)?;
    // The cloth has sagged off its lacing, so the tears stand clear of what is behind them.
    let cloth_at = |lift: f32| {
        sheet(28, 16, move |u, v| {
            let belly = (u * 3.1).sin() * (v * std::f32::consts::PI).sin();
            let ripple = (u * 23.0 + v * 5.0).sin() * 0.012 + (u * 9.0 - v * 13.0).cos() * 0.02;
            (
                Vec3::new(
                    -hw + 2.0 * hw * u,
                    SCREEN.y - hh + 2.0 * hh * v,
                    SCREEN.z + lift + 0.09 * belly + ripple,
                ),
                [u, 1.0 - v],
            )
        })
    };
    let mut fabric = Kit::new();
    fabric.append(&cloth_at(0.0), Mat4::IDENTITY, false);
    // The cloth throws no shadow, so the projector reaches what stands behind the tears.
    for node in fabric.add(
        &mut set.scene,
        StandardMaterial::new([0.25, 0.25, 0.25], 0.0, 0.7)
            .with_rim(0.0)
            .with_albedo_map(cloth)
            .with_alpha_cutoff(0.5)
            .with_alpha_to_coverage(true)
            .with_translucency(0.3, 0xfff2e0)
            .with_double_sided(true),
        "screen",
    ) {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }

    // The projected picture: an unlit additive layer whose texture offset steps through the
    // frames of the reel. Its black albedo keeps the room's light out of it.
    let reel = ctx.texture(&mut set.scene, "film_atlas.jpg", TexKind::Color)?;
    let mut picture = Kit::new();
    picture.append(&cloth_at(0.012), Mat4::IDENTITY, false);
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

/// What is left in the wings: scenery flats against the walls, a ladder, the rope lines of
/// the fly system on their pin rail, sandbags.
fn wings(set: &mut Set) {
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mut canvas = Kit::new();
    let mut timber = Kit::new();
    let mut rope = Kit::new();
    for (k, (x, z, w, h, lean, yaw)) in [
        (-6.55_f32, -9.2_f32, 1.5_f32, 3.6_f32, 0.1_f32, 1.5_f32),
        (-6.3, -9.0, 1.2, 3.1, 0.16, 1.42),
        (-5.9, -10.7, 1.8, 3.9, 0.08, 0.05),
        (6.5, -9.6, 1.4, 3.4, -0.12, 1.55),
        (5.6, -10.72, 1.6, 2.9, 0.07, -0.04),
    ]
    .into_iter()
    .enumerate()
    {
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-lean);
        let base = c(x, STAGE_Y, z);
        canvas.cuboid_rot(base + rot * Vec3::Y * h * 0.5, Vec3::new(w, h, 0.012), rot);
        // The frame and its braces on the back of the flat.
        for (at, size) in [
            (
                Vec3::new(-w * 0.5 + 0.035, h * 0.5, -0.03),
                Vec3::new(0.07, h, 0.03),
            ),
            (
                Vec3::new(w * 0.5 - 0.035, h * 0.5, -0.03),
                Vec3::new(0.07, h, 0.03),
            ),
            (Vec3::new(0.0, 0.035, -0.03), Vec3::new(w, 0.07, 0.03)),
            (Vec3::new(0.0, h - 0.035, -0.03), Vec3::new(w, 0.07, 0.03)),
            (
                Vec3::new(0.0, h * (0.4 + 0.1 * hash(k as u32, 260)), -0.03),
                Vec3::new(w, 0.06, 0.03),
            ),
        ] {
            timber.cuboid_rot(base + rot * at, size, rot);
        }
    }
    // A ladder against the back wall.
    let (foot, top) = (c(-4.9, STAGE_Y, -10.1), c(-4.9, STAGE_Y + 4.4, -10.92));
    for dx in [-0.22_f32, 0.22] {
        timber.rod(foot + Vec3::X * dx, top + Vec3::X * dx, 0.028, 6);
    }
    for r in 1..15 {
        let p = foot.lerp(top, r as f32 / 15.0);
        timber.rod(p - Vec3::X * 0.22, p + Vec3::X * 0.22, 0.016, 6);
    }
    // Pin rails on both sides with their lines running up into the flies.
    for sgn in [-1.0_f32, 1.0] {
        let x = sgn * (HW - 0.35);
        timber.span(
            c(x - 0.06, STAGE_Y + 0.95, -10.6),
            c(x + 0.06, STAGE_Y + 1.05, -8.0),
        );
        for z in [-10.5_f32, -9.3, -8.1] {
            timber.span(
                c(x - 0.05, STAGE_Y, z - 0.05),
                c(x + 0.05, STAGE_Y + 0.95, z + 0.05),
            );
        }
        for k in 0..11_u32 {
            let id = k + if sgn > 0.0 { 20 } else { 0 };
            let z = -10.4 + k as f32 * 0.22;
            let sway = shash(id, 261) * 0.25;
            if hash(id, 262) < 0.2 {
                // A line that let go hangs in a heap of loops.
                rope.rod(
                    c(x, STAGE_Y + 1.0, z),
                    c(x - sgn * 0.2, STAGE_Y + 0.05, z + sway),
                    0.011,
                    5,
                );
                continue;
            }
            rope.rod(
                c(x, STAGE_Y + 1.0, z),
                c(x - sgn * (0.5 + hash(id, 263) * 1.8), CEIL + 1.4, z + sway),
                0.011,
                5,
            );
            if hash(id, 264) < 0.4 {
                timber.drum(c(x - sgn * 0.12, STAGE_Y + 0.02, z), 0.11, 0.08, 0.32, 10);
            }
        }
    }
    canvas.add(
        &mut set.scene,
        set.mats.concrete.with_color_hex(0xb8ac98),
        "wing-flats",
    );
    timber.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0xb8a488),
        "wing-timber",
    );
    for node in rope.add(&mut set.scene, plain(0x6a5c44, 0.95), "fly-lines") {
        set.probe_lit.push(node);
    }
    // A little of the picture's light and the evening leak into the wings.
    for sgn in [-1.0_f32, 1.0] {
        set.baked
            .points
            .push(PointLight::new(c(sgn * 5.5, 3.4, -9.2), 0xa8b4c8, 1.1, 6.5));
    }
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
    // The right one has come off its last runners and sags at the edge. It is drawn well back: the
    // slide ends right in front of it, and whoever comes down there looks past it.
    let fallen = |u: f32| {
        let hang = (u / 0.45).clamp(0.0, 1.0);
        top - 0.9 * (1.0 - hang).powi(2)
    };
    cloth.append(
        &drape((4.25, 5.7), STAGE_Y + 0.01, 5.0, 8.0, 2.1, fallen),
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
    // The heap of fallen velvet on the boards, tucked cleanly beside/under the slide mouth.
    let heap = sheet(28, 20, |u, v| {
        let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let r = (a * a + b * b).sqrt().min(1.0);
        let lump = 0.5 + 0.5 * ((a * 7.0).sin() * (b * 5.0 + 1.0).cos());
        let y = STAGE_Y + 0.01 + (1.0 - r * r) * (0.12 + 0.16 * lump);
        (
            Vec3::new(3.75 + a * 1.05, y, Z_CURTAIN + 0.18 - b * 0.65),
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
