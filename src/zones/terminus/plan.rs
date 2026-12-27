//! Where everything is at Terminus. The tram stands over the origin and faces `-Z`; the landing the ride
//! arrives at is on its left, and beyond that a round of setts with everything else on its edge.

use relic::prelude::*;

use crate::player::EYE_HEIGHT;
use crate::zone::{Chute, Exit, Gap, Gate, Pose};

/// The middle of the round, and how far it reaches.
pub const MIDDLE: Vec3 = Vec3::new(-14.0, 0.0, 8.0);
pub const ROUND: f32 = 12.55;
/// How far out the player gets, and how high.
pub const BRINK: f32 = 12.3;
pub const LID: f32 = 13.4;
/// The straight part of the landing: from the kerb to its far side, and its two ends.
pub const KERB: f32 = -1.42;
pub const STRIP: (f32, f32, f32) = (-7.92, -8.95, 12.6);
/// Where a railing closes it, behind the tram: what goes on there lies in the cloud.
pub const END: f32 = -8.4;

/// The way through each of the three arches, out into the sky.
pub const THROUGH: [Vec3; 3] = [
    Vec3::new(-0.7923, 0.0, -0.6101),
    Vec3::new(-1.0, 0.0, 0.0),
    Vec3::new(-0.7923, 0.0, 0.6101),
];
/// How far from the middle they stand.
const ARCHES: f32 = 11.3;
/// Half the opening of an arch, the height its bow springs from, and the thickness of a pier.
pub const OPENING: f32 = 2.0;
pub const SPRING: f32 = 7.4;
pub const PIER: f32 = 1.1;

/// The foot of arch `k`, in the middle of its opening.
pub fn arch(k: usize) -> Vec3 {
    MIDDLE + THROUGH[k % 3] * ARCHES
}

/// How high the first mouth is.
pub const HIGH: f32 = 7.2;
/// The steps to the second: how many, how high and how deep each is, how wide and how thick.
pub const STEPS: usize = 9;
pub const RISE: f32 = 0.36;
pub const TREAD: f32 = 0.5;
pub const SLAB: Vec3 = Vec3::new(0.56, 0.13, 1.3);
/// The top one is a landing.
pub const LANDING: f32 = 1.36;

/// The clock tower: the middle of its front at the ground, half its width, its depth and its height.
pub const TOWER: Vec3 = Vec3::new(-14.0, 0.0, 19.4);
pub const TOWER_HALF: f32 = 2.2;
pub const TOWER_HIGH: f32 = 15.5;
/// How high the mouth in its front is.
pub const HATCH: f32 = 9.6;
/// Half the shaft behind it.
pub const SHAFT: f32 = 0.95;
/// How high the last cornice is that somebody on the wall gets to.
pub const CORNICE: f32 = 12.2;

/// The great clock: the foot of its middle, how high the floor before it is, and its radius.
pub const CLOCK: Vec3 = Vec3::new(-14.0, 0.0, -3.2);
pub const DAIS: f32 = 1.2;
pub const CLOCK_RADIUS: f32 = 2.3;
/// Half the width of the dais, and how far it reaches into the round before its steps.
pub const DAIS_HALF: f32 = 2.7;
pub const DAIS_DEEP: f32 = 2.0;

/// Height of the middle of a mouth over the floor before it.
const MOUTH: f32 = 1.12;

/// The ways out: to the Deep Sky, the Cutting Room, the Other Yous and the last door.
pub fn exits() -> [Exit; 4] {
    let first = {
        let mouth = arch(0) + Vec3::Y * HIGH;
        let mut exit = Exit::new(mouth, THROUGH[0], 0.0);
        // A swimmer is in it with their eyes, not with their feet.
        exit.trigger_center = mouth - THROUGH[0] * 0.45 - Vec3::Y * EYE_HEIGHT;
        // As high as the mouth, and not as far out as the basket when that is shut.
        exit.trigger_half = Vec3::new(0.6, 0.80, 0.6);
        exit
    };
    let second = Exit::new(
        arch(1) + Vec3::Y * (stair(STEPS - 1).0.y + MOUTH),
        THROUGH[1],
        stair(STEPS - 1).0.y,
    );
    let third = {
        let mouth = TOWER + Vec3::Y * HATCH;
        let mut exit = Exit::new(mouth, Vec3::Z, 0.0);
        // Down there, for whoever stands on the wall.
        exit.trigger_center = mouth + Vec3::Z * 0.62;
        exit.trigger_half = Vec3::new(0.9, 0.9, 0.42);
        exit
    };
    let last = Exit::new(CLOCK + Vec3::Y * (DAIS + MOUTH), Vec3::NEG_Z, DAIS);
    // One gets in by getting there.
    [first, second, third, last].map(|exit| Exit {
        interact_radius: 0.0,
        ..exit
    })
}

/// The first length of each of the first three, straight in: the same tube three times over, as there is one
/// ride for each. It is no whole number of steps long, or a rounding would make one of them a step longer. The
/// last leads through the hole of the clock, where there is no tube.
pub fn ways_out() -> Vec<Gate> {
    let [tubes @ .., _] = exits();
    (tubes.iter())
        .map(|exit| {
            Gate::Chute(Chute::new(vec![
                exit.mouth,
                exit.mouth + exit.direction * 1.4,
            ]))
        })
        .chain([Gate::Open(clock_hole())])
        .collect()
}

/// The hole of the clock, just behind the leaves of its iris.
pub fn clock_hole() -> Gap {
    let middle = CLOCK + Vec3::new(0.0, DAIS + MOUTH, -0.22);
    Gap::new(middle, Vec3::NEG_Z)
        .with_radius(1.10)
        .with_within(0.6)
}

/// The middle of the top of step `k` of the stair, and its size.
pub fn stair(k: usize) -> (Vec3, Vec3) {
    let edge = arch(1).x + LANDING;
    let high = Vec3::Y * RISE * (k + 1) as f32;
    let last = STEPS - 1;
    if k >= last {
        let at = arch(1) + Vec3::X * LANDING * 0.5 + high;
        return (at, SLAB.with_x(LANDING));
    }
    let x = edge + TREAD * ((last - 1 - k) as f32 + 0.5);
    (Vec3::new(x, 0.0, arch(1).z) + high, SLAB)
}

/// Where somebody stands who comes out of a slide, and the first time out of the tram if the ride is
/// left out.
pub fn arrival() -> Pose {
    let at = MIDDLE + Vec3::new(-0.42, 0.0, -0.9075) * 10.3;
    Pose::facing(at, MIDDLE)
}

/// The trolley pole: its foot on the roof, its tip when it has caught something, and where that is when
/// it has come down: before the end of the tram, where whoever has pulled at the rope is looking.
pub const POLE: Vec3 = Vec3::new(0.0, 2.95, 0.4);
pub const CAUGHT: Vec3 = Vec3::new(0.25, 6.6, 3.3);
pub const DOWN: Vec3 = Vec3::new(-1.78, 2.10, 5.10);
/// The eye at the edge of the roof its rope goes through, and the knot at the end of it: higher than
/// somebody without a head can reach.
pub const CLEAT: Vec3 = Vec3::new(-1.24, 2.64, 5.40);
pub const KNOT: Vec3 = Vec3::new(-1.27, 2.10, 5.44);
/// Where the rope hangs before the platform once the pole is down.
pub const SLACK: Vec3 = Vec3::new(-1.72, 1.05, 4.90);

/// The hinge of the basket over the first mouth, the edge its chain is made fast to when it is shut,
/// and how long that chain is.
pub fn hinge() -> Vec3 {
    arch(0) + Vec3::Y * (HIGH + 1.08) - THROUGH[0] * 0.08
}
pub fn rim() -> Vec3 {
    arch(0) + Vec3::Y * (HIGH - 0.62) - THROUGH[0] * 0.98
}
pub const CHAIN: f32 = 3.3;
/// The hook at the end of the chain, with a ring hung on it.
pub fn hook() -> Vec3 {
    rim() - Vec3::Y * CHAIN
}

/// Where the lifebuoy hangs: the foot of its post.
pub const BUOY: Vec3 = Vec3::new(-9.2, 0.0, 1.4);

/// The bell cord on the rear platform of the tram.
pub const CORD: Vec3 = Vec3::new(-0.52, 1.92, 4.42);

/// The shelter: the middle of its floor, and half its size.
pub const SHELTER: Vec3 = Vec3::new(-5.3, 0.0, 9.4);
pub const SHELTER_HALF: Vec2 = Vec2::new(2.1, 1.7);

/// How high over this Terminus the other one hangs, upside down, on each visit. On the last one the
/// columns of both carry the same hall.
pub const OVER: [f32; 4] = [430.0, 110.0, 74.0, 42.0];
