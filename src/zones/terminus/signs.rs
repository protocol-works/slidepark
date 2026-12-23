//! The signs of the rooms: over every arch a round window of leaded glass in an iron frame, with a whale,
//! a reel or a bathrobe in it as a constellation. It lights up when the player comes back from there. And
//! the great net in the waist of the hall, two cages of iron that turn against each other.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::hall::{OUT, SPRING};
use super::plan::{MIDDLE, OVER, THROUGH};
use super::set::{Set, Stick, eyelet, stud};
use super::state::ease;
use super::vault::GROWS;
use crate::interact::kit::Parts;
use crate::neon::{Neon, Shape, Turns};

/// How far from the middle of the round a window hangs, how high, and its radius.
const OFF: f32 = 10.5;
const HIGH: f32 = 12.75;
const RADIUS: f32 = 1.75;

/// Points on a disc from `-1.0` to `1.0`, and the lines between them.
struct Figure {
    stars: Vec<Vec2>,
    lines: Vec<Vec<Vec2>>,
}

/// The whale, on its way up.
fn whale() -> Figure {
    let v = Vec2::new;
    let back = vec![
        v(0.98, 0.42),
        v(0.72, 0.58),
        v(0.40, 0.52),
        v(0.05, 0.34),
        v(-0.32, 0.22),
        v(-0.62, 0.26),
        v(-0.86, 0.44),
    ];
    let belly = vec![
        v(0.98, 0.42),
        v(0.86, 0.10),
        v(0.58, -0.16),
        v(0.22, -0.20),
        v(-0.18, -0.06),
        v(-0.52, 0.12),
        v(-0.86, 0.44),
    ];
    let fluke = vec![
        v(-0.86, 0.44),
        v(-1.0, 0.74),
        v(-0.76, 0.62),
        v(-0.62, 0.84),
        v(-0.86, 0.44),
    ];
    let fin = vec![
        v(0.44, -0.16),
        v(0.30, -0.52),
        v(0.18, -0.62),
        v(0.24, -0.20),
    ];
    let mut lines = vec![back, belly, fluke, fin];
    for k in 0..4 {
        let k = k as f32;
        lines.push(vec![
            v(0.94 - 0.03 * k, 0.30 - 0.09 * k),
            v(0.62, 0.10 - 0.07 * k),
            v(0.24 - 0.05 * k, -0.02 - 0.05 * k),
        ]);
    }
    Figure {
        stars: vec![
            v(0.98, 0.42),
            v(0.40, 0.52),
            v(-0.32, 0.22),
            v(-0.86, 0.44),
            v(-1.0, 0.74),
            v(-0.62, 0.84),
            v(0.58, -0.16),
            v(0.18, -0.62),
            v(0.78, 0.34),
        ],
        lines,
    }
}

/// The reel, with an end of film hanging off it.
fn reel() -> Figure {
    let round = |at: Vec2, r: f32, n: u32| -> Vec<Vec2> {
        (0..=n)
            .map(|k| at + Vec2::from_angle(k as f32 / n as f32 * TAU) * r)
            .collect()
    };
    let hub = Vec2::new(-0.1, 0.2);
    let mut lines = vec![round(hub, 0.72, 28), round(hub, 0.12, 10)];
    let mut stars = Vec::new();
    for k in 0..6 {
        let at = hub + Vec2::from_angle(k as f32 / 6.0 * TAU + 0.3) * 0.42;
        lines.push(round(at, 0.16, 12));
        stars.push(hub + Vec2::from_angle(k as f32 / 6.0 * TAU + 0.8) * 0.72);
    }
    for off in [0.0, 0.16] {
        lines.push(
            (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    Vec2::new(
                        -0.1 + 1.1 * t,
                        -0.52 - off * (1.0 - 0.3 * t) - 0.22 * (t * PI * 1.3).sin(),
                    )
                })
                .collect(),
        );
    }
    stars.push(Vec2::new(1.0, -0.36));
    Figure { stars, lines }
}

/// A bathrobe with its sleeves out, and nobody in it.
fn robe() -> Figure {
    let v = Vec2::new;
    let mirror = |line: &[Vec2]| -> Vec<Vec2> { line.iter().map(|p| v(-p.x, p.y)).collect() };
    let half = vec![
        v(0.0, 0.80),
        v(0.14, 0.76),
        v(0.22, 0.66),
        v(0.50, 0.52),
        v(0.98, 0.10),
        v(0.86, -0.12),
        v(0.66, 0.06),
        v(0.42, 0.20),
        v(0.36, -0.06),
        v(0.46, -0.50),
        v(0.52, -0.86),
        v(0.24, -0.92),
        v(0.0, -0.90),
    ];
    let lapel = vec![
        v(0.22, 0.66),
        v(0.12, 0.36),
        v(-0.02, -0.02),
        v(0.06, -0.46),
        v(0.04, -0.90),
    ];
    let collar = vec![v(-0.22, 0.66), v(-0.13, 0.36), v(-0.02, -0.02)];
    let belt = vec![v(-0.37, -0.02), v(-0.02, -0.06), v(0.37, -0.02)];
    let ends = vec![v(0.16, -0.46), v(-0.02, -0.04), v(-0.10, -0.40)];
    Figure {
        stars: vec![
            v(0.22, 0.66),
            v(-0.22, 0.66),
            v(0.98, 0.10),
            v(-0.98, 0.10),
            v(0.52, -0.86),
            v(-0.52, -0.86),
            v(-0.02, -0.04),
            v(0.0, 0.80),
        ],
        lines: vec![mirror(&half), half, lapel, collar, belt, ends],
    }
}

/// The window of one room.
struct Sign {
    neon: Neon,
    /// The other one, upside down.
    twin: Neon,
    stars: [NodeId; 2],
}

/// All of them, and the net.
pub struct Signs {
    signs: [Sign; 3],
    nets: [(NodeId, NodeId); 2],
    neon: Neon,
}

/// Where the window over arch `k` hangs: it looks down at whoever stands in the middle.
fn place(k: usize) -> Transform {
    let at = MIDDLE + THROUGH[k] * OFF + Vec3::Y * HIGH;
    let to = (MIDDLE + Vec3::Y * 4.0 - at).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(to).normalize_or(Vec3::X);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(right, to.cross(right), to));
    Transform::from_translation(at).with_rotation(turn)
}

/// The frame: a heavy ring, a lighter one, spokes between them, and buds all round.
fn frame() -> Parts {
    let mut iron = Parts::new();
    for (r, thick) in [
        (RADIUS, 0.075),
        (RADIUS * 0.84, 0.028),
        (RADIUS + 0.2, 0.024),
    ] {
        iron.add(&relic::core::torus_mesh(r, thick, 8, 64), Mat4::IDENTITY);
    }
    for k in 0..32 {
        let a = k as f32 / 32.0 * TAU;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        iron.stick(out * RADIUS * 0.84, out * (RADIUS + 0.2), 0.014, 5);
        stud(&mut iron, out * (RADIUS + 0.2), 0.045);
        let next = (k as f32 + 0.5) / 32.0 * TAU;
        let mid = Vec3::new(next.cos(), next.sin(), 0.0) * RADIUS * 0.92;
        eyelet(&mut iron, mid, Vec3::Z, 0.075, 0.011);
    }
    // What it hangs by.
    for side in [-0.6, 0.6_f32] {
        iron.stick(
            Vec3::new(side * RADIUS, 0.8 * RADIUS, -0.03),
            Vec3::new(side * RADIUS * 0.9, 1.75 * RADIUS, -0.9),
            0.02,
            6,
        );
    }
    iron
}

impl Signs {
    pub fn new(set: &mut Set<'_>) -> Self {
        let signs = [whale(), reel(), robe()];
        let signs = std::array::from_fn(|k| sign(set, k, &signs[k]));
        let (nets, neon) = nets(set);
        Self { signs, nets, neon }
    }

    /// `lit` of the windows burn. The last one has just come on, `since` seconds ago.
    pub fn show(&mut self, scene: &mut Scene, lit: u8, since: f32, time: f32) {
        for (k, sign) in self.signs.iter_mut().enumerate() {
            let burns = match usize::from(lit).checked_sub(k + 1) {
                None => 0.0,
                Some(0) => ((since - 6.0) / 4.0).clamp(0.0, 1.0),
                Some(_) => 1.0,
            };
            sign.neon.run(scene, time, burns);
            sign.twin.run(scene, time, burns);
            for star in sign.stars {
                if let Some(mesh) = scene.mesh_mut(star) {
                    mesh.material.emissive = 0.05 + 3.6 * burns;
                }
            }
        }
        // The net comes down into the waist once the hall is closed.
        let there = if lit < 3 {
            0.0
        } else {
            ease((since - GROWS) / 4.0)
        };
        self.neon.run(scene, time, there);
        for (lines, iron) in self.nets {
            scene.set_visible(lines, there > 0.0);
            scene.set_visible(iron, there > 0.0);
            let mut turn = Quat::IDENTITY;
            if let Some(place) = scene.transform_mut(lines) {
                place.scale = Vec3::new(there, 0.2 + 0.8 * there, there).max(Vec3::splat(1e-3));
                turn = place.rotation;
            }
            if let Some(place) = scene.transform_mut(iron) {
                place.scale = Vec3::new(there, 0.2 + 0.8 * there, there).max(Vec3::splat(1e-3));
                place.rotation = turn;
            }
        }
    }
}

/// Hangs the window of room `k`, here and overhead.
fn sign(set: &mut Set<'_>, k: usize, figure: &Figure) -> Sign {
    let at = place(k);
    let local = Mat4::from_rotation_translation(at.rotation, at.position);
    let on = |p: Vec2, out: f32| Vec3::new(p.x, p.y, 0.0) * RADIUS * 0.80 + Vec3::Z * out;
    let mut iron = Parts::new();
    iron.add(&frame().mesh(), local);
    let mut brass = Parts::new();
    let mut light = Shape::default();
    for (j, line) in figure.lines.iter().enumerate() {
        let back: Vec<Vec3> = line.iter().map(|p| on(*p, 0.03)).collect();
        for pair in back.windows(2) {
            brass.stick(pair[0], pair[1], 0.021, 6);
        }
        let front: Vec<Vec3> = line.iter().map(|p| on(*p, 0.066)).collect();
        let hue = 0.02 + 0.33 * k as f32 + 0.02 * j as f32;
        light.tube(&front, hue, hue + 0.12);
    }
    let (mut stars, mut settings) = (Parts::new(), Parts::new());
    for (j, star) in figure.stars.iter().enumerate() {
        let size = 0.034 + 0.022 * ((j * 7 % 5) as f32 / 4.0);
        stars.bead(size, on(*star, 0.085), Quat::IDENTITY);
        eyelet(&mut settings, on(*star, 0.07), Vec3::Z, size + 0.016, 0.012);
    }
    let mut glass = Parts::new();
    glass.dial(
        Vec3::ZERO,
        Vec3::X * RADIUS,
        Vec3::Y * RADIUS,
        0.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let put = |parts: Parts| {
        let mut there = Parts::new();
        there.add(&parts.mesh(), local);
        there
    };
    let pane = StandardMaterial::from_hex([0x16306a, 0x6a3414, 0x4a2350][k])
        .with_roughness(0.16)
        .with_emissive(0.34)
        .with_rim(0.0)
        .transparent(0.88);
    let (green, gilt) = (set.skins.iron, set.skins.brass);
    let bright = StandardMaterial::from_hex(0xfff0d4)
        .with_emissive(0.05)
        .with_rim(0.0);
    let since = k + 1;
    set.lit(iron, green, "terminus-sign", since);
    set.lit(put(glass), pane, "terminus-sign-glass", since);
    brass.add(&settings.mesh(), Mat4::IDENTITY);
    set.lit(put(brass), gilt, "terminus-sign-brass", since);
    let mine = set.lit(put(stars), bright, "sign-stars", since);
    let theirs = crate::interact::kit::twin(set.scene, mine, bright).unwrap_or(mine);
    set.shadowless(theirs);
    let overhead = set.over[since.min(3)];
    set.scene.graph_mut().set_parent(theirs, Some(overhead));
    let still = Turns {
        round: Vec3::Z,
        seconds: 1e9,
    };
    let mut hang = |group: NodeId| {
        let mut neon = Neon::default();
        let node = neon.hang(set.scene, &light, 0.024, at, still);
        set.scene.graph_mut().set_parent(node, Some(group));
        neon
    };
    Sign {
        neon: hang(set.since[since.min(3)]),
        twin: hang(overhead),
        stars: [mine, theirs],
    }
}

/// Two cages, one in the other, of straight threads like the hall itself, with glass along each.
fn nets(set: &mut Set<'_>) -> ([(NodeId, NodeId); 2], Neon) {
    const THREADS: usize = 16;
    let high = OVER[3] - SPRING * 2.0;
    let mut neon = Neon::default();
    let middle = MIDDLE + Vec3::Y * OVER[3] * 0.5;
    let nets = [(0.62, 1.0_f32), (0.50, -1.0)].map(|(share, way)| {
        let (mut iron, mut light) = (Parts::new(), Shape::default());
        let long = high * 0.42;
        for k in 0..THREADS {
            let a = k as f32 / THREADS as f32 * TAU;
            let end = |a: f32, y: f32| Vec3::new(a.cos(), 0.0, a.sin()) * OUT * share + Vec3::Y * y;
            let (from, to) = (end(a, -long), end(a + way * 1.9, long));
            iron.stick(from, to, 0.03, 6);
            let into = |p: Vec3| p - p.with_y(0.0).normalize_or(Vec3::X) * 0.055;
            let points: Vec<Vec3> = (0..=10)
                .map(|j| into(from.lerp(to, j as f32 / 10.0)))
                .collect();
            let hue = if way > 0.0 { 0.0 } else { 0.55 };
            light.tube(&points, hue, hue + 0.45);
            for j in 0..=6 {
                stud(&mut iron, from.lerp(to, j as f32 / 6.0), 0.055);
            }
        }
        for (k, thick) in [
            (0.0, 0.05),
            (0.25, 0.022),
            (0.5, 0.05),
            (0.75, 0.022),
            (1.0, 0.05),
        ] {
            let y = -long + 2.0 * long * k;
            let r = end_radius(k) * OUT * share;
            iron.add(
                &relic::core::torus_mesh(r, thick, 6, 64),
                Mat4::from_rotation_translation(Quat::from_rotation_x(PI * 0.5), Vec3::Y * y),
            );
        }
        let black = set.skins.black;
        let iron = iron.spawn(set.scene, black, "vault-net", super::set::still(middle));
        set.shadowless(iron);
        let lines = neon.hang(
            set.scene,
            &light,
            0.045,
            Transform::from_translation(middle),
            Turns {
                round: Vec3::Y,
                seconds: 96.0 * way,
            },
        );
        neon.shine(set.scene, &light, 3, 22.0, 30.0);
        (lines, iron)
    });
    (nets, neon)
}

/// How far from the middle a thread of a net is at `k` of its length, by how far its ends are.
fn end_radius(k: f32) -> f32 {
    let half = 1.9_f32 * 0.5;
    let off = (2.0 * k - 1.0) * half.sin();
    (half.cos().powi(2) + off * off).sqrt()
}
