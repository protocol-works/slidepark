//! What people came in on the last day of the season of 1988: blousons, shirts with stripes,
//! jeans, shorts, a dress with flowers and white trainers. No skin, no hands and no head: every
//! piece keeps the shape of somebody. Legs and arms are made as halves that hang along `-Y`, so
//! that one shape does for every step.

mod below;
mod held;
mod limbs;
mod print;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::Bearing;
use super::cloth::Piece;
pub(in crate::zones::guests) use super::cloth::summer::Summer;
use super::cloth::summer::{self as cloth, BLOUSON as NYLON, HEM, JERSEY};
use super::tailor::{self, Cloths, Grain};
use super::Style;
use crate::interact::kit::Parts;
pub(in crate::zones::guests) use below::{hips, shoe, sock, swim_ring, vinyl};
pub(in crate::zones::guests) use held::{ball, cone, radio, towel};
pub(in crate::zones::guests) use limbs::{
    LEG, long_sleeve, shin, short_leg, short_sleeve, stocking, thigh, wristband,
};
pub(in crate::zones::guests) use print::cloth as printed_cloth;

/// One ring round a body: height, half the width and half the depth.
type Ring = (f32, f32, f32);

/// A shirt that hangs loose over the trousers.
const SHIRT: [Ring; 9] = [
    (0.885, 0.206, 0.142),
    (0.98, 0.199, 0.136),
    (1.10, 0.194, 0.131),
    (1.24, 0.208, 0.134),
    (1.325, 0.238, 0.127),
    (1.382, 0.240, 0.112),
    (1.421, 0.190, 0.100),
    (1.447, 0.128, 0.091),
    (1.462, 0.086, 0.084),
];
/// A blouson: held in by a band at the hips, and full above it.
const BLOUSON: [Ring; 10] = [
    (0.905, 0.196, 0.138),
    (0.950, 0.200, 0.142),
    (0.985, 0.232, 0.164),
    (1.10, 0.236, 0.162),
    (1.25, 0.238, 0.154),
    (1.335, 0.252, 0.140),
    (1.394, 0.238, 0.124),
    (1.437, 0.176, 0.108),
    (1.465, 0.113, 0.095),
    (1.480, 0.088, 0.088),
];
/// The upper half of a dress.
const BODICE: [Ring; 7] = [
    (1.035, 0.164, 0.118),
    (1.12, 0.168, 0.122),
    (1.24, 0.190, 0.136),
    (1.33, 0.200, 0.126),
    (1.385, 0.186, 0.108),
    (1.42, 0.138, 0.094),
    (1.442, 0.092, 0.084),
];
/// What is seen down the neck of anything: inside of all of them.
const NECK: [Ring; 5] = [
    (1.190, 0.170, 0.102),
    (1.300, 0.176, 0.104),
    (1.375, 0.166, 0.092),
    (1.412, 0.126, 0.084),
    (1.438, 0.084, 0.076),
];
/// The lower half of it.
const SKIRT: [Ring; 5] = [
    (0.50, 0.305, 0.270),
    (0.66, 0.262, 0.225),
    (0.84, 0.214, 0.170),
    (0.97, 0.180, 0.134),
    (1.05, 0.164, 0.118),
];

/// The ring of `cut` at `v`, `0.0..=1.0` from the lowest up, on a smooth line through all of them.
fn ring(cut: &[Ring], v: f32) -> Ring {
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
    )
}

/// A place `a` of the way round on a ring: nobody fills it, so it hangs flat in front and behind, as from a
/// coat hanger, and only at the neck is it round.
fn hung(a: f32, y: f32, w: f32, d: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    let square = |x: f32, k: f32| x.signum() * x.abs().powf(k);
    let flat = ((w - d) / 0.055).clamp(0.0, 1.0);
    let front = d * (1.0 - 0.10 * flat) * square(c, 0.82 - 0.26 * flat);
    Vec3::new(w * square(s, 0.82), y, -front)
}

/// How far an edge hangs down at `a`, `above` metres over it: a hand's breadth higher up it is as it was cut.
/// No hem is level, and behind it is the longest.
fn sags(a: f32, above: f32) -> f32 {
    let k = 1.0 - (above / 0.14).clamp(0.0, 1.0);
    let behind = 0.5 - 0.5 * a.cos();
    let edge = 0.015 * behind + 0.0050 * (a * 2.0 + 0.7).sin() + 0.0028 * (a * 5.0 + 2.0).sin();
    edge * k * k * (3.0 - 2.0 * k)
}

/// How cloth is laid round a body.
#[derive(Clone, Copy)]
struct Lay {
    /// The part of the cut it covers, from the lowest ring up.
    from: f32,
    to: f32,
    /// How far out it lies.
    out: f32,
    /// Whose folds it has.
    of: Option<Piece>,
    /// How deep the ribs or pleats are at the hem, and how many of them there are.
    ribs: (f32, f32),
    faces: (u32, u32),
    /// How much its lower edge sags.
    sags: f32,
    /// Whether it is seen from within.
    inside: bool,
}

/// Faces round a body. What is sewn onto something has as many, or one would show through the other.
const ROUND: u32 = 56;

impl Lay {
    const WHOLE: Self = Self {
        from: 0.0,
        to: 1.0,
        out: 0.0,
        of: Some(JERSEY),
        ribs: (0.0, 0.0),
        faces: (ROUND, 34),
        sags: 1.0,
        inside: false,
    };

    /// Lays it: `edge` moves the cloth at `(angle, height along it)` up or down.
    fn round(
        self,
        parts: &mut Parts,
        cut: &[Ring],
        edge: impl Fn(f32, f32) -> f32,
        uv: impl Fn(f32, f32) -> [f32; 2],
    ) {
        parts.sheet(self.faces.0, self.faces.1, |u, v| {
            let a = TAU * if self.inside { u } else { 1.0 - u };
            let v = self.from + (self.to - self.from) * v;
            let v = (v + edge(a, v)).clamp(0.0, 1.0);
            let (y, w, d) = ring(cut, v);
            let fold = self.of.map_or(0.0, |of| of.lies(a * 0.2, y - HEM));
            let ribs = self.ribs.0 * (a * self.ribs.1).sin() * (1.0 - v).powi(2);
            let out = self.out + fold + ribs;
            let low = y - self.sags * sags(a, y - cut[0].0);
            (hung(a, low, w + out, d + out), uv(a, y))
        });
    }
}

/// Where a place round the body lies on a piece that begins at the hem.
fn bodily(a: f32, y: f32) -> [f32; 2] {
    [a * 0.2, y - HEM]
}

/// Where it lies on the print, in tiles.
fn printed(a: f32, y: f32) -> [f32; 2] {
    [a * 0.2 / print::TILE, -y / print::TILE]
}

fn level(_: f32, _: f32) -> f32 {
    0.0
}

fn done(parts: Parts) -> Geometry {
    Geometry::custom(parts.mesh())
}

/// Cuts what `make` makes from `of`.
fn from(of: Piece, make: impl FnOnce(&mut Parts)) -> Geometry {
    let mut parts = Parts::new();
    of.cut(&mut parts, make);
    done(parts)
}

/// The dark inside of anything that goes round a body, down to where nobody can see.
pub(in crate::zones::guests) fn lining() -> Geometry {
    from(cloth::WITHIN, |cloth| {
        let deep = |y: f32| (1.446 - y).max(0.0) * 0.60;
        let lay = Lay {
            from: 0.0,
            out: -0.004,
            of: None,
            faces: (32, 11),
            sags: 0.0,
            inside: true,
            ..Lay::WHOLE
        };
        lay.round(cloth, &NECK, level, |a, y| [a * 0.04, deep(y)]);
        // A dark floor in there, or one would see down to the shoes.
        cloth.sheet(12, 1, |u, v| {
            let (y, w, d) = ring(&NECK, 0.02);
            let k = 0.02 + 0.97 * v;
            let at = hung(TAU * (1.0 - u), y, w * k, d * k);
            (at, [u * 0.2, 0.36])
        });
    })
}

/// A shirt.
pub(in crate::zones::guests) fn tee() -> Geometry {
    let mut parts = Parts::new();
    JERSEY.cut(&mut parts, |cloth| {
        Lay::WHOLE.round(cloth, &SHIRT, level, bodily);
        hem(cloth, &SHIRT, JERSEY);
        rib(cloth, false);
    });
    cloth::WITHIN.cut(&mut parts, |cloth| rib(cloth, true));
    done(parts)
}

/// The rib round the neck of a shirt, two fingers wide and long since worn out: it leans, and lies lower in
/// front.
fn rib(cloth: &mut Parts, inside: bool) {
    let (top, r, _) = SHIRT[SHIRT.len() - 1];
    cloth.sheet(48, 5, |u, v| {
        let a = TAU * if inside { u } else { 1.0 - u };
        let front = (0.5 + 0.5 * a.cos()).powi(2);
        let slack = (0.0022 * (a * 3.0 + 0.6).sin() + 0.0014 * (a * 7.0).sin()) * v;
        // A roll, not a sheet of tin.
        let out = 0.0025 * (v * PI).sin() + 0.007 * front * v + slack;
        let back = if inside { 0.0028 - 0.0022 * v } else { 0.0 };
        let high = -0.004 + (0.016 - 0.008 * front) * v + slack;
        let at = tailor::round(a, top + high, r + 0.0015 + out - back, r + 0.0015 + out - back);
        let uv = if inside {
            [0.02 + a * 0.045, 0.020 * (1.0 - v)]
        } else {
            [a * 0.16, 0.42 + v * 0.05]
        };
        (at, uv)
    });
}

/// What a shirt has in a second colour: three stripes.
pub(in crate::zones::guests) fn tee_trim() -> Geometry {
    from(JERSEY, |cloth| {
        for (from, to) in [(0.262, 0.31), (0.346, 0.394), (0.429, 0.477)] {
            let stripe = Lay {
                from,
                to,
                out: 0.0034,
                faces: (ROUND, 4),
                ..Lay::WHOLE
            };
            stripe.round(cloth, &SHIRT, level, bodily);
        }
    })
}

/// A collar that is turned down all round, open in front, with a point on either side of that. It lies
/// on the shirt, `deep` of the way down it.
fn collar(cloth: &mut Parts, deep: f32) {
    let (top, r, _) = SHIRT[SHIRT.len() - 1];
    for inside in [false, true] {
        cloth.sheet(36, 8, |u, v| {
            let a = 0.13 + (TAU - 0.26) * if inside { u } else { 1.0 - u };
            let near = (1.0 - (a.min(TAU - a) - 0.13) / 0.62).clamp(0.0, 1.0);
            let back = if inside { 0.0025 } else { 0.0 };
            // Up from the neck, over, and down on the shoulders.
            let k = v * 1.4 - 0.4;
            let rise = 0.017 - 0.011 * near;
            let (y, w, d) = if k < 0.0 {
                let k = 1.0 + k / 0.4;
                (top + rise * k, r + 0.002, r + 0.002)
            } else {
                let on = ring(&SHIRT, 1.0 - (deep + 0.13 * near * near) * k);
                // It stands off where it turns, and at its edge.
                let turn = (-(k / 0.16).powi(2)).exp();
                let off = 0.0055 + 0.004 * (k * PI).sin() + 0.002 * k;
                (on.0 + rise * turn + 0.004, on.1 + off, on.2 + off)
            };
            let at = hung(a, y - back, w - back, d - back);
            (at, [a * 0.16, 0.42 + v * 0.07])
        });
    }
}

/// The edge of a hem, turned in.
fn hem(cloth: &mut Parts, cut: &[Ring], of: Piece) {
    cloth.sheet(ROUND, 1, |u, v| {
        let (y, w, d) = ring(cut, 0.0);
        let a = TAU * (1.0 - u);
        let inn = of.lies(a * 0.2, y - HEM) - 0.03 * (1.0 - v);
        (hung(a, y - sags(a, 0.0), w + inn, d + inn), [a * 0.2, 0.02])
    });
}

/// A blouson.
pub(in crate::zones::guests) fn blouson() -> Geometry {
    from(NYLON, |cloth| {
        let lay = Lay {
            from: 0.115,
            of: Some(NYLON),
            faces: (ROUND, 38),
            ..Lay::WHOLE
        };
        lay.round(cloth, &BLOUSON, level, bodily);
    })
}

/// What a blouson has in a second colour: the yoke, whose edge falls to a point in front and
/// behind, a chevron under it, the collar that stands up, and the band.
pub(in crate::zones::guests) fn blouson_trim() -> Geometry {
    // It stands, but not like a pipe: on one side it has given way.
    let stands = |cloth: &mut Parts, inside: bool| {
        cloth.sheet(36, 6, |u, v| {
            let a = 0.22 + (TAU - 0.44) * if inside { u } else { 1.0 - u };
            let thick = if inside { 0.007 } else { 0.0 };
            let slack = (0.0042 * (a * 3.0 + v * 2.0).sin() + 0.0022 * (a * 8.0 + v * 4.0).sin()) * v;
            let gives = 0.010 * (-((a - 4.4) / 0.7).powi(2)).exp() * v * v;
            let r = 0.089 + 0.004 * (v * PI).sin() - thick + slack + gives;
            let low = 0.014 * (1.0 - (a.min(TAU - a) - 0.22) / 0.5).clamp(0.0, 1.0);
            let high = (0.058 - low - 1.3 * gives) * v + 0.5 * slack;
            let uv = if inside {
                [0.02 + a * 0.045, 0.058 * (1.0 - v)]
            } else {
                [0.10 + a * 0.09, 0.50 + 0.06 * v]
            };
            (tailor::round(a, 1.475 + high, r, r), uv)
        });
    };
    let mut parts = Parts::new();
    cloth::WITHIN.cut(&mut parts, |cloth| stands(cloth, true));
    NYLON.cut(&mut parts, |cloth| {
        stands(cloth, false);
        let point = |a: f32| 0.116 * (1.0 - (a.sin().abs()).powf(0.8));
        let yoke = Lay {
            out: 0.0046,
            of: Some(NYLON),
            faces: (ROUND, 26),
            ..Lay::WHOLE
        };
        let edge = |a: f32, v: f32| {
            let low = 0.512 - point(a);
            low + (0.985 - low) * v - v
        };
        yoke.round(cloth, &BLOUSON, edge, bodily);
        let chevron = Lay {
            faces: (ROUND, 4),
            ..yoke
        };
        let under = |a: f32, v: f32| 0.422 - point(a) + 0.049 * v - v;
        chevron.round(cloth, &BLOUSON, under, bodily);
        let band = Lay {
            to: 0.135,
            out: 0.0065,
            of: None,
            ribs: (0.0016, 40.0),
            faces: (ROUND * 2, 3),
            ..Lay::WHOLE
        };
        band.round(cloth, &BLOUSON, level, bodily);
        hem(cloth, &BLOUSON, NYLON);
    });
    done(parts)
}

/// A shirt that hangs open at the neck, for the print.
pub(in crate::zones::guests) fn printed_shirt() -> Geometry {
    let mut cloth = Parts::new();
    Lay::WHOLE.round(&mut cloth, &SHIRT, level, printed);
    let mut wide = Parts::new();
    collar(&mut wide, 0.21);
    let mut wide = wide.mesh();
    for vertex in &mut wide.vertices {
        vertex.uv = vertex.uv.map(|k| k / print::TILE);
    }
    cloth.add(&wide, Mat4::IDENTITY);
    done(cloth)
}

/// A dress, for somebody who stands or sits. Its origin is where that of a shirt is.
pub(in crate::zones::guests) fn dress(bearing: Bearing) -> Geometry {
    let mut cloth = Parts::new();
    let bodice = Lay {
        faces: (ROUND, 22),
        sags: 0.0,
        ..Lay::WHOLE
    };
    bodice.round(&mut cloth, &BODICE, level, printed);
    // The middle, half the width, half the thickness: from the waist over the lap to the knees.
    let path: [(Vec3, f32, f32); 8] = [
        (Vec3::new(0.0, 1.045, 0.0), 0.164, 0.118),
        (Vec3::new(0.0, 0.960, -0.005), 0.186, 0.128),
        (Vec3::new(0.0, 0.875, -0.065), 0.206, 0.118),
        (Vec3::new(0.0, 0.830, -0.180), 0.214, 0.104),
        (Vec3::new(0.0, 0.795, -0.300), 0.219, 0.096),
        (Vec3::new(0.0, 0.735, -0.400), 0.224, 0.092),
        (Vec3::new(0.0, 0.645, -0.440), 0.229, 0.092),
        (Vec3::new(0.0, 0.555, -0.450), 0.236, 0.095),
    ];
    for inside in [false, true] {
        let inset = if inside { 0.004 } else { 0.0 };
        if bearing == Bearing::Standing {
            let lay = Lay {
                of: None,
                ribs: (0.022, 11.0),
                out: -inset,
                faces: (66, 8),
                inside,
                ..Lay::WHOLE
            };
            lay.round(&mut cloth, &SKIRT, level, printed);
            continue;
        }
        cloth.sheet(44, 16, |u, v| {
            let at = v * (path.len() - 1) as f32;
            let i = (at as usize).min(path.len() - 2);
            let k = at - i as f32;
            let (a, b) = (path[i], path[i + 1]);
            // Which way it runs changes little by little, or there would be an edge at each ring.
            let way = |n: usize| {
                let (from, to) = (n.saturating_sub(1), (n + 1).min(path.len() - 1));
                (path[to].0 - path[from].0).normalize_or(Vec3::NEG_Y)
            };
            let along = way(i).lerp(way(i + 1), k).normalize_or(Vec3::NEG_Y);
            let up = Vec3::X.cross(along);
            let turn = TAU * if inside { 1.0 - u } else { u };
            let fold = 0.010 * (turn * 9.0).sin() * v * v - inset;
            let wide = a.1 + (b.1 - a.1) * k + fold;
            let thick = a.2 + (b.2 - a.2) * k + fold;
            let p = a.0.lerp(b.0, k) - Vec3::X * (wide * turn.cos()) + up * (thick * turn.sin());
            (p, printed(turn, 1.045 - v * 0.75))
        });
    }
    done(cloth)
}

/// The jacket of the conductor with its tie, and the shirt in it.
pub(in crate::zones::guests) fn uniform() -> [Geometry; 2] {
    let mut cloths = Cloths::default();
    tailor::coat(&mut cloths, Style::Short, Bearing::Standing, &Grain::CLOSE);
    let mut jacket = cloths.coat;
    super::cloth::KNOB.cut(&mut jacket, |jacket| {
        jacket.add(&cloths.black.mesh(), Mat4::IDENTITY);
    });
    // Under it a shirt that has been worn all day: it gives a little beside the tie, and is buttoned.
    super::cloth::SHIRT.cut(&mut cloths.cotton, |cotton| {
        let slack = |a: f32, v: f32| {
            let folds = (v * 17.0 + a * 4.0).sin() + 0.6 * (v * 31.0 - a * 7.0).sin();
            0.0016 + 0.0032 * (0.8 + 0.5 * folds) * a.abs().powf(0.7) * (1.0 - a.abs().powi(4))
        };
        cotton.sheet(28, 44, |u, v| {
            let (a, v) = (1.0 - 2.0 * u, 0.02 + 0.94 * v);
            (tailor::front(a, v, slack(a, v)), [u * 0.25, v * 0.4])
        });
        // The strip the buttons are on, with an edge.
        cotton.sheet(6, 24, |u, v| {
            let (x, v) = (1.0 - 2.0 * u, 0.02 + 0.92 * v);
            let at = tailor::front(0.0, v, 0.0034 - 0.0032 * x.abs().powi(8));
            (at + Vec3::X * 0.019 * x, [0.10 + u * 0.03, v * 0.4])
        });
    });
    for (v, x) in [(0.10_f32, 0.0_f32), (0.36, 0.0), (0.62, 0.0), (0.80, 0.0), (0.93, 0.048), (0.93, -0.048)] {
        let at = tailor::front(0.0, v, 0.004) + Vec3::new(x, 0.0, 0.3 * x.abs());
        cloths.cotton.rod(at, at - Vec3::Z * 0.0022, 0.0052, 10);
    }
    [done(jacket), done(cloths.cotton)]
}

/// A white glove, for either hand; `1.0` for the right one. Its fingers are bent by `curl`: hardly at `0.0`, and
/// round what they hold at `1.0`.
pub(in crate::zones::guests) fn glove(side: f32, curl: f32) -> Geometry {
    let mut parts = Parts::new();
    tailor::hand(&mut parts, Vec3::NEG_Y * super::super::ARM.1, side, curl);
    done(parts)
}
