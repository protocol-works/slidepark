//! What is still running or drying: ices that nobody finished, and the marks of wet feet between the
//! river, the bar and the ices.

use super::*;
use crate::zones::whale::FRONT_X;

/// Two ices on the counter that nobody came back for.
pub(super) fn melting(past: &mut Past<'_>) {
    let p = |x: f32, y: f32, z: f32| site::TABLE + Vec3::new(x, y, z);
    let (mut pink, mut pale, mut cone, mut cups) =
        (Batch::new(), Batch::new(), Batch::new(), Batch::new());
    // A puddle with lobes, thicker in the middle, its rim rounded off.
    let pool = |at: Vec3, r: f32, long: f32, seed: f32| {
        let flat = |u: f32, v: f32| {
            let a = u * TAU;
            let lobes = 1.0 + 0.16 * (a * 3.0 + seed).sin() + 0.09 * (a * 5.0 - seed * 2.0).sin();
            let d = Vec2::new(a.cos(), a.sin() * if a.sin() < 0.0 { long } else { 1.0 })
                * (v * r * lobes);
            let y = 0.0055 * (1.0 - v.powi(6)).max(0.0).sqrt();
            (at + Vec3::new(d.x, y, d.y), [u, v])
        };
        towards(sheet(32, 5, flat), Vec3::Y)
    };
    // The cornet that fell over: its ice has run to the edge and down the front.
    let fell = p(0.88, 0.0, -0.30);
    pink.add(
        &pool(fell + Vec3::new(-0.02, 0.0, -0.06), 0.075, 1.9, 0.4),
        Mat4::IDENTITY,
    );
    let lies = Quat::from_rotation_y(0.7) * Quat::from_rotation_z(FRAC_PI_2 + 0.20);
    let wafer = [
        (0.004, 0.0),
        (0.026, 0.100),
        (0.029, 0.102),
        (0.029, 0.116),
        (0.024, 0.116),
        (0.003, 0.010),
    ];
    cone.at(
        &kit::lathe(&wafer, 18),
        fell + Vec3::new(0.10, 0.010, 0.075),
        lies,
    );
    let mut lump = Parts::new();
    lump.egg(
        Vec3::new(0.034, 0.020, 0.030),
        fell + Vec3::new(-0.018, 0.010, -0.012),
        lies,
    );
    pink.parts(lump);
    for (dx, long) in [(-0.045_f32, 0.24_f32), (-0.012, 0.135), (0.020, 0.31)] {
        let edge = p(0.86 + dx, 0.0, -0.552);
        let run = [
            edge + Vec3::new(0.0, 0.001, 0.050),
            edge + Vec3::new(0.0, 0.001, 0.004),
            edge + Vec3::new(0.001, -0.008, -0.002),
            edge + Vec3::new(0.002, -0.034, -0.001),
            edge + Vec3::new(0.001, -0.042, 0.052),
            edge + Vec3::new(0.0, -0.052, 0.060),
            edge + Vec3::new(0.0, -0.036 - long * 0.4, 0.060),
            edge + Vec3::new(0.002, -0.036 - long, 0.060),
        ];
        pink.add(&kit::wire(&run, 0.0042, 7), Mat4::IDENTITY);
        let drop = [
            (0.0, -0.011),
            (0.0052, -0.007),
            (0.0064, 0.0),
            (0.0040, 0.012),
            (0.0, 0.020),
        ];
        let hangs = edge + Vec3::new(0.002, -0.036 - long, 0.060);
        pink.at(&kit::lathe(&drop, 12), hangs, Quat::IDENTITY);
    }
    // A tub with its spoon still in it, and a lolly off its stick.
    let tub = p(-0.93, 0.0, -0.36);
    let cup = [
        (0.0, 0.002),
        (0.030, 0.002),
        (0.041, 0.058),
        (0.044, 0.060),
        (0.041, 0.062),
        (0.037, 0.050),
        (0.0, 0.046),
    ];
    cups.at(&kit::lathe(&cup, 28), tub, Quat::IDENTITY);
    let cream = [(0.0, 0.056), (0.020, 0.055), (0.036, 0.049), (0.037, 0.046)];
    pale.at(&kit::lathe(&cream, 28), tub, Quat::IDENTITY);
    pale.add(
        &pool(tub + Vec3::new(0.06, 0.0, -0.03), 0.034, 1.2, 2.0),
        Mat4::IDENTITY,
    );
    let mut sticks = Parts::new();
    sticks.rod(
        tub + Vec3::Y * 0.045,
        tub + Vec3::new(0.05, 0.115, 0.03),
        0.0034,
        8,
    );
    let lolly = p(-0.52, 0.0, -0.46);
    sticks.rod(
        lolly + Vec3::Y * 0.005,
        lolly + Vec3::new(-0.088, 0.005, 0.020),
        0.0036,
        8,
    );
    cone.parts(sticks);
    pale.add(&pool(lolly, 0.050, 1.0, 4.1), Mat4::IDENTITY);
    past.thin(pink, 0xe78f97);
    past.thin(pale, 0xf3e0ae);
    past.matt(cone, 0xd0974e);
    past.thin(cups, 0xf3efe3);
}

/// A foot or a splash in `wet.webp`: left, top, right, bottom.
const fn foot(stage: usize) -> [f32; 4] {
    let left = stage as f32 * 0.25;
    [left, 0.0, left + 0.25, 0.5]
}
const SPLASH: [f32; 4] = [0.0, 0.5, 0.5, 1.0];
const DRIPS: [f32; 4] = [0.5, 0.5, 1.0, 1.0];

/// A flat piece of wet on the floor, `size` across and along, its top towards `yaw`.
fn mark(wet: &mut Batch, at: Vec3, yaw: f32, size: Vec2, part: [f32; 4], mirrored: bool) {
    let turn = Quat::from_rotation_y(yaw);
    let lie = |u: f32, v: f32| {
        let p = Vec3::new((u - 0.5) * size.x, 0.0, (v - 0.5) * size.y);
        let u = if mirrored { 1.0 - u } else { u };
        let uv = [
            part[0] + (part[2] - part[0]) * u,
            part[1] + (part[3] - part[1]) * v,
        ];
        (at + turn * p, uv)
    };
    wet.add(&towards(sheet(1, 1, lie), Vec3::Y), Mat4::IDENTITY);
}

/// Where people went when they got out.
pub(super) fn feet(wet: &mut Batch) {
    let mut rng = Rng::new(1408);
    let on = |x: f32, off: f32| bank(x, off).0;
    let trails: [(&[Vec3], f32, f32); 6] = [
        // Out of the river on the near side and over for an ice.
        (
            &[
                on(8.9, HALF + 0.5),
                Vec3::new(8.75, 0.0, 4.2),
                Vec3::new(8.0, 0.0, 5.9),
            ],
            1.0,
            0.0,
        ),
        // A small one after that, round by the stall.
        (
            &[
                on(9.35, HALF + 0.5),
                Vec3::new(8.3, 0.0, 4.3),
                Vec3::new(6.4, 0.0, 4.75),
                Vec3::new(5.6, 0.0, 5.2),
            ],
            0.68,
            1.2,
        ),
        // Out on the far side, along the river, over the bridge, to the bar.
        (
            &[
                on(8.8, -HALF - 0.5),
                on(6.5, -HALF - 0.95),
                on(2.5, -HALF - 1.05),
                on(-1.5, -HALF - 1.0),
                on(-4.1, -HALF - 0.9),
            ],
            1.0,
            0.6,
        ),
        // Out there as well, and past the pipes to the slide for another go.
        (
            &[
                on(4.7, -HALF - 0.5),
                Vec3::new(3.9, 0.0, -7.2),
                Vec3::new(1.9, 0.0, -8.6),
                Vec3::new(-1.6, 0.0, -9.5),
                Vec3::new(-4.6, 0.0, -10.2),
            ],
            0.86,
            0.0,
        ),
        // From the tube one comes by into the hall.
        (
            &[
                Vec3::new(FRONT_X + 0.1, 0.0, WALL_Z - 1.25),
                Vec3::new(FRONT_X + 0.9, 0.0, WALL_Z - 3.0),
                Vec3::new(-1.9, 0.0, 6.7),
                Vec3::new(-0.9, 0.0, 5.5),
            ],
            0.96,
            0.0,
        ),
        (
            &[
                Vec3::new(FRONT_X - 0.35, 0.0, WALL_Z - 1.3),
                Vec3::new(FRONT_X - 0.5, 0.0, WALL_Z - 3.4),
                Vec3::new(-5.2, 0.0, 4.4),
                Vec3::new(-5.9, 0.0, 2.3),
            ],
            0.72,
            0.8,
        ),
    ];
    for (path, size, gone) in trails {
        let long: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum();
        let pace = 0.60 * size.powf(0.7);
        for k in 0..(long / pace) as usize {
            let s = (k as f32 + 0.4) * pace;
            let (mut p, mut way, mut rest) = (path[0], Vec3::X, s);
            for w in path.windows(2) {
                let part = w[0].distance(w[1]);
                way = (w[1] - w[0]) / part;
                p = w[0] + way * rest.min(part);
                if rest <= part {
                    break;
                }
                rest -= part;
            }
            let side = if k % 2 == 0 { 1.0_f32 } else { -1.0 };
            let aside = Vec3::new(-way.z, 0.0, way.x) * (side * 0.085 * size + rng.jitter(0.02));
            let yaw = (-way.x).atan2(-way.z) - side * 0.12 + rng.jitter(0.07);
            let dry = s * 0.17 + gone + rng.jitter(0.35);
            let stage = dry.clamp(0.0, 2.0).round() as usize;
            let at = (p + aside).with_y(0.0065);
            mark(
                wet,
                at,
                yaw,
                Vec2::new(0.158, 0.316) * size,
                foot(stage),
                side < 0.0,
            );
            // It drips off them, less and less.
            if rng.unit() > 0.30 + dry * 0.30 {
                let off = Vec3::new(rng.jitter(0.22), 0.0, rng.jitter(0.22));
                let wide = rng.range(0.22, 0.46);
                mark(
                    wet,
                    (p + off).with_y(0.0055),
                    rng.range(0.0, TAU),
                    Vec2::splat(wide),
                    DRIPS,
                    false,
                );
            }
        }
    }
    // Where they climbed out, stood and waited, or jumped in.
    for (p, wide) in [
        (on(8.9, HALF + 0.75), 1.35),
        (on(9.5, HALF + 0.55), 0.85),
        (on(8.8, -HALF - 0.75), 1.25),
        (Vec3::new(7.75, 0.0, 6.02), 0.95),
        (on(-4.0, -HALF - 0.75), 0.9),
        (on(2.0, HALF + 0.55), 0.8),
        (on(5.2, -HALF - 0.6), 0.95),
        (on(11.9, HALF + 0.6), 1.0),
        (Vec3::new(FRONT_X + 0.05, 0.0, WALL_Z - 1.15), 1.5),
        (Vec3::new(FRONT_X + 0.7, 0.0, WALL_Z - 2.0), 0.8),
    ] {
        let yaw = p.x * 2.3 + p.z;
        mark(
            wet,
            p.with_y(0.0050),
            yaw,
            Vec2::new(wide, wide * 0.8),
            SPLASH,
            p.x > 5.0,
        );
    }
}
