//! Where the screen has torn: the cloth that came away hangs in bent, frayed pieces, and the
//! timber it was laced to, the speaker behind it and the cracks in the dock door show through.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::meshkit::{Kit, sheet};
use super::stage::SCREEN_HALF;
use super::{SCREEN, STAGE_Y, Set, Z_STAGE_BACK, plain};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// A piece of cloth hanging from the line `a..b`: `len` long, standing `out` proud of the
/// screen where it folds over, its free corners curling by `curl`.
fn flap(a: Vec3, b: Vec3, len: f32, out: f32, curl: f32, seed: f32) -> MeshData {
    sheet(12, 18, move |u, v| {
        let hinge = a.lerp(b, u);
        let ragged = 0.82 + 0.18 * (u * 5.3 + seed).sin();
        let fold = (v * 3.0).min(1.0) * FRAC_PI_2;
        let side = u * 2.0 - 1.0;
        let roll = curl * v * v * side * side;
        let ripple = (u * 11.0 + seed * 3.0 + v * 2.0).sin() * 0.035 * v;
        (
            hinge
                + Vec3::new(
                    side * -0.25 * roll + (v * 2.6 + seed).sin() * 0.05 * v,
                    -len * ragged * (v - 0.12 * fold.sin() * (1.0 - v)),
                    out * fold.sin() * (1.0 - 0.35 * v) + roll + ripple,
                ),
            [u, v],
        )
    })
}

/// The edge of the long rip, peeling forward off the frame, widest at the bottom.
fn scroll(top: Vec3, bottom: Vec3, width: f32) -> MeshData {
    sheet(8, 20, move |u, v| {
        let at = top.lerp(bottom, v);
        let w = width * (0.15 + 0.85 * v);
        let radius = w / 1.7 * (1.0 + 0.2 * (v * 7.0).sin());
        let angle = u * 1.7;
        (
            at + Vec3::new(
                -radius * angle.sin() + (v * 5.0).sin() * 0.02,
                0.0,
                radius * (1.0 - angle.cos()) + 0.01,
            ),
            [0.1 + u * 0.4, v * 0.8],
        )
    })
}

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let (hw, hh) = SCREEN_HALF;
    // A point on the hanging cloth from its texture coordinates.
    let on = |u: f32, v: f32, lift: f32| {
        Vec3::new(
            -hw + 2.0 * hw * u,
            SCREEN.y + hh - 2.0 * hh * v,
            SCREEN.z + 0.03 + lift,
        )
    };
    let map = ctx.texture(&mut set.scene, "flap_albedo.png", TexKind::Color)?;
    let mut cloth = Kit::new();
    // The upper right came off its lacing and folded down over the picture.
    cloth.append(
        &flap(
            on(0.615, 0.435, 0.0),
            on(0.86, 0.445, 0.0),
            1.55,
            0.26,
            0.22,
            0.4,
        ),
        Mat4::IDENTITY,
        false,
    );
    // The lower left corner let go and slumped onto the stage.
    cloth.append(
        &flap(
            on(0.0, 0.67, 0.0),
            on(0.165, 0.99, 0.0),
            0.95,
            0.2,
            0.3,
            4.7,
        ),
        Mat4::IDENTITY,
        false,
    );
    cloth.append(
        &scroll(on(0.265, 0.1, 0.0), on(0.315, 1.0, 0.0), 0.34),
        Mat4::IDENTITY,
        false,
    );
    let nodes = cloth.add(
        &mut set.scene,
        StandardMaterial::new([0.3, 0.3, 0.3], 0.0, 0.85)
            .with_rim(0.0)
            .with_albedo_map(map)
            .with_emissive_map(map)
            .with_emissive(0.0)
            .with_alpha_cutoff(0.5)
            .with_alpha_to_coverage(true)
            .with_translucency(0.3, 0xfff2e0)
            .with_double_sided(true),
        "screen-flaps",
    );
    for node in nodes.iter().copied() {
        if let Some(mut n) = set.scene.node_mut_by_id(node) {
            n.set_cast_shadow(false);
        }
    }
    // The projector's picture falls on them too.
    set.glow(nodes.iter().copied(), 0.22);
    set.probe_lit.extend(nodes);

    // The timber frame the cloth was laced to.
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (y0, y1) = (SCREEN.y - hh, SCREEN.y + hh);
    let z = SCREEN.z - 0.2;
    let mut timber = Kit::new();
    for (i, x) in [-2.45_f32, -1.2, 0.05, 1.22, 2.5].into_iter().enumerate() {
        let lean = (i as f32 * 1.7).sin() * 0.03;
        timber.cuboid_rot(
            c(x, (STAGE_Y + y1) * 0.5 + 0.2, z),
            Vec3::new(0.07, y1 - STAGE_Y + 0.4, 0.1),
            Quat::from_rotation_z(lean),
        );
    }
    for (y, tilt) in [
        (y0 + 0.9, 0.006_f32),
        (SCREEN.y + 0.55, -0.01),
        (y1 - 0.35, 0.004),
    ] {
        timber.cuboid_rot(
            c(0.0, y, z - 0.09),
            Vec3::new(2.0 * hw + 0.5, 0.1, 0.06),
            Quat::from_rotation_z(tilt),
        );
    }
    // Braces across the corner that tore, one of them hanging by a single nail.
    timber.cuboid_rot(
        c(1.85, SCREEN.y + 1.2, z - 0.15),
        Vec3::new(2.3, 0.08, 0.05),
        Quat::from_rotation_z(0.82),
    );
    timber.cuboid_rot(
        c(2.75, SCREEN.y + 0.75, z - 0.02),
        Vec3::new(0.06, 1.7, 0.04),
        Quat::from_rotation_z(-0.32) * Quat::from_rotation_x(0.12),
    );
    timber.add(
        &mut set.scene,
        set.mats.boards.with_color_hex(0x5c5248),
        "screen-timber",
    );

    // The black backing drape, slack on its line, between the frame and the dock door.
    let mut drape = Kit::new();
    drape.append(
        &sheet(30, 6, |u, v| {
            let x = -hw - 0.6 + (hw + 1.3) * u;
            let fold = (u * 36.0).sin() * 0.05 + (u * 14.0 + 1.0).sin() * 0.04;
            let sag = 0.25 * (u * std::f32::consts::PI).sin() * v;
            (
                Vec3::new(
                    x,
                    STAGE_Y + 0.05 + (y1 + 0.3 - STAGE_Y) * v - sag,
                    Z_STAGE_BACK + 0.16 + fold,
                ),
                [u * 6.0, v * 3.0],
            )
        }),
        Mat4::IDENTITY,
        false,
    );
    drape.add(
        &mut set.scene,
        plain(0x282420, 0.96).with_double_sided(true),
        "screen-backing",
    );

    // The horn speaker on its stand behind the picture.
    let mut horn = Kit::new();
    let at = c(1.7, 3.95, z - 0.42);
    horn.cuboid(at, Vec3::new(1.15, 1.5, 0.42));
    for k in 0..3 {
        for j in 0..2 {
            let cell = at + Vec3::new(-0.36 + 0.36 * k as f32, 0.42 - 0.3 * j as f32, 0.21);
            horn.cuboid(cell + Vec3::Z * 0.05, Vec3::new(0.32, 0.26, 0.1));
        }
    }
    for x in [-0.5_f32, 0.5] {
        horn.rod(
            c(at.x + x, STAGE_Y, at.z),
            c(at.x + x, at.y - 0.75, at.z),
            0.03,
            8,
        );
    }
    horn.rod(
        c(at.x - 0.5, STAGE_Y + 1.0, at.z),
        c(at.x + 0.5, at.y - 0.9, at.z),
        0.018,
        6,
    );
    horn.add(&mut set.scene, plain(0x2a2622, 0.8), "screen-horn");
    let mut mouths = Kit::new();
    for k in 0..3 {
        for j in 0..2 {
            let cell = at + Vec3::new(-0.36 + 0.36 * k as f32, 0.42 - 0.3 * j as f32, 0.312);
            mouths.cuboid(cell, Vec3::new(0.26, 0.2, 0.004));
        }
    }
    let nodes = mouths.add(&mut set.scene, plain(0x050505, 1.0), "screen-horn-mouths");
    set.probe_lit.extend(nodes);

    // What leaks down from the fly tower keeps the backing from going black.
    set.baked.points.push(PointLight::new(
        c(-1.6, 3.0, SCREEN.z - 0.25),
        0xc8c4b8,
        0.42,
        4.5,
    ));
    // A little of the evening comes in round the dock door behind.
    set.baked.points.push(PointLight::new(
        c(2.4, 4.4, Z_STAGE_BACK + 0.35),
        0xffb46e,
        0.35,
        5.0,
    ));
    Ok(())
}
