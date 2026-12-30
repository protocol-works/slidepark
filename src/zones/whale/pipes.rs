//! The pipe run along the back wall: from the riser and its valve to the spray ring round the
//! mouth of the slide, with three lengths missing. What one of those is like is in [`length`],
//! how it goes in, in [`fit`], how the player draws it home, in [`draw`], and what lifts and holds
//! it, in [`rig`].

pub mod draw;
mod dust;
pub mod fit;
mod length;
pub mod rig;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch};
use super::{BACK_X, MOUTH, Set, TUBE, WALL_Z, slides};
use crate::interact::kit::Parts;
use crate::zone::Collider;
pub use length::{SEEN, fittings, length, marks, water};

/// Height and depth of the run, and the radius of the pipe.
pub const RUN: (f32, f32) = (1.15, -WALL_Z + 0.52);
pub const PIPE: f32 = 0.11;
/// The middles of the three gaps, from the valve to the slide, and half of one's length.
pub const GAPS: [f32; 3] = [8.4, 3.4, -1.9];
pub const HALF: f32 = 0.60;
/// Where the water comes up, and the hand wheel of its valve.
const RISER: f32 = 11.6;
pub const WHEEL: Vec3 = Vec3::new(RISER, 1.42, RUN.1 + 0.36);
/// Where the run turns up beside the slide.
const TURN: f32 = -4.75;

/// A point on the run at `x`.
pub fn on(x: f32) -> Vec3 {
    Vec3::new(x, RUN.0, RUN.1)
}

/// The middle of the lip the ring goes round.
pub fn lip() -> Vec3 {
    Vec3::new(BACK_X, MOUTH, -WALL_Z + slides::PROUD)
}

/// A flange about the X axis at `at`, with its bolts if it is made up.
pub fn flange(body: &mut Batch, bolts: Option<&mut Batch>, at: Vec3, turn: Quat) {
    let disc = kit::lathe(
        &[
            (PIPE, -0.011),
            (0.180, -0.011),
            (0.185, -0.006),
            (0.185, 0.006),
            (0.180, 0.011),
            (PIPE, 0.011),
        ],
        28,
    );
    body.at(&disc, at, turn * Quat::from_rotation_z(-FRAC_PI_2));
    if let Some(bolts) = bolts {
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            let p = at + turn * Vec3::new(0.0, a.cos() * 0.150, a.sin() * 0.150);
            let x = turn * Vec3::X;
            bolts.rod(p - x * 0.034, p + x * 0.034, 0.0075, 8);
            bolts.rod(p - x * 0.024, p - x * 0.011, 0.0135, 6);
            bolts.rod(p + x * 0.011, p + x * 0.024, 0.0135, 6);
        }
    }
}

/// Builds the fixed part of the run. Returns the valve's wheel.
pub fn build(set: &mut Set<'_, '_>) -> NodeId {
    // Between two gaps it is a piece by itself: each is knocked about as the water comes to it.
    let mut pieces: [Batch; 4] = std::array::from_fn(|_| Batch::new());
    let (mut bolts, mut steel, mut caps) = (Batch::new(), Batch::new(), Batch::new());
    // The straight lengths between the gaps, and where they start and stop.
    let ends = [
        RISER - 0.34,
        GAPS[0] + HALF,
        GAPS[0] - HALF,
        GAPS[1] + HALF,
        GAPS[1] - HALF,
        GAPS[2] + HALF,
        GAPS[2] - HALF,
        TURN + 0.30,
    ];
    for (pair, pipe) in ends.as_chunks::<2>().0.iter().zip(&mut pieces) {
        let [a, b] = *pair;
        pipe.at(
            &kit::hollow(PIPE, 0.008, a - b, 32),
            on((a + b) * 0.5),
            Quat::IDENTITY,
        );
    }
    for (k, x) in ends[1..7].iter().enumerate() {
        let way = if k % 2 == 0 { 1.0 } else { -1.0 };
        let piece = &mut pieces[k.div_ceil(2)];
        flange(piece, None, on(x + way * 0.012), Quat::IDENTITY);
    }
    // A coupling half way along the longer lengths.
    for (x, piece) in [5.3_f32, 0.2, -3.4].into_iter().zip(&mut pieces[1..]) {
        for dx in [-0.012_f32, 0.012] {
            flange(
                piece,
                (dx > 0.0).then_some(&mut bolts),
                on(x + dx),
                Quat::IDENTITY,
            );
        }
    }
    let [pipe, .., last] = &mut pieces;
    // The bend up from the ground, with the valve in the riser.
    let foot = Vec3::new(RISER, 0.0, RUN.1);
    let mut bend = Parts::new();
    let corner: Vec<Vec3> = (0..=8)
        .map(|k| {
            let a = FRAC_PI_2 * k as f32 / 8.0;
            on(RISER - 0.34) + Vec3::new(0.34 * a.sin(), -0.34 * (1.0 - a.cos()), 0.0)
        })
        .collect();
    pipe.add(&kit::wire(&corner, PIPE, 32), Mat4::IDENTITY);
    bend.rod(foot, foot.with_y(0.42), PIPE, 32);
    pipe.parts(bend);
    let up = Quat::from_rotation_z(FRAC_PI_2);
    flange(pipe, Some(&mut bolts), foot.with_y(0.43), up);
    flange(pipe, Some(&mut bolts), foot.with_y(0.80), up);
    for dx in [-0.012_f32, 0.012] {
        flange(
            pipe,
            (dx > 0.0).then_some(&mut bolts),
            on(RISER - 0.34 + dx),
            Quat::IDENTITY,
        );
    }
    pipe.at(
        &kit::lathe(&[(0.30, 0.0), (0.30, 0.02), (0.16, 0.05), (PIPE, 0.06)], 40),
        foot,
        Quat::IDENTITY,
    );
    // Six floor anchor bolts around the riser base flange.
    for k in 0..6 {
        let a = (k as f32 + 0.5) / 6.0 * TAU;
        let p = foot + Vec3::new(a.cos() * 0.24, 0.02, a.sin() * 0.24);
        bolts.rod(p, p + Vec3::Y * 0.005, 0.022, 8);
        bolts.rod(p + Vec3::Y * 0.005, p + Vec3::Y * 0.024, 0.014, 6);
    }
    valve(pipe, &mut bolts, &mut steel, foot.with_y(0.615));

    // Up beside the slide, over and into the ring of jets.
    let mut rise = Parts::new();
    let ring_at = lip() + Vec3::Z * 0.05;
    let ring = TUBE + 0.165;
    let top = ring_at + Vec3::new(ring * 0.60_f32.cos(), ring * 0.60_f32.sin(), 0.0);
    let elbow: Vec<Vec3> = [
        on(TURN + 0.30),
        on(TURN + 0.12),
        on(TURN) + Vec3::new(0.0, 0.10, 0.0),
        Vec3::new(TURN, 1.55, RUN.1 + 0.06),
        Vec3::new(TURN - 0.06, 1.80, ring_at.z - 0.02),
        top + Vec3::new(0.16, 0.06, 0.0),
        top,
    ]
    .to_vec();
    rise.bent(&elbow, 0.062, 14);
    last.parts(rise);
    last.at(
        &kit::lathe(&[(PIPE, -0.03), (PIPE, 0.0), (0.062, 0.07)], 32),
        on(TURN + 0.31),
        Quat::from_rotation_z(FRAC_PI_2),
    );
    let mut hoop = Parts::new();
    let arc: Vec<Vec3> = (0..=30)
        .map(|k| {
            let a = -0.35 + (PI + 0.70) * k as f32 / 30.0;
            ring_at + Vec3::new(a.cos() * ring, a.sin() * ring, 0.0)
        })
        .collect();
    hoop.add(&kit::wire(&arc, 0.030, 10), Mat4::IDENTITY);
    for end in [arc.first(), arc.last()].into_iter().flatten() {
        hoop.egg(Vec3::splat(0.036), *end, Quat::IDENTITY);
    }
    last.parts(hoop);
    for (from, way) in jets() {
        steel.rod(from - way * 0.055, from, 0.011, 10);
        steel.rod(from - way * 0.022, from - way * 0.004, 0.016, 6);
    }
    for a in [0.35_f32, FRAC_PI_2, PI - 0.35] {
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        steel.block(
            Vec3::new(0.05, 0.10, 0.012),
            0.003,
            ring_at + out * (TUBE + 0.09) - Vec3::Z * 0.04,
            Quat::from_rotation_z(a - FRAC_PI_2),
        );
    }

    // Brackets: a strut and a split ring every couple of metres.
    for x in [10.2_f32, 7.3, 6.6, 4.6, 2.2, 1.6, -0.7, -3.1, -4.2] {
        let p = on(x);
        steel.block(
            Vec3::new(0.05, 0.05, 0.40),
            0.006,
            Vec3::new(x, RUN.0 - PIPE - 0.035, -WALL_Z + 0.22),
            Quat::IDENTITY,
        );
        steel.block(
            Vec3::new(0.09, 0.30, 0.012),
            0.003,
            Vec3::new(x, RUN.0 - PIPE - 0.08, -WALL_Z + 0.012),
            Quat::IDENTITY,
        );
        let mut hoop = Parts::new();
        hoop.ring(p, Vec3::X, PIPE + 0.008, 0.0065);
        steel.parts(hoop);
        let lean = Quat::from_rotation_x(0.75);
        steel.block(
            Vec3::new(0.04, 0.34, 0.012),
            0.003,
            Vec3::new(x, RUN.0 - PIPE - 0.19, -WALL_Z + 0.15),
            lean,
        );
    }
    // The bare ends of every gap are closed in the same polythene and tape.
    for x in GAPS {
        for side in [-1.0_f32, 1.0] {
            let p = on(x + side * (HALF - 0.001));
            let hood = kit::lathe(
                &[(0.0, -0.004), (PIPE - 0.004, -0.002), (PIPE - 0.002, 0.0)],
                36,
            );
            caps.at(&hood, p, Quat::from_rotation_z(side * FRAC_PI_2));
        }
    }
    let grey = set
        .mats
        .fibre
        .with_color_hex(0xb9bfc0)
        .with_uv_scale(0.8, 0.8);
    for piece in pieces {
        set.single(piece, grey, "pipe-run", true);
    }
    set.trim(bolts, set.mats.galv, "pipe-bolts");
    set.trim(steel, set.mats.galv, "pipe-steel");
    set.trim(caps, set.stuff.plastic(0x16181a), "pipe-caps");

    // The screw holes over every gap, the same three times, where a plate once hung or will.
    let mut holes = Batch::new();
    for x in GAPS {
        for (dx, dy) in [
            (-0.21_f32, 0.085_f32),
            (0.21, 0.085),
            (-0.21, -0.085),
            (0.21, -0.085),
        ] {
            let p = Vec3::new(x + dx, plate_y() + dy, -WALL_Z + 0.001);
            holes.rod(p, p + Vec3::Z * 0.004, 0.0055, 10);
        }
    }
    set.trim(holes, set.stuff.matt(0xa8321f), "plate-plugs");

    // The wheel, on a spindle towards the room.
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, 0.155, 0.0135);
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        wheel.bent(
            &[d * 0.02, d * 0.08 - Vec3::Z * 0.012, d * 0.152],
            0.0075,
            8,
        );
        wheel.add(
            &sphere_mesh(0.019, 8, 12),
            Mat4::from_translation(d * 0.158 + Vec3::Z * 0.002),
        );
    }
    wheel.rod(Vec3::Z * -0.02, Vec3::Z * 0.022, 0.028, 18);
    wheel.rod(Vec3::Z * 0.020, Vec3::Z * 0.034, 0.014, 6);
    let wheel = set.scene.add(
        Mesh::new(Geometry::custom(wheel.mesh()), set.stuff.paint(0xb8281c))
            .with_name("valve-wheel")
            .with_position(WHEEL),
    );
    set.probe_lit.push(wheel);

    // Solid all along, so that nobody climbs the wall by it.
    set.colliders.push(Collider::aabb(
        Vec3::new(TURN - 0.1, RUN.0 - 0.35, -WALL_Z),
        Vec3::new(RISER + 0.3, RUN.0 + PIPE, RUN.1 + PIPE),
    ));
    set.colliders.push(Collider::aabb(
        Vec3::new(RISER - 0.22, 0.0, -WALL_Z),
        Vec3::new(RISER + 0.22, 1.62, RUN.1 + 0.30),
    ));
    set.colliders.push(Collider::aabb(
        Vec3::new(TURN - 0.12, RUN.0, -WALL_Z),
        Vec3::new(TURN + 0.12, 2.1, RUN.1 + 0.36),
    ));
    wheel
}

/// Height of the middle of the plates that name the lengths.
pub fn plate_y() -> f32 {
    RUN.0 + 0.48
}

/// A gate valve standing in the riser, its spindle towards the room.
fn valve(pipe: &mut Batch, bolts: &mut Batch, steel: &mut Batch, at: Vec3) {
    pipe.at(
        &kit::lathe(
            &[
                (PIPE, -0.18),
                (0.135, -0.12),
                (0.165, -0.03),
                (0.165, 0.03),
                (0.135, 0.12),
                (PIPE, 0.18),
            ],
            40,
        ),
        at,
        Quat::IDENTITY,
    );
    // The bonnet leans up and out to the wheel.
    let out = (WHEEL - at).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    let long = (WHEEL - at).length();
    pipe.at(
        &kit::lathe(
            &[
                (0.10, 0.05),
                (0.10, 0.19),
                (0.145, 0.20),
                (0.145, 0.24),
                (0.06, 0.26),
                (0.05, long - 0.22),
                (0.034, long - 0.20),
                (0.034, long - 0.17),
                (0.0, long - 0.17),
            ],
            32,
        ),
        at,
        turn,
    );
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let p = at + turn * Vec3::new(a.cos() * 0.122, 0.2, a.sin() * 0.122);
        bolts.rod(p - out * 0.012, p + out * 0.055, 0.008, 6);
    }
    // Cast bevel-gearbox housing at the top of the bonnet where the angled stem turns into the
    // horizontal wheel spindle.
    let box_at = WHEEL - Vec3::Z * 0.082;
    pipe.cuboid(Vec3::new(0.082, 0.082, 0.076), box_at, Quat::IDENTITY);
    pipe.at(
        &kit::lathe(&[(0.038, 0.0), (0.038, 0.016), (0.024, 0.022)], 12),
        box_at + Vec3::Z * 0.036,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    for (dx, dy) in [
        (-0.028_f32, -0.028_f32),
        (0.028, -0.028),
        (-0.028, 0.028),
        (0.028, 0.028),
    ] {
        let p = box_at + Vec3::new(dx, dy, 0.036);
        bolts.rod(p, p + Vec3::Z * 0.010, 0.006, 6);
    }
    let mut spindle = Parts::new();
    spindle.rod(at + out * (long - 0.20), box_at, 0.012, 12);
    spindle.rod(box_at + Vec3::Z * 0.036, WHEEL, 0.012, 12);
    steel.parts(spindle);
}

/// Where the jets of the ring leave their nozzles, and which way.
pub fn jets() -> impl Iterator<Item = (Vec3, Vec3)> {
    (0..7).map(|k| {
        let a = 0.12 + (PI - 0.24) * k as f32 / 6.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let at = lip() + out * (TUBE + 0.085) + Vec3::Z * 0.055;
        // Just over the lip, then the water falls the rest of the way.
        let way = (Vec3::NEG_Z * 0.56 - out).normalize();
        (at + way * 0.04, way)
    })
}

/// The first mesh of `batch`, which is small enough to be one.
pub fn whole(batch: Batch) -> MeshData {
    batch
        .finish()
        .into_iter()
        .next()
        .unwrap_or_else(|| MeshData::new(Vec::new(), Vec::new()))
}
