//! The clothes of a guest: a coat, a jacket or a gown with a hollow where a neck would be, a shirt
//! front with collar and tie and nobody in it, sleeves, gloves and shoes.

mod arms;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::Bearing;
use super::cloth;
use super::{Detail, Style};
use crate::interact::kit::Parts;
pub(in crate::zones::guests) use arms::Fingers;
pub(super) use arms::{fore, hand, sleeve, upper};

/// The cloth of one guest while they are being made, by what it is of.
#[derive(Default)]
pub(super) struct Cloths {
    /// Coat, trousers and sleeves.
    pub coat: Parts,
    /// White cotton: gloves, shirt, socks.
    pub cotton: Parts,
    /// Black and polished: shoes and ties.
    pub black: Parts,
}

/// How finely somebody is made: faces across and along, and round.
pub(super) struct Grain {
    coat: (u32, u32),
    lining: (u32, u32),
    lapel: (u32, u32),
    sleeve: (u32, u32),
    /// Faces across a shirt front.
    front: u32,
    /// How far a lapel rolls, as a part of its width; `0.0` is a flat one with a cut edge.
    rolls: f32,
    ball: (u32, u32),
    /// Corners of a finger; none if a hand is a mitten.
    finger: Option<u32>,
    /// Corners round a hat.
    pub hat: u32,
}

impl Grain {
    /// The jacket of somebody who is seen at arm's length: no corner of it shows.
    pub const CLOSE: Self = Self {
        coat: (48, 34),
        lining: (24, 12),
        lapel: (12, 34),
        sleeve: (13, 9),
        front: 18,
        rolls: 1.0,
        ball: (7, 12),
        finger: Some(8),
        hat: 30,
    };

    pub fn of(detail: Detail) -> &'static Self {
        match detail {
            Detail::Fine => &Self {
                coat: (32, 16),
                lining: (18, 8),
                lapel: (4, 12),
                sleeve: (13, 9),
                front: 6,
                rolls: 0.0,
                ball: (7, 12),
                finger: Some(8),
                hat: 30,
            },
            Detail::Middle => &Self {
                coat: (22, 10),
                lining: (12, 5),
                lapel: (3, 7),
                sleeve: (9, 6),
                front: 4,
                rolls: 0.0,
                ball: (5, 8),
                finger: Some(5),
                hat: 20,
            },
            Detail::Plain => &Self {
                coat: (14, 8),
                lining: (8, 3),
                lapel: (2, 4),
                sleeve: (7, 1),
                front: 4,
                rolls: 0.0,
                ball: (4, 6),
                finger: None,
                hat: 12,
            },
        }
    }
}

/// A ball of cloth: a shoulder, a knee.
fn ball(cloth: &mut Parts, r: f32, at: Vec3, (stacks, slices): (u32, u32)) {
    let place = Mat4::from_scale_rotation_translation(Vec3::splat(r), Quat::IDENTITY, at);
    cloth::KNOB.cut(cloth, |ball| {
        ball.add(&sphere_mesh(1.0, stacks, slices), place);
    });
}

/// A small one of what is being cut already: a knuckle.
fn bead(cloth: &mut Parts, r: f32, at: Vec3, (stacks, slices): (u32, u32)) {
    let place = Mat4::from_scale_rotation_translation(Vec3::splat(r), Quat::IDENTITY, at);
    cloth.add(&sphere_mesh(1.0, stacks, slices), place);
}

/// One ring round a body: height, half the width, half the depth, and how far the front is open, in
/// radians to either side.
type Ring = (f32, f32, f32, f32);

/// The cut of what `style` has round the body, from the hem to the neck.
fn cut(style: Style, bearing: Bearing) -> [Ring; 9] {
    // A coat is folded under whoever sits on it.
    let hem = match (style, bearing) {
        (_, Bearing::Seated) => 0.86,
        (Style::Coat, _) => 0.56,
        (Style::Long, _) => 0.30,
        (Style::Short | Style::Child, _) => 0.80,
        (Style::Gown, _) => 0.34,
    };
    let above = |y: f32, by: f32| y.max(hem + by);
    match style {
        Style::Coat => [
            (hem, 0.245, 0.165, 0.10),
            (above(0.78, 0.02), 0.235, 0.155, 0.04),
            (above(0.92, 0.04), 0.215, 0.145, 0.015),
            (1.06, 0.195, 0.132, 0.01),
            (1.18, 0.205, 0.138, 0.30),
            (1.30, 0.225, 0.135, 0.48),
            (1.39, 0.222, 0.118, 0.62),
            (1.435, 0.140, 0.098, 0.74),
            (1.475, 0.088, 0.088, 0.80),
        ],
        // An overcoat nearly to the ground, that is wide at the foot.
        Style::Long => [
            (hem, 0.275, 0.205, 0.12),
            (above(0.62, 0.02), 0.250, 0.175, 0.06),
            (above(0.92, 0.04), 0.222, 0.152, 0.015),
            (1.08, 0.206, 0.142, 0.01),
            (1.20, 0.214, 0.146, 0.24),
            (1.31, 0.234, 0.142, 0.42),
            (1.40, 0.230, 0.124, 0.56),
            (1.445, 0.146, 0.104, 0.70),
            (1.495, 0.096, 0.096, 0.78),
        ],
        // A dinner jacket: open wide, so there is a shirt to be seen.
        Style::Short | Style::Child => [
            (hem, 0.216, 0.150, 0.42),
            (above(0.86, 0.02), 0.212, 0.147, 0.24),
            (above(0.93, 0.05), 0.204, 0.142, 0.10),
            (1.01, 0.194, 0.134, 0.03),
            (1.10, 0.198, 0.136, 0.30),
            (1.26, 0.221, 0.136, 0.56),
            (1.39, 0.222, 0.118, 0.72),
            (1.435, 0.140, 0.098, 0.84),
            (1.468, 0.090, 0.088, 0.92),
        ],
        // A gown: narrow above, wide below, and a low round neck.
        Style::Gown => [
            (hem, 0.290, 0.240, 0.0),
            (above(0.60, 0.02), 0.236, 0.190, 0.0),
            (above(0.84, 0.04), 0.196, 0.150, 0.0),
            (1.02, 0.166, 0.122, 0.0),
            (1.16, 0.160, 0.116, 0.0),
            (1.28, 0.180, 0.126, 0.0),
            (1.36, 0.190, 0.112, 0.0),
            (1.405, 0.170, 0.102, 0.0),
            (1.43, 0.124, 0.092, 0.0),
        ],
    }
}

/// The ring of `cut` at `v`, `0.0..=1.0` from the hem up.
fn ring(cut: &[Ring; 9], v: f32) -> Ring {
    let at = v.clamp(0.0, 1.0) * (cut.len() - 1) as f32;
    let i = (at as usize).min(cut.len() - 2);
    let (k, a, b) = (at - i as f32, cut[i], cut[i + 1]);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3))
}

/// The same on a smooth line through all of them, for cloth with so many faces that the corners would show.
fn curved(cut: &[Ring; 9], v: f32) -> Ring {
    let last = cut.len() - 1;
    let at = v.clamp(0.0, 1.0) * last as f32;
    let i = (at as usize).min(last - 1);
    let k = at - i as f32;
    let p = |n: usize| cut[n.min(last)];
    let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
    let through = |a: f32, b: f32, c: f32, d: f32| {
        0.5 * (2.0 * b
            + (c - a) * k
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k
            + (3.0 * b - a - 3.0 * c + d) * k * k * k)
    };
    (
        b.0 + (c.0 - b.0) * k,
        through(a.1, b.1, c.1, d.1),
        through(a.2, b.2, c.2, d.2),
        through(a.3, b.3, c.3, d.3).max(0.0),
    )
}

/// A point `out` of a body of half `w` by `d`, `a` radians round from the front (`-Z`).
pub(super) fn round(a: f32, y: f32, w: f32, d: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    // Squarer than an ellipse: shoulders and a flat back.
    let square = |x: f32| x.signum() * x.abs().powf(0.82);
    Vec3::new(w * square(s), y, -d * square(c))
}

/// What goes round the body, with its lining, its lapels and its buttons.
pub(super) fn coat(cloths: &mut Cloths, style: Style, bearing: Bearing, grain: &Grain) {
    let cut = cut(style, bearing);
    let ring = if grain.rolls > 0.0 { curved } else { ring };
    let drop = bearing.drop();
    // Cloth hangs in folds towards the hem.
    let (deep, folds) = match style {
        Style::Gown if grain.coat.0 > 20 => (0.016, 13.0),
        Style::Gown => (0.012, 5.0),
        Style::Long => (0.011, 6.0),
        _ => (0.007, 7.0),
    };
    let shell = |u: f32, v: f32, inset: f32| {
        let (y, w, d, open) = ring(&cut, v);
        // From one edge of the front round the back to the other.
        let a = open + (TAU - 2.0 * open) * u;
        let fold = deep * (a * folds).sin() * (1.0 - v).powi(2);
        // The round neck of a gown is cut low in front, and its lining comes up to the edge.
        let (low, inset) = if style == Style::Gown {
            let near = 1.0 - (1.0 - ((v - 0.625) / 0.375).clamp(0.0, 1.0)).powi(3);
            let edge = ((v - 0.8) / 0.2).clamp(0.0, 1.0);
            (
                near * a.cos().max(0.0).powf(1.4),
                inset * (1.0 - 0.75 * edge),
            )
        } else {
            (0.0, inset)
        };
        let deep = d + 0.016 * low;
        let at = round(
            a,
            y - 0.082 * low - drop,
            w + fold - inset,
            deep + fold - inset,
        );
        (at, [a * 0.2, y])
    };
    let cloth = &mut cloths.coat;
    let outside = if style == Style::Gown {
        cloth::GOWN
    } else {
        cloth::COAT
    };
    outside.cut(cloth, |cloth| {
        cloth.sheet(grain.coat.0, grain.coat.1, |u, v| shell(1.0 - u, v, 0.0));
    });
    // The lining is coarser: behind the shirt, or its corners would come out in front of that.
    let behind = if style == Style::Gown { 0.024 } else { 0.042 };
    cloth::LINING.cut(cloth, |cloth| {
        cloth.sheet(grain.lining.0, grain.lining.1, |u, v| shell(u, v, behind));
    });
    if style == Style::Gown {
        // Pearls lie round the neck there is none of.
        if grain.finger.is_some() {
            for k in 0..13_u8 {
                let a = (f32::from(k) / 12.0 - 0.5) * 2.2;
                let (at, _) = shell(a.rem_euclid(TAU) / TAU, 0.86, -0.007);
                ball(&mut cloths.cotton, 0.0082, at, (3, 6));
            }
            // A white edge to the neck, that keeps it round.
            cloth::COLLAR.cut(&mut cloths.cotton, |cotton| {
                cotton.sheet(grain.coat.0 * 3 / 4, 3, |u, v| {
                    let (at, _) = shell(1.0 - u, 1.0, 0.0);
                    let out = (at.with_y(0.0)).normalize_or(Vec3::NEG_Z);
                    let turn = v * TAU;
                    let off = out * turn.cos() + Vec3::Y * turn.sin();
                    (at + off * 0.0055, [u * 0.4, v * 0.03])
                });
            });
        }
        return;
    }
    // The collar stands up behind and falls into lapels.
    for side in [-1.0_f32, 1.0] {
        cloth::LAPEL.cut(cloth, |cloth| {
            cloth.sheet(grain.lapel.0, grain.lapel.1, |u, v| {
                let (y, w, d, open) = ring(&cut, 0.42 + 0.56 * v);
                let a = open + 0.5 * u * (0.35 + v);
                // One that rolls comes round from under itself where it folds, lies a little hollow, and has an edge.
                let fold = (1.0 - u / 0.22).clamp(0.0, 1.0);
                let edge = ((u - 0.90) / 0.10).clamp(0.0, 1.0);
                let rolled = 0.040 * (u * std::f32::consts::PI).sin() - 0.075 * fold * fold - 0.055 * edge * edge;
                let out = 1.05 + 0.05 * u + grain.rolls * rolled;
                let at = round(a, y + 0.006 - drop, w * out, d * out);
                (at * Vec3::new(side, 1.0, 1.0), [u * 0.1, v * 0.4])
            });
        });
    }
    shirt(cloths, style, &cut, drop, grain);
    if grain.finger.is_none() {
        return;
    }
    let buttons: &[f32] = match style {
        Style::Long => &[1.06, 0.92],
        Style::Short | Style::Child => &[1.005],
        _ => &[1.04, 0.93],
    };
    for y in buttons {
        if *y > cut[0].0 + 0.05 {
            cloths.black.rod(
                Vec3::new(0.018, y - drop, -0.136),
                Vec3::new(0.018, y - drop, -0.155),
                0.0125,
                8,
            );
        }
    }
}

/// A place on the shirt in the open front of a [`Style::Short`]: `a` of the way from its middle to an edge of it,
/// `-1.0..=1.0`, `v` of the way up, `out` metres before it.
pub(super) fn front(a: f32, v: f32, out: f32) -> Vec3 {
    let bearing = Bearing::Standing;
    let (y, w, d, open) = curved(&cut(Style::Short, bearing), 0.40 + 0.56 * v);
    let tuck = 0.012 + 0.02 * a.abs().powi(3);
    round(a * (open + 0.16), y - bearing.drop(), w - tuck + out, d - tuck + out)
}

/// The shirt front with its collar and tie. They keep the shape of somebody.
fn shirt(cloths: &mut Cloths, style: Style, cut: &[Ring; 9], drop: f32, grain: &Grain) {
    let fine = grain.finger.is_some();
    // Its rows are those of the cloth over it, or its edges would show between them.
    let rows = grain.coat.1;
    let first = rows * 2 / 5;
    let across = grain.front;
    let ring = if grain.rolls > 0.0 { curved } else { ring };
    // As high as the open front goes, and a little under the cloth on either side of it.
    let front = |a: f32, v: f32, out: f32| {
        let (y, w, d, open) = ring(cut, 0.40 + 0.56 * v);
        // Its edges are tucked in well behind the lapels.
        let tuck = 0.012 + 0.02 * a.abs().powi(3);
        round(a * (open + 0.16), y - drop, w - tuck + out, d - tuck + out)
    };
    cloth::SHIRT.cut(&mut cloths.cotton, |cotton| {
        cotton.sheet(across, rows - first, |u, v| {
            let from = first as f32 / rows as f32;
            let v = (from + (1.0 - from) * v - 0.40) / 0.56;
            (front(1.0 - 2.0 * u, v, 0.0), [u * 0.25, v * 0.4])
        });
    });
    // A stand-up collar with two wings, open to the air inside.
    let neck = cut[8].0 - drop - 0.012;
    let sides = if fine { 18 } else { 9 };
    for inside in [false, true] {
        cloth::COLLAR.cut(&mut cloths.cotton, |cotton| {
            cotton.sheet(sides, 1, |u, v| {
                let u = if inside { u } else { 1.0 - u };
                let a = 0.10 + (TAU - 0.20) * u;
                let r = 0.074 - 0.003 * v - if inside { 0.0025 } else { 0.0 };
                let at = round(a, neck - 0.05 + 0.082 * v, r, r);
                // Inside it is as dark as at its foot.
                (at, [a * 0.08, if inside { 0.0 } else { v * 0.05 }])
            });
        });
    }
    let throat = Vec3::new(0.0, neck - 0.004, -0.081);
    let turn = Quat::from_rotation_x(0.18);
    if fine {
        // Each wing hangs down from the edge of the collar to a tip.
        for (side, front) in [(-1.0_f32, true), (-1.0, false), (1.0, true), (1.0, false)] {
            cloth::COLLAR.cut(&mut cloths.cotton, |cotton| {
                cotton.sheet(2, 1, |u, v| {
                    let u = if front == (side > 0.0) { u } else { 1.0 - u };
                    let a = side * (0.10 + 0.62 * u);
                    let long = 0.034 * (1.0 - u).powf(0.8);
                    let r = 0.0725 + (0.004 + 0.011 * (1.0 - u)) * v;
                    (
                        round(a, neck + 0.032 - long * v, r, r),
                        [u * 0.05, v * 0.03],
                    )
                });
            });
        }
    }
    let tie = &mut cloths.black;
    if style == Style::Short {
        // A long one, in its knot, down into the jacket.
        tie.cuboid(
            Vec3::new(0.027, 0.028, 0.014),
            throat - Vec3::Y * 0.012,
            turn,
        );
        tie.sheet(1, if fine { 8 } else { 3 }, |u, v| {
            let wide = 0.012 + 0.026 * v;
            let at = front(0.0, 0.84 * (1.0 - v), 0.006);
            let x = wide * (1.0 - 2.0 * u);
            (Vec3::new(x, at.y, at.z - 0.002), [u * 0.05, v * 0.3])
        });
    } else {
        // A bow: a knot, and a wing to either side that is widest near its end.
        tie.cuboid(
            Vec3::new(0.017, 0.020, 0.016),
            throat - Vec3::Y * 0.004,
            turn,
        );
        for side in [-1.0_f32, 1.0] {
            for (front, z) in [(true, -0.004), (false, 0.004)] {
                tie.sheet(3, 1, |u, v| {
                    let u = if front == (side > 0.0) { 1.0 - u } else { u };
                    let high = [0.007, 0.015, 0.019, 0.016][(u * 3.0).round() as usize];
                    let at = Vec3::new(side * (0.006 + 0.046 * u), high * (2.0 * v - 1.0), z);
                    (throat + turn * (at - Vec3::Y * 0.004), [u * 0.05, v * 0.04])
                });
            }
        }
    }
    if fine {
        for v in [0.12_f32, 0.32, 0.51] {
            let at = front(0.0, v, 0.004);
            ball(&mut cloths.black, 0.0045, at, (4, 6));
        }
    }
}

/// The hip, the knee and the ankle on `side`.
fn leg(bearing: Bearing, side: f32) -> [Vec3; 3] {
    let x = side * 0.095;
    match bearing {
        Bearing::Standing => [
            Vec3::new(x, 0.86, 0.0),
            Vec3::new(x, 0.47, -0.01),
            Vec3::new(x, 0.085, 0.01),
        ],
        Bearing::Seated => [
            Vec3::new(x, 0.52, 0.02),
            Vec3::new(x * 1.35, 0.53, -0.43),
            Vec3::new(x * 1.25, 0.085, -0.44),
        ],
    }
}

/// What is under the coat, and the shoes.
pub(super) fn legs(cloths: &mut Cloths, style: Style, bearing: Bearing, grain: &Grain) {
    if style == Style::Gown && bearing == Bearing::Seated {
        skirt(&mut cloths.coat, grain);
    }
    for side in [-1.0_f32, 1.0] {
        let [hip, knee, ankle] = leg(bearing, side);
        let upper = match bearing {
            Bearing::Standing => cloth::THIGH,
            Bearing::Seated => cloth::LAP,
        };
        match style {
            // White stockings, from under the hem down.
            Style::Gown => {
                let from = knee.lerp(ankle, if bearing == Bearing::Seated { 0.4 } else { 0.1 });
                let sides = grain.sleeve.0;
                cloth::STOCKING.cut(&mut cloths.cotton, |cotton| {
                    cotton.cone(from, ankle, 0.047, 0.031, sides);
                });
            }
            // Short trousers, and stockings that go up under them.
            Style::Child => {
                // Far away they end at the knee, where the stockings begin.
                let plain = grain.finger.is_none();
                let cuff = hip.lerp(knee, if plain { 1.0 } else { 0.86 });
                sleeve(&mut cloths.coat, upper, (hip, cuff), (0.098, 0.092), grain);
                if !plain {
                    let from = hip.lerp(knee, 0.8);
                    cloth::STOCKING.cut(&mut cloths.cotton, |cotton| {
                        cotton.cone(from, knee, 0.064, 0.057, grain.sleeve.0);
                    });
                }
                let down = (knee, ankle);
                sleeve(
                    &mut cloths.cotton,
                    cloth::STOCKING,
                    down,
                    (0.057, 0.042),
                    grain,
                );
            }
            _ => {
                let coat = &mut cloths.coat;
                sleeve(coat, upper, (hip, knee), (0.092, 0.074), grain);
                sleeve(coat, cloth::SHIN, (knee, ankle), (0.074, 0.062), grain);
                if bearing == Bearing::Seated {
                    ball(&mut cloths.coat, 0.074, knee, grain.ball);
                }
            }
        }
        let sole = Vec3::new(ankle.x, 0.0, ankle.z);
        shoe(&mut cloths.black, sole, side, style, grain);
    }
}

fn shoe(black: &mut Parts, sole: Vec3, side: f32, style: Style, grain: &Grain) {
    let turn = Quat::from_rotation_y(-side * 0.12);
    if grain.finger.is_none() {
        black.cuboid(
            Vec3::new(0.085, 0.07, 0.25),
            sole + Vec3::new(0.0, 0.035, -0.055),
            turn,
        );
        return;
    }
    let (wide, heel) = if style == Style::Gown {
        (0.036, 0.045)
    } else {
        (0.047, 0.016)
    };
    black
        .add(
            &sphere_mesh(1.0, grain.ball.0 + 1, grain.ball.1 + 2),
            Mat4::from_scale_rotation_translation(
                Vec3::new(wide, 0.05, 0.135),
                turn * Quat::from_rotation_x(-heel * 1.6),
                sole + Vec3::new(0.0, 0.032 + heel * 0.7, -0.065),
            ),
        )
        // The sole goes no further than the shoe does.
        .add(
            &sphere_mesh(1.0, 2, 9),
            Mat4::from_scale_rotation_translation(
                Vec3::new(wide * 1.02, 0.013, 0.134),
                turn,
                sole + Vec3::new(0.0, 0.012, -0.065),
            ),
        )
        .cuboid(
            Vec3::new(wide * 1.1, heel + 0.012, 0.05),
            sole + turn * Vec3::new(0.0, (heel + 0.012) * 0.5, 0.03),
            turn,
        );
}

/// The skirt of a gown that sits: over the lap, over the knees and down.
fn skirt(cloth: &mut Parts, grain: &Grain) {
    // The middle, half the width, half the thickness.
    let path: [(Vec3, f32, f32); 6] = [
        (Vec3::new(0.0, 0.50, 0.06), 0.20, 0.10),
        (Vec3::new(0.0, 0.53, -0.18), 0.21, 0.088),
        (Vec3::new(0.0, 0.535, -0.38), 0.215, 0.082),
        (Vec3::new(0.0, 0.47, -0.49), 0.22, 0.082),
        (Vec3::new(0.0, 0.34, -0.51), 0.235, 0.088),
        (Vec3::new(0.0, 0.17, -0.505), 0.262, 0.105),
    ];
    let long = if grain.finger.is_some() { 12 } else { 5 };
    for inside in [false, true] {
        cloth::SKIRT.cut(cloth, |cloth| {
            cloth.sheet(grain.coat.0 * 3 / 4, long, |u, v| {
                let at = v * (path.len() - 1) as f32;
                let i = (at as usize).min(path.len() - 2);
                let k = at - i as f32;
                let (a, b) = (path[i], path[i + 1]);
                let before = path[i.saturating_sub(1)].0;
                let along = (b.0 - before).normalize_or(Vec3::NEG_Z);
                let up = Vec3::X.cross(along);
                let turn = TAU * if inside { 1.0 - u } else { u };
                let fold = 0.012 * (turn * 9.0).sin() * v * v;
                let inset = if inside { 0.01 } else { 0.0 };
                let wide = a.1 + (b.1 - a.1) * k + fold - inset;
                let thick = a.2 + (b.2 - a.2) * k + fold - inset;
                let p =
                    a.0.lerp(b.0, k) - Vec3::X * (wide * turn.cos()) + up * (thick * turn.sin());
                (p, [turn * 0.2, v * 0.9])
            });
        });
    }
}
