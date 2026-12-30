//! What stands on the islands past the lawn and the tower: the telescope, the balloon stand, the
//! deckchair on the beach, the jetty, and whoever's things lie on the rock.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::super::plan::{
    BEACH, FUNNEL, ISLANDS, JETTY, LAWN, MOUTH, NET, SCOPE, STAND, VIEW,
};
use super::super::hash;
use super::{Pile, UP};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// The lookout: a brass telescope on a post, which can be turned, a second lamp post, still alight, and a
/// picnic table. Returns where the lamp is.
pub fn view(pile: &mut Pile, colliders: &mut Vec<Collider>) -> Vec3 {
    let island = ISLANDS[VIEW].at;
    let post = SCOPE - Vec3::Y * 1.30;
    pile.iron.turned(
        &[
            (0.0, -0.05),
            (0.24, -0.05),
            (0.24, 0.05),
            (0.13, 0.09),
            (0.075, 0.20),
            (0.060, 0.98),
            (0.095, 1.03),
            (0.095, 1.09),
            (0.0, 1.10),
        ],
        20,
        post,
        UP,
    );
    // It turns on a knob on top of the post, any way one likes.
    pile.brass.cone(
        post + Vec3::Y * 1.05,
        post + Vec3::Y * 1.27,
        0.040,
        0.024,
        12,
    );
    let tube = &mut pile.scope;
    tube.bead(0.062, Vec3::ZERO, UP);
    tube.turned(
        &[
            (0.0, -0.44),
            (0.026, -0.44),
            (0.034, -0.40),
            (0.030, -0.37),
            (0.030, -0.22),
            (0.042, -0.21),
            (0.042, -0.02),
            (0.062, 0.0),
            (0.066, 0.05),
            (0.066, 0.52),
            (0.084, 0.55),
            (0.084, 0.63),
            (0.070, 0.63),
            (0.070, 0.60),
            (0.0, 0.60),
        ],
        26,
        Vec3::ZERO,
        UP,
    );
    tube.ring(Vec3::Y * 0.10, Vec3::Y, 0.068, 0.006);
    tube.ring(Vec3::Y * 0.46, Vec3::Y, 0.068, 0.006);
    colliders.push(Collider::cuboid(
        post + Vec3::Y * 0.6,
        Vec3::new(0.3, 1.2, 0.3),
    ));

    // Boards on two crosses, with a bench along either side.
    let table = island + Vec3::new(1.2, 0.0, -1.4);
    let spin = Quat::from_rotation_y(0.5);
    let p = |x: f32, y: f32, z: f32| table + spin * Vec3::new(x, y, z);
    for k in 0..5 {
        let z = -0.30 + k as f32 * 0.15;
        (pile.wood).block(Vec3::new(1.75, 0.04, 0.14), 0.01, p(0.0, 0.74, z), spin);
    }
    for side in [-1.0, 1.0_f32] {
        for k in 0..2 {
            let z = side * (0.66 + 0.145 * k as f32);
            (pile.wood).block(Vec3::new(1.75, 0.04, 0.135), 0.01, p(0.0, 0.44, z), spin);
        }
        let x = side * 0.62;
        for z in [-1.0, 1.0] {
            (pile.wood).rod(p(x, 0.0, z * 0.72), p(x, 0.72, z * 0.22), 0.034, 8);
        }
        (pile.wood).rod(p(x, 0.41, -0.82), p(x, 0.41, 0.82), 0.034, 8);
    }
    colliders.push(Collider::Box {
        center: p(0.0, 0.38, 0.0),
        half_extents: Vec3::new(0.88, 0.38, 0.74),
        rotation: spin,
    });

    let foot = island + Vec3::new(-0.4, 0.0, -2.9);
    pile.iron.turned(
        &[
            (0.0, -0.1),
            (0.20, -0.1),
            (0.20, 0.08),
            (0.15, 0.12),
            (0.13, 0.46),
            (0.085, 0.60),
            (0.055, 1.10),
            (0.045, 3.00),
            (0.090, 3.06),
            (0.060, 3.12),
            (0.0, 3.12),
        ],
        16,
        foot,
        UP,
    );
    let light = foot + Vec3::Y * 3.36;
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        pile.iron.rod(
            light - Vec3::Y * 0.24 + out * 0.09,
            light + Vec3::Y * 0.22 + out * 0.17,
            0.010,
            6,
        );
    }
    pile.iron.turned(
        &[
            (0.0, 0.20),
            (0.20, 0.20),
            (0.19, 0.24),
            (0.06, 0.40),
            (0.03, 0.50),
            (0.0, 0.52),
        ],
        16,
        light,
        UP,
    );
    pile.bulbs.egg(Vec3::new(0.095, 0.15, 0.095), light, UP);
    colliders.push(Collider::cuboid(
        foot + Vec3::Y * 1.5,
        Vec3::new(0.24, 3.0, 0.24),
    ));
    light
}

/// The balloon stand right under her belly: a cart with a bottle of gas, and balloons that pull at their
/// strings. In the sea its bottle bubbles, up into the place where a star is missing.
pub fn balloon_stand(pile: &mut Pile, colliders: &mut Vec<Collider>) {
    let at = ISLANDS[STAND].at + Vec3::new(1.9, 0.0, -1.3);
    let turn = Quat::from_rotation_y(-0.5);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    pile.red
        .block(Vec3::new(1.25, 0.62, 0.7), 0.03, p(0.0, 0.78, 0.0), turn);
    (pile.wood).block(Vec3::new(1.40, 0.045, 0.84), 0.015, p(0.0, 1.11, 0.0), turn);
    for (x, z) in [(-0.40, 0.40), (-0.40, -0.40)] {
        let hub = p(x, 0.40, z);
        let axle = turn * Vec3::Z;
        pile.iron.ring(hub, axle, 0.38, 0.024);
        pile.brass.bead(0.055, hub, UP);
        for k in 0..10 {
            let a = k as f32 / 10.0 * TAU;
            let rim = hub + turn * Vec3::new(a.cos(), a.sin(), 0.0) * 0.37;
            pile.red.rod(hub, rim, 0.010, 5);
        }
    }
    for z in [-0.28, 0.28] {
        pile.iron.rod(p(0.52, 0.0, z), p(0.52, 0.5, z), 0.02, 8);
        (pile.wood).rod(p(0.6, 0.98, z), p(1.18, 1.02, z), 0.022, 8);
        for x in [-0.62, 0.62] {
            pile.brass
                .rod(p(x, 1.1, z * 1.35), p(x, 2.35, z * 1.35), 0.014, 8);
        }
    }
    (pile.wood).rod(p(1.16, 1.02, -0.30), p(1.16, 1.02, 0.30), 0.022, 8);
    // A little roof of canvas over it.
    for side in [-1.0, 1.0_f32] {
        pile.canvas.sheet(20, 5, |u, v| {
            let x = (u - 0.5) * 1.55;
            let hang = if v > 0.8 {
                0.10 * (0.7 + 0.3 * (u * TAU * 6.0).cos())
            } else {
                0.0
            };
            let v = v.min(0.8) / 0.8;
            (
                p(x, 2.66 - 0.32 * v - hang, side * 0.56 * v),
                [u * 1.2, v * 0.4],
            )
        });
    }
    // The bottle, with its valve and gauge.
    let b = p(-0.95, 0.0, 0.05);
    pile.teal.turned(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.135, 0.05),
            (0.135, 1.08),
            (0.10, 1.20),
            (0.045, 1.25),
            (0.045, 1.32),
            (0.0, 1.32),
        ],
        20,
        b,
        UP,
    );
    pile.brass
        .rod(b + Vec3::Y * 1.30, b + Vec3::Y * 1.44, 0.022, 10);
    pile.brass.ring(b + Vec3::Y * 1.43, Vec3::Y, 0.05, 0.010);
    pile.brass
        .rod(b + Vec3::Y * 1.37, b + Vec3::new(0.12, 1.37, 0.0), 0.014, 8);
    // The bunch, tied to the corner of the cart.
    let tie = p(0.62, 2.30, 0.38);
    for k in 0..11_u32 {
        let a = k as f32 * 2.399;
        let r = 0.13 * (k as f32 + 0.6).sqrt();
        let head = tie
            + Vec3::new(
                a.cos() * r,
                1.55 - 0.45 * r + 0.25 * hash(k, 900),
                a.sin() * r,
            );
        let bend = tie.lerp(head, 0.5) + Vec3::new(a.cos(), 0.0, a.sin()) * r * -0.12;
        pile.rope.bent(&[tie, bend, head], 0.0022, 4);
        let parts = &mut pile.rubber[k as usize % 3];
        parts.turned(
            &[
                (0.0, -0.016),
                (0.012, -0.012),
                (0.006, 0.0),
                (0.022, 0.014),
                (0.070, 0.075),
                (0.112, 0.145),
                (0.136, 0.215),
                (0.139, 0.270),
                (0.118, 0.330),
                (0.072, 0.372),
                (0.0, 0.388),
            ],
            18,
            head,
            Quat::from_rotation_arc(Vec3::Y, (head - tie + Vec3::Y).normalize()),
        );
    }
    colliders.push(Collider::Box {
        center: p(-0.1, 1.2, 0.0),
        half_extents: Vec3::new(0.98, 1.2, 0.44),
        rotation: turn,
    });
}

/// A deckchair by the hole that the sand runs into, and what a child was doing there.
pub fn beach(pile: &mut Pile) {
    let at = ISLANDS[BEACH].at + Vec3::new(-3.0, 0.02, 1.2);
    let turn = Quat::from_rotation_y(2.2);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    for x in [-0.30, 0.30] {
        (pile.wood).rod(p(x, 0.02, 0.62), p(x, 0.98, -0.52), 0.021, 8);
        (pile.wood).rod(p(x * 0.9, 0.02, -0.50), p(x * 0.9, 0.50, 0.42), 0.021, 8);
    }
    for (y, z) in [(0.98, -0.52), (0.50, 0.42), (0.02, -0.50), (0.02, 0.62)] {
        (pile.wood).rod(p(-0.31, y, z), p(0.31, y, z), 0.019, 8);
    }
    pile.canvas.sheet(8, 14, |u, v| {
        let (a, b) = (Vec2::new(0.97, -0.51), Vec2::new(0.50, 0.42));
        let q = a.lerp(b, v) - Vec2::new(0.24, 0.02) * (v * PI).sin();
        (p((u - 0.5) * 0.53, q.x, q.y), [u * 0.6, v * 1.2])
    });
    // Castles round the edge of the hole, as if it were a moat.
    for (k, a) in [0.4, 1.3, 2.35, 3.9, 5.1_f32].into_iter().enumerate() {
        let c = FUNNEL + Vec3::new(a.cos(), 0.0, a.sin()) * (1.75 + 0.2 * (k % 2) as f32);
        let size = 0.8 + 0.35 * hash(k as u32, 905);
        castle(&mut pile.sand, c - Vec3::Y * 0.14, size, k as u32);
        // On the largest a flag: a matchstick and a sweet's paper.
        if k == 1 || k == 3 {
            let foot = c + Vec3::Y * 0.18 * size;
            let head = foot + Vec3::new(0.02, 0.30, 0.01);
            (pile.wood).rod(foot, head, 0.004, 6);
            pile.canvas.sheet(6, 3, |u, v| {
                let wave = 0.012 * (u * 7.0).sin() * u;
                (
                    head + Vec3::new(u * 0.13, -0.085 * v * (1.0 - 0.5 * u), wave),
                    [v * 0.2, u * 0.2],
                )
            });
        }
    }
}

/// A castle out of a child's bucket: the walls lean in, four merlons stand on it, one of them has
/// broken off a little, and the sand that fell lies round its foot.
fn castle(into: &mut Parts, at: Vec3, size: f32, seed: u32) {
    let whole = |a: f32| {
        // One where a merlon stands, nought in the gaps between them.
        let wave = (a * 4.0).cos();
        let stands = ((wave + 0.25) / 0.35).clamp(0.0, 1.0);
        let worn = 1.0 - 0.7 * hash(seed * 8 + (a / TAU * 4.0 + 0.5) as u32 % 4, 906);
        stands * (0.45 + 0.55 * worn)
    };
    // How far out and how high, from the loose sand buried in the slope over the wall to the middle of the top.
    let line = [
        (0.365, 0.000, 0.0),
        (0.310, 0.075, 0.0),
        (0.240, 0.112, 0.0),
        (0.196, 0.150, 0.0),
        (0.184, 0.240, 0.0),
        (0.170, 0.330, 0.0),
        (0.176, 0.335, 0.0),
        (0.172, 0.352, 0.0),
        (0.160, 0.356, 0.075),
        (0.112, 0.356, 0.075),
        (0.104, 0.352, 0.0),
        (0.050, 0.349, 0.0),
        (0.000, 0.350, 0.0),
    ];
    let last = line.len() - 1;
    into.sheet(48, last as u32 * 2, |u, v| {
        let a = (1.0 - u) * TAU;
        let along = v * last as f32;
        let k = (along as usize).min(last - 1);
        let t = along - k as f32;
        let (r, y, up) = (
            line[k].0 + (line[k + 1].0 - line[k].0) * t,
            line[k].1 + (line[k + 1].1 - line[k].1) * t,
            line[k].2 + (line[k + 1].2 - line[k].2) * t,
        );
        // It is only sand: nowhere quite round, and crumbling.
        let crumbles = 0.006 * (a * 5.0 + y * 31.0 + seed as f32).sin()
            + 0.004 * (a * 13.0 - y * 57.0).sin()
            + 0.03 * (a * 3.0 + seed as f32).sin() * f32::from(u8::from(k == 0));
        let r = (r + crumbles * (r / 0.1).min(1.0)) * size;
        let p = at + Vec3::new(a.cos() * r, (y + up * whole(a)) * size, a.sin() * r);
        (p, [u * 1.1, v * 0.7])
    });
}

/// Planks on piles that reach down into nothing, with a rope along one side and lamps at the end.
pub fn jetty(pile: &mut Pile, colliders: &mut Vec<Collider>) {
    let from = ISLANDS[LAWN].at.x - 5.6;
    let (long, z) = (from - MOUTH.x, MOUTH.z);
    let count = (long / 0.19) as u32;
    for k in 0..count {
        let x = from - 0.095 - k as f32 * 0.19;
        let wide = 2.0 * JETTY + 0.10 * (hash(k, 910) - 0.5);
        // The grain runs along the board.
        let turn = Quat::from_rotation_y(FRAC_PI_2 + (hash(k, 911) - 0.5) * 0.018);
        let y = -0.022 + 0.008 * (hash(k, 912) - 0.5);
        pile.wood.block(
            Vec3::new(wide, 0.045, 0.172),
            0.008,
            Vec3::new(x, y, z),
            turn,
        );
    }
    for side in [-0.85, 0.85] {
        let at = Vec3::new((from + MOUTH.x) * 0.5, -0.13, z + side);
        (pile.wood).block(Vec3::new(long, 0.17, 0.10), 0.01, at, UP);
    }
    let posts = 5;
    for k in 0..posts {
        let x = from - 0.5 - k as f32 * (long - 0.8) / (posts - 1) as f32;
        for side in [-1.0, 1.0_f32] {
            let head = Vec3::new(x, 0.98, z + side * (JETTY - 0.05));
            let deep = -2.4 - 2.6 * hash(k * 2 + u32::from(side > 0.0), 913);
            pile.wood.cone(head.with_y(deep), head, 0.055, 0.075, 12);
            pile.iron.turned(
                &[(0.0, 0.0), (0.082, 0.0), (0.082, 0.05), (0.0, 0.09)],
                12,
                head,
                UP,
            );
            // Iron rope-eyelet collar around each post where the swag line hangs.
            let eye_y = Vec3::Y * -0.16;
            pile.iron.ring(head + eye_y, Vec3::Y, 0.078, 0.010);
            if k + 1 < posts {
                let next = head - Vec3::X * ((long - 0.8) / (posts - 1) as f32);
                let swag: Vec<Vec3> = (0..=6)
                    .map(|j| {
                        let t = j as f32 / 6.0;
                        let dip = 4.0 * t * (1.0 - t) * 0.26;
                        head.lerp(next, t) + eye_y - Vec3::Y * dip
                    })
                    .collect();
                pile.rope.bent(&swag, 0.016, 8);
            }
            if k == posts - 1 {
                pile.iron.rod(head, head + Vec3::Y * 0.80, 0.018, 8);
                // Turned cast-iron base collar and gallery under the lantern globe.
                pile.iron.turned(
                    &[
                        (0.0, 0.06),
                        (0.048, 0.06),
                        (0.036, 0.14),
                        (0.022, 0.18),
                        (0.0, 0.18),
                    ],
                    10,
                    head,
                    UP,
                );
                let bulb = head + Vec3::Y * 0.86;
                pile.iron.turned(
                    &[
                        (0.0, -0.12),
                        (0.028, -0.12),
                        (0.062, -0.07),
                        (0.066, -0.05),
                        (0.0, -0.05),
                    ],
                    12,
                    bulb,
                    UP,
                );
                pile.bulbs.bead(0.075, bulb, UP);
                pile.brass
                    .cone(bulb + Vec3::Y * 0.05, bulb + Vec3::Y * 0.17, 0.11, 0.02, 14);
                pile.brass.bead(0.022, bulb + Vec3::Y * 0.18, UP);
            }
        }
    }
    let deck = Vec3::new((from + MOUTH.x) * 0.5, -0.07, z);
    colliders.push(Collider::cuboid(deck, Vec3::new(long, 0.14, 2.0 * JETTY)));
    for side in [-1.0, 1.0] {
        let rail = deck + Vec3::new(0.0, 0.6, side * (JETTY + 0.02));
        colliders.push(Collider::cuboid(rail, Vec3::new(long, 1.2, 0.10)));
    }
}

/// The rock of whoever watches for falling stars: a stool, a flask, and a jar for what is caught.
pub fn lookout(pile: &mut Pile) {
    let at = ISLANDS[NET].at + Vec3::new(1.2, 0.0, -1.2);
    pile.wood.turned(
        &[(0.0, 0.40), (0.17, 0.40), (0.175, 0.44), (0.0, 0.445)],
        18,
        at,
        UP,
    );
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.3;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        (pile.wood).rod(at + out * 0.20, at + out * 0.11 + Vec3::Y * 0.41, 0.016, 7);
    }
    let jar = at + Vec3::new(0.45, 0.0, 0.25);
    pile.brass.turned(
        &[(0.0, 0.20), (0.055, 0.20), (0.055, 0.225), (0.0, 0.23)],
        16,
        jar,
        UP,
    );
    pile.teal.turned(
        &[
            (0.0, 0.0),
            (0.045, 0.0),
            (0.045, 0.17),
            (0.02, 0.20),
            (0.02, 0.24),
            (0.0, 0.24),
        ],
        14,
        jar + Vec3::new(-0.2, 0.0, 0.12),
        UP,
    );
}
