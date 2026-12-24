//! The clocks: a great round face of brass and glass in the arch at either end of the room. A hand goes round once in
//! everybody's time. What of it has gone by is lit, and two bands of enamel say when the shutter is up and when the
//! bridge is down.

use std::f32::consts::{PI, TAU};

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::mats::Mats;
use super::{Works, put};
use crate::interact::kit::{Parts, plain};
use crate::zones::yous::plan::{ARCH, HALF, Side};
use crate::zones::yous::state::{LASTS, Yous};

/// Stones round it: a second each.
const STONES: usize = LASTS as usize;
/// Where the bands of the shutter and of the bridge are.
const BANDS: [f32; 2] = [ARCH - 0.30, ARCH - 0.62];

pub struct Clock {
    stones: NodeId,
    bands: NodeId,
    hands: [NodeId; 2],
    told: Option<Told>,
}

/// What is on it now.
#[derive(Clone, Copy, PartialEq)]
struct Told {
    gone: usize,
    side: Side,
    opens: [bool; STONES],
    downs: [bool; STONES],
}

/// How wide a piece of a band is before it is stretched, in metres.
const BAND_WIDE: f32 = 0.7;

/// Which way the twelve is for `side` on the clock at the end `k`: over whoever looks at it, as a part of a turn to the
/// right of the pink one's.
fn top(k: usize, side: Side) -> f32 {
    let right = side as u8 as f32 * 0.25;
    if k == 0 { right } else { -right }
}

/// From a face with its twelve along `Y`, seen along its `-Z`, to the one at the end `k`, turned to the right by a part
/// of a round.
fn face(k: usize, round: f32) -> Mat4 {
    let (turn, z) = if k == 0 { (0.0, -HALF.z) } else { (PI, HALF.z) };
    Mat4::from_rotation_translation(Quat::from_rotation_y(turn), Vec3::Z * z)
        * Mat4::from_rotation_z(-round * TAU)
}

/// A piece of a ring: from `from` to `to` metres out, over the angle `wide`, with its front at `z`.
fn arc(from: f32, to: f32, wide: f32, z: f32) -> MeshData {
    let mut parts = Parts::new();
    let at = |r: f32, a: f32, z: f32| Vec3::new(r * a.sin(), r * a.cos(), z);
    parts.sheet(4, 1, |u, v| {
        let (r, a) = (from + (to - from) * v, (u - 0.5) * wide);
        (at(r, a, z), [u * wide * r, v * (to - from)])
    });
    for (r, flip) in [(to, false), (from, true)] {
        parts.sheet(4, 1, |u, v| {
            let u = if flip { 1.0 - u } else { u };
            (
                at(r, (u - 0.5) * wide, z * (1.0 - v)),
                [u * wide * r, z * v],
            )
        });
    }
    for side in [-0.5_f32, 0.5] {
        parts.sheet(1, 1, |u, v| {
            let u = if side < 0.0 { 1.0 - u } else { u };
            (
                at(from + (to - from) * u, side * wide, z * v),
                [u * (to - from), z * v],
            )
        });
    }
    parts.mesh()
}

/// A second of a round.
const SECOND: f32 = TAU / STONES as f32;

impl Clock {
    pub fn new(works: &mut Works<'_>, m: &Mats) -> Self {
        let enamel = StandardMaterial::new([1.0; 3], 0.0, 0.16)
            .with_clearcoat(0.6, 0.06)
            .with_rim(0.0);
        let stone = arc(ARCH + 0.08, ARCH + 0.62, SECOND - 0.006, 0.06);
        let mut mesh = InstancedMesh::new(Geometry::custom(stone), enamel, STONES * 2)
            .with_name("yous-clock")
            .with_pickable(false);
        for i in 0..STONES * 2 {
            mesh.set_matrix_at(
                i,
                face(i / STONES, ((i % STONES) as f32 + 0.5) / STONES as f32),
            );
        }
        let stones = works.crowd(mesh);
        // Bands stay out of sight until there is something to say.
        let mut band = Parts::new();
        band.cuboid(
            Vec3::new(BAND_WIDE, 0.22, 0.05),
            Vec3::Z * 0.03,
            Quat::IDENTITY,
        );
        let mesh = InstancedMesh::new(Geometry::custom(band.mesh()), enamel, STONES * 4)
            .with_name("yous-bands")
            .with_pickable(false)
            .with_cast_shadow(false);
        let bands = works.crowd(mesh);

        // The frame of the glass: a ring, twelve bars that end short of the middle, and what holds the hand.
        let mut frame = Parts::new();
        frame.ring(Vec3::Z * 0.02, Vec3::Z, ARCH - 0.80, 0.022);
        frame.ring(Vec3::Z * 0.02, Vec3::Z, 0.62, 0.035);
        for k in 0..12 {
            let way = Quat::from_rotation_z(k as f32 * TAU / 12.0) * Vec3::Y;
            let from = if k % 3 == 0 { 0.62 } else { ARCH - 0.80 };
            frame.rod(
                way * from + Vec3::Z * 0.02,
                way * ARCH + Vec3::Z * 0.02,
                0.026,
                8,
            );
        }
        frame.cone(Vec3::ZERO, Vec3::Z * 0.10, 0.62, 0.50, 40);
        let frame = frame.mesh();
        // The hand: a long blade with a ring near its end, and a weight behind the middle.
        let mut hand = Parts::new();
        for front in [true, false] {
            hand.sheet(2, 12, |u, v| {
                let u = if front { u } else { 1.0 - u };
                let y = -1.1 + (ARCH + 0.02) * v + 1.1 * v;
                let half = 0.17 - 0.115 * v;
                (
                    Vec3::new((u - 0.5) * 2.0 * half, y, if front { 0.17 } else { 0.14 }),
                    [u * half * 2.0, y],
                )
            });
        }
        hand.cone(Vec3::Z * 0.09, Vec3::Z * 0.24, 0.30, 0.16, 32);
        hand.egg(
            Vec3::new(0.28, 0.28, 0.05),
            Vec3::new(0.0, -1.1, 0.155),
            Quat::IDENTITY,
        );
        hand.ring(Vec3::new(0.0, ARCH - 1.15, 0.155), Vec3::Z, 0.26, 0.035);
        let hand = hand.mesh();
        let red = plain(0xc8_2f_2a, 0.28, 0.0)
            .with_clearcoat(0.7, 0.07)
            .with_double_sided(true)
            .with_rim(0.0);
        let hands = [0, 1].map(|k| {
            let node = works.mover(frame.clone(), m.brass, "yous-face");
            let (_, turn, at) = face(k, 0.0).to_scale_rotation_translation();
            put(works.scene, node, at, turn);
            works.mover(hand.clone(), red, "yous-hand")
        });
        Self {
            stones,
            bands,
            hands,
            told: None,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, yous: &Yous) {
        let side = yous.side;
        let now = (yous.seconds() / LASTS).clamp(0.0, 1.0);
        for (k, node) in self.hands.iter().enumerate() {
            let (_, turn, at) = face(k, now + top(k, side)).to_scale_rotation_translation();
            put(scene, *node, at, turn);
        }
        let told = Told {
            gone: ((now * STONES as f32) as usize).min(STONES),
            side,
            opens: yous.opens,
            downs: yous.downs,
        };
        if self.told == Some(told) {
            return;
        }
        self.told = Some(told);
        // What is gone is lit, in the same light whoever's turn it is.
        let lit = srgb_to_linear(hex_rgb(0xff_d2_8a)).map(|c| c * 2.2);
        let plain = srgb_to_linear(hex_rgb(0xea_ea_e2));
        let place = |i: usize| (i % STONES) as f32 / STONES as f32;
        if let Some(mesh) = scene.instanced_mesh_mut(self.stones) {
            for i in 0..STONES * 2 {
                let gone = (place(i) - top(i / STONES, side)).rem_euclid(1.0) * STONES as f32;
                mesh.set_color_at(
                    i,
                    if gone + 0.01 < told.gone as f32 {
                        lit
                    } else {
                        plain
                    },
                );
            }
        }
        let colours = [Side::Pink, Side::Green].map(|side| srgb_to_linear(hex_rgb(side.colour())));
        if let Some(mesh) = scene.instanced_mesh_mut(self.bands) {
            for i in 0..STONES * 4 {
                let (kind, second) = (i / (STONES * 2), i % STONES);
                let there = if kind == 0 { told.opens } else { told.downs }[second];
                let out = Vec3::new(0.0, BANDS[kind], 0.0);
                let end = (i / STONES) % 2;
                let round = (second as f32 + 0.5) / STONES as f32 + top(end, side);
                // A band is made for no radius in particular: it is as wide as it is far out.
                let wide = if there {
                    BANDS[kind] * (SECOND * 0.5).tan() * 2.0 / BAND_WIDE
                } else {
                    0.0
                };
                let size = if there {
                    Vec3::new(wide, 1.0, 1.0)
                } else {
                    Vec3::splat(1e-4)
                };
                let at = face(end, round) * Mat4::from_translation(out) * Mat4::from_scale(size);
                mesh.set_matrix_at(i, at);
                mesh.set_color_at(i, colours[kind]);
            }
        }
    }
}
