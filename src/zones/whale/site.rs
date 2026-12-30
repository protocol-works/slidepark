//! Where the builders were working: the table with the drawings under its lamp, and what somebody
//! chalked up on the wall of the deck.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet};
use super::lamps::HALOGEN;
use super::{Set, WALL_X, damp, deck, ground, hooter, ladder, mixer};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Collider};

/// The site table: the middle of its top.
pub const TABLE: Vec3 = Vec3::new(7.3, 0.78, 6.9);
/// Where the lamp over it hangs from, and how long its lead is.
const HOOK: Vec3 = Vec3::new(7.3, 2.74, 6.9);
pub const LEAD: f32 = 0.62;
/// The middle of that lamp, where a hand would push it.
pub fn bulb() -> Vec3 {
    HOOK - Vec3::Y * (LEAD + 0.13)
}

/// What the puzzle and the toys need to take hold of.
pub struct Site {
    /// The hanging lamp: a push swings it.
    pub lamp: NodeId,
    pub lamp_parts: Vec<NodeId>,
    /// The mixer's drum.
    pub drum: mixer::Drum,
    /// The hooter's plate, and its beacon.
    pub plate: NodeId,
    pub beacon: NodeId,
    /// The ladder beside it.
    pub ladder: ladder::Ladder,
}

/// What the drawings and the letters are on.
pub fn paper(set: &mut Set<'_, '_>) -> BuildResult<StandardMaterial> {
    let drawings = set
        .ctx
        .texture(&mut set.scene, "drawings.jpg", TexKind::Color)?;
    Ok(StandardMaterial::from_hex(0xffffff)
        .with_roughness(0.86)
        .with_rim(0.0)
        .with_albedo_map(drawings)
        .with_double_sided(true))
}

/// Builds it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<Site> {
    let paper = paper(set)?;
    table(set, paper);
    let (lamp, lamp_parts) = lamp(set);
    let drum = mixer::build(set)?;
    let (plate, beacon) = hooter::build(set)?;
    let ladder = ladder::build(set);
    tally(set)?;
    Ok(Site {
        lamp,
        lamp_parts,
        drum,
        plate,
        beacon,
        ladder,
    })
}

/// A sheet of paper `size` across with the part `rect` of the atlas on it, curling by `curl` at
/// its corners, flat in the X-Z plane with its head towards -Z.
pub fn leaf(size: Vec2, rect: [f32; 4], curl: f32) -> MeshData {
    let point = |u: f32, v: f32| {
        let (x, z) = (u - 0.5, v - 0.5);
        let corner =
            (x.abs() * 2.0).powi(4) * (z.abs() * 2.0).powi(3) + 0.5 * (x.abs() * 2.0).powi(8);
        let y = curl * corner + 0.0012 * ((x * 14.0).sin() + (z * 11.0).cos());
        let uv = [
            rect[0] + (rect[2] - rect[0]) * u,
            rect[1] + (rect[3] - rect[1]) * v,
        ];
        (Vec3::new(x * size.x, y, z * size.y), uv)
    };
    super::shell::towards(sheet(14, 14, point), Vec3::Y)
}

fn table(set: &mut Set<'_, '_>, paper: StandardMaterial) {
    let (mut ply, mut wood, mut steel, mut hardware) =
        (Batch::new(), Batch::new(), Batch::new(), Batch::new());
    let top = TABLE.y;
    ply.block(
        Vec3::new(2.2, 0.018, 1.1),
        0.002,
        TABLE - Vec3::Y * 0.009,
        Quat::from_rotation_y(0.015),
    );
    for side in [-1.0_f32, 1.0] {
        let x = TABLE.x + side * 0.72;
        wood.block(
            Vec3::new(0.075, 0.075, 1.0),
            0.004,
            Vec3::new(x, top - 0.056, TABLE.z),
            Quat::IDENTITY,
        );
        for end in [-1.0_f32, 1.0] {
            for s in [-1.0_f32, 1.0] {
                let a = Vec3::new(x + s * 0.03, top - 0.075, TABLE.z + end * 0.36);
                let b = Vec3::new(x + s * 0.21, 0.0, TABLE.z + end * 0.45);
                let turn = Quat::from_rotation_arc(Vec3::Y, (a - b).normalize());
                wood.block(
                    Vec3::new(0.034, (a - b).length(), 0.07),
                    0.003,
                    (a + b) * 0.5,
                    turn,
                );
            }
            wood.block(
                Vec3::new(0.36, 0.06, 0.022),
                0.003,
                Vec3::new(x, 0.26, TABLE.z + end * 0.455),
                Quat::IDENTITY,
            );
            // Galvanized steel hinge plates & carriage bolt heads at the trestle crown.
            hardware.cuboid(
                Vec3::new(0.082, 0.062, 0.006),
                Vec3::new(x, top - 0.058, TABLE.z + end * 0.40),
                Quat::IDENTITY,
            );
            for sx in [-0.024_f32, 0.024] {
                let b = Vec3::new(x + sx, top - 0.068, TABLE.z + end * 0.403);
                hardware.rod(b, b + Vec3::Z * (end * 0.008), 0.005, 6);
            }
        }
    }
    set.colliders.push(Collider::cuboid(
        TABLE - Vec3::Y * (top * 0.5),
        Vec3::new(2.2, top, 1.1),
    ));

    // The sheets: the whale on top, the plan beneath it, the letter, the pad.
    let mut sheets = Batch::new();
    let lie = |x: f32, y: f32, z: f32| TABLE + Vec3::new(x, y, z);
    sheets.at(
        &leaf(Vec2::new(0.84, 0.84), [0.002, 0.002, 0.498, 0.998], 0.016),
        lie(-0.46, 0.0030, 0.04),
        Quat::from_rotation_y(0.10),
    );
    let small = |x0: f32, y0: f32, w: f32, h: f32| {
        [
            x0 / 2048.0,
            y0 / 1024.0,
            (x0 + w) / 2048.0,
            (y0 + h) / 1024.0,
        ]
    };
    sheets.at(
        &leaf(
            Vec2::new(0.21, 0.297),
            small(1034.0, 522.0, 336.0, 476.0),
            0.010,
        ),
        lie(0.90, 0.0036, 0.28),
        Quat::from_rotation_y(-0.35),
    );
    sheets.at(
        &leaf(
            Vec2::new(0.15, 0.24),
            small(1382.0, 522.0, 296.0, 476.0),
            0.003,
        ),
        lie(0.86, 0.0120, -0.18),
        Quat::from_rotation_y(0.28),
    );
    let over = leaf(Vec2::new(0.92, 0.46), [0.502, 0.002, 0.998, 0.498], 0.012);
    sheets.at(&over, lie(0.22, 0.0055, 0.06), Quat::from_rotation_y(-0.07));
    set.trim(sheets, paper, "drawings");
    let mut pad = Batch::new();
    pad.block(
        Vec3::new(0.152, 0.010, 0.242),
        0.001,
        lie(0.86, 0.005, -0.18),
        Quat::from_rotation_y(0.28),
    );
    set.trim(pad, set.stuff.matt(0xe6e1d2), "pad");
    // A rolled drawing, pencils, a tape, a mug of something long dry, a brick as a paperweight.
    let mut rolls = Batch::new();
    rolls.at(
        &kit::hollow(0.030, 0.002, 0.86, 24),
        lie(0.08, 0.031, -0.40),
        Quat::from_rotation_y(0.08),
    );
    rolls.at(
        &kit::hollow(0.024, 0.002, 0.70, 20),
        lie(0.16, 0.025, -0.335),
        Quat::from_rotation_y(0.11),
    );
    set.trim(rolls, set.stuff.matt(0xe3dcc8), "rolls");
    let mut brick = Batch::new();
    brick.block(
        Vec3::new(0.215, 0.065, 0.1025),
        0.005,
        lie(-0.80, 0.037, -0.28),
        Quat::from_rotation_y(0.5),
    );
    set.trim(brick, set.stuff.matt(0x9a4f38), "paperweight");
    let mut mug = Parts::new();
    let foot = lie(0.56, 0.0, -0.30);
    mug.add(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.036, 0.0),
                (0.040, 0.005),
                (0.041, 0.088),
                (0.0395, 0.092),
                (0.0375, 0.088),
                (0.0365, 0.010),
                (0.0, 0.008),
            ],
            36,
        ),
        Mat4::from_translation(foot),
    );
    mug.bent(
        &[
            foot + Vec3::new(0.039, 0.074, 0.0),
            foot + Vec3::new(0.062, 0.072, 0.004),
            foot + Vec3::new(0.070, 0.048, 0.006),
            foot + Vec3::new(0.058, 0.024, 0.004),
            foot + Vec3::new(0.039, 0.018, 0.0),
        ],
        0.0052,
        10,
    );
    let mut mugs = Batch::new();
    mugs.parts(mug);
    set.trim(mugs, set.stuff.paint(0xe9e4d6), "mug");
    let mut tea = Batch::new();
    tea.at(
        &kit::lathe(&[(0.037, 0.0), (0.0, 0.0)], 24),
        foot + Vec3::Y * 0.030,
        Quat::IDENTITY,
    );
    set.trim(tea, set.stuff.matt(0x2c1a10), "tea");
    let mut pencil = Parts::new();
    for (x, z, yaw) in [(0.30_f32, 0.36_f32, 0.3_f32), (0.40, 0.40, 0.9)] {
        let d = Quat::from_rotation_y(yaw) * Vec3::X;
        let p = lie(x, 0.0075, z);
        pencil.rod(p, p + d * 0.155, 0.0036, 6).cone(
            p + d * 0.155,
            p + d * 0.172,
            0.0036,
            0.0006,
            6,
        );
    }
    let mut pencils = Batch::new();
    pencils.parts(pencil);
    set.trim(pencils, set.stuff.paint(0xc4342a), "pencils");
    // A builder's pocket tape measure beside the pencils.
    let tape_at = lie(0.56, 0.036, 0.34);
    let tape_turn = Quat::from_rotation_y(-0.55);
    let mut tape_case = Batch::new();
    tape_case.cuboid(Vec3::new(0.074, 0.072, 0.034), tape_at, tape_turn);
    set.trim(tape_case, set.stuff.plastic(0xd99b1e), "tape-case");
    let mut tape_grip = Batch::new();
    tape_grip.cuboid(
        Vec3::new(0.052, 0.054, 0.038),
        tape_at + tape_turn * Vec3::new(-0.006, 0.004, 0.0),
        tape_turn,
    );
    set.trim(tape_grip, set.stuff.matt(0x1b1c1d), "tape-grip");
    hardware.cuboid(
        Vec3::new(0.024, 0.014, 0.004),
        tape_at + tape_turn * Vec3::new(0.044, -0.024, 0.0),
        tape_turn,
    );

    // The goalpost of scaffold tube that carries the lamp.
    for side in [-1.0_f32, 1.0] {
        let p = Vec3::new(TABLE.x + side * 1.42, 0.0, TABLE.z);
        steel.rod(p, p.with_y(HOOK.y + 0.16), 0.024, 14);
        steel.block(
            Vec3::new(0.15, 0.007, 0.15),
            0.002,
            p + Vec3::Y * 0.0035,
            Quat::IDENTITY,
        );
        let brace = p + Vec3::Z * 0.62;
        steel.rod(brace, p.with_y(1.35) + Vec3::Z * 0.03, 0.024, 12);
        // Baseplate for the diagonal brace and swivel coupler where it meets the upright.
        hardware.cuboid(
            Vec3::new(0.15, 0.007, 0.15),
            brace + Vec3::Y * 0.0035,
            Quat::IDENTITY,
        );
        let join = p.with_y(1.35) + Vec3::Z * 0.018;
        hardware.cuboid(Vec3::new(0.072, 0.080, 0.084), join, Quat::IDENTITY);
        hardware.rod(
            join + Vec3::new(0.036, 0.0, 0.01),
            join + Vec3::new(0.056, 0.0, 0.01),
            0.008,
            6,
        );
        set.colliders.push(Collider::cylinder(p, 0.05, 2.8));
    }
    let y = HOOK.y + 0.046;
    steel.rod(
        Vec3::new(TABLE.x - 1.62, y, TABLE.z),
        Vec3::new(TABLE.x + 1.62, y, TABLE.z),
        0.024,
        14,
    );
    for side in [-1.0_f32, 1.0] {
        let c = Vec3::new(TABLE.x + side * 1.42, y, TABLE.z + 0.02);
        hardware.cuboid(Vec3::new(0.085, 0.07, 0.07), c, Quat::IDENTITY);
        hardware.rod(
            c + Vec3::new(0.0, 0.0, 0.034),
            c + Vec3::new(0.0, 0.0, 0.052),
            0.008,
            6,
        );
    }
    set.detail(ply, set.mats.ply, "site-table");
    set.detail(wood, set.mats.timber, "site-trestles");
    set.detail(steel, set.mats.galv, "site-goalpost");
    set.trim(hardware, set.mats.galv, "site-hardware");
}

/// The lamp over the table: a bulb in a wire cage under a tin shade, on its lead.
fn lamp(set: &mut Set<'_, '_>) -> (NodeId, Vec<NodeId>) {
    // The draught of the whale going by stirs the outer group, a push swings the inner one.
    let outer = set.scene.add_group(
        "lamp-draught",
        Transform {
            position: HOOK,
            ..Transform::IDENTITY
        },
    );
    let inner = set.scene.add_group_to(outer, "lamp", Transform::IDENTITY);
    let down = |y: f32| Vec3::Y * -y;
    let mut black = Parts::new();
    black.bent(
        &[down(0.0), down(LEAD * 0.5) + Vec3::X * 0.004, down(LEAD)],
        0.0045,
        8,
    );
    black.add(
        &kit::lathe(
            &[
                (0.0, -LEAD - 0.11),
                (0.024, -LEAD - 0.11),
                (0.026, -LEAD - 0.02),
                (0.015, -LEAD + 0.02),
                (0.006, -LEAD + 0.03),
            ],
            24,
        ),
        Mat4::IDENTITY,
    );
    black.bent(
        &[
            Vec3::new(0.0, 0.0, -0.03),
            Vec3::new(0.0, 0.10, -0.028),
            Vec3::new(0.0, 0.10, 0.028),
            Vec3::new(0.0, 0.0, 0.03),
        ],
        0.004,
        8,
    );
    let shade = kit::lathe(
        &[
            (0.028, -LEAD - 0.045),
            (0.032, -LEAD - 0.052),
            (0.135, -LEAD - 0.115),
            (0.142, -LEAD - 0.128),
            (0.139, -LEAD - 0.128),
            (0.131, -LEAD - 0.119),
            (0.030, -LEAD - 0.056),
        ],
        48,
    );
    let mut cage = Parts::new();
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let p = |r: f32, y: f32| Vec3::new(a.cos() * r, -LEAD - y, a.sin() * r);
        cage.bent(
            &[
                p(0.036, 0.085),
                p(0.058, 0.12),
                p(0.060, 0.18),
                p(0.044, 0.235),
                p(0.004, 0.256),
            ],
            0.0019,
            6,
        );
    }
    for (r, y) in [(0.0595_f32, 0.145_f32), (0.057, 0.20)] {
        cage.ring(Vec3::Y * (-LEAD - y), Vec3::Y, r, 0.0019);
    }
    let bulb = kit::lathe(
        &[
            (0.0, -LEAD - 0.222),
            (0.018, -LEAD - 0.217),
            (0.029, -LEAD - 0.200),
            (0.032, -LEAD - 0.178),
            (0.026, -LEAD - 0.150),
            (0.016, -LEAD - 0.122),
            (0.014, -LEAD - 0.108),
        ],
        28,
    );
    // Its filament, zigzag between two wires.
    let mut coil = Parts::new();
    let zigzag: Vec<Vec3> = (0..=8)
        .map(|k| {
            let a = (k as f32 / 8.0 - 0.5) * 2.2;
            Vec3::new(
                a.sin() * 0.019,
                -LEAD - 0.178 - 0.011 * (k % 2) as f32,
                a.cos() * 0.010,
            )
        })
        .collect();
    coil.add(&kit::wire(&zigzag, 0.0016, 6), Mat4::IDENTITY);
    for end in [zigzag.first(), zigzag.last()].into_iter().flatten() {
        coil.rod(
            *end,
            Vec3::new(end.x * 0.3, -LEAD - 0.115, end.z * 0.3),
            0.0007,
            5,
        );
    }
    let hang = |scene: &mut Scene,
                mesh: MeshData,
                material: StandardMaterial,
                name: &str,
                shadow: bool| {
        let mesh = Mesh::new(Geometry::custom(mesh), material)
            .with_name(name)
            .with_cast_shadow(shadow);
        kit::child(scene, inner, mesh)
    };
    let rubber = set.stuff.matt(0x17181a);
    let tin = set.stuff.paint(0x2f5b43).with_double_sided(true);
    let parts = [
        hang(&mut set.scene, black.mesh(), rubber, "lamp-lead", false),
        hang(&mut set.scene, shade, tin, "lamp-shade", true),
        hang(
            &mut set.scene,
            cage.mesh(),
            set.mats.galv,
            "lamp-cage",
            true,
        ),
        // Dim enough for the eye: the light comes from the lamp below and the glow from the picture.
        hang(
            &mut set.scene,
            coil.mesh(),
            StandardMaterial::emissive_hex(0xffe0ac, 6.0),
            "lamp-filament",
            false,
        ),
        hang(
            &mut set.scene,
            bulb,
            StandardMaterial::emissive_hex(0xffc98a, 2.1).transparent(0.62),
            "lamp-bulb",
            false,
        ),
    ];
    set.probe_lit.extend(parts);
    let index = set.scene.spot_lights().len();
    let at = HOOK - Vec3::Y * (LEAD + 0.14);
    set.scene.add_spot_light(
        SpotLight::look_at(at, at - Vec3::Y, HALOGEN, 13.0, 9.0, 1.24)
            .with_angles(0.95, 1.24)
            .with_cast_shadow(true)
            .with_shadow_bias(0.000_6),
    );
    set.animators
        .push(Box::new(move |scene: &mut Scene, time: f32| {
            // It never hangs quite still: the whale stirs the air each time it comes round.
            let near = 0.5 + 0.5 * (time * TAU / 36.0 - 1.0).cos();
            let stir = 0.012 + 0.030 * near * near;
            let sway = Quat::from_rotation_z(stir * (time * 3.55).sin())
                * Quat::from_rotation_x(stir * 0.6 * (time * 3.55 + 1.1).sin());
            if let Some(t) = scene.transform_mut(outer) {
                t.rotation = sway;
            }
            let hang = scene.world_matrix(inner);
            if let Some(light) = scene.spot_lights_mut().get_mut(index) {
                light.position = hang.transform_point3(Vec3::Y * -(LEAD + 0.165));
                light.direction = hang
                    .transform_vector3(Vec3::NEG_Y)
                    .normalize_or(Vec3::NEG_Y);
            }
        }));
    (inner, parts.to_vec())
}

/// Somebody sat up here and counted how often the whale came round.
fn tally(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let (wide, high) = (1.9_f32, 0.95_f32);
    let middle = Vec3::new(-WALL_X + 0.006, deck::TOP + 1.18, 3.0);
    let point = |u: f32, v: f32| {
        let p = middle + Vec3::new(0.0, (0.5 - v) * high, (0.5 - u) * wide);
        (p, [u, damp::STAINS + (1.0 - damp::STAINS) * v])
    };
    let mut marks = Batch::new();
    marks.add(
        &super::shell::towards(sheet(1, 1, point), Vec3::X),
        Mat4::IDENTITY,
    );
    let look = ground::layer(set, damp::PICTURE)?;
    set.trim(marks, look, "tally");
    // A stub of chalk on the toe of the pier below it, and a litter of ends.
    let mut ends = Parts::new();
    let mut rng = Rng::new(6);
    for _ in 0..7 {
        let p = Vec3::new(
            -WALL_X + rng.range(0.10, 0.36),
            deck::TOP + 0.005,
            3.0 + rng.jitter(0.6),
        );
        let d = Quat::from_rotation_y(rng.range(0.0, TAU)) * Vec3::X;
        ends.rod(p, p + d * rng.range(0.012, 0.035), 0.0048, 8);
    }
    let mut batch = Batch::new();
    batch.parts(ends);
    set.trim(batch, set.stuff.matt(0xe8e8e2), "chalk-ends");
    Ok(())
}
