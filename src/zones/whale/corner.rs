//! What hangs and stands by the way out: a board with the last orders on it, somebody's vest, a
//! fire point, and the rings for the river, still black and tied together as they were delivered.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, Rng, retouch, sheet, smooth};
use super::shell::towards;
use super::{Mats, Set, WALL_Z, site};
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Collider};

/// The wall itself, and the face of the pier in it.
const WALL: f32 = -WALL_Z;
const PIER: Vec3 = Vec3::new(-9.4, 0.0, WALL + 0.18);
/// The middle of the stack of rings.
pub const RINGS: Vec3 = Vec3::new(-8.62, 0.0, WALL + 0.68);
/// The fire point in front of the pier, and how much room it takes.
pub const POINT: Vec3 = Vec3::new(PIER.x, 0.0, PIER.z + 0.19);
pub const ROOM: Vec3 = Vec3::new(0.50, 0.96, 0.34);
/// The row of pegs over the sheets of ply: its middle, and how far apart they are.
pub const PEGS: Vec3 = Vec3::new(-10.72, 1.93, WALL);
pub const APART: f32 = 0.44;

/// Builds all of it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let paper = site::paper(set)?;
    board(set, paper);
    pegs(set);
    point(set);
    rings(set);
    Ok(())
}

/// What the notice board is made of, as the bake has it.
fn fibreboard(mats: &Mats) -> StandardMaterial {
    mats.card.with_color_hex(0xb9a78c)
}

/// Presses the notice board: its ribs are as fine and as flat as those of real fibreboard. Runs
/// after the bake.
pub fn press(scene: &mut Scene, mats: &Mats) {
    retouch(scene, &fibreboard(mats), |look| {
        look.color = look.color.map(|c| c * 0.86);
        look.color[0] *= 0.82;
        look.uv_scale = look.uv_scale.map(|s| s * 2.4);
        look.normal_scale = 0.16;
    });
}

/// The sheet of fibreboard with what was pinned to it.
fn board(set: &mut Set<'_, '_>, paper: StandardMaterial) {
    let middle = Vec3::new(-8.48, 1.72, WALL + 0.016);
    let mut back = Batch::new();
    back.block(
        Vec3::new(1.04, 0.74, 0.018),
        0.002,
        middle,
        Quat::from_rotation_z(-0.012),
    );
    set.detail(back, fibreboard(&set.mats), "notice-board");
    let mut sheets = Batch::new();
    let mut pins = Batch::new();
    // Paper is modelled lying with its head to the back.
    let up = Quat::from_rotation_x(FRAC_PI_2);
    let mut pin = |x: f32, y: f32, size: Vec2, part: [f32; 4], lean: f32, curl: f32| {
        let turn = Quat::from_rotation_z(lean);
        let at = middle + Vec3::new(x, y, 0.0135);
        sheets.at(&site::leaf(size, part, curl), at, turn * up);
        let wide = if size.x > 0.4 { 0.46 } else { 0.0 };
        for side in [-1.0_f32, 1.0] {
            let on = at + turn * Vec3::new(side * wide * size.x, size.y * 0.46, 0.0);
            pins.rod(on, on + Vec3::Z * 0.007, 0.005, 8);
        }
    };
    let part = |x: f32, y: f32, w: f32, h: f32| {
        [x / 2048.0, y / 1024.0, (x + w) / 2048.0, (y + h) / 1024.0]
    };
    pin(
        -0.19,
        0.15,
        Vec2::new(0.60, 0.30),
        [0.502, 0.002, 0.998, 0.498],
        0.02,
        0.010,
    );
    pin(
        0.33,
        0.10,
        Vec2::new(0.23, 0.325),
        part(1034.0, 522.0, 336.0, 476.0),
        -0.05,
        0.014,
    );
    pin(
        -0.36,
        -0.20,
        Vec2::new(0.24, 0.24),
        [0.002, 0.002, 0.498, 0.998],
        -0.04,
        0.012,
    );
    pin(
        0.05,
        -0.17,
        Vec2::new(0.15, 0.24),
        part(1382.0, 522.0, 296.0, 476.0),
        0.06,
        0.016,
    );
    set.trim(sheets, paper, "notices");
    set.trim(pins, set.stuff.matt(0xc23a2a), "notice-pins");
}

/// A batten with pegs in it: a vest, a coil of rope and a lead.
fn pegs(set: &mut Set<'_, '_>) {
    let mut wood = Batch::new();
    let mut pegs = Batch::new();
    wood.block(
        Vec3::new(4.0 * APART, 0.085, 0.022),
        0.003,
        PEGS + Vec3::Z * 0.012,
        Quat::from_rotation_z(0.006),
    );
    let peg = |k: i32| PEGS + Vec3::new((k as f32 - 1.5) * APART, 0.0, 0.022);
    for k in 0..4 {
        let (from, to) = (peg(k), peg(k) + Vec3::new(0.0, 0.022, 0.105));
        pegs.rod(from, to, 0.0085, 10);
        pegs.rod(
            to - Vec3::Z * 0.004,
            to + Vec3::new(0.0, 0.001, 0.006),
            0.0125,
            10,
        );
    }
    set.detail(wood, set.mats.timber, "pegs");
    set.trim(pegs, set.mats.galv, "pegs");
    vest(set, peg(0) + Vec3::new(0.0, 0.0, 0.035));
    coils(set, peg(2), peg(3));
}

/// A vest hung up by its collar.
fn vest(set: &mut Set<'_, '_>, peg: Vec3) {
    // How wide half of it is, `y` below the peg: shoulders that droop, armholes, the hem.
    let half = |y: f32| {
        let shoulder = 0.055 + 0.150 * smooth(0.0, 0.13, y);
        let hole = 0.050 * smooth(0.13, 0.17, y) * smooth(0.40, 0.30, y);
        shoulder - hole + 0.030 * smooth(0.25, 0.66, y)
    };
    let cloth = |x: f32, y: f32, out: f32| {
        // Folds that run down from the peg and open towards the hem, and the sides fall back.
        let full = smooth(0.02, 0.50, y);
        let fold = 0.017 * full * ((x * 31.0 + 0.6).sin() + 0.6 * (x * 57.0 - y * 3.0).sin());
        let back = 0.055 * (x / 0.22).powi(2);
        let sag = 0.030 * (x / 0.2).abs().powf(1.4) * smooth(0.2, 0.0, y);
        peg + Vec3::new(x, -y - sag, 0.030 * full + fold - back + out)
    };
    let (mut orange, mut bands) = (Batch::new(), Batch::new());
    let body = |u: f32, v: f32| {
        let y = 0.66 * v;
        (cloth((u * 2.0 - 1.0) * half(y), y, 0.0), [u, v])
    };
    orange.add(&towards(sheet(28, 30, body), Vec3::Z), Mat4::IDENTITY);
    let band = |u: f32, v: f32| {
        let y = 0.47 + 0.052 * v;
        (cloth((u * 2.0 - 1.0) * half(y), y, 0.0025), [u, v])
    };
    bands.add(&towards(sheet(28, 2, band), Vec3::Z), Mat4::IDENTITY);
    for side in [-1.0_f32, 1.0] {
        let brace = |u: f32, v: f32| {
            let y = 0.055 + 0.415 * v;
            (
                cloth(side * (0.075 + 0.045 * v) + (u - 0.5) * 0.046, y, 0.0025),
                [u, v],
            )
        };
        bands.add(&towards(sheet(3, 18, brace), Vec3::Z), Mat4::IDENTITY);
    }
    // The opening down the front.
    let zip: Vec<Vec3> = (0..=14)
        .map(|k| cloth(0.004, 0.05 + 0.61 * k as f32 / 14.0, 0.001))
        .collect();
    let mut dark = Batch::new();
    dark.add(&kit::wire(&zip, 0.0035, 5), Mat4::IDENTITY);
    set.trim(orange, set.stuff.matt(0xf0682a), "vest");
    set.trim(bands, set.stuff.matt(0xd3d8d2), "vest-bands");
    set.trim(dark, set.stuff.matt(0x2a2622), "vest-zip");
}

/// A hank of blue rope and an orange lead.
fn coils(set: &mut Set<'_, '_>, rope: Vec3, lead: Vec3) {
    let mut rng = Rng::new(12);
    let mut hank = |at: Vec3, wide: f32, long: f32, turns: i32, thick: f32| {
        let mut batch = Batch::new();
        for k in 0..turns {
            let (w, l) = (wide * rng.range(0.82, 1.10), long * rng.range(0.90, 1.06));
            let out = 0.020 + 0.012 * k as f32;
            let swing = rng.jitter(0.012);
            let path: Vec<Vec3> = (0..=34)
                .map(|i| {
                    let a = i as f32 / 34.0 * TAU;
                    // Drawn together where it hangs from the peg.
                    let y = -l * (1.0 - a.cos()) * 0.5;
                    let x = a.sin() * w * smooth(-0.02, 0.5, -y / l).max(0.16);
                    at + Vec3::new(x + swing * y / -l, y + 0.016, out)
                })
                .collect();
            batch.add(&kit::wire(&path, thick, 6), Mat4::IDENTITY);
        }
        batch
    };
    let mut blue = hank(rope, 0.115, 0.46, 6, 0.0065);
    // Wound round itself to keep it, and an end.
    for k in 0..4 {
        let mut wrap = Parts::new();
        wrap.ring(
            rope + Vec3::new(0.0, -0.088 - 0.013 * k as f32, 0.050),
            Vec3::new(0.05, 1.0, 0.1).normalize(),
            0.036,
            0.0065,
        );
        blue.parts(wrap);
    }
    let orange = hank(lead, 0.13, 0.30, 6, 0.0048);
    let mut plug = Batch::new();
    plug.block(
        Vec3::new(0.030, 0.050, 0.030),
        0.005,
        lead + Vec3::new(0.085, -0.345, 0.055),
        Quat::from_rotation_z(0.3),
    );
    set.trim(blue, set.stuff.matt(0x2f6fa8), "rope");
    set.trim(orange, set.stuff.paint(0xd9662a), "lead");
    set.trim(plug, set.stuff.matt(0x1c1c1d), "lead-plug");
}

/// Two extinguishers on their stand, a bell over them, and the box for cut fingers on the pier.
fn point(set: &mut Set<'_, '_>) {
    let (mut red, mut black, mut pale, mut steel) =
        (Batch::new(), Batch::new(), Batch::new(), Batch::new());
    let at = |x: f32, y: f32, z: f32| POINT + Vec3::new(x, y, z);
    // The stand: a back plate, a tray, a rail.
    red.block(
        Vec3::new(0.46, 0.90, 0.012),
        0.004,
        at(0.0, 0.49, -0.135),
        Quat::IDENTITY,
    );
    red.block(
        Vec3::new(0.48, 0.035, 0.31),
        0.006,
        at(0.0, 0.048, 0.0),
        Quat::IDENTITY,
    );
    for x in [-0.20_f32, 0.20] {
        for z in [-0.12_f32, 0.12] {
            steel.rod(at(x, 0.0, z), at(x, 0.034, z), 0.016, 10);
        }
    }
    let body = kit::lathe(
        &[
            (0.0, 0.0),
            (0.070, 0.0),
            (0.076, 0.012),
            (0.076, 0.355),
            (0.066, 0.395),
            (0.038, 0.420),
            (0.022, 0.428),
            (0.020, 0.455),
            (0.0, 0.455),
        ],
        28,
    );
    for (k, x) in [-0.112_f32, 0.112].into_iter().enumerate() {
        let foot = at(x, 0.066, 0.015);
        let turn = Quat::from_rotation_y(0.35 - 0.8 * k as f32);
        red.at(&body, foot, turn);
        // What is in it is told by its band: cream for foam, black for gas.
        let band = kit::lathe(&[(0.0768, 0.255), (0.0768, 0.325)], 28);
        let label = kit::lathe(&[(0.0764, 0.105), (0.0764, 0.215)], 28);
        if k == 0 { &mut pale } else { &mut black }.at(&band, foot, turn);
        pale.at(&label, foot, turn);
        let on = |p: Vec3| foot + turn * p;
        steel.block(
            Vec3::new(0.022, 0.010, 0.125),
            0.003,
            on(Vec3::new(0.0, 0.474, 0.030)),
            turn * Quat::from_rotation_x(-0.20),
        );
        black.block(
            Vec3::new(0.020, 0.010, 0.105),
            0.003,
            on(Vec3::new(0.0, 0.502, 0.032)),
            turn * Quat::from_rotation_x(-0.52),
        );
        let mut hose = Parts::new();
        hose.bent(
            &[
                on(Vec3::new(0.0, 0.455, -0.02)),
                on(Vec3::new(0.06, 0.462, -0.01)),
                on(Vec3::new(0.104, 0.39, 0.01)),
                on(Vec3::new(0.098, 0.23, 0.02)),
                on(Vec3::new(0.086, 0.13, 0.03)),
            ],
            0.0085,
            8,
        );
        hose.cone(
            on(Vec3::new(0.088, 0.145, 0.028)),
            on(Vec3::new(0.080, 0.060, 0.036)),
            0.0095,
            0.018,
            12,
        );
        black.parts(hose);
        red.block(
            Vec3::new(0.006, 0.026, 0.026),
            0.002,
            on(Vec3::new(-0.024, 0.468, 0.0)),
            turn,
        );
    }
    // A bell turned by hand.
    let bell = Quat::from_rotation_x(FRAC_PI_2);
    let dome = kit::lathe(
        &[
            (0.105, 0.0),
            (0.104, 0.012),
            (0.086, 0.040),
            (0.045, 0.058),
            (0.0, 0.062),
        ],
        32,
    );
    red.at(&dome, at(0.0, 0.79, -0.118), bell);
    steel.rod(at(0.0, 0.79, -0.06), at(0.0, 0.79, -0.044), 0.014, 12);
    steel.rod(at(0.0, 0.79, -0.047), at(0.052, 0.745, -0.047), 0.005, 8);
    steel.rod(
        at(0.052, 0.745, -0.052),
        at(0.052, 0.745, -0.020),
        0.0075,
        8,
    );

    let mut green = Batch::new();
    let aid = PIER + Vec3::new(0.0, 1.62, 0.055);
    green.block(Vec3::new(0.29, 0.22, 0.105), 0.010, aid, Quat::IDENTITY);
    for size in [
        Vec3::new(0.108, 0.036, 0.003),
        Vec3::new(0.036, 0.108, 0.003),
    ] {
        pale.cuboid(size, aid + Vec3::new(-0.052, 0.0, 0.0535), Quat::IDENTITY);
    }
    for y in [0.052_f32, 0.026, 0.0, -0.026] {
        let long = if y > 0.04 { 0.082 } else { 0.066 };
        pale.cuboid(
            Vec3::new(long, if y > 0.04 { 0.012 } else { 0.005 }, 0.003),
            aid + Vec3::new(0.032 + long * 0.5, y, 0.0535),
            Quat::IDENTITY,
        );
    }
    set.detail(red, set.stuff.paint(0xa92a20), "fire-point");
    set.trim(green, set.stuff.paint(0x2f7350), "first-aid");
    set.trim(black, set.stuff.matt(0x1c1c1d), "fire-point-hose");
    set.trim(pale, set.stuff.matt(0xe6e0cf), "fire-point-labels");
    set.trim(steel, set.mats.galv, "fire-point-steel");
    set.colliders
        .push(Collider::cuboid(POINT + Vec3::Y * (ROOM.y * 0.5), ROOM));
}

/// Five inner tubes, one on the other, and one that rolled off.
fn rings(set: &mut Set<'_, '_>) {
    let (mut rubber, mut twine, mut tag) = (Batch::new(), Batch::new(), Batch::new());
    let mut rng = Rng::new(52);
    const R: f32 = 0.335;
    const THICK: f32 = 0.112;
    let tube = |flat: f32, soft: f32| {
        let point = |u: f32, v: f32| {
            let (a, b) = (u * TAU, v * TAU);
            // Not quite full: it spreads where it lies, and has a fold or two on its inside.
            let pucker = 0.004 * soft * (a * 13.0).sin() * smooth(0.2, 1.0, -b.cos());
            let r = R + b.cos() * (THICK + 0.010 * flat) + pucker;
            let y = b.sin() * THICK * (1.0 - 0.14 * flat);
            (Vec3::new(a.cos() * r, y, a.sin() * r), [u * 2.0, v * 0.7])
        };
        sheet(32, 10, point)
    };
    let mut tops = 0.0;
    for k in 0..5 {
        let flat = 1.0 - 0.18 * k as f32;
        let high = THICK * (1.0 - 0.14 * flat) * 0.985;
        let at = RINGS + Vec3::new(rng.jitter(0.022), tops + high, rng.jitter(0.022));
        let turn =
            Quat::from_rotation_y(rng.range(0.0, TAU)) * Quat::from_rotation_x(rng.jitter(0.012));
        let mut mesh = tube(flat, rng.range(0.4, 1.4));
        for v in &mut mesh.vertices {
            let p = Vec3::from(v.pos);
            let side = (p - p.with_y(0.0).normalize_or(Vec3::X) * R).normalize_or(Vec3::Y);
            if Vec3::from(v.normal).dot(side) < 0.0 {
                v.normal = (-Vec3::from(v.normal)).to_array();
            }
        }
        kit::fix_winding(&mut mesh);
        rubber.at(&mesh, at, turn);
        // The valve stands up on its inside.
        let valve = at + turn * Vec3::new(R - THICK * 0.80, 0.035, 0.0);
        twine.rod(valve, valve + Vec3::new(-0.01, 0.034, 0.0), 0.0045, 8);
        tops += 2.0 * high;
    }
    for a in [0.75_f32, 2.75, 4.9] {
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let near = RINGS + d * (R - THICK - 0.012);
        let far = RINGS + d * (R + THICK + 0.026);
        let round = [
            near.with_y(0.004),
            near.with_y(tops - 0.05),
            (RINGS + d * (R - 0.05)).with_y(tops + 0.004),
            (RINGS + d * (R + 0.05)).with_y(tops + 0.003),
            far.with_y(tops - 0.10),
            far.with_y(0.12),
            (RINGS + d * R).with_y(0.003),
        ];
        twine.add(&kit::wire(&round, 0.0038, 5), Mat4::IDENTITY);
    }
    // The label it came with, on a string.
    let label = RINGS + Vec3::new(0.335, tops - 0.17, 0.375);
    tag.block(
        Vec3::new(0.075, 0.125, 0.002),
        0.0008,
        label,
        Quat::from_rotation_y(0.72) * Quat::from_rotation_z(0.12) * Quat::from_rotation_x(0.06),
    );
    twine.rod(
        label + Vec3::Y * 0.058,
        label + Vec3::new(-0.04, 0.17, -0.06),
        0.0016,
        5,
    );
    set.detail(
        rubber,
        set.stuff.matt(0x2b2c2d).with_roughness(0.62),
        "tubes",
    );
    set.trim(twine, set.stuff.matt(0xb39d74), "tubes-twine");
    set.trim(tag, set.stuff.matt(0xd9c28a), "tubes-tag");
    set.colliders.push(Collider::cylinder(RINGS, 0.46, tops));
}
