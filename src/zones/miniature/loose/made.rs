//! How the loose things are modelled.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::{BALL_R, Made, WHEEL_R};
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;

/// One slice of a ball, seen from outside.
fn gore(radius: f32, from: f32, to: f32) -> MeshData {
    const UP: u16 = 20;
    const ROUND: u16 = 7;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=UP {
        let polar = f32::from(j) / f32::from(UP) * PI;
        for i in 0..=ROUND {
            let k = f32::from(i) / f32::from(ROUND);
            let a = from + (to - from) * k;
            let n = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            let seam = ((k - 0.5).abs() * 2.0).powi(8);
            let r = radius * (1.0 - 0.012 * seam * polar.sin());
            (mesh.vertices).push(Vertex::new(
                (n * r).to_array(),
                n.to_array(),
                [a * r, polar * r],
            ));
        }
    }
    let across = ROUND + 1;
    for j in 0..UP {
        for i in 0..ROUND {
            let a = j * across + i;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// A beach ball in white and two colours.
pub(super) fn ball(stuff: &Stuff, colours: [u32; 2]) -> Made {
    let mut panels = [Parts::new(), Parts::new(), Parts::new()];
    for k in 0..6 {
        let (a, b) = (k as f32 / 6.0 * TAU, (k + 1) as f32 / 6.0 * TAU);
        let which = [0, 1, 0, 2, 0, 1][k];
        panels[which].add(&gore(BALL_R, a, b), Mat4::IDENTITY);
        if which != 0 {
            panels[0].add(&gore(BALL_R * 0.97, a, b), Mat4::IDENTITY);
        }
    }
    for pole in [1.0, -1.0] {
        let cap = [(0.0, 0.0), (0.022, 0.0), (0.019, 0.0018), (0.0, 0.0026)];
        let up = Quat::from_rotation_arc(Vec3::Y, Vec3::Y * pole);
        panels[0].turned(&cap, 24, Vec3::Y * (pole * (BALL_R - 0.0012)), up);
    }
    let [white, one, two] = panels;
    vec![
        (white, stuff.plastic(0xe9e4d6)),
        (one, stuff.plastic(colours[0])),
        (two, stuff.plastic(colours[1])),
    ]
}

/// How many spokes the wheel has, and the reel.
pub const SPOKES: usize = 6;

/// A cartwheel on edge, its axle along `Z`.
pub(super) fn wheel(stuff: &Stuff) -> Made {
    let (r, deep) = (WHEEL_R, 0.034);
    let mut wood = Parts::new();
    let lie = Quat::from_rotation_x(FRAC_PI_2);
    let rim = [
        (r - 0.045, -deep * 0.5),
        (r - 0.006, -deep * 0.5),
        (r - 0.006, deep * 0.5),
        (r - 0.045, deep * 0.5),
        (r - 0.045, -deep * 0.5),
    ];
    wood.turned(&rim, 48, Vec3::ZERO, lie);
    let hub = [
        (0.001, -0.052),
        (0.026, -0.052),
        (0.036, -0.030),
        (0.045, 0.0),
        (0.036, 0.030),
        (0.026, 0.052),
        (0.001, 0.052),
    ];
    wood.turned(&hub, 24, Vec3::ZERO, lie);
    for k in 0..SPOKES {
        // Flat staves, as wide as those of the reel.
        let turn = Quat::from_rotation_z(k as f32 / SPOKES as f32 * TAU);
        wood.block(
            Vec3::new(0.034, r - 0.06, 0.020),
            0.005,
            turn * (Vec3::Y * (r * 0.53)),
            turn,
        );
    }
    let mut iron = Parts::new();
    let tyre = [
        (r - 0.007, -deep * 0.5 - 0.001),
        (r, -deep * 0.5 - 0.001),
        (r, deep * 0.5 + 0.001),
        (r - 0.007, deep * 0.5 + 0.001),
    ];
    iron.turned(&tyre, 48, Vec3::ZERO, lie);
    for z in [-0.034, 0.034] {
        iron.ring(Vec3::Z * z, Vec3::Z, 0.035, 0.004);
    }
    vec![
        (wood, stuff.timber(0x9a7448)),
        (iron, stuff.metal(0x4c4a47, 0.5)),
    ]
}

/// A reel of film as big as the wheel, with the same spokes.
pub(super) fn reel(stuff: &Stuff, r: f32) -> Made {
    let lie = Quat::from_rotation_x(FRAC_PI_2);
    let s = r / WHEEL_R;
    let mut tin = Parts::new();
    for z in [-0.019 * s, 0.019 * s] {
        tin.ring(Vec3::Z * z, Vec3::Z, r - 0.004 * s, 0.004 * s);
        let band = [
            (r - 0.045 * s, z - 0.0012 * s),
            (r - 0.004 * s, z - 0.0012 * s),
            (r - 0.004 * s, z + 0.0012 * s),
            (r - 0.045 * s, z + 0.0012 * s),
            (r - 0.045 * s, z - 0.0012 * s),
        ];
        tin.turned(&band, 48, Vec3::ZERO, lie);
        for k in 0..SPOKES {
            let turn = Quat::from_rotation_z(k as f32 / SPOKES as f32 * TAU);
            tin.block(
                Vec3::new(0.034, r / s - 0.06, 0.0026) * s,
                0.0008 * s,
                turn * (Vec3::Y * (r * 0.53)) + Vec3::Z * z,
                turn,
            );
        }
    }
    let hub = [
        (0.010 * s, -0.024 * s),
        (0.045 * s, -0.024 * s),
        (0.045 * s, 0.024 * s),
        (0.010 * s, 0.024 * s),
        (0.010 * s, -0.024 * s),
    ];
    tin.turned(&hub, 28, Vec3::ZERO, lie);
    let mut film = Parts::new();
    let wound = [
        (0.045 * s, -0.016 * s),
        // Little film is left: between the spokes one looks through.
        (r * 0.42, -0.016 * s),
        (r * 0.42, 0.016 * s),
        (0.045 * s, 0.016 * s),
    ];
    film.turned(&wound, 48, Vec3::ZERO, lie);
    vec![
        (tin, stuff.paint(0xd8cfb4)),
        (film, plain(0x1c1512, 0.25, 0.0).with_clearcoat(0.6, 0.15)),
    ]
}

/// The tiny reel and the tiny wheel, for the cinema, `r` across from the middle.
pub fn tiny(stuff: &Stuff, r: f32) -> [Made; 2] {
    // They are made at full size: their edges are too fine to be made small.
    [reel(stuff, WHEEL_R), wheel(stuff)].map(|mut made| {
        for (parts, _) in &mut made {
            let own = std::mem::take(parts).mesh();
            parts.add(&own, Mat4::from_scale(Vec3::splat(r / WHEEL_R)));
        }
        made
    })
}

/// A tin of paint with its handle up and a drop on its rim.
pub(super) fn can(stuff: &Stuff) -> Made {
    let (r, h) = (0.082, 0.1);
    let mut tin = Parts::new();
    tin.turned(
        &[
            (0.001, -h),
            (r, -h),
            (r + 0.002, -h + 0.004),
            (r, -h + 0.008),
            (r, h - 0.012),
            (r + 0.003, h - 0.008),
            (r + 0.003, h),
            (r - 0.012, h),
            (r - 0.012, h - 0.008),
            (r - 0.006, h - 0.02),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let handle: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.088 * a.cos(), h - 0.024 + 0.095 * a.sin(), 0.0)
        })
        .collect();
    tin.bent(&handle, 0.003, 8);
    let mut paint = Parts::new();
    paint.turned(
        &[(r - 0.007, h - 0.013), (0.001, h - 0.013)],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // It has run over the rim, in every colour there is.
    let mut runs = [Parts::new(), Parts::new(), Parts::new()];
    for k in 0..15 {
        let a = 0.35 + k as f32 / 15.0 * TAU;
        let long = 0.02 + 0.075 * ((k * 7 % 5) as f32 / 5.0);
        let out = Vec3::new(a.cos(), 0.0, a.sin()) * (r + 0.0035);
        let run = &mut runs[k % 3];
        run.egg(
            Vec3::new(0.011, 0.005, 0.011),
            out * 0.95 + Vec3::Y * h,
            Quat::IDENTITY,
        );
        run.cone(
            out + Vec3::Y * h,
            out + Vec3::Y * (h - long),
            0.0065,
            0.0045,
            8,
        );
        run.egg(
            Vec3::new(0.006, 0.009, 0.006),
            out + Vec3::Y * (h - long),
            Quat::IDENTITY,
        );
    }
    let [red, blue, green] = runs;
    let gloss = |hex: u32| plain(hex, 0.18, 0.0).with_clearcoat(0.9, 0.08);
    vec![
        (tin, stuff.metal(0xb9bab4, 0.34).with_double_sided(true)),
        (paint, gloss(0xf0a51c)),
        (red, gloss(0xd23a22)),
        (blue, gloss(0x1f86a8)),
        (green, gloss(0xf2b52a)),
    ]
}

/// The same can once it has run out: one looks down into bare tin, with a little of every colour
/// left at the bottom.
pub(super) fn emptied(stuff: &Stuff) -> Made {
    let mut made = can(stuff);
    let (r, h) = (0.0745, 0.1);
    let mut inside = Parts::new();
    inside.turned(
        &[(r, h - 0.013), (r, -h + 0.006), (0.001, -h + 0.006)],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut dregs = Parts::new();
    dregs.turned(
        &[
            (0.052, -h + 0.0065),
            (0.046, -h + 0.009),
            (0.001, -h + 0.009),
        ],
        20,
        Vec3::new(0.012, 0.0, 0.006),
        Quat::IDENTITY,
    );
    made[1] = (inside, stuff.metal(0x6d6e69, 0.55).with_double_sided(true));
    made.push((dregs, plain(0xf0a51c, 0.3, 0.0)));
    made
}

/// An enamel jug.
pub(super) fn jug(stuff: &Stuff) -> Made {
    let mut body = Parts::new();
    body.turned(
        &[
            (0.001, -0.12),
            (0.058, -0.12),
            (0.066, -0.112),
            (0.078, -0.06),
            (0.076, -0.01),
            (0.056, 0.05),
            (0.048, 0.085),
            (0.056, 0.115),
            (0.059, 0.12),
            (0.053, 0.116),
            (0.044, 0.085),
            (0.05, 0.05),
            (0.07, -0.01),
            (0.06, -0.11),
            (0.001, -0.112),
        ],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    body.sheet(6, 6, |u, v| {
        // The lip that it pours over.
        let a = (u - 0.5) * 1.3;
        let r = 0.052 + v * 0.036 * (1.0 - (2.0 * u - 1.0).powi(2));
        let y = 0.092 + v * 0.032;
        (Vec3::new(r * a.sin(), y, r * a.cos()), [u * 0.05, v * 0.03])
    });
    let mut dark = Parts::new();
    dark.ring(Vec3::Y * 0.119, Vec3::Y, 0.0575, 0.0032);
    dark.bent(
        &[
            Vec3::new(0.0, 0.10, -0.052),
            Vec3::new(0.0, 0.115, -0.095),
            Vec3::new(0.0, 0.05, -0.125),
            Vec3::new(0.0, -0.03, -0.112),
            Vec3::new(0.0, -0.055, -0.076),
        ],
        0.0075,
        10,
    );
    vec![
        (
            body,
            plain(0xe6e2d6, 0.24, 0.0)
                .with_clearcoat(0.7, 0.12)
                .with_double_sided(true),
        ),
        (dark, stuff.paint(0x27437a)),
    ]
}

/// A globe with the observatory in it. The flakes in it are the room's to draw.
pub(super) fn globe(stuff: &Stuff) -> Made {
    let foot = -0.085;
    let mut base = Parts::new();
    base.turned(
        &[
            (0.001, foot),
            (0.062, foot),
            (0.064, foot + 0.006),
            (0.055, foot + 0.018),
            (0.057, foot + 0.026),
            (0.046, foot + 0.034),
            (0.001, foot + 0.036),
        ],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut hill = Parts::new();
    hill.egg(
        Vec3::new(0.044, 0.017, 0.044),
        Vec3::Y * -0.042,
        Quat::IDENTITY,
    );
    hill.turned(
        &[
            (0.018, -0.028),
            (0.018, -0.006),
            (0.0195, -0.005),
            (0.0195, -0.003),
        ],
        24,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut dome = Parts::new();
    dome.egg(
        Vec3::new(0.0175, 0.0185, 0.0175),
        Vec3::Y * -0.003,
        Quat::IDENTITY,
    );
    let mut glass = Parts::new();
    glass.egg(Vec3::splat(0.062), Vec3::Y * 0.004, Quat::IDENTITY);
    vec![
        (base, stuff.timber(0x5b3420)),
        (hill, stuff.matt(0xe4e2dc)),
        (dome, stuff.paint(0x3f8f7c)),
        (
            glass,
            plain(0xffffff, 0.04, 0.0)
                .transparent(0.13)
                .with_clearcoat(1.0, 0.03),
        ),
    ]
}

/// A rubber duck.
pub(super) fn duck(stuff: &Stuff) -> Made {
    let tilt = Quat::from_rotation_x;
    let mut body = Parts::new();
    body.egg(
        Vec3::new(0.036, 0.029, 0.05),
        Vec3::new(0.0, -0.014, 0.0),
        Quat::IDENTITY,
    )
    .egg(
        Vec3::splat(0.025),
        Vec3::new(0.0, 0.034, 0.024),
        Quat::IDENTITY,
    )
    .egg(
        Vec3::new(0.024, 0.02, 0.026),
        Vec3::new(0.0, 0.004, -0.04),
        tilt(-0.7),
    )
    .egg(
        Vec3::splat(0.0172),
        Vec3::new(0.0, 0.012, 0.02),
        Quat::IDENTITY,
    );
    for side in [-1.0, 1.0] {
        body.egg(
            Vec3::new(0.008, 0.016, 0.03),
            Vec3::new(side * 0.032, -0.004, -0.008),
            Quat::from_rotation_y(side * 0.2) * tilt(0.25),
        );
    }
    let mut beak = Parts::new();
    beak.egg(
        Vec3::new(0.012, 0.0042, 0.014),
        Vec3::new(0.0, 0.031, 0.05),
        tilt(0.12),
    )
    .egg(
        Vec3::new(0.0105, 0.0034, 0.011),
        Vec3::new(0.0, 0.026, 0.048),
        tilt(0.3),
    );
    let mut eyes = Parts::new();
    for side in [-1.0, 1.0] {
        let at = Vec3::new(side * 0.0125, 0.042, 0.0445);
        eyes.egg(
            Vec3::new(0.0042, 0.0055, 0.003),
            at,
            Quat::from_rotation_y(side * 0.45),
        );
    }
    vec![
        (body, stuff.plastic(0xe6b21c)),
        (beak, stuff.plastic(0xd4602a)),
        (eyes, plain(0x14110f, 0.15, 0.0)),
    ]
}

/// A galvanised bucket.
pub(super) fn bucket(stuff: &Stuff) -> Made {
    let h = 0.13;
    let mut pail = Parts::new();
    pail.turned(
        &[
            (0.001, -h + 0.012),
            (0.098, -h + 0.012),
            (0.1, -h),
            (0.104, -h),
            (0.117, -0.03),
            (0.1195, -0.023),
            (0.117, -0.016),
            (0.139, h - 0.006),
            (0.144, h - 0.002),
            (0.138, h + 0.002),
            (0.1, -h + 0.016),
            (0.001, -h + 0.016),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let swing: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.146 * a.cos(), h - 0.02 - 0.03 * a.sin(), 0.15 * a.sin())
        })
        .collect();
    pail.bent(&swing, 0.0035, 8);
    vec![(pail, stuff.metal(0xa3a7a6, 0.5).with_double_sided(true))]
}
