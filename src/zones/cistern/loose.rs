//! What a boatman leaves about, in paint, canvas, cork and rope: net floats on their cord, a wooden
//! decoy, an enamel mug, a coil of wet rope and the belt off one of the boats. All of it is painted
//! from one picture, `loose.webp`, which `assets/cistern/tools/paint_loose.py` draws.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::geo;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::zone::{BuildCtx, BuildResult};

/// The picture's paint, dry and under enamel.
#[derive(Clone, Copy)]
pub(super) struct Paint {
    dull: StandardMaterial,
    gloss: StandardMaterial,
}

/// Loads it.
pub(super) fn paint(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Paint> {
    let map = ctx.texture(scene, "loose.webp", TexKind::Color)?;
    let dull = StandardMaterial::new([1.0; 3], 0.0, 0.82)
        .with_albedo_map(map)
        .with_rim(0.0);
    Ok(Paint {
        dull,
        gloss: dull.with_roughness(0.34).with_clearcoat(0.5, 0.18),
    })
}

/// Parts of the picture: left, top, width and height in its pixels.
const BELT: [f32; 4] = [0.0, 0.0, 1024.0, 256.0];
const DECOY: [f32; 4] = [0.0, 256.0, 576.0, 320.0];
const CORK: [f32; 4] = [576.0, 256.0, 320.0, 320.0];
const ROPE: [f32; 4] = [896.0, 256.0, 128.0, 320.0];
const ENAMEL: [f32; 4] = [0.0, 576.0, 512.0, 320.0];
const RIM: [f32; 4] = [512.0, 576.0, 128.0, 320.0];

/// The place in the picture at `(u, v)` of a part of it.
fn at(part: [f32; 4], u: f32, v: f32) -> [f32; 2] {
    let inner = |from: f32, size: f32, t: f32| from + 1.5 + (size - 3.0) * t.clamp(0.0, 1.0);
    [
        inner(part[0], part[2], u) / 1024.0,
        inner(part[1], part[3], v) / 896.0,
    ]
}

/// Rope `radius` thick along `path`, `0.0..=1.0`, in `laid` lengths of the picture's, with five
/// corners round it.
fn cord(mesh: &mut MeshData, radius: f32, laid: u16, path: impl Fn(f32) -> Vec3) {
    for k in 0..laid {
        geo::patch(mesh, (5, 5), |a, b| {
            let t = (f32::from(k) + a) / f32::from(laid);
            let way = (path(t + 0.002) - path(t - 0.002)).normalize_or(Vec3::X);
            let side = way.cross(Vec3::new(0.12, 1.0, 0.07)).normalize_or(Vec3::Z);
            let up = side.cross(way);
            let r = b * TAU;
            let n = side * r.cos() + up * r.sin();
            (path(t) + n * radius, n, at(ROPE, b, a))
        });
    }
}

/// Something turned on a lathe about `axis` through `middle`: `outline` gives the radius and the
/// height at `0.0..=1.0`, its outside on the right as one goes along it.
fn turned(
    mesh: &mut MeshData,
    (middle, axis): (Vec3, Vec3),
    (round, along): (u16, u16),
    part: [f32; 4],
    outline: impl Fn(f32) -> (f32, f32),
) {
    let turn = Quat::from_rotation_arc(Vec3::Y, axis);
    geo::patch(mesh, (round, along), |a, b| {
        let d = Vec3::new((a * TAU).cos(), 0.0, (a * TAU).sin());
        let on = |b: f32| {
            let (r, y) = outline(b.clamp(0.0, 1.0));
            d * r + Vec3::Y * y
        };
        let way = on(b + 0.01) - on(b - 0.01);
        let n = way.cross(Vec3::new(-d.z, 0.0, d.x)).normalize_or(Vec3::Y);
        (middle + turn * on(b), turn * n, at(part, a, b))
    });
}

/// The point at `t` of a line through `points`, evenly spaced, with its corners rounded off.
fn along(points: &[f32], t: f32) -> f32 {
    let last = points.len() - 1;
    let f = t.clamp(0.0, 1.0) * last as f32;
    let i = (f as usize).min(last - 1);
    let k = f - i as f32;
    let p = |j: usize| points[j.min(last)];
    let (a, b, c, d) = (p(i.saturating_sub(1)), p(i), p(i + 1), p(i + 2));
    let (m, n) = ((c - a) * 0.5, (d - b) * 0.5);
    let (k2, k3) = (k * k, k * k * k);
    b * (2.0 * k3 - 3.0 * k2 + 1.0)
        + m * (k3 - 2.0 * k2 + k)
        + c * (3.0 * k2 - 2.0 * k3)
        + n * (k3 - k2)
}

fn made(
    scene: &mut Scene,
    mesh: &MeshData,
    (look, part): (StandardMaterial, &str),
    item: Item,
) -> Item {
    let mut one = Parts::new();
    one.add(mesh, Mat4::IDENTITY);
    Item {
        parts: vec![one.spawn(scene, look, part, item.home)],
        ..item
    }
}

/// Six corks of a net, threaded on a cord that has gone stiff in the bend it lay in.
pub(super) fn floats(scene: &mut Scene, paint: &Paint, home: Pose3) -> Item {
    const BEND: f32 = 0.30;
    let on = |t: f32| {
        let a = (t - 0.5) * 2.0;
        Vec3::new(
            (a * 0.95).sin() * BEND,
            0.010 * (a * 9.0).sin(),
            (a * 0.95).cos() * BEND - BEND * 0.80 + 0.010 * (a * 6.0).cos(),
        )
    };
    let mut mesh = geo::empty();
    cord(&mut mesh, 0.0065, 7, on);
    for k in 0..6 {
        let t = 0.10 + 0.16 * k as f32;
        let way = (on(t + 0.01) - on(t - 0.01)).normalize();
        let (r, half) = (
            geo::between(k + 8600, 0.047, 0.055),
            geo::between(k + 8610, 0.018, 0.023),
        );
        let lean = (way + Vec3::new(0.0, geo::between(k + 8620, -0.12, 0.12), 0.0)).normalize();
        turned(&mut mesh, (on(t), lean), (16, 8), CORK, |b| {
            // A lens with its edge worn round, and the hole the cord goes through.
            let a = b * PI;
            let wide = a.sin().max(0.0).powf(0.55);
            (
                0.009 + (r - 0.009) * wide,
                -a.cos() * half * (1.0 + 0.1 * wide),
            )
        });
    }
    // A stopper knot at either end.
    for t in [0.02, 0.98] {
        turned(&mut mesh, (on(t), Vec3::X), (8, 5), ROPE, |b| {
            ((b * PI).sin() * 0.014, -(b * PI).cos() * 0.016)
        });
    }
    made(
        scene,
        &mesh,
        (paint.dull, "net-floats"),
        Item {
            name: "net floats",
            parts: Vec::new(),
            half: Vec3::new(0.26, 0.052, 0.11),
            home,
            mass: 0.5,
            hold: Quat::from_rotation_x(0.35),
            nature: Nature::RISES.with_density(0.28).with_bounce(0.3),
        },
    )
}

/// A drake whittled out of a block to call others down, its paint mostly on it.
pub(super) fn decoy(scene: &mut Scene, paint: &Paint, home: Pose3) -> Item {
    const LONG: f32 = 0.36;
    const HIGH: f32 = 0.20;
    // From the picture's place to the block's.
    let spot = |u: f32, v: f32, z: f32| Vec3::new((u - 0.5) * LONG, (0.5 - v) * HIGH, z);
    let seen = |p: Vec3| at(DECOY, p.x / LONG + 0.5, 0.5 - p.y / HIGH);
    let mut mesh = geo::empty();
    let top = [0.70, 0.53, 0.47, 0.45, 0.43, 0.425, 0.43, 0.44, 0.45];
    let foot = [0.72, 0.92, 0.985, 1.0, 1.0, 0.985, 0.86, 0.64, 0.49];
    let wide = [
        0.002, 0.044, 0.063, 0.073, 0.077, 0.071, 0.050, 0.027, 0.006,
    ];
    let body = |a: f32, r: f32| {
        let (t, f, w) = (along(&top, a), along(&foot, a), along(&wide, a));
        // Flat underneath and full at the sides.
        let (c, s) = (r.cos(), r.sin());
        let full = |x: f32, e: f32| x.signum() * x.abs().powf(e);
        let v = (t + f) * 0.5 - full(s, if s < 0.0 { 0.62 } else { 0.9 }) * (f - t) * 0.5;
        spot(0.085 + 0.91 * a, v, full(c, 0.82) * w.max(0.0))
    };
    let sheet = |mesh: &mut MeshData, n: (u16, u16), f: &dyn Fn(f32, f32) -> Vec3| {
        geo::patch(mesh, n, |a, b| {
            let e = 0.004;
            let p = f(a, b);
            let (da, db) = (
                f((a + e).min(1.0), b) - f((a - e).max(0.0), b),
                f(a, b + e) - f(a, b - e),
            );
            (p, da.cross(db).normalize_or(Vec3::Y), seen(p))
        });
    };
    sheet(&mut mesh, (18, 16), &|a, b| body(a, -b * TAU));
    // The neck and the head in one, and the bill.
    let (u, v) = (
        [0.275, 0.250, 0.225, 0.205, 0.200],
        [0.62, 0.46, 0.33, 0.20, 0.06],
    );
    let thick = [0.052, 0.036, 0.034, 0.041, 0.002];
    sheet(&mut mesh, (10, 12), &|a, b| {
        let r = along(&thick, a).max(0.0);
        let turn = b * TAU;
        spot(along(&u, a), along(&v, a), turn.sin() * r * 0.74) + Vec3::X * (turn.cos() * r)
    });
    sheet(&mut mesh, (6, 10), &|a, b| {
        let turn = b * TAU;
        let r = [0.018, 0.016, 0.014, 0.015, 0.002];
        let (w, h) = (along(&r, a), along(&r, a) * (0.62 - 0.35 * a));
        spot(0.125 - 0.115 * a, 0.235 + 0.035 * a, -turn.sin() * w) + Vec3::Y * (turn.cos() * h)
    });
    made(
        scene,
        &mesh,
        (paint.dull, "decoy"),
        Item {
            name: "decoy",
            parts: Vec::new(),
            // As wide as it is long, so that it floats the way it was carved.
            half: Vec3::new(LONG * 0.5, HIGH * 0.5, LONG * 0.5),
            home,
            mass: 0.9,
            hold: Quat::from_rotation_y(0.5),
            nature: Nature::RISES
                .with_density(0.30)
                .with_bounce(0.18)
                .with_keel(),
        },
    )
}

/// An enamel mug. It ships water as soon as it is in it, and goes up.
pub(super) fn mug(scene: &mut Scene, paint: &Paint, home: Pose3) -> Item {
    const TALL: f32 = 0.053;
    const R: f32 = 0.052;
    let mut mesh = geo::empty();
    // Out from the middle of its foot, up the side, over the lip and down again inside.
    let (r, y) = (
        [
            0.001,
            R * 0.86,
            R * 0.96,
            R * 0.985,
            R,
            R,
            R * 0.94,
            R * 0.93,
            R * 0.84,
            0.001,
        ],
        [-1.0, -1.0, -0.94, -0.3, 0.4, 0.985, 0.97, 0.0, -0.93, -0.94],
    );
    turned(&mut mesh, (Vec3::ZERO, Vec3::Y), (24, 22), ENAMEL, |b| {
        (along(&r, b).max(0.0005), along(&y, b) * TALL)
    });
    turned(&mut mesh, (Vec3::Y * TALL, Vec3::Y), (24, 6), RIM, |b| {
        let a = b * TAU;
        (R + 0.0005 + a.cos() * 0.0028, a.sin() * 0.0026)
    });
    geo::patch(&mut mesh, (12, 8), |a, b| {
        let (t, r) = (a * PI, b * TAU);
        let on = Vec3::new(
            R - 0.004 + 0.034 * t.sin().max(0.0).powf(0.7),
            0.004 + 0.024 * t.cos(),
            0.0,
        );
        let out = Vec3::new(t.sin(), t.cos(), 0.0);
        let n = (out * (r.cos() * 2.0) + Vec3::Z * r.sin()).normalize();
        (
            on + out * (r.cos() * 0.0022) + Vec3::Z * (r.sin() * 0.0065),
            n,
            at(RIM, b, a),
        )
    });
    made(
        scene,
        &mesh,
        (paint.gloss.with_double_sided(true), "mug"),
        Item {
            name: "tin mug",
            parts: Vec::new(),
            half: Vec3::new(R, TALL, R),
            home,
            mass: 0.35,
            hold: Quat::from_rotation_y(-0.6),
            nature: Nature::RISES
                .with_gravity(-1.0)
                .with_density(1.14)
                .with_bounce(0.25),
        },
    )
}

/// A coil of rope that has drunk all it can hold, made up with its own end.
pub(super) fn rope(scene: &mut Scene, paint: &Paint, home: Pose3) -> Item {
    let mut mesh = geo::empty();
    let (thick, bend) = (0.0115, 0.132);
    let coil = |t: f32| {
        let turns = t * 6.0;
        let a = turns * TAU;
        // Three on three, none of them quite where it should be.
        let layer = if turns < 3.0 { -1.0 } else { 1.0 };
        let lane = (turns % 3.0) - 1.4 + 0.25 * (a * 0.37).sin();
        let r = bend + lane * thick * 1.75;
        Vec3::new(
            a.cos() * r,
            layer * thick * 0.95 + 0.005 * (a * 1.3 + layer).sin(),
            a.sin() * r * 0.94,
        )
    };
    cord(&mut mesh, thick, 30, coil);
    let heart = Vec3::new(bend, 0.0, 0.0);
    cord(&mut mesh, thick * 0.92, 5, |t| {
        let a = t * TAU * 2.7;
        heart
            + Vec3::new(
                a.cos() * 0.042,
                a.sin() * 0.034,
                (t - 0.5) * 0.062 + 0.004 * (a * 0.5).sin(),
            )
    });
    // The end that is left over.
    cord(&mut mesh, thick * 0.92, 2, |t| {
        heart
            + Vec3::new(
                0.036 + 0.020 * (t * 3.0).sin(),
                0.016 - 0.010 * t,
                0.030 + 0.125 * t,
            )
    });
    turned(
        &mut mesh,
        (heart + Vec3::new(0.039, 0.006, 0.158), Vec3::Z),
        (8, 4),
        ROPE,
        |b| ((b * FRAC_PI_2).cos() * 0.0125, b * 0.008),
    );
    made(
        scene,
        &mesh,
        (paint.dull, "rope-coil"),
        Item {
            name: "coil of rope",
            parts: Vec::new(),
            half: Vec3::new(0.175, 0.036, 0.165),
            home,
            mass: 3.0,
            hold: Quat::from_rotation_x(0.7),
            nature: Nature::RISES
                .with_gravity(-1.15)
                .with_density(1.5)
                .with_bounce(0.03),
        },
    )
}

/// A belt of cork under painted canvas, off the second boat, with its name on it.
pub(super) fn belt(scene: &mut Scene, paint: &Paint, home: Pose3) -> Item {
    const BEND: f32 = 0.272;
    const HALF: Vec2 = Vec2::new(0.070, 0.047);
    let square = |x: f32| x.signum() * x.abs().powf(0.62);
    // The side it is read from is the one away from what it lies against.
    let on = |a: f32, r: f32, grow: f32| {
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        d * (BEND + square(r.cos()) * (HALF.x + grow))
            + Vec3::Y * (square(r.sin()) * (HALF.y + grow))
    };
    let mut mesh = geo::empty();
    geo::patch(&mut mesh, (44, 16), |a, b| {
        // Once round the section from the middle of its back.
        let (a, r) = (a * TAU, b * TAU - FRAC_PI_2);
        let e = 0.02;
        let way = on(a, r + e, 0.0) - on(a, r - e, 0.0);
        let round = Vec3::new(-a.sin(), 0.0, a.cos());
        let mut n = round.cross(way).normalize_or(Vec3::Y);
        let from = on(a, r, 0.0) - Vec3::new(a.cos(), 0.0, a.sin()) * BEND;
        if n.dot(from) < 0.0 {
            n = -n;
        }
        (on(a, r, 0.0), n, at(BELT, a / TAU, 1.0 - b))
    });
    for k in 0..4 {
        let a = (k as f32 + 0.5) * FRAC_PI_2;
        // Lashed on in four places, and slack between them.
        cord(&mut mesh, 0.0055, 3, |t| {
            let r = t * TAU;
            on(a + 0.02 * (t - 0.5), r, 0.005)
        });
        cord(&mut mesh, 0.0060, 4, |t| {
            let on = a + FRAC_PI_2 * t;
            let r = BEND + HALF.x + 0.006 + 0.030 * (t * PI).sin();
            Vec3::new(on.cos() * r, -0.022 * (t * PI).sin(), on.sin() * r)
        });
    }
    made(
        scene,
        &mesh,
        (paint.dull, "lifebelt"),
        Item {
            name: "lifebuoy",
            parts: Vec::new(),
            half: Vec3::new(BEND + HALF.x, HALF.y, BEND + HALF.x),
            home,
            mass: 2.4,
            hold: Quat::from_rotation_x(0.9),
            nature: Nature::RISES.with_density(0.3).with_bounce(0.2),
        },
    )
}
