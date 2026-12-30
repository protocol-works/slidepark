//! The guard's high chair: painted timber, four splayed legs, rungs with non-slip treads,
//! steel joint brackets, and a seat at shoulder height.

use relic::prelude::*;

use super::junk::Piles;
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// Where the guard's high chair stands.
const PERCH: Vec3 = Vec3::new(8.2, 0.0, 6.85);

/// Builds the guard's high chair into `piles` and adds its colliders.
pub(super) fn build(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let white = &mut piles.white;
    let (seat, foot, top) = (1.28, 0.44, 0.3);
    let leg = |sx: f32, sz: f32, y: f32| {
        let w = foot + (top - foot) * (y / seat);
        PERCH + Vec3::new(sx * w, y, sz * w)
    };
    let beam = |parts: &mut Parts, a: Vec3, b: Vec3, size: Vec2| {
        let long = (b - a).length();
        let along = Quat::from_rotation_arc(Vec3::Y, (b - a) / long);
        parts.block(Vec3::new(size.x, long, size.y), 0.007, (a + b) * 0.5, along);
    };
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            let up = if sz > 0.0 { 2.05 } else { 1.56 };
            let head = leg(sx, sz, seat);
            beam(white, leg(sx, sz, 0.0), head, Vec2::splat(0.06));
            beam(white, head, head + Vec3::Y * (up - seat), Vec2::splat(0.06));
        }
        beam(
            white,
            leg(sx, -1.0, 0.95),
            leg(sx, 1.0, 0.95),
            Vec2::new(0.03, 0.06),
        );
        beam(
            white,
            leg(sx, -1.0, 0.1),
            leg(sx, 1.0, 0.95),
            Vec2::new(0.025, 0.05),
        );
        let arm = PERCH + Vec3::new(sx * top, 1.58, 0.0);
        white.block(Vec3::new(0.09, 0.028, 0.74), 0.01, arm, Quat::IDENTITY);
    }
    for y in [0.28, 0.56, 0.84] {
        beam(
            white,
            leg(-1.0, -1.0, y),
            leg(1.0, -1.0, y),
            Vec2::new(0.06, 0.035),
        );
        beam(
            white,
            leg(-1.0, 1.0, y),
            leg(1.0, 1.0, y),
            Vec2::new(0.06, 0.025),
        );
    }
    for k in 0..5 {
        let z = -0.26 + k as f32 * 0.13;
        white.block(
            Vec3::new(0.66, 0.022, 0.11),
            0.006,
            PERCH + Vec3::new(0.0, seat + 0.012, z),
            Quat::IDENTITY,
        );
    }
    for k in 0..4 {
        let at = PERCH + Vec3::new(0.0, 1.58 + k as f32 * 0.135, 0.27);
        white.block(Vec3::new(0.62, 0.1, 0.02), 0.006, at, Quat::IDENTITY);
    }
    // Non-slip rubber tread strips on the front ladder rungs and steel joint brackets.
    for y in [0.28, 0.56, 0.84] {
        let mid = (leg(-1.0, -1.0, y) + leg(1.0, -1.0, y)) * 0.5;
        let span = leg(1.0, -1.0, y).x - leg(-1.0, -1.0, y).x - 0.12;
        piles.rubber.cuboid(
            Vec3::new(span.max(0.2), 0.006, 0.024),
            mid + Vec3::Y * 0.031,
            Quat::IDENTITY,
        );
    }
    for sx in [-1.0, 1.0] {
        piles.steel.cuboid(
            Vec3::new(0.072, 0.04, 0.072),
            leg(sx, -1.0, seat) - Vec3::Y * 0.03,
            Quat::IDENTITY,
        );
    }
    solid.push(Collider::cuboid(
        PERCH + Vec3::Y * 0.8,
        Vec3::new(0.94, 1.6, 0.94),
    ));
    solid.push(Collider::cuboid(
        PERCH + Vec3::new(0.0, 1.8, 0.3),
        Vec3::new(0.7, 0.5, 0.08),
    ));
}
