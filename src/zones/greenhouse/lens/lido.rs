//! How one spends an afternoon in 1936 in a glasshouse with the water up to the ankles: in a deck
//! chair, under a parasol, with a drink on a tray that floats. Nobody there finds anything odd about
//! it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::WATER_Y;
use super::GUEST;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zone::Collider;
use crate::zones::guests::{Bearing, Manner};

/// The way the chair faces, how far back it leans, and how far whoever sits in it has sunk into the
/// cloth.
const YAW: f32 = -1.7;
const LEANS: f32 = 0.3;
const SUNK: f32 = 0.05;
/// Half the width of the chair, and how thick its laths are.
const HALF: f32 = 0.29;
const LATH: f32 = 0.034;
/// Its cloth from the front bar to the top one, as distance to the back and height.
const SLING: [(f32, f32); 7] = [
    (-0.36, 0.46),
    (-0.20, 0.38),
    (0.02, 0.27),
    (0.22, 0.24),
    (0.38, 0.40),
    (0.49, 0.72),
    (0.60, 1.06),
];
/// Where the parasol stands, from the chair, and where the tray floats.
const POLE: Vec3 = Vec3::new(0.56, 0.0, 0.56);
const TRAY: Vec3 = Vec3::new(0.50, WATER_Y, -0.36);

/// Whoever sits there.
pub fn guest() -> Manner {
    let mut guest = Manner::new(GUEST - Vec3::Y * SUNK, YAW, Bearing::Seated);
    guest.bow(-LEANS);
    // They have been there since lunch.
    for _ in 0..90 {
        guest.step(1.0 / 30.0);
    }
    guest
}

/// What nobody walks through.
pub fn in_the_way() -> Collider {
    Collider::cuboid(GUEST + Vec3::Y * 0.55, Vec3::new(1.0, 1.1, 1.0))
}

/// All of it, to be shown in the film only; the tray and what is on it are the last.
#[derive(Clone, Debug)]
pub struct Lido {
    pub nodes: Vec<NodeId>,
    tray: [NodeId; 3],
}

fn chair() -> Pose3 {
    Pose3::new(GUEST, Quat::from_rotation_y(YAW))
}

/// A lath from one place to another, as seen from the side.
fn lath(wood: &mut Parts, x: f32, (az, ay): (f32, f32), (bz, by): (f32, f32)) {
    let (a, b) = (Vec3::new(x, ay, az), Vec3::new(x, by, bz));
    let way = (b - a).normalize_or(Vec3::Y);
    wood.cuboid(
        Vec3::new(LATH * 0.7, a.distance(b), LATH),
        a.lerp(b, 0.5),
        Quat::from_rotation_arc(Vec3::Y, way),
    );
}

/// The cloth at `k`, `0.0..=1.0` from the front.
fn sling(k: f32) -> Vec2 {
    let at = k.clamp(0.0, 1.0) * (SLING.len() - 1) as f32;
    let i = (at as usize).min(SLING.len() - 2);
    let p = |k: usize| Vec2::from(SLING[k.min(SLING.len() - 1)]);
    let (a, b, u) = (p(i), p(i + 1), at - i as f32);
    let (m, n) = ((b - p(i.saturating_sub(1))) * 0.5, (p(i + 2) - a) * 0.5);
    let (u2, u3) = (u * u, u * u * u);
    a * (2.0 * u3 - 3.0 * u2 + 1.0)
        + m * (u3 - 2.0 * u2 + u)
        + b * (3.0 * u2 - 2.0 * u3)
        + n * (u3 - u2)
}

/// Builds it.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> Lido {
    let own = chair();
    let mut wood = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let (out, inner) = (side * HALF, side * (HALF - LATH));
        lath(&mut wood, out, (0.60, 1.06), (-0.50, 0.0));
        lath(&mut wood, inner, (-0.36, 0.46), (0.62, 0.0));
        // The strut with the notches it is set by.
        lath(&mut wood, out + side * 0.022, (0.34, 0.80), (0.66, 0.14));
    }
    for (z, y) in [
        (0.60, 1.06),
        (-0.36, 0.46),
        (-0.46, 0.05),
        (0.58, 0.05),
        (0.66, 0.14),
    ] {
        wood.rod(
            Vec3::new(-HALF - 0.02, y, z),
            Vec3::new(HALF + 0.02, y, z),
            0.014,
            10,
        );
    }
    // Broad stripes, each its own cloth.
    let (mut light, mut dark) = (Parts::new(), Parts::new());
    let stripes = 7_u8;
    for stripe in 0..stripes {
        let cloth = if stripe % 2 == 0 {
            &mut light
        } else {
            &mut dark
        };
        let wide = 2.0 * (HALF - LATH * 1.2) / f32::from(stripes);
        cloth.sheet(2, 26, |u, v| {
            let p = sling(v);
            let x = -(HALF - LATH * 1.2) + wide * (f32::from(stripe) + u);
            // It hangs lower in the middle.
            let sag = 0.018 * (1.0 - (x / HALF).powi(2)) * (v * PI).sin();
            (Vec3::new(x, p.y - sag, p.x), [x, v * 1.6])
        });
    }
    // The parasol: eight panels with a scalloped edge.
    let lean = Quat::from_rotation_z(0.12) * Quat::from_rotation_x(0.10);
    let up = |p: Vec3| POLE + lean * p;
    wood.rod(up(Vec3::ZERO), up(Vec3::Y * 2.2), 0.017, 12).egg(
        Vec3::new(0.026, 0.045, 0.026),
        up(Vec3::Y * 2.24),
        lean,
    );
    for panel in 0..8_u8 {
        let cloth = if panel % 2 == 0 {
            &mut light
        } else {
            &mut dark
        };
        let from = f32::from(panel) * TAU / 8.0;
        for (inside, low) in [(false, 0.0), (true, -0.006)] {
            cloth.sheet(8, 6, |u, v| {
                let u = if inside { 1.0 - u } else { u };
                let a = from + u * TAU / 8.0;
                // Flat between its ribs.
                let r = 0.98 * v * (1.0 - 0.05 * (u * PI).sin());
                let y = 2.18 - 0.36 * v.powf(1.5) + low - 0.02 * v * (u * PI).sin();
                (up(Vec3::new(r * a.cos(), y, r * a.sin())), [r, a])
            });
        }
        // The edge hangs down.
        cloth.sheet(8, 1, |u, v| {
            let a = from + u * TAU / 8.0;
            let r = 0.98 * (1.0 - 0.05 * (u * PI).sin());
            let y = 1.82 - 0.02 * (u * PI).sin() - v * (0.05 + 0.055 * (u * PI).sin());
            (up(Vec3::new(r * a.cos(), y, r * a.sin())), [a, v * 0.1])
        });
        let a = from;
        wood.rod(
            up(Vec3::Y * 1.72),
            up(Vec3::new(0.62 * a.cos(), 1.98, 0.62 * a.sin())),
            0.004,
            5,
        );
    }
    // The tray, a tall glass with a straw and a slice in it, and the newspaper.
    let tray = Pose3::new(GUEST + own.rotation * TRAY, own.rotation);
    let mut silver = Parts::new();
    silver.turned(
        &[
            (0.001, 0.0),
            (0.17, 0.0),
            (0.19, 0.008),
            (0.205, 0.026),
            (0.209, 0.027),
            (0.198, 0.002),
            (0.17, -0.008),
            (0.001, -0.008),
        ],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let at = Vec3::new(0.055, 0.001, 0.03);
    let mut glass = Parts::new();
    glass.turned(
        &[
            (0.001, 0.004),
            (0.027, 0.004),
            (0.029, 0.0),
            (0.031, 0.006),
            (0.036, 0.145),
            (0.034, 0.146),
            (0.030, 0.012),
            (0.001, 0.010),
        ],
        24,
        at,
        Quat::IDENTITY,
    );
    let mut drink = Parts::new();
    drink
        .turned(
            &[(0.029, 0.013), (0.0325, 0.104), (0.001, 0.104)],
            20,
            at,
            Quat::IDENTITY,
        )
        .rod(
            at + Vec3::new(-0.012, 0.02, 0.0),
            at + Vec3::new(0.040, 0.215, 0.012),
            0.0032,
            7,
        )
        .turned(
            &[
                (0.001, -0.002),
                (0.026, -0.002),
                (0.026, 0.002),
                (0.001, 0.002),
            ],
            18,
            at + Vec3::new(-0.034, 0.148, 0.0),
            Quat::from_rotation_z(1.35),
        )
        .cuboid(
            Vec3::new(0.10, 0.012, 0.16),
            Vec3::new(-0.075, 0.008, -0.01),
            Quat::from_rotation_y(0.35),
        );
    let clear = StandardMaterial::from_hex(0xe8f0ee)
        .with_roughness(0.05)
        .with_clearcoat(1.0, 0.04)
        .with_opacity(0.3)
        .with_double_sided(true)
        .with_rim(0.0);
    let canvas = |hex: u32| {
        stuff
            .matt(hex)
            .with_translucency(0.3, hex)
            .with_double_sided(true)
    };
    let tray = [
        silver.spawn(
            scene,
            stuff.matt(0xe6e2d8).with_roughness(0.38),
            "lido-tray",
            tray,
        ),
        glass.spawn(scene, clear, "lido-glass", tray),
        drink.spawn(scene, stuff.matt(0xd8b878), "lido-drink", tray),
    ];
    let mut nodes = vec![
        wood.spawn(scene, stuff.timber(0xb98a58), "lido-wood", own),
        light.spawn(scene, canvas(0xe9e2d2), "lido-canvas", own),
        dark.spawn(scene, canvas(0x5a3438), "lido-stripes", own),
    ];
    nodes.extend(tray);
    Lido { nodes, tray }
}

impl Lido {
    /// Lets the tray ride on the water.
    pub fn draw(&self, scene: &mut Scene, time: f32) {
        let own = chair();
        let bob = Vec3::new(
            0.05 * (time * 0.23).sin(),
            0.006 * (time * 1.3).sin() + 0.004,
            0.06 * (time * 0.17).cos(),
        );
        let turn = own.rotation
            * Quat::from_rotation_y(0.4 * (time * 0.11).sin())
            * Quat::from_rotation_x(0.02 * (time * 1.1).sin())
            * Quat::from_rotation_z(0.02 * (time * 0.9).cos());
        for node in self.tray {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(GUEST + own.rotation * (TRAY + bob));
                node.set_rotation(turn);
            }
        }
    }
}
