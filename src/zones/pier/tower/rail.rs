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
/// How far from the corner they are cut off.
const CUT: f32 = 0.3;

/// The inner end of tread `step` of `flight`.
fn end(flight: usize, step: u8) -> Vec3 {
    let (at, way) = tread(flight, step);
    at + Vec3::Y.cross(way) * ((STAIR.1 - STAIR.0) * 0.5)
}

/// Posts along the inner side of the flights and what stops one there. Returns the lines the ropes
/// follow.
pub fn inside(set: &mut Set<'_>, posts: &mut Parts) -> [Vec<Vec3>; 3] {
    let deep = 2.0 * STAIR.0 / f32::from(STEPS - 1);
    let cut = STAIR.0 - CUT;
    [0_usize, 1, 2].map(|flight| {
        let at = |x: f32, z: f32, landing: usize| TOWER + v(x, LANDINGS[landing], z);
        let (from, to) = [
            (None, at(cut, STAIR.0, 1)),
            (Some(at(STAIR.0, cut, 1)), at(STAIR.0, -cut, 2)),
            (Some(at(cut, -STAIR.0, 2)), at(-STAIR.0, -STAIR.0, 3)),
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
            // At a corner that is cut off it stops short of it.
            let (mut back, mut on) = (deep * 0.5, deep * 0.5);
            if step == 0 {
                back -= CUT;
            }
            if step == STEPS - 2 && flight < 2 {
                on -= CUT;
            }
            // On the tower's side of the treads, for them to stay as wide as they are.
            let into = Vec3::Y.cross(way) * 0.025;
            let size = (way * (back + on) + into * 2.0).abs();
            set.colliders.push(Collider::cuboid(
                at + into + way * ((on - back) * 0.5) + Vec3::Y * ((SOLID - 0.1) * 0.5),
                size.with_y(SOLID + 0.1),
            ));
        }
        line.push(to);
        line
    })
}

/// What leads one in at the foot of the first flight: where a rail begins right at a step one would
/// catch on both at once, and stand still.
pub fn mouth(set: &mut Set<'_>) {
    let inner = v(
        -STAIR.0 + 2.0 * STAIR.0 / f32::from(STEPS - 1),
        0.0,
        STAIR.0,
    );
    let outer = v(-STAIR.0, 0.0, STAIR.1 - 0.05);
    for (from, way) in [(inner, v(-1.0, 0.0, -1.0)), (outer, v(-1.0, 0.0, 0.5))] {
        let (long, way) = (0.3, way.normalize_or(Vec3::NEG_X));
        // Its near side is in line with where the rail begins.
        let off = v(way.z, 0.0, -way.x);
        let off = off * (0.03 * off.z.signum() * way.z.signum());
        set.colliders.push(Collider::cuboid_yaw(
            TOWER + from + way * (long * 0.5) + off + Vec3::Y * 0.6,
            v(long, 1.2, 0.06),
            (-way.z).atan2(way.x),
        ));
    }
}

/// The shafts at the two back corners, from the rock up to the rope: nothing falls in there, and what
/// comes to lie on their lids can be reached. The corner one goes round is cut off: on a sharp one, with
/// a step right behind it, one gets caught.
pub fn shafts(set: &mut Set<'_>, planks: &mut Parts) {
    for (sx, sz, landing) in SHAFTS {
        let floor = LANDINGS[landing];
        let top = floor + ROPE + 0.03;
        let half = WIDE * 0.5;
        let mid = TOWER + v(sx, 0.0, sz) * (STAIR.0 - half);
        // Its outline, from the tower's side round to the corner.
        let line = [
            (-half, -half),
            (half, -half),
            (half, half - CUT),
            (half - CUT, half),
            (-half, half),
        ]
        .map(|(x, z)| v(x * sx, 0.0, z * sz));
        for (side, a) in line.into_iter().enumerate() {
            let b = line[(side + 1) % line.len()];
            let long = (b - a).length();
            let out = Vec3::Y.cross(b - a).normalize_or(Vec3::Z) * (sx * sz);
            let turn = Quat::from_rotation_y(out.x.atan2(out.z));
            let count = (long / 0.19).ceil() as u8;
            let wide = long / f32::from(count);
            for k in 0..count {
                let on = a.lerp(b, (f32::from(k) + 0.5) / f32::from(count));
                // The length of the plank goes up, its width across.
                plank(
                    planks,
                    v(top, 0.025, wide - 0.008),
                    mid + on - out * 0.0125 + Vec3::Y * (top * 0.5),
                    turn * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                    landing as u32 * 31 + side as u32 * 5 + u32::from(k),
                );
            }
        }
        for (k, short) in [0.0, 0.08, 0.24].into_iter().enumerate() {
            let wide = (WIDE + 0.05) / 3.0;
            plank(
                planks,
                v(WIDE + 0.05 - short, 0.03, wide - 0.006),
                mid + v(-0.5 * short * sx, top + 0.015, (k as f32 - 1.0) * wide * sz),
                Quat::IDENTITY,
                landing as u32 * 17 + k as u32,
            );
        }
        let high = top + 0.03;
        let mut solid = |x: (f32, f32), z: (f32, f32)| {
            let at = v((x.0 + x.1) * 0.5 * sx, high * 0.5, (z.0 + z.1) * 0.5 * sz);
            let size = v(x.1 - x.0, high, z.1 - z.0);
            set.colliders.push(Collider::cuboid(mid + at, size));
        };
        solid((-half, half), (-half, half - CUT));
        solid((-half, half - CUT), (-half, half));
        // The cut, and the board that fills the floor in front of it.
        let slant = CUT * std::f32::consts::SQRT_2;
        let deep = slant * 0.5;
        let yaw = std::f32::consts::FRAC_PI_4 * sx * sz;
        let out = v(sx, 0.0, sz) * std::f32::consts::FRAC_1_SQRT_2;
        let edge = mid + v(sx, 0.0, sz) * (half - CUT * 0.5);
        set.colliders.push(Collider::cuboid_yaw(
            edge - out * (deep * 0.5) + Vec3::Y * (high * 0.5),
            v(slant, high, deep),
            yaw,
        ));
        // Square to the steps on either side: a corner that sticks out over one of them holds a foot.
        let wide = CUT * 0.8;
        let on = half - wide * 0.5;
        let board = mid + v(on * sx, floor - 0.012 - 0.0225, on * sz);
        plank(
            planks,
            v(wide, 0.045, wide),
            board,
            Quat::IDENTITY,
            landing as u32 * 13 + 3,
        );
        set.colliders.push(Collider::cuboid(
            board - Vec3::Y * 0.02,
            v(wide, 0.085, wide),
        ));
    }
}
