//! What a lesson leaves by a pool: rings and a stick to dive for, a buoy to hold between the knees,
//! one flipper, and the attendant's torpedo buoy. Each is modelled once, in two parts of different
//! colours; today's is the same with the skin it has now (see [`super::aged::dress`]).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{Stuff, tiny};

/// What something is made of: the most of it, and what is of another colour.
pub(super) type Two = [Parts; 2];

/// A flat thing between the heights `y`, with the outline `rim` (how far it is from the middle at
/// each angle) and its edges rounded by `edge`.
fn slab(rim: impl Fn(f32) -> f32, y: (f32, f32), edge: f32, around: u32) -> Parts {
    let mut parts = Parts::new();
    parts.sheet(around, 10, |u, v| {
        let a = u * TAU;
        // From the middle of the top over the edge to the middle of the bottom.
        let (inset, high) = if v < 0.5 {
            let k = (v * 2.0 - 0.4).max(0.0) / 0.6 * FRAC_PI_2;
            let flat = (1.0 - v * 5.0).max(0.0);
            (edge * (1.0 - k.sin()) + flat, y.1 - edge * (1.0 - k.cos()))
        } else {
            let k = ((1.0 - v) * 2.0 - 0.4).max(0.0) / 0.6 * FRAC_PI_2;
            let flat = (v * 5.0 - 4.0).max(0.0);
            (edge * (1.0 - k.sin()) + flat, y.0 + edge * (1.0 - k.cos()))
        };
        let r = (rim(a) - inset.min(edge)) * (1.0 - (inset - edge).max(0.0)).max(0.002);
        (Vec3::new(a.cos() * r, high, a.sin() * r), [u, v])
    });
    parts
}

/// A pull buoy of three layers of foam: two lobes with a waist.
pub(super) fn pull_buoy() -> Two {
    const ROUND: f32 = 0.060;
    const APART: f32 = 0.056;
    let rim = |a: f32| {
        let way = Vec2::from_angle(a);
        let mut far = 0.0;
        for step in 1..=240 {
            let p = way * (step as f32 * 0.0005);
            let lobe = |s: f32| (p - Vec2::new(0.0, s * APART)).length() - ROUND;
            let (a, b) = (lobe(1.0), lobe(-1.0));
            let k = (0.5 + 0.5 * (b - a) / 0.05).clamp(0.0, 1.0);
            if b + (a - b) * k - 0.05 * k * (1.0 - k) < 0.0 {
                far = step as f32 * 0.0005;
            }
        }
        far
    };
    let mut outer = slab(rim, (0.016, 0.048), 0.010, 56);
    outer.add(
        &slab(rim, (-0.048, -0.016), 0.010, 56).mesh(),
        Mat4::IDENTITY,
    );
    [
        outer,
        slab(|a| rim(a) - 0.001, (-0.0165, 0.0165), 0.003, 56),
    ]
}

/// The torpedo buoy: a hard shell pointed at both ends, with three grips moulded on and an eye for
/// the line.
pub(super) fn torpedo() -> Two {
    let along = Quat::from_rotation_x(FRAC_PI_2);
    let profile: Vec<(f32, f32)> = (0..=24)
        .map(|k| {
            let t = -1.0 + 2.0 * k as f32 / 24.0;
            // Blunt at the nose, finer at the tail, with a welt where the halves meet.
            let end = if t > 0.0 { 2.6 } else { 2.0 };
            let welt = 0.0022 * (-(t / 0.035).powi(2)).exp();
            let r = 0.080 * (1.0 - t.abs().powf(end)).max(0.0).powf(0.62) + welt;
            (r, t * 0.335)
        })
        .collect();
    let mut shell = Parts::new();
    shell.turned(&profile, 36, Vec3::ZERO, along);
    let mut grips = Parts::new();
    for k in 0..3 {
        let (s, c) = (TAU * (k as f32 + 0.25) / 3.0).sin_cos();
        let out = Vec3::new(c, s, 0.0);
        let path: Vec<Vec3> = [
            (-0.125, 0.066),
            (-0.108, 0.094),
            (-0.070, 0.107),
            (0.0, 0.110),
            (0.070, 0.107),
            (0.108, 0.094),
            (0.125, 0.066),
        ]
        .iter()
        .map(|(z, r)| out * *r + Vec3::Z * *z)
        .collect();
        grips.bent(&path, 0.0095, 10);
    }
    grips.ring(Vec3::Z * -0.345, Vec3::X, 0.017, 0.0045);
    // A hand of line is still made fast to it.
    let line: Vec<Vec3> = (0..=22)
        .map(|k| {
            let t = k as f32 / 22.0;
            let a = 0.6 + 8.6 * t;
            let r = 0.030 + 0.030 * t;
            Vec3::new(a.cos() * r, a.sin() * r * 0.5, -0.36 - 0.012 * t * a.sin())
                * Vec3::new(1.0, 1.0, 1.0)
        })
        .collect();
    grips.bent(&line, 0.0035, 6);
    [shell, grips]
}

/// A swimmer's flipper, its blade first and then the pocket for the foot. It lies along `z`, the
/// heel towards `-z`.
pub(super) fn flipper() -> Two {
    /// Its length, and how far along it the blade begins.
    const LONG: f32 = 0.50;
    const FROM: f32 = 0.36;
    let z = |v: f32| (v - 0.5) * LONG;
    // The blade droops from the foot and turns up at its tip.
    let middle = |v: f32| -0.016 - 0.020 * ((v - FROM) / (1.0 - FROM) * PI).sin().max(0.0);
    let half = |v: f32| {
        let k = ((v - FROM) / (1.0 - FROM)).clamp(0.0, 1.0);
        0.050 + 0.045 * k.powf(0.8)
    };
    let mut blade = Parts::new();
    blade.sheet(28, 14, |u, v| {
        let a = -u * TAU;
        let w = FROM - 0.02 + (1.02 - FROM) * v;
        let soft = |x: f32| x.abs().powf(0.45) * x.signum();
        let (x, y) = (soft(a.cos()), soft(a.sin()));
        // Its end is cut in a shallow curve.
        let end = -0.022 * v.powi(6) * (1.0 - (2.0 * x * x - 1.0).powi(2) * 0.4);
        let thick = if v >= 1.0 {
            0.0004
        } else {
            0.0050 - 0.0026 * v
        };
        let groove = 1.0 - 0.35 * (x * 9.4).cos().max(0.0).powi(4) * f32::from(y > 0.0);
        (
            Vec3::new(x * half(w), middle(w) + y * thick * groove, z(w) + end),
            [u, v],
        )
    });
    // Rails along both edges stiffen it.
    for side in [-1.0_f32, 1.0] {
        let rail: Vec<Vec3> = (0..=10)
            .map(|k| {
                let w = FROM - 0.06 + (0.97 - FROM + 0.06) * k as f32 / 10.0;
                Vec3::new(side * (half(w) - 0.002), middle(w) + 0.003, z(w))
            })
            .collect();
        blade.bent(&rail, 0.0068, 8);
    }
    // The pocket: a shell that is open at the heel and shows the foot's place.
    let mut pocket = Parts::new();
    for (skin, out) in [(0.0, 1.0), (0.0038, -1.0)] {
        pocket.sheet(24, 9, |u, v| {
            let a = out * -u * TAU;
            let top = a.sin().max(0.0);
            // Cut back on top, where the foot goes in.
            let from = 0.02 + 0.17 * top;
            let w = from + (FROM + 0.05 - from) * v;
            let toe = ((w - 0.22) / 0.20).clamp(0.0, 1.0);
            let high = 0.041 - 0.030 * toe * toe;
            let wide = 0.047 + 0.004 * (w * 9.0).sin();
            let y = if a.sin() > 0.0 {
                a.sin() * high - 0.019
            } else {
                a.sin() * 0.0075 - 0.019
            };
            let x = a.cos() * wide;
            let k = 1.0 - skin / 0.045;
            (Vec3::new(x * k, (y + 0.015) * k - 0.015, z(w)), [u, v])
        });
    }
    // The strap behind the heel.
    let strap: Vec<Vec3> = (0..=12)
        .map(|k| {
            let a = PI * k as f32 / 12.0;
            Vec3::new(a.cos() * 0.047, -0.004, z(0.055) - a.sin() * 0.030)
        })
        .collect();
    pocket.strap(&strap, Vec3::Y, 0.020, 0.0035);
    [blade, pocket]
}

/// A weighted ring to dive for, ribbed so that wet fingers hold it.
pub(super) fn dive_ring() -> Two {
    const RADIUS: f32 = 0.074;
    let mut ring = Parts::new();
    ring.sheet(84, 10, |u, v| {
        let (a, b) = (u * TAU, PI * (1.0 - 2.0 * v));
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let tube = 0.0100 * (1.0 + 0.10 * (a * 21.0).sin().signum() * (0.5 + 0.5 * b.cos()));
        (
            out * (RADIUS + tube * b.cos()) + Vec3::Y * (tube * b.sin()),
            [u, v],
        )
    });
    [ring, Parts::new()]
}

/// A stick to dive for. It is heavy at one end, and lies on its side.
pub(super) fn dive_stick() -> Two {
    let mut stick = Parts::new();
    let mut bands = Parts::new();
    let side = Quat::from_rotation_x(FRAC_PI_2);
    stick.turned(
        &[
            (0.0, -0.100),
            (0.010, -0.100),
            (0.0145, -0.095),
            (0.0150, -0.070),
            (0.0110, -0.060),
            (0.0105, 0.070),
            (0.0125, 0.082),
            (0.0115, 0.096),
            (0.0070, 0.100),
            (0.0, 0.100),
        ],
        18,
        Vec3::ZERO,
        side,
    );
    for k in 0..3 {
        let from = -0.030 + 0.034 * k as f32;
        bands.turned(
            &[
                (0.0106, from),
                (0.0119, from + 0.0012),
                (0.0119, from + 0.0128),
                (0.0106, from + 0.014),
            ],
            18,
            Vec3::ZERO,
            side,
        );
    }
    [stick, bands]
}

/// One of them as it was in 1988: its name, its two colours, and what it is like.
struct New {
    name: &'static str,
    nodes: [&'static str; 2],
    colours: [u32; 2],
    half: Vec3,
    mass: f32,
    nature: Nature,
}

fn item(scene: &mut Scene, stuff: &Stuff, two: Two, new: New, home: Pose3) -> Item {
    let [most, rest] = two;
    let mut parts = vec![most.spawn(scene, stuff.plastic(new.colours[0]), new.nodes[0], home)];
    let rest = rest.mesh();
    if !rest.vertices.is_empty() {
        let mut more = Parts::new();
        more.add(&rest, Mat4::IDENTITY);
        let node = more.spawn(scene, stuff.matt(new.colours[1]), new.nodes[1], home);
        parts.push(tiny(scene, node));
    }
    Item {
        name: new.name,
        parts,
        half: new.half,
        home,
        mass: new.mass,
        hold: Quat::IDENTITY,
        nature: new.nature,
    }
}

/// The pull buoy at `home`.
pub(super) fn buoy_item(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let new = New {
        name: "pull buoy",
        nodes: ["pull-buoy", "pull-buoy-core"],
        colours: [0x1f5f9e, 0xe9e6da],
        half: Vec3::new(0.060, 0.048, 0.115),
        mass: 0.12,
        nature: Nature::PLAIN.with_density(0.11).with_bounce(0.35).kicked(),
    };
    item(scene, stuff, pull_buoy(), new, home)
}

/// The torpedo buoy at `home`.
pub(super) fn torpedo_item(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let new = New {
        name: "torpedo buoy",
        nodes: ["torpedo", "torpedo-grips"],
        colours: [0xc8402c, 0xe6dfcc],
        // A hair flatter than wide: so it floats the way up that it lies.
        half: Vec3::new(0.090, 0.088, 0.335),
        mass: 1.1,
        nature: Nature::PLAIN.with_density(0.13).with_bounce(0.38).kicked(),
    };
    item(scene, stuff, torpedo(), new, home)
}

/// The flipper at `home`.
pub(super) fn flipper_item(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let new = New {
        name: "flipper",
        nodes: ["flipper", "flipper-pocket"],
        colours: [0x2c6ea0, 0x22262a],
        half: Vec3::new(0.092, 0.032, 0.25),
        mass: 0.55,
        nature: Nature::PLAIN.with_density(0.55).with_bounce(0.22),
    };
    item(scene, stuff, flipper(), new, home)
}

/// A ring to dive for at `home`, of the colour `hex`.
pub(super) fn ring_item(scene: &mut Scene, stuff: &Stuff, hex: u32, home: Pose3) -> Item {
    let new = New {
        name: "dive ring",
        nodes: ["dive-ring", ""],
        colours: [hex, hex],
        half: Vec3::new(0.084, 0.011, 0.084),
        mass: 0.17,
        nature: Nature::PLAIN.with_density(1.5).with_bounce(0.34),
    };
    item(scene, stuff, dive_ring(), new, home)
}

/// A stick to dive for at `home`.
pub(super) fn stick_item(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let new = New {
        name: "dive stick",
        nodes: ["dive-stick", "dive-stick-bands"],
        colours: [0xe0622c, 0xf0e9d4],
        half: Vec3::new(0.014, 0.014, 0.100),
        mass: 0.14,
        nature: Nature::PLAIN.with_density(1.5).with_bounce(0.30),
    };
    item(scene, stuff, dive_stick(), new, home)
}
