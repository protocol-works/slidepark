//! The inner side of the lighthouse stairs. They go round it in a square and it is round, so that at the
//! back corners there is room to fall between the two: a rope runs there as well, and the corners are
//! boarded up.

use relic::prelude::*;

use super::{STEPS, plank, post, tread, v};
use crate::interact::kit::Parts;
use crate::zone::Collider;
use crate::zones::pier::plan::{LANDINGS, STAIR, TOWER};
use crate::zones::pier::shell::Set;

/// How high the rope is over a tread, and what is solid of it: a jump from the next tread up does not
/// get over that.
pub const ROPE: f32 = 0.93;
const SOLID: f32 = 1.17;
/// The first tread it runs along: under that one steps down onto the rock, next to the painted lantern.
const FIRST: u8 = 1;
/// The corners that are boarded up, which landing each is at, and how wide the shafts are.
const SHAFTS: [(f32, f32, usize); 2] = [(1.0, 1.0, 1), (1.0, -1.0, 2)];
const WIDE: f32 = 0.56;

/// The inner end of tread `step` of `flight`.
fn end(flight: usize, step: u8) -> Vec3 {
    let (at, way) = tread(flight, step);
    at + Vec3::Y.cross(way) * ((STAIR.1 - STAIR.0) * 0.5)
}

/// Posts along the inner side of the flights and what stops one there. Returns the lines the ropes
/// follow.
pub fn inside(set: &mut Set<'_>, posts: &mut Parts) -> [Vec<Vec3>; 3] {
    let deep = 2.0 * STAIR.0 / f32::from(STEPS - 1);
    [0_usize, 1, 2].map(|flight| {
        let corner = |sx: f32, sz: f32, landing: usize| {
            TOWER + v(sx * STAIR.0, LANDINGS[landing], sz * STAIR.0)
        };
        let (from, to) = [
            (None, corner(1.0, 1.0, 1)),
            (Some(corner(1.0, 1.0, 1)), corner(1.0, -1.0, 2)),
            (Some(corner(1.0, -1.0, 2)), corner(-1.0, -1.0, 3)),
        ][flight];
        let first = if flight == 0 { FIRST } else { 0 };
        let mut line: Vec<Vec3> = from.into_iter().collect();
        for step in first..STEPS - 1 {
            let at = end(flight, step);
            let (_, way) = tread(flight, step);
            line.push(at);
            if step % 2 == first % 2 {
                let climb = (flight as f32 * 7.0 + f32::from(step)) / 21.0;
                let girth = 0.040 * (1.0 - climb) + 0.02 * climb;
                let foot = at - Vec3::Y * 0.12;
                post(posts, foot, Quat::IDENTITY, 1.1, (girth, girth * 0.92));
            }
            // On the tower's side of the treads, for them to stay as wide as they are.
            let into = Vec3::Y.cross(way) * 0.025;
            let size = (way * deep + into * 2.0).abs();
            set.colliders.push(Collider::cuboid(
                at + into + Vec3::Y * ((SOLID - 0.1) * 0.5),
                size.with_y(SOLID + 0.1),
            ));
        }
        line.push(to);
        line
    })
}

/// The shafts at the two back corners, from the rock up to the rope: nothing falls in there, and what
/// comes to lie on their lids can be reached.
pub fn shafts(set: &mut Set<'_>, planks: &mut Parts) {
    for (sx, sz, landing) in SHAFTS {
        let top = LANDINGS[landing] + ROPE + 0.03;
        let mid = TOWER + v(sx, 0.0, sz) * (STAIR.0 - WIDE * 0.5);
        for (side, turn) in [0.0_f32, 0.25, 0.5, 0.75].into_iter().enumerate() {
            let turn = Quat::from_rotation_y(turn * std::f32::consts::TAU);
            for k in 0..3_u8 {
                let wide = WIDE / 3.0;
                let off = v((f32::from(k) - 1.0) * wide, top * 0.5, WIDE * 0.5 - 0.0125);
                // The length of the plank goes up, its width across.
                plank(
                    planks,
                    v(top, 0.025, wide - 0.008),
                    mid + turn * off,
                    turn * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                    landing as u32 * 31 + side as u32 * 5 + u32::from(k),
                );
            }
        }
        for k in 0..3_u8 {
            let wide = (WIDE + 0.05) / 3.0;
            plank(
                planks,
                v(WIDE + 0.05, 0.03, wide - 0.006),
                mid + v(0.0, top + 0.015, (f32::from(k) - 1.0) * wide),
                Quat::IDENTITY,
                landing as u32 * 17 + u32::from(k),
            );
        }
        set.colliders.push(Collider::cuboid(
            mid + Vec3::Y * ((top + 0.03) * 0.5),
            v(WIDE, top + 0.03, WIDE),
        ));
    }
}
