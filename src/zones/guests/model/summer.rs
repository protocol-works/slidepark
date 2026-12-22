//! What people came in on the last day of the season of 1988: blousons, shirts with stripes,
//! jeans, shorts, a dress with flowers and white trainers. No skin, no hands and no head: every
//! piece keeps the shape of somebody. Legs and arms are made as halves that hang along `-Y`, so
//! that one shape does for every step.

mod below;
mod limbs;
mod print;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::Bearing;
use super::cloth::{self, Piece};
use super::tailor::{self, Cloths, Grain};
use super::{Detail, Style};
use crate::interact::kit::Parts;
pub(in crate::zones::guests) use below::{hips, shoe, sock, swim_ring, vinyl};
pub(in crate::zones::guests) use limbs::{
    LEG, long_sleeve, shin, short_leg, short_sleeve, thigh, wristband,
};
pub(in crate::zones::guests) use print::cloth as printed_cloth;

/// One ring round a body: height, half the width and half the depth.
type Ring = (f32, f32, f32);

/// A shirt that hangs loose over the trousers.
const SHIRT: [Ring; 8] = [
    (0.885, 0.206, 0.142),
    (0.98, 0.199, 0.136),
    (1.10, 0.196, 0.132),
    (1.24, 0.212, 0.136),
    (1.34, 0.218, 0.126),
    (1.395, 0.196, 0.110),
    (1.432, 0.130, 0.094),
    (1.462, 0.080, 0.080),
];
/// A blouson: held in by a band at the hips, and full above it.
const BLOUSON: [Ring; 9] = [
    (0.905, 0.196, 0.138),
    (0.950, 0.200, 0.142),
    (0.985, 0.232, 0.164),
    (1.10, 0.234, 0.160),
    (1.25, 0.238, 0.154),
    (1.35, 0.236, 0.138),
    (1.405, 0.206, 0.118),
    (1.445, 0.134, 0.100),
    (1.478, 0.088, 0.088),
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

/// How cloth is laid round a body.
#[derive(Clone, Copy)]
struct Lay {
    /// The part of the cut it covers, from the lowest ring up.
    from: f32,
    to: f32,
    /// How far out it lies.
    out: f32,
    /// How deep the folds are at the hem, and how many of them there are.
    folds: (f32, f32),
    faces: (u32, u32),
    /// Whether it is seen from within.
    inside: bool,
}

impl Lay {
    const WHOLE: Self = Self {
        from: 0.0,
        to: 1.0,
        out: 0.0,
        folds: (0.005, 5.0),
        faces: (28, 14),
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
            let fold = self.folds.0 * (a * self.folds.1).sin() * (1.0 - v).powi(2);
            let out = self.out + fold;
            (tailor::round(a, y, w + out, d + out), uv(a, y))
        });
    }
}

/// Where a place round the body lies on a piece that begins at the hem.
fn bodily(a: f32, y: f32) -> [f32; 2] {
    [a * 0.2, y - cloth::HEM]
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
    from(cloth::LINING, |cloth| {
        let lay = Lay {
            from: 0.52,
            to: 0.995,
            out: -0.012,
            faces: (20, 6),
            inside: true,
            ..Lay::WHOLE
        };
        lay.round(cloth, &SHIRT, level, |a, y| [a * 0.2, y]);
        // A dark floor in there, or one would see down to the shoes.
        cloth.sheet(12, 1, |u, v| {
            let (y, w, d) = ring(&SHIRT, 0.55);
            let k = 0.02 + 0.97 * v;
            let at = tailor::round(TAU * (1.0 - u), y, w * k, d * k);
            (at, [u, 0.6])
        });
    })
}

/// A shirt.
pub(in crate::zones::guests) fn tee() -> Geometry {
    from(cloth::JERSEY, |cloth| {
        Lay::WHOLE.round(cloth, &SHIRT, level, bodily);
        hem(cloth, &SHIRT);
    })
}

/// What a shirt has in a second colour: a collar with two points and three stripes.
pub(in crate::zones::guests) fn tee_trim() -> Geometry {
    from(cloth::JERSEY, |cloth| {
        for (from, to) in [(0.30, 0.355), (0.395, 0.45), (0.49, 0.545)] {
            let stripe = Lay {
                from,
                to,
                out: 0.0028,
                faces: (28, 1),
                ..Lay::WHOLE
            };
            stripe.round(cloth, &SHIRT, level, bodily);
        }
        collar(cloth, 1.462, 0.080, 0.045);
    })
}

/// A collar that is turned down all round, open in front, with a point on either side of that.
fn collar(cloth: &mut Parts, y: f32, r: f32, deep: f32) {
    for inside in [false, true] {
        cloth.sheet(22, 3, |u, v| {
            let a = 0.16 + (TAU - 0.32) * if inside { u } else { 1.0 - u };
            let near = (1.0 - (a.min(TAU - a) - 0.16) / 0.55).clamp(0.0, 1.0);
            // Up from the neck, over, and down on the shoulders.
            let k = v * 1.35 - 0.35;
            let (up, out) = if k < 0.0 {
                (0.022 * (k + 0.35) / 0.35, 0.002)
            } else {
                (
                    0.022 - (deep + 0.03 * near) * k,
                    0.004 + 0.036 * k.powf(0.8),
                )
            };
            let back = if inside { 0.002 } else { 0.0 };
            let at = tailor::round(a, y + up - 0.010, r + out - back, r + out - back);
            (at, [a * 0.08, 0.3 + v * 0.05])
        });
    }
}

/// The edge of a hem, turned in.
fn hem(cloth: &mut Parts, cut: &[Ring]) {
    cloth.sheet(28, 1, |u, v| {
        let (y, w, d) = ring(cut, 0.0);
        let a = TAU * (1.0 - u);
        let fold = 0.005 * (a * 5.0).sin();
        let inn = fold - 0.03 * (1.0 - v);
        (tailor::round(a, y, w + inn, d + inn), [a * 0.2, 0.02])
    });
}

/// A blouson.
pub(in crate::zones::guests) fn blouson() -> Geometry {
    from(cloth::BLOUSON, |cloth| {
        let lay = Lay {
            from: 0.125,
            folds: (0.006, 9.0),
            faces: (36, 16),
            ..Lay::WHOLE
        };
        lay.round(cloth, &BLOUSON, level, bodily);
    })
}

/// What a blouson has in a second colour: the yoke, whose edge falls to a point in front and
/// behind, a chevron under it, the collar that stands up, and the band.
pub(in crate::zones::guests) fn blouson_trim() -> Geometry {
    from(cloth::BLOUSON, |cloth| {
        let point = |a: f32| 0.13 * (1.0 - (a.sin().abs()).powf(0.8));
        let yoke = Lay {
            out: 0.0032,
            // It lies in the folds of what it is sewn to.
            folds: (0.006, 9.0),
            faces: (36, 9),
            ..Lay::WHOLE
        };
        let edge = |a: f32, v: f32| {
            let low = 0.575 - point(a);
            low + (0.985 - low) * v - v
        };
        yoke.round(cloth, &BLOUSON, edge, bodily);
        let chevron = Lay {
            faces: (36, 1),
            ..yoke
        };
        chevron.round(
            cloth,
            &BLOUSON,
            |a, v| 0.475 - point(a) + 0.055 * v - v,
            bodily,
        );
        let band = Lay {
            to: 0.15,
            out: 0.0065,
            folds: (0.0014, 40.0),
            faces: (56, 2),
            ..Lay::WHOLE
        };
        band.round(cloth, &BLOUSON, level, bodily);
        hem(cloth, &BLOUSON);
        for inside in [false, true] {
            cloth.sheet(20, 3, |u, v| {
                let a = 0.22 + (TAU - 0.44) * if inside { u } else { 1.0 - u };
                let thick = if inside { 0.007 } else { 0.0 };
                let r = 0.089 + 0.004 * (v * PI).sin() - thick;
                let low = 0.014 * (1.0 - (a.min(TAU - a) - 0.22) / 0.5).clamp(0.0, 1.0);
                (
                    tailor::round(a, 1.474 + (0.058 - low) * v, r, r),
                    [a * 0.09, 0.3 + 0.06 * v],
                )
            });
        }
    })
}

/// A shirt that hangs open at the neck, for the print.
pub(in crate::zones::guests) fn printed_shirt() -> Geometry {
    let mut cloth = Parts::new();
    Lay::WHOLE.round(&mut cloth, &SHIRT, level, printed);
    let mut wide = Parts::new();
    collar(&mut wide, 1.462, 0.080, 0.055);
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
        folds: (0.0, 1.0),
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
                folds: (0.020, 11.0),
                out: -inset,
                faces: (54, 7),
                inside,
                ..Lay::WHOLE
            };
            lay.round(&mut cloth, &SKIRT, level, printed);
            continue;
        }
        cloth.sheet(36, 14, |u, v| {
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
    let grain = Grain::of(Detail::Fine);
    tailor::coat(&mut cloths, Style::Short, Bearing::Standing, grain);
    let mut jacket = cloths.coat;
    cloth::KNOB.cut(&mut jacket, |jacket| {
        jacket.add(&cloths.black.mesh(), Mat4::IDENTITY);
    });
    [done(jacket), done(cloths.cotton)]
}

/// A white glove, for either hand; `1.0` for the right one.
pub(in crate::zones::guests) fn glove(side: f32) -> Geometry {
    let mut parts = Parts::new();
    tailor::hand(&mut parts, Vec3::NEG_Y * super::super::ARM.1, side);
    done(parts)
}
