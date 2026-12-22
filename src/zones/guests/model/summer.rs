//! What people came in on the last day of the season of 1988: blousons, shirts with stripes,
//! jeans, shorts, a dress with flowers and white trainers. No skin, no hands and no head: every
//! piece keeps the shape of somebody. Legs and arms are made as halves that hang along `-Y`, so
//! that one shape does for every step.

mod below;
mod print;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::Bearing;
use super::cloth::{self, Piece};
use super::tailor::{self, Cloths, Grain};
use super::{Detail, Style};
use crate::interact::kit::Parts;
pub(in crate::zones::guests) use below::{
    LEG, hips, shin, shoe, short_leg, sock, swim_ring, thigh, vinyl,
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
            from: 0.08,
            folds: (0.006, 9.0),
            faces: (34, 18),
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
            folds: (0.0, 1.0),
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
            out: 0.002,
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

/// The upper half of a dress.
pub(in crate::zones::guests) fn bodice() -> Geometry {
    let mut cloth = Parts::new();
    let lay = Lay {
        folds: (0.0, 1.0),
        ..Lay::WHOLE
    };
    lay.round(&mut cloth, &BODICE, level, printed);
    done(cloth)
}

/// The lower half of it, for somebody who stands or sits. A seated one has its origin where the
/// standing one has: on the floor.
pub(in crate::zones::guests) fn skirt(bearing: Bearing) -> Geometry {
    let mut cloth = Parts::new();
    // The middle, half the width, half the thickness, from the waist over the lap to the knees.
    let path: [(Vec3, f32, f32); 6] = [
        (Vec3::new(0.0, 0.60, 0.03), 0.165, 0.120),
        (Vec3::new(0.0, 0.54, -0.06), 0.205, 0.105),
        (Vec3::new(0.0, 0.535, -0.22), 0.215, 0.088),
        (Vec3::new(0.0, 0.535, -0.38), 0.220, 0.082),
        (Vec3::new(0.0, 0.49, -0.49), 0.225, 0.082),
        (Vec3::new(0.0, 0.40, -0.52), 0.235, 0.085),
    ];
    for inside in [false, true] {
        let inset = if inside { 0.004 } else { 0.0 };
        if bearing == Bearing::Standing {
            let lay = Lay {
                folds: (0.020, 11.0),
                out: -inset,
                faces: (66, 9),
                inside,
                ..Lay::WHOLE
            };
            lay.round(&mut cloth, &SKIRT, level, printed);
            continue;
        }
        cloth.sheet(40, 14, |u, v| {
            let at = v * (path.len() - 1) as f32;
            let i = (at as usize).min(path.len() - 2);
            let k = at - i as f32;
            let (a, b) = (path[i], path[i + 1]);
            let along = (b.0 - path[i.saturating_sub(1)].0).normalize_or(Vec3::NEG_Z);
            let up = Vec3::X.cross(along);
            let turn = TAU * if inside { 1.0 - u } else { u };
            let fold = 0.010 * (turn * 9.0).sin() * v * v - inset;
            let wide = a.1 + (b.1 - a.1) * k + fold;
            let thick = a.2 + (b.2 - a.2) * k + fold;
            let p = a.0.lerp(b.0, k) - Vec3::X * (wide * turn.cos()) + up * (thick * turn.sin());
            (p, printed(turn, v * 0.6))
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

/// The upper half of a long sleeve, and the lower one with a cuff that is gathered.
pub(in crate::zones::guests) fn long_sleeve() -> [Geometry; 2] {
    let grain = Grain::of(Detail::Fine);
    let (a, b) = super::super::ARM;
    let (mut upper, mut fore) = (Parts::new(), Parts::new());
    let (elbow, wrist) = (Vec3::NEG_Y * a, Vec3::NEG_Y * (b * 0.84));
    let down = (Vec3::ZERO, elbow);
    tailor::sleeve(&mut upper, cloth::SLEEVE, down, (0.076, 0.066), grain);
    let down = (Vec3::ZERO, wrist + Vec3::Y * 0.03);
    tailor::sleeve(&mut fore, cloth::FORE, down, (0.066, 0.054), grain);
    cloth::FORE.cut(&mut fore, |cuff| {
        cuff.cone(wrist + Vec3::Y * 0.034, wrist, 0.050, 0.041, 14);
    });
    cloth::LINING.cut(&mut fore, |dark| hole(dark, wrist, 0.0405, 0.05));
    [done(upper), done(fore)]
}

/// The dark end of a sleeve or a leg that nobody comes out of.
fn hole(dark: &mut Parts, end: Vec3, r: f32, deep: f32) {
    dark.sheet(14, 1, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let r = 0.002 + (r - 0.002) * (1.0 - v);
        (end + Vec3::new(c * r, 0.002 + deep * v, s * r), [u, 0.7])
    });
}

/// A short sleeve, from the shoulder down; one cut from the sheet, and one from the print.
pub(in crate::zones::guests) fn short_sleeve() -> [Geometry; 2] {
    let grain = Grain::of(Detail::Fine);
    let end = Vec3::NEG_Y * 0.185;
    let fall = (Vec3::ZERO, end);
    let mut plain = Parts::new();
    tailor::sleeve(&mut plain, cloth::SLEEVE, fall, (0.074, 0.079), grain);
    cloth::LINING.cut(&mut plain, |dark| hole(dark, end, 0.078, 0.09));
    let mut print = Parts::new();
    print.sheet(14, 5, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let r = 0.074 + 0.007 * v;
        let at = end * v + Vec3::new(c * r, 0.0, -s * r);
        (at, [u * 0.45 / print::TILE, v * 0.185 / print::TILE])
    });
    print.add(
        &sphere_mesh(1.0, 7, 12),
        Mat4::from_scale(Vec3::splat(0.0735)),
    );
    // The print goes on on the inside.
    print.sheet(14, 1, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let r = 0.002 + 0.077 * (1.0 - v);
        let at = end + Vec3::new(c * r, 0.002 + 0.09 * v, s * r);
        (
            at,
            [u * 0.45 / print::TILE, (0.185 + 0.09 * v) / print::TILE],
        )
    });
    [done(plain), done(print)]
}

/// A band of terry cloth round a wrist: it tells where there would be a hand.
pub(in crate::zones::guests) fn wristband() -> Geometry {
    let at = Vec3::NEG_Y * (super::super::ARM.1 * 0.74);
    from(cloth::COLLAR, |band| {
        band.sheet(16, 6, |u, v| {
            let (s, c) = (TAU * (1.0 - u)).sin_cos();
            // Round over and back in.
            let k = v * PI;
            let r = 0.0335 + 0.0065 * k.sin();
            let y = -0.030 * k.cos().signum() * k.cos().abs().powf(0.45);
            (at + Vec3::new(s * r, y, -c * r), [u * 0.4, 0.05])
        });
    })
}

/// A white glove, for either hand; `1.0` for the right one.
pub(in crate::zones::guests) fn glove(side: f32) -> Geometry {
    let mut parts = Parts::new();
    tailor::hand(&mut parts, Vec3::NEG_Y * super::super::ARM.1, side);
    done(parts)
}
