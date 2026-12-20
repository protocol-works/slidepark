//! What has happened to seven of the nine mouths since the hall was shut: leaves, a break and its
//! splint, barrier tape, a drawing, lime, a rope, and a tin of the bolts that were taken out. The
//! rest is in [`keep`](super::keep), and what the light and the water did is in the
//! [`skins`](super::skins).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::geo::{Point, Sheets, hash, smooth};
use super::keep::{blob, skin};
use super::trough::{self, END, OPENED, STEP_FRONT, STEP_TOP, section};
use super::{BACK, MOUTH_HEIGHT, mouth};
use crate::interact::kit::Parts;

/// The slide each of them is about.
const LEAVES: usize = 1;
const BROKEN: usize = 2;
const TAPED: usize = 3;
const DRAWN: usize = 6;
const LIMED: usize = 7;
const ROPED: usize = 8;

/// One dry leaf, curled about its rib: `size` long, its tip along `way`, its face along `up`.
fn leaf(to: &mut Sheets, at: Vec3, (way, up): (Vec3, Vec3), size: f32, curl: f32) {
    let side = way.cross(up).normalize_or(Vec3::X);
    let rows: Vec<Vec<Point>> = [(0.0, 0.04), (0.28, 0.3), (0.62, 0.24), (1.0, 0.01)]
        .into_iter()
        .map(|(t, half): (f32, f32)| {
            let bow = up * (curl * size * (t - 0.5).powi(2) * 2.0);
            let edge = up * (curl * size * half);
            let p = at + way * (size * (t - 0.5)) + bow;
            [-1.0, 0.0, 1.0]
                .map(|s: f32| {
                    let q = p + side * (s * half * size) + edge * s.abs();
                    (q, Vec2::new(s * half, t))
                })
                .to_vec()
        })
        .collect();
    to.whole(&rows, false);
}

/// What has blown in, year after year, and stayed: banked up on either side, thin where water has
/// gone through it once, and all over the step and the floor before it.
pub(super) fn leaves(colours: &mut [Sheets; 3], under: &mut Sheets) {
    let x = mouth(LEAVES).x;
    for (k, (z, s, long, wide, up)) in [
        (-7.15, -0.72, 0.75, 0.4, 0.1),
        (-7.0, 0.74, 0.8, 0.42, 0.11),
        (-5.6, 0.6, 0.85, 0.28, 0.07),
        (-4.2, -0.62, 0.9, 0.3, 0.08),
        (-3.8, 0.58, 0.5, 0.24, 0.06),
    ]
    .into_iter()
    .enumerate()
    {
        let rows = blob(LEAVES, (z, s), Vec2::new(long, wide), 60 + k as u32, up);
        under.whole(&rows, false);
    }
    for k in 0..560 {
        let h = |salt: u32| hash(k, 5, 800 + salt);
        let turn = h(0) * TAU;
        let curl = 0.25 + 0.8 * h(1);
        let size = 0.055 + 0.055 * h(2);
        let flat = Vec3::new(turn.cos(), 0.0, turn.sin());
        let (at, up) = if k < 430 {
            // Most of it far up, against the collar, and less and less of it down to the step.
            let z = -7.85 + 4.6 * h(3).powf(1.5);
            let side = if h(4) < 0.5 { -1.0 } else { 1.0 };
            let s = side * (0.34 + 0.62 * h(5).powf(1.3));
            let thin = k % 9 == 0;
            let s = if thin { s * 0.5 } else { s };
            // Down the middle it is swept by whoever slides.
            let s = side * s.abs().max(0.3);
            let heap = if thin {
                0.012
            } else {
                0.02 + 0.09 * h(6) * smooth(0.36, 0.6, s.abs())
            };
            let (_, out) = trough::skin(z, s);
            let out = Vec3::new(out.x, out.y, 0.0);
            (skin(LEAVES, z, s, heap), (out + Vec3::Y).normalize())
        } else if k < 480 {
            let side = if h(4) < 0.5 { -1.0 } else { 1.0 };
            let at = Vec3::new(
                x + side * (0.22 + 0.42 * h(5)),
                STEP_TOP + 0.012 + 0.02 * h(6),
                END + 0.04 + 0.42 * h(3),
            );
            (at, Vec3::Y)
        } else {
            let a = h(3) * PI;
            let d = 0.1 + 1.5 * h(5).powf(1.6);
            let at = Vec3::new(
                x + a.cos() * d,
                0.012,
                STEP_FRONT + 0.05 + a.sin() * d * 0.8,
            );
            (at, Vec3::Y)
        };
        let lean = Vec3::new(h(7) - 0.5, 0.0, h(8) - 0.5) * 0.9;
        let up = (up + lean).normalize_or(Vec3::Y);
        let way = (flat - up * flat.dot(up)).normalize_or(Vec3::X);
        leaf(
            &mut colours[(h(9) * 3.0) as usize % 3],
            at,
            (way, up),
            size,
            curl,
        );
    }
}

/// A strip of glass mat `wide` across `z`, laid into the broken slide from `from` metres beside the
/// middle of its bed up to the rim, over it, and `drop` down the outside.
fn mat(mend: &mut Sheets, which: i32, (z, wide): (f32, f32), from: f32, drop: f32) {
    let x = mouth(BROKEN).x;
    let lift = 0.004 + 0.0025 * which as f32;
    let rows: Vec<Vec<Point>> = (0..=12)
        .map(|k| {
            let t = k as f32 / 12.0;
            let frayed = |salt: i32| 0.045 * (hash(k, salt, 880 + which as u32) - 0.5);
            let z = z + (t - 0.5) * wide;
            let shape = section(z);
            let flat = shape.half - shape.round;
            let rim = flat + shape.round * (PI / 2.0) + shape.rim - shape.floor - shape.round;
            let begins = from + frayed(1);
            let mut line: Vec<Vec3> = (0..=10)
                .map(|n| skin(BROKEN, z, begins + (rim - begins) * n as f32 / 10.0, lift))
                .collect();
            let out = shape.half + 0.068 + lift;
            let end = shape.rim - drop - frayed(2);
            for (dx, y) in [
                (shape.half + 0.012, shape.rim + 0.034 + lift),
                (shape.half + 0.045, shape.rim + 0.04 + lift),
                (out, shape.rim - 0.01),
                (out + 0.004, (shape.rim + end) * 0.5),
                (out + 0.012, end),
            ] {
                line.push(Vec3::new(x + dx, y, z));
            }
            let mut far = 0.0;
            let mut last = line[0];
            line.into_iter()
                .map(|p| {
                    far += p.distance(last);
                    last = p;
                    // The edges along it are cut, but not straight.
                    let side = if k == 0 || k == 12 {
                        0.2 * frayed(3)
                    } else {
                        0.0
                    };
                    (p + Vec3::Z * side, Vec2::new(z + 0.37 * which as f32, far))
                })
                .collect()
        })
        .collect();
    mend.whole(&rows, true);
}

/// The third slide: its right side has split down from the rim, and somebody has laid fibre over
/// it, inside and out, and screwed a splint of two boards to what held.
pub(super) fn splint(mend: &mut Sheets, wood: &mut Parts, steel: &mut Parts, dark: &mut Parts) {
    let x = mouth(BROKEN).x;
    let end = section(END);
    // Cracks that run on from the break, across the bed and up the far side.
    for (k, (z, s, turn, long)) in [
        (-3.95, 0.5, 2.6, 0.75),
        (-3.6, 0.42, 2.1, 0.55),
        (-4.3, 0.55, 3.6, 0.9),
        (-3.45, 0.2, 2.8, 0.5),
        (-4.75, 0.36, 2.9, 0.42),
    ]
    .into_iter()
    .enumerate()
    {
        let mut at = Vec2::new(z, s);
        let mut way = turn as f32;
        let line: Vec<Vec3> = (0..=9)
            .map(|n| {
                let p = skin(BROKEN, at.x.min(END - 0.02), at.y, 0.0016);
                way += (hash(n, k as i32, 870) - 0.5) * 1.1;
                at += Vec2::new(way.cos(), way.sin()) * (long / 9.0);
                p
            })
            .collect();
        dark.strap(&line, Vec3::X, 0.004 + 0.002 * (k % 2) as f32, 0.0012);
    }
    for (k, (z, wide, from, drop)) in [
        (-4.08, 0.3, 0.46, 0.26),
        (-3.84, 0.34, 0.24, 0.34),
        (-3.58, 0.3, 0.38, 0.22),
    ]
    .into_iter()
    .enumerate()
    {
        mat(mend, k as i32, (z, wide), from, drop);
    }
    for (drop, from, to, lean) in [(0.13, -4.75, -3.3, 0.02), (0.29, -4.4, -3.24, -0.035)] {
        let (a, b) = (section(from), section(to));
        let at = |s: super::trough::Section, z: f32, up: f32| {
            Vec3::new(x + s.half + 0.1 + 0.05 * drop, s.rim - drop + up, z)
        };
        let (p, q) = (at(a, from, lean), at(b, to, -lean));
        let way = (q - p).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_arc(Vec3::Z, way);
        wood.block(
            Vec3::new(0.026, 0.095, (q - p).length()),
            0.004,
            (p + q) * 0.5,
            turn,
        );
        for t in [0.06, 0.34, 0.66, 0.94] {
            let at = p.lerp(q, t) + Vec3::X * 0.014;
            steel
                .rod(at, at + Vec3::X * 0.003, 0.016, 14)
                .rod(at, at + Vec3::X * 0.011, 0.0085, 6);
        }
    }
    // A third one across the end, under the lip, where it had come away from its foot.
    let across = Vec3::new(x + end.half - 0.1, 0.39, END + 0.024);
    wood.block(
        Vec3::new(0.3, 0.09, 0.024),
        0.004,
        across,
        Quat::from_rotation_z(0.09),
    );
    for dx in [-0.11, 0.11] {
        let at = across + Vec3::new(dx, dx * 0.09, 0.012);
        steel
            .rod(at, at + Vec3::Z * 0.003, 0.016, 14)
            .rod(at, at + Vec3::Z * 0.011, 0.0085, 6);
    }
}

/// Barrier tape on the rails of the fourth, as somebody once walked through it: whole still where
/// it goes on to the neighbours, its torn ends on the floor.
pub(super) fn barrier(tape: &mut Parts) {
    const WIDE: f32 = 0.075;
    let x = mouth(TAPED).x;
    let front = STEP_FRONT + 0.05;
    let mut run = |points: &[Vec3], side: Vec3| {
        tape.strap(points, side, WIDE, 0.0008);
    };
    // Between the slides, sagging, with a twist in the middle of one of them.
    for (from, to, high, sag) in [
        (x + 0.84, mouth(TAPED + 1).x - 0.84, 0.82, 0.13),
        (x + 0.84, mouth(TAPED + 1).x - 0.84, 0.52, 0.07),
        (x - 0.84, mouth(TAPED - 1).x + 0.84, 0.8, 0.17),
    ] {
        let line: Vec<Vec3> = (0..=12)
            .map(|k| {
                let t = k as f32 / 12.0;
                let drop = sag * 4.0 * t * (1.0 - t);
                let lean = 0.02 * (t * 9.0).sin();
                Vec3::new(from + (to - from) * t, high - drop, front + 0.024 + lean)
            })
            .collect();
        run(&line, Vec3::Y);
    }
    // Round both rails, where it was tied.
    for (side, high) in [(-1.0, 0.8), (1.0, 0.82), (1.0, 0.52), (-1.0, 0.56)] {
        let rail = Vec3::new(x + side * 0.82, high, front);
        let knot: Vec<Vec3> = (0..=10)
            .map(|k| {
                let a = k as f32 / 10.0 * TAU;
                rail + Vec3::new(a.cos(), 0.02 * (a * 0.5).sin(), a.sin()) * 0.0225
            })
            .collect();
        run(&knot, Vec3::Y);
    }
    // The ends of what went across.
    for (side, high, far) in [(-1.0, 0.8, 0.95), (1.0, 0.52, 0.5)] {
        let rail = Vec3::new(x + side * 0.82, high, front + 0.024);
        let inward = -side;
        let mut line = vec![
            rail,
            rail + Vec3::new(inward * 0.04, -0.12, 0.02),
            rail + Vec3::new(inward * 0.06, -high * 0.5, 0.035),
            rail + Vec3::new(inward * 0.07, -high + 0.05, 0.05),
        ];
        run(&line, Vec3::X);
        line.clear();
        line.extend((0..=9).map(|k| {
            let t = k as f32 / 9.0;
            let wave = 0.11 * (t * 8.0 + side).sin() * t;
            let up = 0.006 + 0.028 * (t * 13.0).sin().max(0.0) * (1.0 - t);
            Vec3::new(
                rail.x + inward * (0.07 + far * t),
                up,
                rail.z + 0.06 + 0.16 * t + wave,
            )
        }));
        run(&line, Vec3::Z);
    }
}

/// What children have drawn on the outside of the seventh, as high as they could reach.
pub(super) fn drawing() -> Sheets {
    let mut sheet = Sheets::new();
    let x = mouth(DRAWN).x;
    let (from, to) = (-7.7, END - 0.12);
    let rows: Vec<Vec<Point>> = trough::skirt(x, -1.0, (from, to), 0.003)
        .into_iter()
        .map(|row| {
            row[9..14]
                .iter()
                .map(|(p, _)| {
                    let uv = Vec2::new((p.z - from) / (to - from), 1.0 - p.y / 1.25);
                    (*p, uv)
                })
                .collect()
        })
        .collect();
    sheet.whole(&rows, false);
    sheet
}

/// The lime that has come down with the water of the eighth: a curtain from the lip of the collar,
/// broken away in the middle, and what it has built under itself.
pub(super) fn lime(curtain: &mut Sheets, drops: &mut Parts) {
    const ACROSS: usize = 64;
    const DOWN: usize = 9;
    let x = mouth(LIMED).x;
    let lip = |a: f32, r: f32| Vec3::new(x + a.sin() * r, MOUTH_HEIGHT + a.cos() * r, -7.975);
    let hang = |k: usize| {
        let a = (k as f32 / ACROSS as f32 - 0.5) * 2.0 * 1.75;
        let side = smooth(0.24, 0.5, a.sin().abs() * 0.87);
        let ragged = hash(k as i32, 1, 900);
        let broad = hash(k as i32 / 5, 2, 901);
        let long = 0.05 + 0.07 * ragged + side * (0.16 + 0.5 * broad + 0.2 * ragged);
        (a, long)
    };
    let rows: Vec<Vec<Point>> = (0..=ACROSS)
        .map(|k| {
            let (a, long) = hang(k);
            let top = lip(a, 0.885);
            let floor = MOUTH_HEIGHT - 0.8;
            (0..=DOWN)
                .map(|n| {
                    let t = n as f32 / DOWN as f32;
                    let fold = 0.02 * (k as f32 * 1.1).sin() + 0.012 * (k as f32 * 2.7).sin();
                    let at = Vec3::new(
                        top.x - a.sin() * 0.03 * smooth(0.0, 0.2, t),
                        (top.y - long * t).max(floor),
                        top.z + fold * smooth(0.0, 0.5, t) + 0.02 * (1.0 - t) * t * 4.0,
                    );
                    (at, Vec2::new(k as f32 * 0.05, long * t))
                })
                .collect()
        })
        .collect();
    curtain.whole(&rows, false);
    for k in (0..=ACROSS).step_by(2) {
        let (a, long) = hang(k);
        let end = lip(a, 0.885) - Vec3::Y * (long - 0.03) - Vec3::X * (a.sin() * 0.03);
        if end.y < MOUTH_HEIGHT - 0.7 {
            continue;
        }
        let more = 0.05 + 0.13 * hash(k as i32, 3, 902);
        drops.cone(end, end - Vec3::Y * more, 0.016, 0.002, 7);
    }
    // It has run down the bed on both sides, in terraces.
    for (k, (z, s, long, wide, up)) in [
        (-7.45, -0.66, 0.55, 0.42, 0.05),
        (-7.4, 0.66, 0.6, 0.42, 0.055),
        (-6.5, -0.6, 0.7, 0.3, 0.03),
        (-6.2, 0.58, 0.9, 0.3, 0.035),
        (-5.0, -0.52, 0.8, 0.22, 0.018),
        (-4.6, 0.52, 0.8, 0.2, 0.016),
    ]
    .into_iter()
    .enumerate()
    {
        let rows = blob(LIMED, (z, s), Vec2::new(long, wide), 30 + k as u32, up);
        curtain.whole(&rows, false);
    }
}

/// The ninth was roped off. The rope is still lashed round its collar and coiled on one rail; its
/// hook lies on the floor before the other.
pub(super) fn rope(hemp: &mut Parts, steel: &mut Parts) {
    const THICK: f32 = 0.0135;
    let x = mouth(ROPED).x;
    let c = Vec3::new(x, MOUTH_HEIGHT, 0.0);
    for k in 0..5 {
        let z = BACK + 0.3 + k as f32 * 0.029;
        let ring: Vec<Vec3> = (0..=10)
            .map(|n| {
                let a = n as f32 / 10.0 * TAU;
                let r = 0.974 + THICK;
                let slant = 0.012 * (a + k as f32).sin();
                c + Vec3::new(a.sin() * r, a.cos() * r, z + slant)
            })
            .collect();
        hemp.bent(&ring, THICK, 6);
    }
    // A loose end from the lashing down to the floor.
    let from = c + Vec3::new(-0.99, 0.1, BACK + 0.42);
    hemp.bent(
        &[
            from,
            from + Vec3::new(-0.05, -0.5, 0.05),
            Vec3::new(from.x - 0.09, 0.12, from.z + 0.1),
            Vec3::new(from.x - 0.16, THICK, from.z + 0.3),
            Vec3::new(from.x - 0.02, THICK, from.z + 0.62),
        ],
        THICK,
        6,
    );
    // The coil over the left rail.
    let rail = Vec3::new(x - 0.82, 0.95, END - 0.2);
    for k in 0..6 {
        let h = |salt: u32| hash(k, 9, 920 + salt);
        let z = rail.z + (k as f32 - 2.5) * 0.026;
        let long = 0.44 + 0.07 * h(0);
        let wide = 0.1 + 0.03 * h(1);
        let loop_: Vec<Vec3> = (0..=8)
            .map(|n| {
                let a = n as f32 / 8.0 * TAU;
                let down = (1.0 - a.cos()) * 0.5 * long;
                let out = a.sin() * wide * (0.45 + 0.55 * down / long);
                Vec3::new(
                    rail.x + out,
                    rail.y + 0.031 - down,
                    z + 0.02 * a.sin() * h(2),
                )
            })
            .collect();
        hemp.bent(&loop_, THICK, 6);
    }
    // From the coil down, and across before the step to its hook.
    let line = [
        rail + Vec3::new(0.05, -0.36, 0.06),
        Vec3::new(x - 0.74, 0.3, STEP_FRONT - 0.08),
        Vec3::new(x - 0.7, 0.03, STEP_FRONT + 0.12),
        Vec3::new(x - 0.45, THICK, STEP_FRONT + 0.3),
        Vec3::new(x - 0.1, THICK, STEP_FRONT + 0.2),
        Vec3::new(x + 0.22, THICK, STEP_FRONT + 0.36),
        Vec3::new(x + 0.52, THICK, STEP_FRONT + 0.22),
    ];
    hemp.bent(&line, THICK, 6);
    let end = line[line.len() - 1];
    steel
        .rod(end, end + Vec3::new(0.06, 0.0, -0.02), 0.016, 10)
        .ring(end + Vec3::new(0.095, 0.0, -0.03), Vec3::Y, 0.03, 0.006);
    // And the eye it was hooked into.
    steel.ring(
        Vec3::new(x + 0.82, 0.8, STEP_FRONT + 0.077),
        Vec3::X,
        0.018,
        0.004,
    );
}

/// The bolts of the sixth, in a tin on its step, the last of them in a row beside it with the
/// spanner; nobody came back for either.
pub(super) fn bolts(tin: &mut Parts, steel: &mut Parts) {
    let x = mouth(OPENED).x;
    let at = Vec3::new(x - 0.5, STEP_TOP, -2.93);
    tin.turned(
        &[
            (0.0, 0.004),
            (0.058, 0.004),
            (0.06, 0.0),
            (0.062, 0.006),
            (0.062, 0.088),
            (0.065, 0.091),
            (0.062, 0.094),
            (0.059, 0.09),
            (0.059, 0.008),
            (0.0, 0.008),
        ],
        26,
        at,
        Quat::IDENTITY,
    );
    let mut bolt = |at: Vec3, way: Vec3, long: f32| {
        steel
            .rod(at, at + way * long, 0.006, 7)
            .rod(at - way * 0.008, at, 0.012, 6);
    };
    for k in 0..26 {
        let h = |salt: u32| hash(k, 6, 940 + salt);
        let a = h(0) * TAU;
        let d = 0.042 * h(1).sqrt();
        let high = 0.016 + 0.062 * k as f32 / 26.0;
        let way = Vec3::new(h(2) - 0.5, 0.7 * (h(3) - 0.25), h(4) - 0.5).normalize_or(Vec3::X);
        let p = at + Vec3::new(a.cos() * d, high, a.sin() * d);
        bolt(p - way * 0.016, way, 0.032);
    }
    for k in 0..6 {
        let h = |salt: u32| hash(k, 8, 950 + salt);
        let p = at + Vec3::new(0.13 + 0.034 * k as f32, 0.012, 0.03 + 0.008 * h(0));
        let way = Vec3::new(0.2 * (h(1) - 0.5), 0.0, -1.0).normalize();
        bolt(p, way, 0.045);
    }
    // An open spanner across them.
    let lie = Quat::from_rotation_y(0.3);
    let key = at + Vec3::new(0.2, 0.006, 0.095);
    steel.block(Vec3::new(0.2, 0.007, 0.017), 0.003, key, lie);
    for side in [-1.0_f32, 1.0] {
        let end = key + lie * Vec3::X * (side * 0.112);
        for jaw in [-1.0, 1.0] {
            let p = end + lie * Vec3::new(side * 0.008, 0.0, jaw * 0.014);
            steel.block(
                Vec3::new(0.034, 0.009, 0.011),
                0.003,
                p,
                lie * Quat::from_rotation_y(side * jaw * -0.25),
            );
        }
        steel.rod(end - Vec3::Y * 0.0045, end + Vec3::Y * 0.0045, 0.014, 12);
    }
}

/// What the middle one is polished with: a duster over the rim, the tin, and its lid.
pub(super) fn polish(duster: &mut Sheets, tin: &mut Parts) {
    let index = 4;
    let x = mouth(index).x;
    // Hung over the right rim, in folds.
    let z0 = -3.95;
    let rows: Vec<Vec<Point>> = (0..=14)
        .map(|k| {
            let t = k as f32 / 14.0;
            let z = z0 + 0.36 * t;
            let s = section(z);
            let fold = 0.008 + 0.009 * (t * 17.0).sin().abs();
            let (a, b) = (0.13 + 0.035 * (t * 5.0).sin(), 0.2 + 0.04 * (t * 4.0).cos());
            [
                (s.half - fold - 0.004, s.rim - a),
                (s.half - fold - 0.002, s.rim - 0.4 * a),
                (s.half - 0.003, s.rim + 0.006),
                (s.half + 0.034, s.rim + 0.038 + fold * 0.4),
                (s.half + 0.072, s.rim + 0.004),
                (s.half + 0.07 + fold, s.rim - 0.45 * b),
                (s.half + 0.074 + fold, s.rim - b),
            ]
            .into_iter()
            .enumerate()
            .map(|(n, (dx, y))| {
                (
                    Vec3::new(x + dx, y, z),
                    Vec2::new(t * 0.36, n as f32 * 0.06),
                )
            })
            .collect()
        })
        .collect();
    duster.whole(&rows, true);
    let at = Vec3::new(x + 0.5, STEP_TOP, -2.98);
    let round = [
        (0.0, 0.0),
        (0.05, 0.0),
        (0.052, 0.003),
        (0.052, 0.026),
        (0.049, 0.028),
        (0.047, 0.02),
        (0.0, 0.018),
    ];
    tin.turned(&round, 28, at, Quat::IDENTITY);
    let lid = [
        (0.0, 0.012),
        (0.05, 0.012),
        (0.054, 0.01),
        (0.054, 0.0),
        (0.052, 0.0),
        (0.051, 0.008),
        (0.0, 0.009),
    ];
    let lean = Quat::from_rotation_y(0.6) * Quat::from_rotation_x(-FRAC_PI_2 * 0.32);
    tin.turned(&lid, 28, at + Vec3::new(0.09, 0.012, 0.05), lean);
}

/// Red and white, aslant, as the stuff comes off the roll: two stripes to a hand's width.
pub(super) fn stripes() -> Texture2D {
    const WIDE: u32 = 128;
    const HIGH: u32 = 32;
    let mut out = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let t = (x as f32 / WIDE as f32 + 0.5 * y as f32 / HIGH as f32).fract();
            let red = smooth(0.0, 0.02, t) * smooth(0.5, 0.48, t);
            let worn = 0.9 + 0.1 * hash(x as i32 / 3, y as i32, 960);
            let mix = |a: f32, b: f32| ((a + (b - a) * red) * worn * 255.0) as u8;
            out.extend([mix(0.82, 0.7), mix(0.8, 0.09), mix(0.74, 0.07), 255]);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, out)
}
