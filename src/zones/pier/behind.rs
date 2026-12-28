//! The room behind the sky: the bare back of the canvas on its frame, the bench of whoever painted
//! it, a crate for the moon, and the slide out.

use relic::prelude::*;

use super::plan::{BACK, BRIDGE, BRIDGE_SIZE, CLOTH, EAVES, FLOOR, HALL, RENT, SEAM, ease};
use super::shell::{HOLE, MOUTH, Set, collar, gable};
use super::sky::cloud;
use super::state::Pier;
use super::tower::plank;
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::interact::things::{Stuff, unshadowed};
use crate::zone::{BuildCtx, BuildResult, Collider};

/// Half the width of the room, and how high it is.
const ROOM: (f32, f32) = (2.4, 3.3);
/// The crate the moon came in: the middle of its floor, half its size and its height.
const CRATE: Vec3 = Vec3::new(-0.72, BRIDGE.y, -15.72);
const CRATE_SIZE: (f32, f32) = (0.56, 0.52);
/// How big the moon is that lands in it.
const LANDS: f32 = 0.52;
/// The easel and the stool in front of it.
const EASEL: Vec3 = Vec3::new(2.62, BRIDGE.y, -16.75);
const STOOL: Vec3 = Vec3::new(2.02, BRIDGE.y, -16.0);
/// The bulb over all of it.
pub const BULB: Vec3 = Vec3::new(0.35, BRIDGE.y + 2.42, -16.3);

/// The colours of the painter's things, in their places in the picture sheet.
#[derive(Clone, Copy)]
enum Hue {
    Night = 0,
    Sea = 1,
    Moon = 2,
    Red = 3,
    Black = 7,
    Tin = 8,
    Brass = 9,
    Bristle = 10,
    Paper = 11,
    Wood = 12,
    Dark = 13,
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Adds what `make` builds to `parts`, all of it in one colour of the sheet.
fn dyed(parts: &mut Parts, hue: Hue, make: impl FnOnce(&mut Parts)) {
    let mut own = Parts::new();
    make(&mut own);
    let mut mesh = own.mesh();
    let at = [(hue as u8 as f32 + 0.5) / 16.0, 0.625];
    for vertex in &mut mesh.vertices {
        vertex.uv = at;
    }
    parts.add(&mesh, Mat4::IDENTITY);
}

/// Where the moon is `t` seconds after it went through the sky at `from`, how far it has turned, and
/// how big it is: into its crate, with one hop.
pub fn landing(from: Vec3, t: f32) -> (Vec3, f32, f32) {
    let k = ease(0.0, 1.0, t / 1.25);
    let rest = CRATE + Vec3::Y * (0.10 + LANDS * 0.86);
    let bow = 0.75 * (k * std::f32::consts::PI).sin();
    let hop = 0.13 * ((t - 1.25) * 5.5).sin().abs() * (-(t - 1.25).max(0.0) * 2.6).exp();
    let hop = if t > 1.25 { hop } else { 0.0 };
    let size = 0.9 + (LANDS - 0.9) * k;
    (from.lerp(rest, k) + Vec3::Y * (bow + hop), -2.3 * k, size)
}

/// Where the moon lies and how it looks today, once it has landed there.
pub fn relic(pier: &Pier) -> Option<(Vec3, Quat, Vec3)> {
    let (_, t) = pier.fell?;
    // Eighty-nine years are a long time for paste and paper.
    let at = CRATE + Vec3::Y * (0.08 + LANDS * 0.60);
    let turn = Quat::from_rotation_z(-2.3) * Quat::from_rotation_x(0.5);
    (t > 0.5).then_some((at, turn, v(1.02, 0.64, 1.0) * LANDS))
}

/// Builds the wall behind the sky and the room behind that. Returns the bulb, which burns in 1936.
pub fn build(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>, stuff: &Stuff) -> BuildResult<NodeId> {
    let sheet = ctx.texture(set.scene, "painter_albedo.jpg", TexKind::Color)?;
    let sheet = plain(0xffffff, 0.8, 0.0).with_albedo_map(sheet);
    shell(set);
    frame(set);
    Ok(bench(set, sheet, stuff))
}

fn shell(set: &mut Set<'_>) {
    let skins = set.skins;
    let thick = 0.35;
    let z1 = CLOTH - 0.42;
    let z0 = z1 - 0.2;
    let (left, right) = (SEAM.x - RENT.x, SEAM.x + RENT.x);
    let (low, top) = (BRIDGE.y, SEAM.y + RENT.y);
    let mut wall = Parts::new();
    set.solid(&mut wall, v(-HALL, FLOOR, z0), v(left, EAVES, z1));
    set.solid(&mut wall, v(right, FLOOR, z0), v(HALL, EAVES, z1));
    set.solid(&mut wall, v(left, top, z0), v(right, EAVES, z1));
    set.solid(&mut wall, v(left, FLOOR, z0), v(right, low, z1));
    gable(&mut wall, (z0 + z1) * 0.5, 0.2);
    // The canvas in front of it is as good as a wall: what floats against it must not end up behind it.
    set.colliders.extend([
        Collider::aabb(v(-HALL, FLOOR, z1), v(left, 14.0, CLOTH)),
        Collider::aabb(v(right, FLOOR, z1), v(HALL, 14.0, CLOTH)),
        Collider::aabb(v(left, top, z1), v(right, 14.0, CLOTH)),
        Collider::aabb(v(left, FLOOR, z1), v(right, low - 0.1, CLOTH)),
    ]);
    set.put(wall, skins.boards, "wall");
    set.colliders
        .push(Collider::aabb(v(-HALL, EAVES, z0), v(HALL, 14.0, z1)));

    let (half, high) = ROOM;
    let (x0, x1) = (BRIDGE.x - half, BRIDGE.x + half);
    let mut room = Parts::new();
    for x in [x0 - thick, x1] {
        set.solid(
            &mut room,
            v(x, low - 0.3, BACK),
            v(x + thick, low + high, z0),
        );
    }
    set.solid(
        &mut room,
        v(x0, low + high, BACK),
        v(x1, low + high + 0.2, z0),
    );
    let (a, b) = (MOUTH.x - HOLE, MOUTH.x + HOLE);
    let (d, u) = (MOUTH.y - HOLE, MOUTH.y + HOLE);
    set.solid(&mut room, v(x0, low, BACK - thick), v(a, low + high, BACK));
    set.solid(&mut room, v(b, low, BACK - thick), v(x1, low + high, BACK));
    set.solid(&mut room, v(a, u, BACK - thick), v(b, low + high, BACK));
    set.solid(&mut room, v(a, low, BACK - thick), v(b, d, BACK));
    let boards = skins.boards.with_normal_scale(0.25);
    set.put(room, boards.with_color_hex(0xa9998a), "behind");
    let mut floor = Parts::new();
    set.solid(&mut floor, v(x0, low - 0.3, BACK), v(x1, low, z0));
    set.put(floor, boards.with_color_hex(0x83705c), "behind-floor");
    // And over the gap to the bridge.
    let near = BRIDGE.z - BRIDGE_SIZE.z * 0.5;
    let mut sill = Parts::new();
    for k in 0..3_u8 {
        let deep = (near - z1) / 3.0;
        plank(
            &mut sill,
            v(right - left, 0.05, deep - 0.01),
            v(SEAM.x, low - 0.025, z1 + deep * (f32::from(k) + 0.5)),
            Quat::IDENTITY,
            u32::from(k) + 96,
        );
    }
    set.trim(sill, skins.jetty, "sill");
    (set.colliders).push(Collider::aabb(v(left, low - 0.1, z1), v(right, low, near)));
    collar(set, MOUTH, -1.0);
}

/// The back of the canvas: bare, laced to a frame of battens with braces across it.
fn frame(set: &mut Set<'_>) {
    let (half, high) = ROOM;
    let z = CLOTH - 0.70;
    let (low, roof) = (BRIDGE.y, BRIDGE.y + high);
    let (x0, x1) = (BRIDGE.x - half, BRIDGE.x + half);
    let (left, right) = (SEAM.x - RENT.x, SEAM.x + RENT.x);
    let top = SEAM.y + RENT.y;
    let mut cloth = Parts::new();
    let mut wood = Parts::new();
    let mut lace = Parts::new();
    for (a, b, c, d) in [
        (x0, left - 0.1, low, roof),
        (right + 0.1, x1, low, roof),
        (left - 0.1, right + 0.1, top + 0.05, roof),
    ] {
        cloth.sheet(14, 24, |u, w| {
            let (x, y) = (b + (a - b) * u, c + (d - c) * w);
            // Tight at the battens and slack between them.
            let slack = (u * std::f32::consts::PI).sin() * (w * std::f32::consts::PI).sin();
            let ply = 0.012 * (x * 9.0 + y * 2.0).sin() + 0.008 * (y * 13.0 - x * 4.0).sin();
            (v(x, y, z + 0.03 * slack + ply * slack), [x, y])
        });
    }
    let back = z - 0.05;
    let mut bar = |a: Vec3, b: Vec3, wide: f32| {
        let way = (b - a).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_z(way.y.atan2(way.x));
        wood.cuboid(v((b - a).length(), wide, 0.045), (a + b) * 0.5, turn);
    };
    for x in [x0 + 0.05, left - 0.06, right + 0.06, x1 - 0.05] {
        bar(v(x, low, back), v(x, roof, back), 0.09);
    }
    for (a, b) in [(x0, left), (right, x1)] {
        for y in [low + 0.05, low + 1.55, roof - 0.05] {
            bar(v(a, y, back - 0.004), v(b, y, back - 0.004), 0.08);
        }
        let out = if a < BRIDGE.x { (a, b) } else { (b, a) };
        bar(
            v(out.0, low + 0.1, back - 0.012),
            v(out.1, low + 1.5, back - 0.012),
            0.065,
        );
        bar(
            v(out.0, low + 3.1, back - 0.012),
            v(out.1, low + 1.6, back - 0.012),
            0.065,
        );
    }
    bar(v(left, top + 0.06, back), v(right, top + 0.06, back), 0.09);
    // Laced round the battens beside the opening.
    for side in [left - 0.06, right + 0.06] {
        let mut y = low + 0.12;
        while y < roof - 0.1 {
            let w = 0.055;
            lace.rod(
                v(side - w, y, back - 0.03),
                v(side + w, y + 0.05, back - 0.03),
                0.005,
                5,
            );
            y += 0.16;
        }
    }
    // The wire of the moon comes through here, over a pulley and down to a bag of sand.
    let wheel = v(-1.02, roof - 0.16, z - 0.25);
    lace.rod(
        wheel + v(-0.07, 0.0, 0.0),
        v(-1.09, low + 1.52, wheel.z),
        0.006,
        5,
    )
    .rod(
        wheel + v(0.0, 0.07, 0.0),
        v(-0.98, roof - 0.02, CLOTH - 0.6),
        0.006,
        5,
    );
    let raw = set.skins.canvas.with_color_hex(0xb7a888);
    set.trim(cloth, raw, "canvas-back");
    let mut iron = Parts::new();
    iron.turned(
        &[
            (0.001, -0.02),
            (0.075, -0.02),
            (0.06, 0.0),
            (0.075, 0.02),
            (0.001, 0.02),
        ],
        20,
        wheel,
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    )
    .cuboid(
        v(0.03, 0.2, 0.06),
        wheel + v(0.0, 0.08, 0.0),
        Quat::IDENTITY,
    );
    // The cord and the shade of the bulb.
    iron.rod(BULB + Vec3::Y * 0.1, v(BULB.x, roof, BULB.z), 0.006, 6)
        .turned(
            &[(0.17, 0.0), (0.05, 0.1), (0.03, 0.15), (0.001, 0.15)],
            24,
            BULB + Vec3::Y * 0.02,
            Quat::IDENTITY,
        );
    let dark = set.skins.iron.with_double_sided(true);
    set.trim(iron, dark, "behind-iron");
    let timber = set.skins.timber.with_color_hex(0x8d7658);
    set.trim(wood, timber, "canvas-frame");
    let hemp = StandardMaterial::from_hex(0xb99f70)
        .with_roughness(0.9)
        .with_rim(0.0);
    set.trim(lace, hemp, "canvas-lace");
    let mut sand = Parts::new();
    sand.turned(
        &[
            (0.001, 0.0),
            (0.13, 0.01),
            (0.17, 0.09),
            (0.155, 0.26),
            (0.07, 0.38),
            (0.045, 0.41),
            (0.075, 0.47),
            (0.001, 0.48),
        ],
        22,
        v(-1.09, low + 1.06, wheel.z),
        Quat::IDENTITY,
    );
    set.trim(sand, set.skins.canvas.with_color_hex(0x9b8a66), "sandbag");
    // Skies that were never needed.
    let mut spare = Parts::new();
    let mut one = Parts::new();
    cloud(&mut one, 0.95, false);
    let lean = Quat::from_rotation_y(1.45) * Quat::from_rotation_x(-0.16);
    spare.add(
        &one.mesh(),
        Mat4::from_rotation_translation(lean, v(x0 + 0.20, low + 0.05, -17.35)),
    );
    let mut one = Parts::new();
    cloud(&mut one, 0.7, true);
    let lean = Quat::from_rotation_y(1.3) * Quat::from_rotation_x(-0.24);
    spare.add(
        &one.mesh(),
        Mat4::from_rotation_translation(lean, v(x0 + 0.36, low + 0.04, -17.1)),
    );
    let ply = set.skins.ply.with_color_hex(0xc9ccd2);
    set.trim(spare, ply, "spare-clouds");
}

/// One tin of paint with its label, open and with paint down its side.
fn tin(parts: &mut Parts, at: Vec3, turn: f32, hue: Hue, label: u8) {
    dyed(parts, Hue::Tin, |p| {
        p.turned(
            &[
                (0.001, 0.0),
                (0.085, 0.0),
                (0.085, 0.17),
                (0.09, 0.175),
                (0.085, 0.18),
                (0.078, 0.175),
                (0.078, 0.15),
            ],
            20,
            at,
            Quat::IDENTITY,
        );
    });
    parts.sheet(12, 1, |a, b| {
        let angle = turn - 1.1 + 2.2 * a;
        let p = at + v(angle.sin() * 0.0862, 0.03 + 0.10 * b, angle.cos() * 0.0862);
        let u = (f32::from(label % 4) + a) / 4.0;
        (p, [u, (832.0 - 128.0 * b) / 1024.0])
    });
    dyed(parts, hue, |p| {
        p.turned(
            &[(0.078, 0.14), (0.078, 0.152), (0.001, 0.152)],
            18,
            at,
            Quat::IDENTITY,
        );
        for (k, long) in [(0.4_f32, 0.12_f32), (0.75, 0.06), (2.3, 0.09)] {
            let a = turn + k + 0.9;
            let top = at + v(a.sin() * 0.088, 0.178, a.cos() * 0.088);
            p.rod(top, top - Vec3::Y * long, 0.007, 6);
        }
    });
}

fn bench(set: &mut Set<'_>, sheet: StandardMaterial, stuff: &Stuff) -> NodeId {
    let low = BRIDGE.y;
    let x1 = BRIDGE.x + ROOM.0;
    let mut things = Parts::new();
    // The crate, which says what is in it.
    let (half, high) = CRATE_SIZE;
    let mut crate_ = Parts::new();
    for row in 0..3_u8 {
        let y = 0.09 + 0.17 * f32::from(row);
        for side in [-1.0_f32, 1.0] {
            crate_
                .cuboid(
                    v(2.0 * half, 0.155, 0.022),
                    CRATE + v(0.0, y, side * half),
                    Quat::IDENTITY,
                )
                .cuboid(
                    v(0.022, 0.155, 2.0 * half),
                    CRATE + v(side * half, y, 0.0),
                    Quat::IDENTITY,
                );
        }
    }
    for (x, z) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        crate_.cuboid(
            v(0.06, high, 0.06),
            CRATE + v(x * (half - 0.03), high * 0.5, z * (half - 0.03)),
            Quat::IDENTITY,
        );
    }
    crate_.cuboid(
        v(2.0 * half, 0.03, 2.0 * half),
        CRATE + Vec3::Y * 0.02,
        Quat::IDENTITY,
    );
    set.trim(crate_, set.skins.ply.with_color_hex(0xb79f7d), "moon-crate");
    set.colliders.push(Collider::aabb(
        CRATE - v(half, 0.0, half),
        CRATE + v(half, 2.2, half),
    ));
    let board = [0.5, 0.375, 1.0, 0.5625];
    things.card(
        CRATE + v(half + 0.013, high * 0.5, 0.0),
        Vec3::NEG_Z * 0.86,
        Vec3::Y * 0.32,
        board,
    );
    things.card(
        CRATE + v(0.0, high * 0.5, -half - 0.013),
        Vec3::NEG_X * 0.86,
        Vec3::Y * 0.32,
        board,
    );
    // Beside the way out: nobody has ever listened.
    things.card(
        v(-1.0, low + 1.62, BACK + 0.012),
        Vec3::X * 0.84,
        Vec3::Y * 0.315,
        [0.0, 0.375, 0.5, 0.5625],
    );

    // A shelf of paint: nearly all of it is night.
    let shelf = low + 0.98;
    let mut wood = Parts::new();
    wood.cuboid(
        v(0.30, 0.03, 1.5),
        v(x1 - 0.15, shelf, -15.75),
        Quat::IDENTITY,
    );
    for z in [-15.15_f32, -16.35] {
        wood.rod(
            v(x1 - 0.01, shelf - 0.24, z),
            v(x1 - 0.26, shelf - 0.01, z),
            0.014,
            6,
        );
    }
    for (k, hue) in [Hue::Night, Hue::Night, Hue::Moon, Hue::Night, Hue::Night]
        .into_iter()
        .enumerate()
    {
        let k = k as f32;
        let at = v(
            x1 - 0.15 + 0.03 * (k * 2.3).sin(),
            shelf + 0.015,
            -15.18 - 0.27 * k,
        );
        let label = if matches!(hue, Hue::Moon) { 2 } else { 0 };
        tin(&mut things, at, -1.45 + 0.3 * (k * 1.7).sin(), hue, label);
    }
    for (at, turn, hue) in [
        (v(x1 - 0.42, low, -15.25), -0.9, Hue::Night),
        (v(x1 - 0.22, low, -15.42), -1.6, Hue::Night),
        (v(1.62, low, -16.35), 0.4, Hue::Red),
    ] {
        tin(&mut things, at, turn, hue, 1);
    }

    // The easel.
    let face = Quat::from_rotation_y(-0.72);
    let place = |p: Vec3| EASEL + face * p;
    for x in [-0.30_f32, 0.30] {
        wood.rod(
            place(v(x, 0.0, 0.14)),
            place(v(x * 0.25, 1.95, -0.14)),
            0.018,
            8,
        );
    }
    wood.rod(
        place(v(0.0, 0.0, -0.62)),
        place(v(0.0, 1.85, -0.14)),
        0.018,
        8,
    );
    let lean = face * Quat::from_rotation_x(-0.14);
    wood.cuboid(v(0.78, 0.03, 0.07), place(v(0.0, 0.92, 0.055)), lean);
    let middle = place(v(0.0, 1.21, 0.045));
    wood.cuboid(v(0.74, 0.56, 0.02), middle - lean * Vec3::Z * 0.012, lean);
    for (name, left) in [("film-easel", 0.0), ("today-easel", 0.5)] {
        let mut picture = Parts::new();
        picture.card(
            middle + lean * Vec3::Z * 0.002,
            lean * Vec3::X * 0.75,
            lean * Vec3::Y * 0.5625,
            [left + 0.002, 0.002, left + 0.498, 0.373],
        );
        let node = set.trim(picture, sheet, name);
        unshadowed(set.scene, node);
    }
    // The stool, with the brushes in a jar and a palette that is mostly red, white and blue now.
    for k in 0..3_u8 {
        let a = f32::from(k) * 2.094 + 0.4;
        let out = v(a.cos(), 0.0, a.sin());
        wood.rod(
            STOOL + out * 0.2,
            STOOL + out * 0.11 + Vec3::Y * 0.6,
            0.017,
            8,
        );
    }
    wood.turned(
        &[
            (0.001, 0.59),
            (0.17, 0.59),
            (0.18, 0.605),
            (0.17, 0.625),
            (0.001, 0.625),
        ],
        24,
        STOOL,
        Quat::IDENTITY,
    );
    set.trim(wood, stuff.timber(0x8a6a44), "painter-wood");
    let jar = STOOL + v(-0.06, 0.625, -0.03);
    dyed(&mut things, Hue::Paper, |p| {
        p.turned(
            &[
                (0.001, 0.0),
                (0.042, 0.0),
                (0.045, 0.11),
                (0.038, 0.11),
                (0.036, 0.02),
            ],
            16,
            jar,
            Quat::IDENTITY,
        );
    });
    for k in 0..5_u8 {
        let a = f32::from(k) * 1.3;
        let foot = jar + v(a.cos() * 0.015, 0.02, a.sin() * 0.015);
        let tip = jar
            + v(
                a.cos() * 0.055,
                0.24 + 0.02 * (a * 3.0).sin(),
                a.sin() * 0.055,
            );
        dyed(&mut things, Hue::Wood, |p| {
            p.rod(foot, tip, 0.004, 6);
        });
        dyed(&mut things, Hue::Brass, |p| {
            p.rod(tip, tip.lerp(foot, -0.09), 0.0062, 6);
        });
        let end = tip.lerp(foot, -0.09);
        let hue = [Hue::Bristle, Hue::Night, Hue::Red, Hue::Sea, Hue::Bristle][usize::from(k)];
        dyed(&mut things, hue, |p| {
            p.cone(end, end.lerp(foot, -0.17), 0.0075, 0.002, 7);
        });
    }
    let dish = STOOL + v(0.07, 0.63, 0.07);
    dyed(&mut things, Hue::Dark, |p| {
        p.egg(v(0.12, 0.006, 0.085), dish, Quat::from_rotation_y(0.6));
    });
    for (k, hue) in [Hue::Red, Hue::Moon, Hue::Sea, Hue::Night, Hue::Black]
        .into_iter()
        .enumerate()
    {
        let a = 0.6 + k as f32 * 0.75;
        dyed(&mut things, hue, |p| {
            p.egg(
                v(0.016, 0.006, 0.013),
                dish + v(a.cos() * 0.075, 0.007, a.sin() * 0.05),
                Quat::IDENTITY,
            );
        });
    }
    set.trim(things, sheet, "painter-things");
    set.colliders.extend([
        Collider::cylinder(STOOL, 0.2, 2.0),
        Collider::cylinder(EASEL, 0.36, 2.0),
        Collider::aabb(v(x1 - 0.32, low, -16.5), v(x1, low + 2.0, -14.7)),
    ]);
    let mut bulb = Parts::new();
    bulb.egg(
        v(0.032, 0.042, 0.032),
        BULB - Vec3::Y * 0.02,
        Quat::IDENTITY,
    );
    let node = set.trim(bulb, plain(0xfff0cf, 0.4, 0.0), "behind-bulb");
    unshadowed(set.scene, node)
}
