//! The walk-in safe on its mattresses, with the slide behind its round door, and the two lengths of
//! slide tube that the room models itself.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{Kind, Set, Skin, When};
use super::plan::{BACK, LIP, MOUTH, SAFE, SAFE_TOP};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zone::Collider;

/// Half the width of the safe, and the radius of its doorway.
const HALF: f32 = 1.16;
const DOORWAY: f32 = 0.93;
/// Inner radius of a slide.
const BORE: f32 = 0.85;
/// How high its mattresses are in the end.
const PILE: f32 = 0.31;
/// The hinge of the door.
const HINGE: Vec3 = Vec3::new(1.02, SAFE.y, SAFE.z + 0.06);
/// How much of either slide the room models: the rides' own begin after two metres, and soon after
/// that they bend away, through whatever would still be here.
const STUB: f32 = 2.4;
/// Where the reel stands.
pub const REEL: Vec3 = Vec3::new(0.0, 1.16, SAFE.z - 0.12);

/// The inside of a round tube from `a` to `b` along `Z`.
fn bore(parts: &mut Parts, a: Vec3, b: Vec3, radius: f32) {
    parts.sheet(40, 6, |u, v| {
        let turn = u * TAU;
        let at = a.lerp(b, v) + Vec3::new(turn.cos(), turn.sin(), 0.0) * radius;
        (at, [turn * radius, at.z])
    });
}

/// What stands still: the safe and its bed, the ends of the slides.
pub fn build(set: &mut Set) {
    let mut place = set.at(Mat4::IDENTITY, Kind::Sinks, When::Both);
    let (front, back) = (SAFE.z, BACK + 0.1);
    let depth = front - back;
    let middle = (front + back) * 0.5;
    let floor = 0.3;
    place.of(Skin::Iron, |parts| {
        let high = SAFE_TOP - floor;
        for side in [-1.0_f32, 1.0] {
            parts.block(
                Vec3::new(0.16, high, depth),
                0.03,
                Vec3::new(side * (HALF - 0.08), floor + high * 0.5, middle),
                Quat::IDENTITY,
            );
        }
        // The lower one stays under the bore.
        for y in [floor - 0.095, SAFE_TOP - 0.08] {
            parts.block(
                Vec3::new(HALF * 2.0, 0.16, depth),
                0.03,
                Vec3::new(0.0, y, middle),
                Quat::IDENTITY,
            );
        }
        // The front: a square plate with a round hole in it.
        parts.sheet(64, 3, |u, v| {
            let turn = -u * TAU;
            let way = Vec2::new(turn.cos(), turn.sin());
            let reach =
                (HALF / way.x.abs().max(1e-4)).min((SAFE_TOP - SAFE.y) / way.y.abs().max(1e-4));
            let r = DOORWAY + (reach - DOORWAY) * v;
            let at = SAFE + (way * r).extend(0.0);
            let y = at.y.clamp(floor, SAFE_TOP);
            (Vec3::new(at.x, y, front + 0.001), [at.x, y])
        });
        bore(parts, SAFE.with_z(front), MOUTH, DOORWAY);
        // Rivets round the edge.
        for k in 0..28_u8 {
            let t = f32::from(k) / 28.0 * 4.0;
            let (side, along) = (t as u32, t.fract() * 2.0 - 1.0);
            let (w, h) = (HALF - 0.07, high * 0.5 - 0.07);
            let centre = floor + high * 0.5;
            let at = match side {
                0 => Vec2::new(along * w, centre + h),
                1 => Vec2::new(w, centre - along * h),
                2 => Vec2::new(-along * w, centre - h),
                _ => Vec2::new(-w, centre + along * h),
            };
            parts.knob(
                Vec3::new(0.022, 0.022, 0.012),
                at.extend(front + 0.004),
                Quat::IDENTITY,
            );
        }
    });
    place.of(Skin::Brass, |parts| {
        hoop(parts, SAFE + Vec3::Z * 0.01, DOORWAY + 0.03, 0.028);
        for y in [0.55_f32, 1.9] {
            parts.rod(HINGE.with_y(y - 0.12), HINGE.with_y(y + 0.12), 0.045, 16);
        }
    });
    // Three mattresses as they are in the end, flat as biscuits under it and fat where they come out;
    // until then they are twice as high.
    let mut place = set.at(Mat4::IDENTITY, Kind::Gives, When::Both);
    place.of(Skin::Ticking, |parts| {
        for (k, (wide, deep, y)) in [
            (3.0_f32, 2.35_f32, 0.0_f32),
            (2.88, 2.25, 0.1),
            (2.75, 2.15, 0.2),
        ]
        .into_iter()
        .enumerate()
        {
            for top in [true, false] {
                parts.sheet(28, 24, |u, v| {
                    let (x, z) = ((u - 0.5) * wide, (0.5 - v) * deep);
                    let edge = (1.0 - (2.0 * u - 1.0).abs()).min(1.0 - (2.0 * v - 1.0).abs());
                    let round = (edge * 9.0).min(1.0).sqrt();
                    let out = ((x.abs() - HALF).max(z - 0.72) / 0.3).clamp(0.0, 1.0);
                    let fat = 0.044 + 0.028 * out;
                    let tuft = 0.012 * (x * 14.0).sin() * (z * 14.0).sin() * out;
                    let half = fat * round + tuft * round;
                    let side = if top { 1.0 } else { -1.0 };
                    let twist = Quat::from_rotation_y([0.05, -0.06, 0.02][k]);
                    let own = Vec3::new(if top { x } else { -x }, 0.0, z);
                    let at = twist * own + Vec3::new(0.0, y + 0.052 + side * half, middle + 0.28);
                    (at, [x, z])
                });
            }
        }
    });
    let solid = |low: Vec3, high: Vec3| Collider::aabb(low, high);
    set.solid.extend([
        // Up onto the mattresses in two steps, and into the doorway.
        solid(
            Vec3::new(-1.4, 0.0, back),
            Vec3::new(1.4, 0.16, front + 0.62),
        ),
        solid(
            Vec3::new(-1.25, 0.0, back),
            Vec3::new(1.25, 0.3, front + 0.4),
        ),
        solid(
            Vec3::new(-HALF, 0.3, back),
            Vec3::new(-0.78, SAFE_TOP, front),
        ),
        solid(Vec3::new(0.78, 0.3, back), Vec3::new(HALF, SAFE_TOP, front)),
        solid(
            Vec3::new(-HALF, 2.12, back),
            Vec3::new(HALF, SAFE_TOP, front),
        ),
    ]);
}

/// The barrier that is the shut door.
pub fn shut() -> Collider {
    Collider::aabb(
        Vec3::new(-0.8, 0.3, SAFE.z - 0.25),
        Vec3::new(0.8, 2.5, SAFE.z + 0.12),
    )
}

/// The barrier that is the mattresses before anything has landed on them: nobody gets up there.
pub fn pile() -> Collider {
    Collider::aabb(
        Vec3::new(-1.4, 0.0, BACK + 0.1),
        Vec3::new(1.4, PILE + super::state::PROUD, SAFE.z + 0.62),
    )
}

/// The slides' own plastic at both ends.
pub fn slides(scene: &mut Scene, material: StandardMaterial) -> NodeId {
    let mut tube = Parts::new();
    bore(
        &mut tube,
        MOUTH + Vec3::Z * 0.02,
        MOUTH - Vec3::Z * STUB,
        BORE,
    );
    let lip = LIP + Vec3::Z * 0.0;
    bore(&mut tube, LIP + Vec3::Z * STUB, lip - Vec3::Z * 0.12, BORE);
    for (at, z) in [(MOUTH, 0.02_f32), (LIP, -0.12)] {
        hoop(&mut tube, at + Vec3::Z * z, BORE + 0.035, 0.036);
    }
    // The outside of the length that sticks out of the wall.
    tube.sheet(40, 1, |u, v| {
        let turn = -u * TAU;
        let at = lip + Vec3::Z * (0.05 - 0.17 * v);
        let out = Vec3::new(turn.cos(), turn.sin(), 0.0) * (BORE + 0.07);
        (at + out, [turn, v])
    });
    tube.spawn(
        scene,
        material,
        "hotel-slides",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}

/// The door and the reel.
#[derive(Clone, Debug)]
pub struct Vault {
    door: [NodeId; 2],
    wheel: NodeId,
    /// The reel in the doorway.
    pub reel: Vec<NodeId>,
    /// What goes down with it when something lands on it, and what gives under it.
    pub sinks: Vec<NodeId>,
    pub gives: Vec<NodeId>,
}

/// Builds what moves.
pub fn vault(scene: &mut Scene, stuff: &Stuff) -> Vault {
    let steel = stuff.metal(0x6b6f74, 0.32);
    let brass = stuff.metal(0xc79a4b, 0.25);
    let at = Pose3::new(HINGE, Quat::IDENTITY);
    let axis = Vec3::new(-HINGE.x, 0.0, 0.0);
    let turn = Quat::from_rotation_x(FRAC_PI_2);
    let mut plug = Parts::new();
    plug.turned(
        &[
            (0.001, -0.3),
            (0.74, -0.3),
            (0.76, -0.28),
            (0.80, -0.12),
            (0.86, -0.1),
            (0.88, 0.0),
            (0.98, 0.0),
            (1.0, 0.02),
            (1.0, 0.07),
            (0.98, 0.09),
            (0.70, 0.10),
            (0.68, 0.075),
            (0.36, 0.075),
            (0.34, 0.11),
            (0.001, 0.12),
        ],
        56,
        axis,
        turn,
    );
    let mut trim = Parts::new();
    for k in 0..12_u8 {
        // Bolts, out all round.
        let a = f32::from(k) / 12.0 * TAU;
        let way = Vec3::new(a.cos(), a.sin(), 0.0);
        trim.rod(
            axis + way * 0.7 - Vec3::Z * 0.2,
            axis + way * 0.84 - Vec3::Z * 0.2,
            0.035,
            12,
        );
        trim.knob(
            Vec3::splat(0.022),
            axis + way * 0.84 + Vec3::Z * 0.095,
            Quat::IDENTITY,
        );
    }
    hoop(&mut trim, axis + Vec3::Z * 0.1, 0.52, 0.02);
    // The dial, off the middle.
    trim.turned(
        &[
            (0.11, 0.0),
            (0.11, 0.02),
            (0.06, 0.03),
            (0.055, 0.07),
            (0.001, 0.075),
        ],
        28,
        axis + Vec3::new(0.0, 0.42, 0.09),
        turn,
    );
    trim.block(
        Vec3::new(0.2, 0.18, 0.06),
        0.02,
        Vec3::new(-0.06, 0.0, 0.02),
        Quat::IDENTITY,
    );
    let mut wheel = Parts::new();
    wheel
        .ring(Vec3::Z * 0.09, Vec3::Z, 0.25, 0.017)
        .rod(Vec3::ZERO, Vec3::Z * 0.1, 0.03, 16);
    for k in 0..5_u8 {
        let a = f32::from(k) / 5.0 * TAU;
        let way = Vec3::new(a.cos(), a.sin(), 0.0);
        wheel
            .rod(Vec3::Z * 0.09, way * 0.33 + Vec3::Z * 0.09, 0.012, 10)
            .knob(
                Vec3::splat(0.026),
                way * 0.34 + Vec3::Z * 0.09,
                Quat::IDENTITY,
            );
    }
    let door = [
        plug.spawn(scene, steel, "safe-door", at),
        trim.spawn(scene, brass, "safe-door-brass", at),
    ];
    let wheel = wheel.spawn(scene, brass, "safe-wheel", at);

    // The reel on a stand, as in a museum: two flanges of a rim, a hub and five spokes, with the film
    // between them.
    let mut tin = Parts::new();
    for z in [-0.021_f32, 0.021] {
        let ring = [(0.185, 0.02), (0.045, 0.034)];
        for (inner, wide) in ring {
            let outer = inner + wide;
            tin.turned(
                &[
                    (inner, -0.002),
                    (outer, -0.002),
                    (outer, 0.002),
                    (inner, 0.002),
                    (inner, -0.002),
                ],
                48,
                Vec3::Z * z,
                turn,
            );
        }
        tin.ring(Vec3::Z * z, Vec3::Z, 0.206, 0.0055);
        for k in 0..5_u8 {
            let a = f32::from(k) / 5.0 * TAU + 0.3;
            let way = Vec3::new(a.cos(), a.sin(), 0.0);
            tin.block(
                Vec3::new(0.12, 0.036, 0.0036),
                0.001,
                way * 0.132 + Vec3::Z * z,
                Quat::from_rotation_z(a),
            );
        }
    }
    tin.rod(Vec3::Z * -0.03, Vec3::Z * 0.03, 0.03, 20)
        .rod(Vec3::NEG_Y * 0.2, Vec3::NEG_Y * 0.78, 0.018, 12)
        .turned(
            &[
                (0.001, -0.86),
                (0.15, -0.86),
                (0.15, -0.84),
                (0.04, -0.80),
                (0.02, -0.76),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    let mut film = Parts::new();
    film.turned(
        &[
            (0.05, -0.016),
            (0.172, -0.016),
            (0.172, 0.016),
            (0.05, 0.016),
        ],
        40,
        Vec3::ZERO,
        turn,
    );
    let there = Pose3::new(REEL, Quat::from_rotation_y(0.35));
    let reel = vec![
        tin.spawn(scene, stuff.metal(0xd8a93e, 0.24), "reel", there),
        film.spawn(scene, stuff.plastic(0x7c1f14), "reel-film", there),
    ];
    Vault {
        door,
        wheel,
        reel,
        sinks: Vec::new(),
        gives: Vec::new(),
    }
}

impl Vault {
    /// Puts the door where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        // It flies open, hits its stop and comes back a little.
        let k = hotel.safe;
        let t = (k * 2.6).min(1.0);
        let bounce = ((k - 0.38).max(0.0) * 13.0).sin() * (1.0 - k).powi(2) * 0.5;
        let swing = Quat::from_rotation_y(2.1 * t * (1.6 - 0.6 * t) - bounce);
        let down = Vec3::Y * hotel.proud();
        for node in &self.sinks {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_position(down);
            }
        }
        for node in &self.gives {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_scale(Vec3::new(1.0, 1.0 + down.y / PILE, 1.0));
            }
        }
        for node in &self.reel {
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_position(REEL + down);
            }
        }
        for node in self.door {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(HINGE + down);
                node.set_rotation(swing);
            }
        }
        if let Some(mut node) = scene.node_mut_by_id(self.wheel) {
            node.set_position(HINGE + down + swing * Vec3::new(-HINGE.x, 0.0, 0.11));
            node.set_rotation(swing * Quat::from_rotation_z(k * 7.0));
        }
    }
}

/// A big ring round the `Z` axis at `at` that is round from close by.
fn hoop(parts: &mut Parts, at: Vec3, radius: f32, thick: f32) {
    let profile: Vec<(f32, f32)> = (0..=10_u8)
        .map(|k| {
            let a = f32::from(k) / 10.0 * std::f32::consts::TAU;
            (radius + thick * a.cos(), thick * a.sin())
        })
        .collect();
    parts.turned(
        &profile,
        72,
        at,
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    );
}
