//! What gives light in the office: the lamps in its ceiling, the sign that hangs from it, and the
//! light standing in the air.

use relic::prelude::*;

use super::super::super::to_cistern::stretch::moved;
use super::shell::{CEILING, DEEP, LONG, at, beyond};
use super::stock::{LAMP, NEXT, Set, Stuff, Swatch, WAIT, sheet};
use super::{LAMPS, Round};
use crate::interact::kit::{Parts, plain};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Which of [`LAMPS`] flickers, and which has come down at one end.
pub(super) const FLICKERS: (i32, i32) = (16, 13);
const HANGS: (i32, i32) = (6, 7);
/// Where the sign hangs, and which way it looks.
pub(super) const SIGN: Vec3 = at(4.15, 2.14, 4.05);
const SIGN_TURN: f32 = -0.62;
/// How bright a lamp, the corridor and the sign look.
pub(super) const LAMP_GLOWS: f32 = 2.6;
pub(super) const CORRIDOR_GLOWS: f32 = 1.25;
pub(super) const SIGN_GLOWS: f32 = 13.0;

/// The middle of the lamp in the ceiling's tiles `i` and the next, `j` rows from the slide.
pub(super) const fn lamp_at((i, j): (i32, i32)) -> Vec3 {
    let (i, j) = (i as f32, j as f32);
    at(LONG.0 + 0.6 * i + 0.6, CEILING, DEEP.0 + 0.6 * j + 0.3)
}

/// The prisms of a lamp, facing down.
fn prisms(parts: &mut Parts, middle: Vec3) {
    parts.card(
        middle - Vec3::Y * 0.006,
        Vec3::X * 1.16,
        Vec3::Z * 0.56,
        LAMP,
    );
}

/// Every lamp but for the glass of those that are lit.
pub(super) fn hang(set: &mut Set, round: &Round) {
    for lamp in LAMPS {
        let middle = lamp_at(lamp);
        if lamp == HANGS {
            fallen(set, middle);
            continue;
        }
        for (size, x, z) in [
            (Vec3::new(1.20, 0.05, 0.022), 0.0, 0.289),
            (Vec3::new(1.20, 0.05, 0.022), 0.0, -0.289),
            (Vec3::new(0.022, 0.05, 0.56), 0.589, 0.0),
            (Vec3::new(0.022, 0.05, 0.56), -0.589, 0.0),
        ] {
            set.slab(Stuff::Steel, size, middle + Vec3::new(x, 0.012, z));
        }
        if lamp != round.lamp && lamp != FLICKERS {
            prisms(set.of(Stuff::Props), middle);
        }
    }
    sign_box(set);
}

/// A lamp hanging by one end, with a tube that has slid half out of it.
fn fallen(set: &mut Set, middle: Vec3) {
    let hinge = middle - Vec3::X * 0.6;
    let turn = Quat::from_rotation_z(-0.46);
    let place = Mat4::from_rotation_translation(turn, hinge);
    let mut lamp = Set::new();
    lamp.slab(
        Stuff::Steel,
        Vec3::new(1.18, 0.016, 0.56),
        Vec3::new(0.6, 0.06, 0.0),
    );
    for (size, p) in [
        (Vec3::new(1.18, 0.075, 0.014), Vec3::new(0.6, 0.028, 0.275)),
        (Vec3::new(1.18, 0.075, 0.014), Vec3::new(0.6, 0.028, -0.275)),
        (Vec3::new(0.014, 0.075, 0.56), Vec3::new(1.183, 0.028, 0.0)),
        (Vec3::new(0.014, 0.075, 0.56), Vec3::new(0.017, 0.028, 0.0)),
    ] {
        lamp.slab(Stuff::Steel, size, p);
    }
    lamp.dab(Swatch::White, |p| {
        p.rod(
            Vec3::new(0.06, 0.018, 0.13),
            Vec3::new(1.14, 0.018, 0.13),
            0.013,
            10,
        );
    });
    set.place(lamp, place);
    let end = place.transform_point3(Vec3::new(1.10, 0.01, -0.13));
    set.dab(Swatch::White, |p| {
        p.rod(
            end + Vec3::new(0.02, 0.10, 0.0),
            end + Vec3::new(0.30, -0.62, 0.10),
            0.013,
            10,
        );
    });
    set.dab(Swatch::Black, |p| {
        let tail = place.transform_point3(Vec3::new(1.18, 0.07, 0.10));
        p.bent(
            &[
                middle + Vec3::new(0.50, 0.30, -0.1),
                middle + Vec3::new(0.62, 0.02, -0.05),
                tail + Vec3::new(0.10, 0.16, 0.0),
                tail,
            ],
            0.004,
            6,
        );
    });
}

fn sign_turn() -> Quat {
    Quat::from_rotation_y(SIGN_TURN)
}

/// The box of the sign on its two rods.
fn sign_box(set: &mut Set) {
    let mut sign = Set::new();
    sign.dab(Swatch::Charcoal, |p| {
        p.block(
            Vec3::new(1.22, 0.64, 0.13),
            0.012,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    let metal = sign.of(Stuff::Metal);
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.46;
        metal.rod(
            Vec3::new(x, 0.31, 0.0),
            Vec3::new(x, CEILING - SIGN.y + 0.1, 0.0),
            0.008,
            8,
        );
    }
    for y in [-0.302, 0.0, 0.302] {
        metal.block(
            Vec3::new(1.20, 0.014, 0.010),
            0.003,
            Vec3::new(0.0, y, 0.066),
            Quat::IDENTITY,
        );
    }
    set.place(sign, Mat4::from_rotation_translation(sign_turn(), SIGN));
}

/// Which face of the sign a mesh is.
fn face(upper: bool) -> MeshData {
    let mut parts = Parts::new();
    let turn = sign_turn();
    let y = if upper { 0.152 } else { -0.152 };
    let middle = SIGN + turn * Vec3::new(0.0, y, 0.0665);
    let part = if upper { WAIT } else { NEXT };
    parts.card(middle, turn * Vec3::X * 1.17, Vec3::Y * 0.274, part);
    parts.mesh()
}

/// What shines, as it is lit or dark.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shining {
    pub flickers: NodeId,
    pub wait: NodeId,
    pub next: NodeId,
}

/// Adds everything that shines by itself, placed by `world`.
pub(super) fn shine(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    round: &Round,
    world: Mat4,
) -> BuildResult<Shining> {
    let sheet = sheet(ctx, scene)?;
    let glass = |dark: u32| {
        plain(dark, 0.16, 0.0)
            .with_albedo_map(sheet)
            .with_emissive_map(sheet)
    };
    // Frosted, or every light in the room would have its image on it.
    let matt = |dark: u32| glass(dark).with_roughness(0.75);
    let mut add = |mesh: MeshData, material: StandardMaterial, glows: f32, name: &str| {
        scene.add(
            Mesh::new(
                Geometry::custom(moved(&mesh, world)),
                material.with_emissive(glows),
            )
            .with_name(name)
            .with_cast_shadow(false)
            .with_pickable(false),
        )
    };
    let lit = |lamp| {
        let mut parts = Parts::new();
        prisms(&mut parts, lamp_at(lamp));
        parts.mesh()
    };
    add(
        beyond(),
        glass(0x101010).with_color_hex(0xffb468),
        CORRIDOR_GLOWS,
        "outside-office-beyond",
    );
    add(
        lit(round.lamp),
        glass(0xffffff),
        LAMP_GLOWS,
        "outside-office-lamp",
    );
    let shining = Shining {
        flickers: add(
            lit(FLICKERS),
            glass(0xffffff),
            LAMP_GLOWS * 0.3,
            "outside-office-lamp",
        ),
        wait: add(
            face(true),
            matt(0x2c2c2c),
            SIGN_GLOWS,
            "outside-office-wait",
        ),
        next: add(face(false), matt(0x2c2c2c), 0.0, "outside-office-next"),
    };
    let haze = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{HAZE_WGSL}"))
        .with_uniform(0, [0.80, 1.0, 0.84, round.haze])
        .additive()
        .with_double_sided(true);
    scene.add(
        Mesh::from_shader(
            Geometry::custom(moved(&beam(lamp_at(round.lamp)), world)),
            haze,
        )
        .with_name("outside-office-haze")
        .with_cast_shadow(false)
        .with_pickable(false),
    );
    Ok(shining)
}

/// Sheets standing one behind another in the light of a lamp at `top`, facing the slide.
fn beam(top: Vec3) -> MeshData {
    const SHEETS: i32 = 7;
    let mut parts = Parts::new();
    let turn = Quat::from_rotation_y(SIGN_TURN * 0.8);
    for k in 0..SHEETS {
        let off = k as f32 / (SHEETS - 1) as f32 * 2.0 - 1.0;
        parts.sheet(1, 1, |u, v| {
            let side = u * 2.0 - 1.0;
            let p = turn * Vec3::new(side * 1.75, 0.0, off * 0.62);
            let foot = Vec3::new(top.x, 0.02 + (top.y - 0.03) * v, top.z);
            (foot + p, [side, 1.0 - v + 4.0 * k as f32])
        });
    }
    parts.mesh()
}

/// Light in the dust under a lamp. `uv` = across it, and down it, with the sheet's number in
/// fours. Uniform 0 = its colour and strength.
const HAZE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sheet = floor(in.uv.y / 4.0);
    let down = in.uv.y - sheet * 4.0;
    let half = 0.34 + 0.62 * down;
    let across = in.uv.x / half;
    let edge = exp(-across * across * 2.2) * smoothstep(1.0, 0.75, abs(in.uv.x));
    let falls = exp(-down * 1.9) * smoothstep(0.0, 0.04, down) * smoothstep(1.0, 0.8, down);
    let t = scene.time.x;
    let drift = in.world_pos * 1.7 + vec3<f32>(0.05 * t, -0.03 * t, sheet * 3.1);
    let dust = 0.62 + 0.76 * noise2(drift.xy + drift.z) * noise2(drift.zy * 1.9);
    // Nothing of it hangs in front of one's face.
    let near = smoothstep(0.5, 2.2, length(in.world_pos - scene.camera_pos.xyz));
    let k = model.custom[0].w * edge * falls * dust * near;
    return vec4<f32>(model.custom[0].rgb * k, 1.0);
}
"#;
