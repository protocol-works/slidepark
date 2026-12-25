//! A bathrobe with nobody in it: towelling, a wide white collar that is folded over, a belt in a bow, and
//! slippers. It is cut from the same sheet as everybody's coats, and comes in shapes without a place or a
//! posture, for a room that hangs them on every wall at any angle.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::model::robe_cloth;
use crate::interact::kit::Parts;

/// The parts of one robe, for one distance.
#[derive(Clone, Debug)]
pub struct Robe {
    /// Round the body and inside it, in the colour of whoever wears it; its feet are at the origin and it looks along
    /// `-Z`.
    pub body: Geometry,
    /// White: the collar, the belt and its bow.
    pub trim: Geometry,
    /// Half a sleeve, a metre long along `Y`: the upper half and the lower.
    pub upper: Geometry,
    pub fore: Geometry,
    /// The turned-back end of a sleeve, round the origin, open towards `Y`.
    pub cuff: Geometry,
    /// One slipper, looking along `-Z`.
    pub slipper: Geometry,
}

/// Where the shoulders are.
pub const SHOULDER: Vec3 = Vec3::new(0.205, 1.375, 0.0);
/// The two halves of a sleeve, in metres.
pub const SLEEVE: (f32, f32) = (0.30, 0.30);

/// One ring round a body: height, half the width, half the depth, and how far the front is open, in radians to either
/// side.
const CUT: [(f32, f32, f32, f32); 10] = [
    (0.34, 0.285, 0.215, 0.16),
    (0.60, 0.262, 0.190, 0.09),
    (0.84, 0.232, 0.166, 0.03),
    (1.00, 0.196, 0.140, 0.01),
    (1.06, 0.196, 0.140, 0.02),
    (1.18, 0.216, 0.150, 0.20),
    (1.30, 0.236, 0.146, 0.36),
    (1.40, 0.228, 0.126, 0.50),
    (1.45, 0.150, 0.104, 0.62),
    (1.485, 0.092, 0.090, 0.70),
];

fn ring(v: f32) -> (f32, f32, f32, f32) {
    let at = v.clamp(0.0, 1.0) * (CUT.len() - 1) as f32;
    let i = (at as usize).min(CUT.len() - 2);
    let k = at - i as f32;
    let (a, b) = (CUT[i], CUT[i + 1]);
    let (before, after) = (CUT[i.saturating_sub(1)], CUT[(i + 2).min(CUT.len() - 1)]);
    // Cloth has no corners: the line goes through every ring, and bends on the way.
    let mix = |o: f32, a: f32, b: f32, z: f32| {
        a + 0.5 * k * (b - o + k * (2.0 * o - 5.0 * a + 4.0 * b - z + k * (3.0 * (a - b) + z - o)))
    };
    (
        mix(before.0, a.0, b.0, after.0),
        mix(before.1, a.1, b.1, after.1),
        mix(before.2, a.2, b.2, after.2),
        mix(before.3, a.3, b.3, after.3).max(0.0),
    )
}

/// A point of a body of half `w` by `d`, `a` radians round from the front.
fn round(a: f32, y: f32, w: f32, d: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    let square = |x: f32| x.signum() * x.abs().powf(0.84);
    Vec3::new(w * square(s), y, -d * square(c))
}

/// How finely one is made.
#[derive(Clone, Copy)]
struct Grain {
    body: (u32, u32),
    lining: (u32, u32),
    collar: (u32, u32),
    sleeve: (u32, u32),
    ball: (u32, u32),
    /// How often a cuff and a cap are bent lengthwise.
    cuff: u32,
    sole: Sole,
    bow: bool,
}

/// What a slipper stands on.
#[derive(Clone, Copy)]
enum Sole {
    Smooth,
    Round,
    Flat,
}

/// From an arm's length, from across the room, and from the next one.
const GRAINS: [Grain; 3] = [
    Grain {
        body: (64, 26),
        lining: (40, 20),
        collar: (7, 40),
        sleeve: (32, 18),
        ball: (8, 14),
        cuff: 5,
        sole: Sole::Smooth,
        bow: true,
    },
    Grain {
        body: (26, 12),
        lining: (12, 6),
        collar: (3, 9),
        sleeve: (10, 5),
        ball: (4, 8),
        cuff: 3,
        sole: Sole::Round,
        bow: true,
    },
    Grain {
        body: (10, 6),
        lining: (7, 2),
        collar: (1, 3),
        sleeve: (6, 1),
        ball: (2, 5),
        cuff: 1,
        sole: Sole::Flat,
        bow: false,
    },
];

/// The robe in three steps, the finest first.
pub fn robes() -> [Robe; 3] {
    GRAINS.map(sewn)
}

/// White towelling and what the robes are of, which takes the colour of whoever wears it, with `loops` as the
/// texture of its loops.
pub fn towelling(scene: &mut Scene, loops: TextureId) -> StandardMaterial {
    robe_cloth::cloth(scene, loops)
}

fn sewn(grain: Grain) -> Robe {
    let mut body = Parts::new();
    // Deep folds from the belt down, shallow ones over the back.
    let shell = |u: f32, v: f32, inset: f32| {
        let (y, w, d, open) = ring(v);
        let a = open + (TAU - 2.0 * open) * u;
        let hangs = (1.0 - v / 0.34).clamp(0.0, 1.0);
        let fold = 0.021 * hangs * (a * 8.0 + 0.9 * (a * 3.0).sin()).sin();
        let gathered = 0.006 * (-((y - 1.03) / 0.09).powi(2)).exp() * (a * 21.0).sin();
        let hem = 0.018 * hangs * (a * 2.0 + 0.7).sin();
        let out = fold + gathered - inset;
        (round(a, y + hem, w + out, d + out), [a * 0.2, y])
    };
    robe_cloth::OUTSIDE.cut(&mut body, |cloth| {
        cloth.sheet(grain.body.0, grain.body.1, |u, v| shell(1.0 - u, v, 0.0));
    });
    robe_cloth::HOLLOW.cut(&mut body, |cloth| {
        cloth.sheet(grain.lining.0, grain.lining.1, |u, v| {
            let (at, [x, y]) = shell(u, v, 0.016);
            // Behind the neck it goes up as far as the collar stands, or one would see the inside of that as a lid.
            let behind = 1.0 - (2.0 * u - 1.0).abs();
            let stands = ((v - 0.88) / 0.12).clamp(0.0, 1.0) * (0.1 + 0.9 * behind);
            (
                at + Vec3::Y * (0.036 * stands),
                [x, y - robe_cloth::HOLLOW_FROM],
            )
        });
    });

    let mut trim = Parts::new();
    // The collar: up one side of the front from the belt, round the neck, and down the other, folded outwards.
    let edge = |along: f32| {
        // From -1.0 at the belt on the left over 0.0 behind the neck to 1.0.
        let side = if along < 0.0 { -1.0 } else { 1.0 };
        let k = along.abs();
        if k > 0.36 {
            let v = 1.0 - (k - 0.36) / 0.64 * 0.60;
            let (y, w, d, open) = ring(v);
            let a = side * open;
            (round(a, y, w, d), a, y)
        } else {
            let (y, w, d, open) = ring(1.0);
            let a = side * (open + (std::f32::consts::PI - open) * (1.0 - k / 0.36));
            (round(a, y, w, d), a, y)
        }
    };
    robe_cloth::EDGE.cut(&mut trim, |cloth| {
        for inside in [false, true] {
            cloth.sheet(grain.collar.0, grain.collar.1 * 2, |u, v| {
                let along = v * 2.0 - 1.0;
                let across = if inside { u } else { 1.0 - u };
                let (at, a, y) = edge(along);
                let k = along.abs();
                let out = Vec3::new(a.sin() * 0.8, 0.0, -a.cos()).normalize_or(Vec3::NEG_Z);
                // Narrow at the belt, a hand wide over the chest, standing up behind.
                let wide = 0.030 + 0.062 * ((1.0 - k) * 3.2).min(1.0);
                let round_neck = (1.0 - k / 0.40).clamp(0.0, 1.0);
                let away = Vec3::new(a.sin().signum() * 0.92, 0.34, 0.0) * (1.0 - round_neck)
                    + (out * 0.75 + Vec3::NEG_Y * 0.65) * round_neck;
                let arch = (across * std::f32::consts::PI).sin();
                let lift = 0.014 + 0.022 * arch * (0.35 + round_neck);
                let up = Vec3::Y * (0.030 * round_neck * (1.0 - across * 0.4));
                let skin = if inside { -0.004 } else { 0.0 };
                let p = at + away * (wide * across) + out * (lift + skin) + up;
                (p, [across * 0.09, (y * 1.1).rem_euclid(0.44)])
            });
        }
    });
    // The belt, and its bow and ends a little to the left.
    let belt = |parts: &mut Parts, sides: u32| {
        parts.sheet(sides, 2, |u, v| {
            let a = TAU * (1.0 - u);
            let bulge = 0.013 + 0.010 * (v * std::f32::consts::PI).sin();
            let y = 1.008 + 0.052 * v + 0.010 * (a + 0.6).cos();
            (
                round(a, y, 0.199 + bulge, 0.143 + bulge),
                [0.045 + 0.02 * v, (a * 0.07) % 0.44],
            )
        });
    };
    robe_cloth::EDGE.cut(&mut trim, |cloth| belt(cloth, grain.body.0 / 2 + 4));
    if grain.bow {
        robe_cloth::EDGE.cut(&mut trim, |cloth| {
            let knot = Vec3::new(-0.028, 1.036, -0.176);
            let round = Mat4::from_scale_rotation_translation(
                Vec3::new(0.026, 0.024, 0.020),
                Quat::IDENTITY,
                knot,
            );
            cloth.add(&sphere_mesh(1.0, grain.ball.0, grain.ball.1), round);
            for (side, drop, sway) in [(-1.0_f32, 0.42, 0.018), (1.0, 0.34, -0.012)] {
                // A loop to either side, and an end that hangs down before the folds.
                cloth.strap(
                    &[
                        knot,
                        knot + Vec3::new(side * 0.055, 0.028, -0.014),
                        knot + Vec3::new(side * 0.088, 0.004, -0.010),
                        knot + Vec3::new(side * 0.055, -0.020, -0.012),
                        knot,
                    ],
                    Vec3::new(0.0, 0.3, 1.0).normalize(),
                    0.034,
                    0.008,
                );
                let end = knot + Vec3::new(side * 0.05 + sway, -drop, -0.055);
                cloth.strap(
                    &[
                        knot + Vec3::new(side * 0.012, -0.012, -0.006),
                        knot.lerp(end, 0.4) + Vec3::new(sway, 0.0, -0.012),
                        knot.lerp(end, 0.75) - Vec3::Z * 0.008,
                        end,
                    ],
                    Vec3::X,
                    0.040,
                    0.008,
                );
            }
        });
    }

    // A sleeve is a wide tube with creases, that are pushed together at the elbow.
    let half = |(ra, rb): (f32, f32), lower: bool| {
        let mut parts = Parts::new();
        let at = Mat4::from_scale(Vec3::new(ra, ra * 3.2, ra));
        robe_cloth::KNOB.cut(&mut parts, |cloth| {
            cloth.add(&sphere_mesh(1.0, grain.ball.0, grain.ball.1), at);
        });
        let piece = if lower {
            robe_cloth::LOWER
        } else {
            robe_cloth::UPPER
        };
        let creased = |turn: f32, v: f32| {
            let near = if lower { 1.0 - v } else { v };
            let deep = 0.0022 + 0.0068 * near * near;
            let crease = deep * (v * 26.0 + (turn * 2.0).sin() * 1.7 + (turn + 1.0).cos()).sin();
            (ra + (rb - ra) * v + crease, 1.0 - 0.06 * (turn * 2.0).cos())
        };
        piece.cut(&mut parts, |cloth| {
            cloth.sheet(grain.sleeve.0, grain.sleeve.1, |u, v| {
                let turn = u * TAU;
                let (r, flat) = creased(turn, v);
                (
                    Vec3::new(r * turn.cos() * flat, v, r * turn.sin()),
                    [turn * ra, v * 0.42],
                )
            });
        });
        if lower {
            // Nobody's arm is in it: one looks into the dark.
            robe_cloth::INSIDE.cut(&mut parts, |cloth| {
                cloth.sheet(grain.sleeve.0, grain.sleeve.1.max(3), |u, v| {
                    let turn = -u * TAU;
                    let y = 1.0 - 0.7 * v;
                    let (r, flat) = creased(turn, y);
                    // It closes before the elbow.
                    let shut = 1.0 - ((v - 0.75) / 0.25).clamp(0.0, 1.0).powi(2);
                    let r = (r - 0.006) * shut;
                    (
                        Vec3::new(r * turn.cos() * flat, y, r * turn.sin()),
                        [turn.abs() * rb, 1.0 - 0.9 * v],
                    )
                });
            });
        }
        Geometry::custom(parts.mesh())
    };
    let upper = half((0.082, 0.078), false);
    let fore = half((0.078, 0.092), true);

    let mut cuff = Parts::new();
    robe_cloth::EDGE.cut(&mut cuff, |cloth| {
        cloth.sheet(grain.sleeve.0, grain.cuff, |u, v| {
            // Over the end of the sleeve and back.
            let turn = u * TAU;
            let bend = v * 1.25 - 0.25;
            let (r, y) = if bend < 0.0 {
                (0.087, bend * 0.10)
            } else {
                (
                    0.0885
                        + 0.013 * (bend * std::f32::consts::PI).sin().max(0.0)
                        + 0.013 * (1.0 - bend),
                    -0.075 * bend,
                )
            };
            (
                Vec3::new(r * turn.cos(), y + 0.012, r * turn.sin()),
                [0.05 * v, (turn * 0.07) % 0.44],
            )
        });
    });

    let mut slipper = Parts::new();
    // The sole is dark, or two white eggs would lie there on the tiles.
    robe_cloth::INSIDE.cut(&mut slipper, |cloth| {
        let sole = Vec3::new(0.063, 0.014, 0.147);
        let at = Vec3::new(0.0, 0.010, -0.03);
        let round = Mat4::from_scale_rotation_translation(sole, Quat::IDENTITY, at);
        match grain.sole {
            Sole::Smooth => cloth.egg(sole, at, Quat::IDENTITY),
            Sole::Round => cloth.add(&sphere_mesh(1.0, 4, 10), round),
            Sole::Flat => cloth.cuboid(sole * Vec3::new(1.7, 1.6, 1.8), at, Quat::IDENTITY),
        };
    });
    robe_cloth::EDGE.cut(&mut slipper, |cloth| {
        // Over the toes only.
        let (across, along) = (grain.ball.1, grain.ball.0);
        for inside in [false, true] {
            cloth.sheet(across, along, |u, v| {
                let u = if inside { 1.0 - u } else { u };
                let a = std::f32::consts::PI * u;
                let k = v * 0.62;
                let r = (1.0 - (1.0 - k * 1.1).powi(2)).max(0.0).sqrt();
                let skin = if inside { 0.93 } else { 1.0 };
                let z = -0.166 + 0.24 * k;
                (
                    Vec3::new(
                        -0.055 * r * a.cos() * skin,
                        0.012 + 0.062 * r * a.sin() * skin,
                        z,
                    ),
                    [u * 0.1, v * 0.2],
                )
            });
        }
    });
    Robe {
        body: Geometry::custom(body.mesh()),
        trim: Geometry::custom(trim.mesh()),
        upper,
        fore,
        cuff: Geometry::custom(cuff.mesh()),
        slipper: Geometry::custom(slipper.mesh()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_robe_stands_on_the_floor_and_is_as_tall_as_a_coat() {
        for robe in robes() {
            let Some(body) = robe.body.local_aabb() else {
                panic!("a robe without a body")
            };
            assert!(body.min.y > 0.3 && body.max.y < 1.55, "{body:?}");
            let Some(slipper) = robe.slipper.local_aabb() else {
                panic!("a robe without slippers")
            };
            assert!(
                slipper.min.y > -0.005 && slipper.max.y < 0.12,
                "{slipper:?}"
            );
        }
    }

    #[test]
    fn the_farther_off_the_fewer_corners() {
        let of = |shape: &Geometry| shape.to_mesh_data().triangle_count();
        let all = robes().map(|robe| {
            let pair = of(&robe.upper) + of(&robe.fore) + of(&robe.cuff) + of(&robe.slipper);
            of(&robe.body) + of(&robe.trim) + pair * 2
        });
        println!("triangles of a robe: {all:?}");
        let [near, across, far] = all;
        assert!(near < 25_000 && across < 4_000 && far < 800, "{all:?}");
    }
}
