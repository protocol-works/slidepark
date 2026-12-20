//! The furniture of the office: desks, the chair, cabinets and screens. Each is modelled round
//! the middle of its foot, with the side one sits or stands at towards `+z`.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::stock::{PLANNER, Set, Stuff, Swatch, TOWEL};
use crate::assets::uv::rounded_box_m;
use crate::links::meshkit::{hash1, noise};

/// How high a desk's top is.
pub(super) const DESK: f32 = 0.735;
/// A desk's top.
const TOP: Vec2 = Vec2::new(1.50, 0.75);

/// A front with its handle and the card in its holder, its middle at `at`.
fn front(set: &mut Set, size: Vec2, at: Vec3) {
    set.slab(Stuff::Steel, (size - 0.010).extend(0.018), at);
    let face = at + Vec3::Z * 0.009;
    let grip = 0.055;
    set.of(Stuff::Metal).bent(
        &[
            face + Vec3::new(-grip, -0.012, 0.0),
            face + Vec3::new(-grip, -0.012, 0.022),
            face + Vec3::new(0.0, -0.014, 0.027),
            face + Vec3::new(grip, -0.012, 0.022),
            face + Vec3::new(grip, -0.012, 0.0),
        ],
        0.0045,
        6,
    );
    let card = face + Vec3::new(0.0, 0.028, 0.001);
    set.slab(Stuff::Metal, Vec3::new(0.070, 0.034, 0.003), card);
    set.block(Swatch::Manila, Vec3::new(0.060, 0.024, 0.0036), card);
}

/// What shows of a drawer that stands `out`: its sides, its floor, and papers on edge in it.
fn drawer(set: &mut Set, size: Vec2, at: Vec3, out: f32, seed: u32) {
    let back = at - Vec3::Z * (out * 0.5);
    for side in [-1.0_f32, 1.0] {
        let x = side * (size.x * 0.5 - 0.014);
        set.slab(
            Stuff::Steel,
            Vec3::new(0.004, size.y * 0.7, out),
            back + Vec3::X * x,
        );
    }
    let floor = Vec3::new(size.x - 0.03, 0.004, out);
    set.slab(Stuff::Steel, floor, back - Vec3::Y * (size.y * 0.35));
    let many = (out / 0.022) as u32;
    for k in 0..many {
        let hash = hash1(k, seed);
        let swatch = match (hash * 5.0) as u32 {
            0 => Swatch::White,
            1 => Swatch::Teal,
            2 => Swatch::Card,
            _ => Swatch::Manila,
        };
        let tall = size.y * (0.66 + 0.12 * hash1(k, seed + 1));
        let z = -out + 0.022 * (k as f32 + 0.6);
        set.dab(swatch, |p| {
            let turn = Quat::from_rotation_x(-0.16 + 0.2 * (hash - 0.5));
            p.cuboid(
                Vec3::new(size.x - 0.05, tall, 0.004),
                at + Vec3::new(0.0, tall * 0.5 - size.y * 0.33, z),
                turn,
            );
        });
    }
}

/// A steel desk with a laminate top whose edge has swollen: its drawers are on the side `hand`,
/// and `out` is how far each of the three stands open.
pub(super) fn desk(hand: f32, out: [f32; 3], seed: u32) -> Set {
    let mut set = Set::new();
    let (w, d) = (TOP.x, TOP.y);
    let top = DESK - 0.006;
    // Chipboard between two skins; the upper one has come up at a corner.
    let core = rounded_box_m(Vec3::new(w - 0.006, 0.024, d - 0.006), 0.004, 1);
    set.dab(Swatch::Card, |p| {
        p.add(
            &core,
            Mat4::from_translation(Vec3::new(0.0, top - 0.012, 0.0)),
        );
    });
    for (y, thick) in [(top, 0.0), (top - 0.026, 0.002)] {
        if thick > 0.0 {
            set.slab(Stuff::Steel, Vec3::new(w, 0.004, d), Vec3::new(0.0, y, 0.0));
            continue;
        }
        set.of(Stuff::Laminate).sheet(14, 8, |u, v| {
            let (x, z) = (w * (u - 0.5), d * (0.5 - v));
            let corner = (u - v * 0.8 - 0.62).max(0.0) / 0.38;
            let edge = if (v - 0.5).abs() > 0.499 { 0.014 } else { 0.0 };
            let chip = edge * noise(x * 14.0, 3.0, seed);
            let up = 0.005 + 0.020 * corner * corner + 0.002 * noise(x * 3.0, z * 3.0, seed);
            (
                Vec3::new(x, y + up, z - chip * (0.5 - v).signum()),
                [x + 2.0, z + 1.0],
            )
        });
    }
    // The edging, which has come away along a part of the front.
    let away = -w * 0.5 + w * (0.45 + 0.3 * hash1(seed, 3));
    for (from, to, z) in [(-w * 0.5, away, d * 0.5), (-w * 0.5, w * 0.5, -d * 0.5)] {
        let size = Vec3::new(to - from, 0.028, 0.004);
        set.slab(
            Stuff::Metal,
            size,
            Vec3::new((from + to) * 0.5, top - 0.011, z),
        );
    }
    set.of(Stuff::Metal).strap(
        &[
            Vec3::new(away, top - 0.011, d * 0.5 + 0.002),
            Vec3::new(away + 0.10, top - 0.015, d * 0.5 + 0.020),
            Vec3::new(away + 0.20, top - 0.035, d * 0.5 + 0.060),
            Vec3::new(away + 0.27, top - 0.075, d * 0.5 + 0.085),
        ],
        Vec3::Y,
        0.026,
        0.002,
    );
    for side in [-1.0_f32, 1.0] {
        let x = side * w * 0.5;
        set.slab(
            Stuff::Metal,
            Vec3::new(0.004, 0.028, d),
            Vec3::new(x, top - 0.011, 0.0),
        );
    }

    // The pedestal of three drawers, on a plinth.
    let (px, pw, low, high) = (hand * (w * 0.5 - 0.25), 0.44, 0.07, top - 0.03);
    let body = Vec3::new(pw, high - low, d - 0.09);
    set.slab(
        Stuff::Steel,
        body,
        Vec3::new(px, (low + high) * 0.5, -0.012),
    );
    set.block(
        Swatch::Rubber,
        Vec3::new(pw - 0.05, low, d - 0.16),
        Vec3::new(px, low * 0.5, -0.02),
    );
    let face = -0.012 + body.z * 0.5;
    let mut y = high - 0.006;
    for (k, share) in [0.24, 0.26, 0.50].into_iter().enumerate() {
        let tall = (high - low - 0.012) * share;
        let middle = Vec3::new(px, y - tall * 0.5, face + 0.009 + out[k]);
        let size = Vec2::new(pw - 0.008, tall);
        front(&mut set, size, middle);
        if out[k] > 0.0 {
            drawer(&mut set, size, middle, out[k], seed + k as u32 * 7);
        }
        y -= tall;
    }
    // The other end stands on a frame, with a panel between.
    let x = -hand * (w * 0.5 - 0.04);
    let tall = top - 0.03;
    for z in [-1.0_f32, 1.0] {
        let at = Vec3::new(x, tall * 0.5, z * (d * 0.5 - 0.06));
        set.slab(Stuff::Steel, Vec3::new(0.035, tall, 0.035), at);
    }
    set.slab(
        Stuff::Steel,
        Vec3::new(0.03, 0.03, d - 0.1),
        Vec3::new(x, 0.09, 0.0),
    );
    let modest = Vec3::new(w - pw - 0.12, 0.36, 0.012);
    let at = Vec3::new(-hand * (pw * 0.5 + 0.02), tall - 0.20, -d * 0.5 + 0.10);
    set.slab(Stuff::Steel, modest, at);
    set
}

/// A cushion `size` big whose middle bulges, its ends bent up by `curve`.
fn cushion(set: &mut Set, size: Vec3, place: Mat4, curve: f32) {
    const CUTS: u16 = 14;
    let half = size * 0.5;
    let round = half.y * 0.92;
    let inner = half - Vec3::splat(round);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (n, right, down) in [
        (Vec3::Z, Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
        (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
    ] {
        let base = mesh.vertices.len() as u16;
        let stop = |i: u16| f32::from(i) / f32::from(CUTS) * 2.0 - 1.0;
        for j in 0..=CUTS {
            for i in 0..=CUTS {
                let on_box = n * half + right * half * stop(i) + down * half * stop(j);
                let core = on_box.clamp(-inner, inner);
                let mut normal = (on_box - core).normalize_or(n);
                let mut p = core + normal * round;
                // The stuffing lifts the middle, and the normals follow it.
                let (a, b) = (p.x / half.x, p.z / half.z);
                let (fa, fb) = ((1.0 - a * a).max(0.0), (1.0 - b * b).max(0.0));
                let swell = 0.34 * p.y;
                let lean = Vec2::new(
                    -2.0 * a / half.x * fb * swell + 2.0 * curve * a / half.x,
                    -2.0 * b / half.z * fa * swell,
                );
                normal.x -= lean.x * normal.y;
                normal.z -= lean.y * normal.y;
                p.y += swell * fa * fb + curve * a * a;
                let uv = [on_box.dot(right) + half.x, on_box.dot(down) + half.z];
                let normal = normal.normalize_or(n).to_array();
                mesh.vertices.push(Vertex::new(p.to_array(), normal, uv));
            }
        }
        for j in 0..CUTS {
            for i in 0..CUTS {
                let a = base + j * (CUTS + 1) + i;
                let (b, c, d) = (a + 1, a + CUTS + 1, a + CUTS + 2);
                mesh.indices.extend([a, c, b, b, c, d]);
            }
        }
    }
    set.of(Stuff::Wool).add(&mesh, place);
}

/// The typist's chair, turned to face `+z`: what stands on the floor, and what turns on it.
pub(super) fn chair() -> (Set, Set) {
    let (mut foot, mut top) = (Set::new(), Set::new());
    // Five legs on castors.
    for k in 0..5 {
        let turn = k as f32 / 5.0 * TAU + 0.35;
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        let end = way * 0.29;
        foot.of(Stuff::Metal).bent(
            &[
                way * 0.02 + Vec3::Y * 0.125,
                way * 0.12 + Vec3::Y * 0.112,
                end + Vec3::Y * 0.078,
            ],
            0.0155,
            8,
        );
        let across = Quat::from_rotation_y(-turn + 0.9 * (hash1(k, 9) - 0.5)) * Vec3::Z;
        foot.dab(Swatch::Black, |p| {
            p.rod(end + Vec3::Y * 0.085, end + Vec3::Y * 0.040, 0.010, 8);
            for side in [-1.0_f32, 1.0] {
                let wheel = end + across * (side * 0.014) + Vec3::Y * 0.026;
                p.rod(wheel - across * 0.008, wheel + across * 0.008, 0.026, 14);
            }
        });
    }
    foot.dab(Swatch::Black, |p| {
        p.rod(Vec3::Y * 0.09, Vec3::Y * 0.17, 0.034, 14);
        p.rod(Vec3::Y * 0.17, Vec3::Y * 0.30, 0.025, 14);
    });
    foot.of(Stuff::Metal)
        .rod(Vec3::Y * 0.30, Vec3::Y * 0.40, 0.014, 12);

    top.dab(Swatch::Black, |p| {
        p.block(
            Vec3::new(0.20, 0.035, 0.24),
            0.01,
            Vec3::new(0.0, 0.405, -0.01),
            Quat::IDENTITY,
        );
        // The shell under the seat.
        p.block(
            Vec3::new(0.43, 0.022, 0.40),
            0.010,
            Vec3::new(0.0, 0.432, 0.0),
            Quat::IDENTITY,
        );
        p.rod(
            Vec3::new(0.10, 0.40, 0.04),
            Vec3::new(0.25, 0.385, 0.06),
            0.005,
            8,
        );
        p.egg(
            Vec3::new(0.018, 0.011, 0.011),
            Vec3::new(0.26, 0.385, 0.062),
            Quat::IDENTITY,
        );
    });
    cushion(
        &mut top,
        Vec3::new(0.46, 0.075, 0.43),
        Mat4::from_translation(Vec3::new(0.0, 0.475, 0.0)),
        0.0,
    );
    // The back on its bar.
    top.of(Stuff::Metal).strap(
        &[
            Vec3::new(0.0, 0.40, -0.10),
            Vec3::new(0.0, 0.40, -0.21),
            Vec3::new(0.0, 0.43, -0.262),
            Vec3::new(0.0, 0.55, -0.275),
            Vec3::new(0.0, 0.88, -0.262),
        ],
        Vec3::X,
        0.045,
        0.006,
    );
    let lean = Quat::from_rotation_x(PI * 0.5 + 0.08);
    cushion(
        &mut top,
        Vec3::new(0.41, 0.065, 0.33),
        Mat4::from_rotation_translation(lean, Vec3::new(0.0, 0.83, -0.222)),
        0.030,
    );
    top.dab(Swatch::Black, |p| {
        p.block(
            Vec3::new(0.30, 0.012, 0.24),
            0.005,
            Vec3::new(0.0, 0.83, -0.258),
            lean,
        );
    });
    // Where the cover has split along the front, foam.
    top.dab(Swatch::Foam, |p| {
        for k in 0..5 {
            let at = Vec3::new(
                -0.185 + 0.018 * k as f32,
                0.478 + 0.004 * hash1(k, 6),
                0.212,
            );
            p.egg(
                Vec3::new(0.014, 0.008 + 0.006 * hash1(k, 7), 0.009),
                at,
                Quat::IDENTITY,
            );
        }
    });
    (foot, top)
}

/// A towel folded in three, one end of it hanging over the front of the seat.
pub(super) fn towel() -> Set {
    let mut set = Set::new();
    let (w, d) = (0.31, 0.26);
    let [x0, y0, x1, y1] = TOWEL;
    let spin = Quat::from_rotation_y(0.16);
    // Each fold is a band that goes back over itself: along the top, round, and under.
    let layers = 3;
    let thick = 0.021;
    for k in 0..layers {
        let low = 0.514 + thick * k as f32;
        let hash = |n: u32| hash1(k * 5 + n, 61) - 0.5;
        let (dx, dz) = (0.014 * hash(0), 0.016 * hash(1));
        let around = 2.0 * d + thick;
        set.of(Stuff::Props).sheet(12, 30, |u, v| {
            let s = v * around;
            let (z, y) = if s < d {
                (d * 0.5 - s, 0.0)
            } else if s < d + thick {
                let a = (s - d) / thick * PI;
                (
                    -d * 0.5 - thick * 0.5 * a.sin(),
                    thick * 0.5 * (1.0 - a.cos()),
                )
            } else {
                (-d * 0.5 + (s - d - thick), thick)
            };
            let x = w * (u - 0.5);
            let soft =
                0.006 * noise(x * 22.0 + k as f32 * 4.0, z * 22.0, 62) + 0.006 * (u * PI).sin();
            // The heavy end of the top one slips down over the edge of the seat.
            let over = if k + 1 == layers {
                (z - 0.075).max(0.0)
            } else {
                0.0
            };
            let fall = over * 0.9;
            let p = Vec3::new(x + dx, low + y + soft - fall * 1.5, z + dz + over * 0.10);
            let uv = [
                x0 + (x1 - x0) * (0.04 + 0.9 * u),
                y0 + (y1 - y0) * (0.5 + 0.48 * v),
            ];
            (spin * p, uv)
        });
    }
    set
}

/// A cabinet of four drawers, `out` being how far each stands open, from the top.
pub(super) fn cabinet(out: [f32; 4], seed: u32) -> Set {
    let mut set = Set::new();
    let size = Vec3::new(0.46, 1.32, 0.60);
    set.slab(Stuff::Steel, size, Vec3::new(0.0, size.y * 0.5, 0.0));
    for (k, out) in out.into_iter().enumerate() {
        let at = Vec3::new(
            0.0,
            size.y - 0.18 - 1.272 / 4.0 * k as f32,
            size.z * 0.5 + 0.009 + out,
        );
        let face = Vec2::new(size.x - 0.03, 0.306);
        front(&mut set, face, at);
        if out > 0.0 {
            drawer(&mut set, face, at, out, seed + k as u32);
        }
    }
    set
}

/// A screen covered in cloth, `wide` across, with the year planner pinned to it if it is `the`
/// one.
pub(super) fn screen(wide: f32, the: bool) -> Set {
    let mut set = Set::new();
    let (low, high) = (0.16, 1.62);
    let middle = Vec3::new(0.0, (low + high) * 0.5, 0.0);
    set.slab(
        Stuff::Felt,
        Vec3::new(wide - 0.03, high - low - 0.03, 0.040),
        middle,
    );
    for side in [-1.0_f32, 1.0] {
        let x = side * (wide * 0.5 - 0.008);
        set.slab(
            Stuff::Steel,
            Vec3::new(0.022, high - low, 0.050),
            middle + Vec3::X * x,
        );
        let y = side * ((high - low) * 0.5 - 0.008);
        set.slab(
            Stuff::Steel,
            Vec3::new(wide, 0.022, 0.050),
            middle + Vec3::Y * y,
        );
        let x = side * (wide * 0.5 - 0.12);
        set.slab(
            Stuff::Steel,
            Vec3::new(0.030, low, 0.030),
            Vec3::new(x, low * 0.5, 0.0),
        );
        set.slab(
            Stuff::Steel,
            Vec3::new(0.034, 0.022, 0.42),
            Vec3::new(x, 0.011, 0.0),
        );
    }
    if the {
        let at = middle + Vec3::new(-0.04, 0.22, 0.026);
        let (w, h) = (1.28, 0.838);
        let [x0, y0, x1, y1] = PLANNER;
        // Its lower corner has come off its pin.
        set.of(Stuff::Props).sheet(14, 10, |u, v| {
            let curl = ((u - v) - 0.45).max(0.0) / 0.55;
            let p = Vec3::new(
                w * (u - 0.5) - 0.05 * curl,
                h * (v - 0.5) + 0.07 * curl * curl,
                0.16 * curl * curl,
            );
            (at + p, [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v])
        });
        for (x, y, swatch) in [
            (-0.62, 0.40, Swatch::Red),
            (0.62, 0.40, Swatch::Brass),
            (-0.62, -0.40, Swatch::Teal),
        ] {
            set.dab(swatch, |p| {
                p.egg(
                    Vec3::new(0.011, 0.011, 0.007),
                    at + Vec3::new(x, y, 0.004),
                    Quat::IDENTITY,
                );
            });
        }
    }
    set
}

/// A puddle round `middle`, with a run out of it towards the slide.
pub(super) fn puddle(middle: Vec3) -> MeshData {
    const ROUND: u16 = 56;
    let mut mesh = MeshData::new(
        vec![Vertex::new(middle.to_array(), [0.0, 1.0, 0.0], [0.0; 2])],
        Vec::new(),
    );
    for k in 0..ROUND {
        let a = f32::from(k) / f32::from(ROUND) * std::f32::consts::TAU;
        let (across, out) = (a.cos(), a.sin());
        let run = 0.34 * out.max(0.0).powi(9);
        let r = 0.25 + 0.16 * noise(across * 1.7 + 5.0, out * 1.7 + 5.0, 61) + run;
        let p = middle + Vec3::new(across * r, 0.0, out * r * 0.85);
        mesh.vertices
            .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [p.x, p.z]));
        mesh.indices.extend([0, (k + 1) % ROUND + 1, k + 1]);
    }
    mesh
}
