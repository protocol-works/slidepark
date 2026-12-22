//! The palm: a coconut in a pot in 1936, and ninety years later a trunk one can walk up, with the
//! banister of the painted stairs grown into it.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use relic::core::Vertex;
use relic::prelude::*;

use super::fall::smooth;
use super::kit::hash;
use super::plan::{CROWN, EDGE, GALLERY, GAP, HOLLOW, TREAD, TRUNK};
use super::state::BURIED;
use crate::interact::film::Deck;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::Collider;

/// The trunk as it is to be seen: the way on top of it, and past that to the crown.
fn spine() -> CatmullRomCurve3 {
    let mut points = TRUNK[..10].to_vec();
    points.extend([
        Vec3::new(5.35, 4.72, 1.35),
        Vec3::new(5.95, 5.05, 3.0),
        Vec3::new(6.4, 5.42, 4.35),
        CROWN + Vec3::new(0.1, 0.12, 0.05),
    ]);
    CatmullRomCurve3::new(points)
}

/// How thick the trunk is at `t`, as a share of its full width.
fn girth(t: f32) -> f32 {
    let root = 0.35 + 0.75 * smooth(t * 5.0);
    root * (1.0 - 0.42 * smooth((t - 0.62) / 0.38))
}

/// The trunk.
fn trunk() -> MeshData {
    let curve = spine();
    let (rings, sides) = (260_u32, 26_u32);
    let mut parts = Parts::new();
    let length = 23.0;
    parts.sheet(sides, rings, |u, v| {
        let p = curve.point(v);
        let way = (curve.point((v + 0.002).min(1.0)) - curve.point((v - 0.002).max(0.0)))
            .normalize_or(Vec3::Z);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = side.cross(way);
        let k = girth(v);
        // Rings, each a little cup over the one below.
        let ring = (v * length / 0.21).fract();
        let scar = 0.035 * (1.0 - ring).powi(3) - 0.012;
        let a = -u * TAU;
        let (s, c) = a.sin_cos();
        let wide = (TREAD + 0.06 + scar) * k;
        let high = (0.40 + scar) * k;
        // Trodden flat on top.
        let y = if s > 0.0 { s.powf(0.45) * 0.36 } else { s };
        let flat = high * 0.36;
        let at =
            p + side * (c.signum() * c.abs().powf(0.86) * wide) + up * (y * high - flat + 0.012);
        (at, [u * 2.6, -v * length])
    });
    parts.mesh()
}

/// A frond that leaves `root` along `way`, arching over by its own weight.
fn frond(parts: &mut Parts, root: Vec3, way: Vec3, long: f32, droop: f32, twist: f32) {
    let flat = way.with_y(0.0).normalize_or(Vec3::X);
    let rise = way.y;
    let side = flat.cross(Vec3::Y);
    let spine = |v: f32| {
        let out = long * (v - 0.10 * v * v);
        root + flat * out + Vec3::Y * (rise * long * v - droop * long * v * v)
    };
    for half in [-1.0_f32, 1.0] {
        parts.sheet(1, 9, |u, v| {
            // Both halves hang down from the rib like a tent.
            let lean = half * (0.45 + 0.3 * v) + twist * v;
            let across = side * lean.cos() * half - Vec3::Y * (half * lean.sin());
            let edge = if half > 0.0 { u } else { 1.0 - u };
            let at = spine(v) + across * (0.30 * long.sqrt() * edge);
            (at, [0.5 + half * 0.5 * edge, 1.0 - v])
        });
    }
}

/// The crown of a palm at `at`: `count` fronds of about `long` metres. Those towards `free` stand up
/// and leave the view of what lies below them.
pub fn crown(parts: &mut Parts, at: Vec3, count: u32, long: f32, salt: u32, free: Vec3) {
    for k in 0..count {
        let h = |s: u32| hash(k, s + salt);
        // The golden angle: no two over each other.
        let a = k as f32 * 2.399_963 + h(1) * 0.3;
        let level = k as f32 / count as f32;
        let open = Vec3::new(a.cos(), 0.0, a.sin()).dot(free);
        let held = smooth((open - 0.1) / 0.5);
        let rise = 1.35 - 1.5 * level + held * (1.0 + 1.6 * level);
        let long = long * (1.0 - 0.45 * held);
        let way = Vec3::new(a.cos(), rise, a.sin());
        let root = at + Vec3::new(a.cos(), 0.0, a.sin()) * 0.08;
        frond(
            parts,
            root,
            way,
            long * (0.8 + 0.35 * h(2)),
            (0.55 + 0.35 * (1.0 - level)) * (1.0 - 0.6 * held),
            (h(3) - 0.5) * 0.7,
        );
    }
}

/// The fronds at the end of the trunk, with every leaflet: one stands right in front of them. Those
/// towards `free` leave the way to the nuts open.
fn feathered(parts: &mut Parts, at: Vec3, free: Vec3) {
    let count = 19_u32;
    for k in 0..count {
        let h = |s: u32| hash(k, 1500 + s);
        let a = k as f32 * 2.399_963 + h(1) * 0.3;
        let level = k as f32 / count as f32;
        let flat = Vec3::new(a.cos(), 0.0, a.sin());
        let held = smooth((flat.dot(free) - 0.1) / 0.5);
        let long = (1.75 + 0.5 * h(2)) * (1.0 - 0.45 * held);
        let rise = 1.5 - 1.5 * level + held * (0.9 + 1.5 * level);
        let droop = (0.62 + 0.4 * level) * (1.0 - 0.6 * held);
        let rib = |t: f32| {
            at + flat * (0.06 + long * (t - 0.12 * t * t))
                + Vec3::Y * long * (rise * t - (rise * 0.45 + droop) * t * t)
        };
        let line: Vec<Vec3> = (0..=8_u8).map(|j| rib(f32::from(j) / 8.0)).collect();
        for (j, pair) in line.windows(2).enumerate() {
            let thick = |j: usize| 0.017 * (1.0 - j as f32 / 8.5);
            parts.cone(pair[0], pair[1], thick(j), thick(j + 1), 5);
        }
        let side = flat.cross(Vec3::Y);
        for j in 0..30_u32 {
            let t = 0.17 + 0.82 * j as f32 / 29.0;
            let root = rib(t);
            let ahead = (rib((t + 0.02).min(1.0)) - rib(t - 0.02)).normalize_or(flat);
            let up = side.cross(ahead);
            // Longest in the middle; the last ones point ahead.
            let size = (0.12 + 0.42 * (t * PI).sin().max(0.0).powf(0.7)) * (0.7 + 0.14 * long);
            for half in [-1.0_f32, 1.0] {
                let odd = hash(j + 40 * k, if half > 0.0 { 1600 } else { 1601 });
                if odd > 0.95 {
                    continue;
                }
                let way = (side * half * (1.0 - 0.45 * t)
                    + ahead * (0.45 + 0.6 * t)
                    + up * (0.28 - 0.2 * odd))
                    .normalize_or(side);
                let blade = ahead * 0.017;
                parts.sheet(1, 3, |u, v| {
                    let wide = (1.0 - v).powf(0.6) * (0.5 + 1.6 * v).min(1.0);
                    let sag = Vec3::Y * (0.5 * size * v * v * (0.6 + 0.8 * odd));
                    let p = root + way * (size * v) - sag + blade * ((u - 0.5) * 2.0 * wide);
                    (p, [u, v])
                });
            }
        }
    }
}

/// The nodes of the palm.
#[derive(Clone, Debug)]
pub struct Palm {
    /// Today's, once it was planted.
    pub today: Vec<NodeId>,
    /// The sprout of 1936, which grows.
    pub sprout: Vec<NodeId>,
}

/// The surfaces it takes.
pub struct Coat {
    pub bark: StandardMaterial,
    pub frond: StandardMaterial,
    pub leaf: StandardMaterial,
    pub husk: StandardMaterial,
    pub wood: StandardMaterial,
    pub boards: StandardMaterial,
}

/// A curve beside the way up, `aside` metres to the right of it and `over` metres above.
fn beside(aside: f32, over: f32, t: f32) -> Vec3 {
    let curve = super::plan::trunk();
    let p = curve.point(t);
    let way = curve.point((t + 0.004).min(1.0)) - curve.point((t - 0.004).max(0.0));
    let side = way.with_y(0.0).cross(Vec3::Y).normalize_or(Vec3::X);
    p + side * aside + Vec3::Y * over
}

/// Builds it.
pub fn build(scene: &mut Scene, coat: &Coat) -> Palm {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut wood = Parts::new();
    wood.add(&trunk(), Mat4::IDENTITY);
    // Roots over the rim of the pot and down to the floor.
    for k in 0..9_u32 {
        let a = k as f32 / 9.0 * TAU + hash(k, 5);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let pot = HOLLOW.with_y(0.0);
        let far = 0.85 + 0.7 * hash(k, 6);
        wood.bent(
            &[
                pot + out * 0.15 + Vec3::Y * 0.80,
                pot + out * 0.52 + Vec3::Y * 0.78,
                pot + out * 0.66 + Vec3::Y * 0.38,
                pot + out * far + Vec3::Y * 0.03,
                pot + out * (far + 0.5) - Vec3::Y * 0.03,
            ],
            0.045 + 0.03 * hash(k, 7),
            10,
        );
    }
    let (mut leaves, mut feathers, mut husk) = (Parts::new(), Parts::new(), Parts::new());
    let heart = CROWN + Vec3::new(0.12, 0.25, 0.0);
    feathered(&mut feathers, heart, Vec3::new(-0.93, 0.0, 0.36));
    // The trunk ends in a green shaft that the fronds come out of, wrapped in the fibre of older
    // ones, with a bunch of nuts on stalks under it.
    let foot = CROWN + Vec3::new(0.06, -0.08, -0.12);
    let along = Quat::from_rotation_arc(Vec3::Y, (heart - foot).normalize_or(Vec3::Y));
    feathers.turned(
        &[
            (0.13, 0.0),
            (0.175, 0.07),
            (0.165, 0.2),
            (0.11, 0.36),
            (0.05, 0.5),
            (0.001, 0.56),
        ],
        20,
        foot,
        along,
    );
    husk.turned(
        &[
            (0.12, -0.16),
            (0.2, -0.08),
            (0.215, 0.02),
            (0.19, 0.1),
            (0.15, 0.12),
        ],
        24,
        foot,
        along,
    );
    for k in 0..6_u32 {
        let h = |s: u32| hash(k, 1700 + s);
        let a = 1.2 + 2.6 * k as f32 / 5.0;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let tip = foot + way * (0.27 + 0.09 * h(1)) + Vec3::Y * (0.1 + 0.05 * h(2));
        husk.bent(
            &[
                foot + way * 0.12 + Vec3::Y * 0.1,
                foot + way * 0.24 + Vec3::Y * (0.27 + 0.06 * h(3)),
                tip + Vec3::Y * 0.04,
            ],
            0.01,
            6,
        );
        // The youngest are still small.
        let size = 0.036 + 0.026 * h(4);
        husk.egg(Vec3::new(size, size * 1.2, size), tip, Quat::IDENTITY);
    }
    // A few along the trunk, where it had second thoughts.
    for (k, t) in [0.33_f32, 0.52, 0.7].into_iter().enumerate() {
        let side = if k % 2 == 0 { -0.5 } else { 0.5 };
        crown(
            &mut leaves,
            beside(side, -0.15, t),
            5,
            0.62,
            40 + k as u32,
            Vec3::ZERO,
        );
    }

    // The banister: turned wood at the foot of the stairs, bark by the time it is up.
    let (mut rail, mut grown) = (Parts::new(), Parts::new());
    let aside = TREAD + 0.1;
    let newel = Vec3::new(-4.55, 0.0, 1.32);
    rail.block(
        Vec3::new(0.16, 1.05, 0.16),
        0.02,
        newel + Vec3::Y * 0.52,
        Quat::IDENTITY,
    )
    .egg(Vec3::splat(0.1), newel + Vec3::Y * 1.13, Quat::IDENTITY);
    for side in [-1.0_f32, 1.0] {
        let from = 0.20;
        let to = if side > 0.0 { 0.86 } else { 0.95 };
        let count = 34;
        let points: Vec<Vec3> = (0..=count)
            .map(|k| {
                let t = from + (to - from) * k as f32 / count as f32;
                let sag = 0.035 * (k as f32 * 1.9).sin();
                beside(side * (aside + 0.5 * sag), 0.93 + sag, t)
            })
            .collect();
        let middle = count / 2;
        rail.bent(&points[..=middle], 0.034, 10);
        grown.bent(&points[middle..], 0.036, 10);
        for (k, top) in points.iter().enumerate() {
            let t = from + (to - from) * k as f32 / count as f32;
            let foot = beside(side * (aside - 0.05), -0.12, t);
            if k < middle {
                rail.cone(foot, *top, 0.022, 0.016, 8);
            } else {
                // Shoots, by now, and no two alike.
                let lean = Vec3::new(hash(k as u32, 8) - 0.5, 0.0, hash(k as u32, 9) - 0.5) * 0.2;
                grown.bent(&[foot, foot.lerp(*top, 0.5) + lean, *top], 0.017, 7);
            }
        }
        if side < 0.0 {
            // From the newel of the stairs into the rail.
            rail.bent(
                &[
                    newel + Vec3::Y * 1.0,
                    newel.lerp(points[0], 0.45).with_y(1.12),
                    points[0],
                ],
                0.034,
                10,
            );
        }
    }
    let mut bridge = Parts::new();
    let (a, b) = (
        Vec3::new(5.2, 4.72, 1.5),
        Vec3::new(5.0, GALLERY, EDGE + 0.12),
    );
    for k in 0..3_u8 {
        let x = (f32::from(k) - 1.0) * 0.34;
        let way = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize());
        bridge.block(
            Vec3::new(0.32, 0.045, a.distance(b) + 0.12 * f32::from(k)),
            0.008,
            (a + b) * 0.5 + Vec3::new(x, -0.02 - 0.006 * f32::from(k % 2), 0.0),
            way,
        );
    }
    let today = vec![
        wood.spawn(scene, coat.bark, "palm-trunk", origin),
        leaves.spawn(scene, coat.frond, "palm-fronds", origin),
        feathers.spawn(scene, coat.leaf, "palm-crown", origin),
        husk.spawn(scene, coat.husk, "palm-husk", origin),
        rail.spawn(scene, coat.wood, "palm-banister", origin),
        grown.spawn(scene, coat.bark, "palm-shoots", origin),
        bridge.spawn(scene, coat.boards, "palm-bridge", origin),
    ];

    let there = Pose3::new(HOLLOW, Quat::IDENTITY);
    let mut stem = Parts::new();
    stem.bent(
        &[
            Vec3::new(0.0, -0.1, 0.0),
            Vec3::new(0.02, 0.18, 0.01),
            Vec3::new(-0.03, 0.42, 0.0),
        ],
        0.035,
        10,
    );
    let mut green = Parts::new();
    crown(
        &mut green,
        Vec3::new(-0.03, 0.42, 0.0),
        8,
        0.75,
        90,
        Vec3::ZERO,
    );
    let sprout = vec![
        stem.spawn(scene, coat.bark, "sprout", there),
        green.spawn(scene, coat.frond, "sprout-fronds", there),
    ];
    Palm { today, sprout }
}

impl Palm {
    /// Lets the sprout come out of its pot.
    pub fn draw(&self, scene: &mut Scene, sprout: f32) {
        // It overshoots, as if it had been waiting.
        let k = sprout.clamp(0.0, 1.0);
        let grown = 1.0 - (1.0 - k).powi(3) * (k * PI * 2.6).cos();
        for node in &self.sprout {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_scale(Vec3::new(grown, grown, grown).max(Vec3::splat(0.02)));
                node.set_rotation(Quat::from_rotation_y((1.0 - k) * 2.2));
            }
        }
    }
}

/// The floor on top of the trunk with a wall on either side, which waits under the room until the
/// palm has grown.
pub fn deck() -> Deck {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let count = 72_u16;
    let last = TREAD + 0.12;
    for k in 0..=count {
        let t = f32::from(k) / f32::from(count);
        // The way starts and ends level with a floor, wide open to it.
        for (aside, over) in [
            (-last, 1.4_f32),
            (-last, 0.0),
            (last, 0.0),
            (last, 1.4),
            (last + 0.06, 1.4),
            (last + 0.06, -0.55),
            (-last - 0.06, -0.55),
            (-last - 0.06, 1.4),
        ] {
            // Where the banister begins, and too high to get up on from the pot.
            let low = t < 0.2;
            let over = if over > 0.5 && low { 0.02 } else { over };
            let mut at = beside(aside, over, t);
            if low && over < 0.0 {
                at.y = at.y.max(-0.3);
            }
            mesh.vertices.push(Vertex::new(
                (at - Vec3::Y * BURIED).to_array(),
                [0.0, 1.0, 0.0],
                [0.0, 0.0],
            ));
        }
    }
    let ring = 8;
    for k in 0..count {
        for side in 0..ring {
            let a = k * ring + side;
            let b = k * ring + (side + 1) % ring;
            let (c, d) = (a + ring, b + ring);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    // Both ends are closed, so that nobody gets in between the walls.
    for base in [0, count * ring] {
        for (a, b, c) in [
            (1, 2, 5),
            (1, 5, 6),
            (0, 1, 7),
            (1, 6, 7),
            (2, 3, 4),
            (2, 4, 5),
        ] {
            mesh.indices.extend([base + a, base + b, base + c]);
        }
    }
    let foot = Vec3::Y * -BURIED * 3.0;
    Deck {
        solids: vec![
            // What the shared code takes for the way to stand on. It does not move with anybody.
            Collider::cuboid(foot, Vec3::splat(0.1)),
            Collider::Mesh {
                mesh: Arc::new(mesh),
                position: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
        ],
    }
}

/// What closes the gap in the balustrade while there is no palm.
pub fn gap() -> Collider {
    Collider::aabb(
        Vec3::new(GAP.0, GALLERY, EDGE - 0.07),
        Vec3::new(GAP.1, GALLERY + 1.03, EDGE + 0.13),
    )
}
