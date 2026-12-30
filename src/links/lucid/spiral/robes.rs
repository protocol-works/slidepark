//! The parade: bathrobes with nobody in them. They walk to where the water wells up, step into it one after
//! the other, and from there on they go where their stream goes, upright on whatever wall that is on. Off the
//! rim they fill with air and sink. Where each is, is a matter of how far the rider has come, and of nothing
//! else.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::super::crowd::{Crowd, Figure, WEARS, stands};
use super::streams::{MANY, WELLS, angle};
use super::{RIM, axis, on_wall};
use crate::links::meshkit::{hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// How many there are in each stream, and how far apart, in metres.
const EACH: usize = 30;
const APART: f32 = 2.4;
/// How fast they sink through the air, in metres per second, and how fast time goes by there in metres of the
/// ride.
const SINKS: f32 = 2.2;
const FAST: f32 = 4.8;
/// Who comes down close to the rider, as stream and place in it, and how far to the side.
const NEAR: [(usize, usize); 6] = [(0, 3), (0, 4), (1, 0), (1, 1), (2, 1), (2, 2)];
const BESIDE: f32 = 2.1;

/// How far along the bore robe `n` of stream `k` is, for a rider at `s`.
fn place(k: usize, n: usize, s: f32) -> f32 {
    // The tail is seven metres ahead at first, and one catches up with it.
    let gap = 7.0 - 5.0 * smooth(16.0, 34.0, s);
    let slips = [0.075, 0.0, 0.035][k % MANY] * (s - 52.0).max(0.0);
    s + gap + n as f32 * APART + k as f32 * 0.8 - slips
}

/// Robe `n` of stream `k` when it is `a` metres along the bore.
pub fn figure(rail: &Rail, k: usize, n: usize, a: f32) -> Figure {
    let own = hash1((k * 64 + n) as u32, 41);
    let round = angle(k, a.min(RIM));
    let (wall, inwards) = on_wall(rail, a.min(RIM), round, 0.05);
    let next = on_wall(rail, a.min(RIM) + 0.1, angle(k, a.min(RIM) + 0.1), 0.05).0;
    let before = on_wall(rail, a.min(RIM) - 0.1, angle(k, a.min(RIM) - 0.1), 0.05).0;
    let on = (next - before).normalize_or(Vec3::X);
    // On foot it stands as people stand, and in the water as the wall does.
    let up = Vec3::Y
        .lerp(inwards, smooth(WELLS - 1.0, WELLS + 5.0, a))
        .normalize_or(Vec3::Y);
    let up = (up - on * up.dot(on)).normalize_or(Vec3::Y);
    let hop = ((a - WELLS + 1.0) / 2.0).clamp(0.0, 1.0);
    let bob = 0.03 * (a * 1.3 + own * TAU).sin() * smooth(WELLS, WELLS + 2.0, a);
    let rolls = Quat::from_rotation_z(0.07 * (a * 0.9 + own * 9.0).sin())
        * Quat::from_rotation_x(0.10 * smooth(WELLS, WELLS + 3.0, a));
    let wide = smooth(WELLS - 0.5, WELLS + 1.5, a);
    let hand = |side: f32| {
        let hangs = Vec3::new(
            0.27 * side,
            0.80,
            -0.05 - 0.14 * side * (a * 4.2).sin() * (1.0 - wide),
        );
        hangs.lerp(
            Vec3::new(
                0.66 * side,
                1.16 + 0.06 * (a * 1.7 + own * 5.0).sin(),
                -0.06,
            ),
            wide,
        )
    };
    if a <= RIM {
        return Figure {
            at: wall + up * (0.45 * 4.0 * hop * (1.0 - hop) + bob),
            turn: stands(on, up) * rolls,
            hands: [hand(1.0), hand(-1.0)],
            full: 0.0,
        };
    }
    // Over the rim: with the water at first, and then on air.
    let t = (a - RIM) / FAST;
    let (_, ahead, right, _) = axis(rail, RIM);
    let flat = ahead.with_y(0.0).normalize_or(Vec3::X);
    let side = -inwards;
    let (eased, drifts) = (
        0.9 * (1.0 - (-t / 0.9).exp()),
        right * right.dot(side).signum(),
    );
    let rises = side.y * 2.4 + 0.4;
    let near = NEAR.contains(&(k, n));
    let sinks = if near && k < 2 { 1.0 } else { SINKS };
    let at = wall
        + flat * (4.5 * t)
        + side.with_y(0.0) * (2.4 * eased)
        + drifts * (0.42 * t + 0.35 * smooth(0.0, 1.5, t) * (t * 1.1 + own * 6.0).sin())
        + Vec3::Y * ((rises + sinks) * eased - sinks * t);
    let at = if near {
        let off = (at - rail.position(RIM)).dot(right);
        let beside = if k == 1 { -BESIDE } else { BESIDE } - 0.3 * (n % 2) as f32;
        at + right * ((beside - off) * smooth(0.6, 3.4, t))
    } else {
        at
    };
    let upright = smooth(0.5, 2.2, t);
    let turn = stands(on, (up - on * up.dot(on)).normalize_or(Vec3::Y)) * rolls;
    let falls = turn.slerp(stands(flat, Vec3::Y), upright)
        * Quat::from_rotation_y((own - 0.5) * 1.1 * t)
        * Quat::from_rotation_z(0.12 * (t * 1.1 + own * 6.0).cos() * upright);
    let lifts = smooth(0.2, 1.4, t);
    let hands = [1.0_f32, -1.0].map(|x| {
        hand(x).lerp(
            Vec3::new(0.50 * x, 1.72 + 0.05 * (t * 2.0 + x).sin(), -0.04),
            lifts,
        )
    });
    Figure {
        at,
        turn: falls,
        hands,
        full: smooth(0.1, 1.3, t),
    }
}

/// Everybody.
pub struct Parade {
    crowd: Crowd,
    all: Vec<Option<Figure>>,
}

impl Parade {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let wears: Vec<u32> = (0..MANY * EACH).map(|i| WEARS[i / EACH]).collect();
        Ok(Self {
            crowd: Crowd::new(scene, ctx, &wears, WEARS[0])?,
            all: vec![None; MANY * EACH],
        })
    }

    /// For a rider at `s`.
    pub fn show(&mut self, scene: &mut Scene, rail: &Rail, s: f32) {
        let sight = 34.0 + 30.0 * smooth(96.0, 110.0, s);
        for (i, one) in self.all.iter_mut().enumerate() {
            let (k, n) = (i / EACH, i % EACH);
            let a = place(k, n, s);
            *one = (super::MOUTH + 0.6..s + sight)
                .contains(&a)
                .then(|| figure(rail, k, n, a));
        }
        self.crowd.show(scene, &self.all, None);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::rail;
    use super::*;

    /// Nobody comes nearer to the rider than an arm, and nobody jumps.
    #[test]
    fn nobody_is_in_the_way() {
        let rail = rail();
        let (mut nearest, mut closest) = (f32::MAX, (0, 0, 0.0, 0.0));
        for k in 0..MANY {
            for n in 0..EACH {
                let mut then: Option<Figure> = None;
                for step in 0..1310 {
                    let s = 16.0 + step as f32 * 0.1;
                    let a = place(k, n, s);
                    if a > s + 64.0 {
                        then = None;
                        continue;
                    }
                    let one = figure(&rail, k, n, a);
                    let eye = rail.position(s) + Vec3::Y * 0.27;
                    for h in [0.05, 0.5, 1.0, 1.5] {
                        let far = (one.at + one.turn * (Vec3::Y * h)).distance(eye);
                        if far < nearest {
                            nearest = far;
                            closest = (k, n, a, s);
                        }
                    }
                    if let Some(then) = then {
                        let (far, turned) =
                            (one.at.distance(then.at), one.turn.angle_between(then.turn));
                        assert!(far < 0.30, "robe {n} of {k} jumps {far} at {a}");
                        assert!(turned < 0.16, "robe {n} of {k} turns {turned} at {a}");
                    }
                    then = Some(one);
                }
            }
        }
        println!("{nearest:.2} m: {closest:?}");
        assert!(nearest > 1.05, "{nearest}");
    }
}
