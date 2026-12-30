//! What does not move: the pot, the hook, the box for the palm, the bath, the tea table, the cloud
//! and the corridor up the wall.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::cast::{TEA, on_east_wall};
use super::super::furniture::{chair, cup, lamp, lamp_of, parlour_palm, round_table, table};
use super::super::kit::{Kind, Place, Set, Skin, When, hash, step};
use super::super::plan::{BATH, CEILING, CROWN, DISH, FLOORS, GALLERY, HOLLOW, HOOK, LIES, WIDE};
use super::super::slab::Slab;
use super::{FLAT, v};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// What does not move.
pub fn build(set: &mut Set) {
    // The pot, with a hollow just the size of a coconut in its earth.
    let foot = HOLLOW.with_y(0.0);
    let mut pot = set.at(Mat4::from_translation(foot), Kind::Shell, When::Both);
    pot.of(Skin::Marble, |p| {
        p.turned(
            &[
                (0.30, 0.0),
                (0.33, 0.03),
                (0.30, 0.09),
                (0.24, 0.13),
                (0.30, 0.2),
                (0.46, 0.38),
                (0.53, 0.58),
                (0.52, 0.68),
                (0.57, 0.71),
                (0.58, 0.76),
                (0.55, 0.785),
                (0.49, 0.775),
                (0.47, 0.70),
            ],
            44,
            Vec3::ZERO,
            FLAT,
        );
        // Two rings of beads.
        for (r, y, size) in [(0.468_f32, 0.39_f32, 0.016_f32), (0.542, 0.645, 0.018)] {
            for k in 0..40_u8 {
                let a = f32::from(k) / 40.0 * TAU;
                p.slab(
                    Vec3::splat(size * 2.0),
                    size,
                    v(a.cos() * r, y, a.sin() * r),
                    Quat::from_rotation_y(-a),
                );
            }
        }
    });
    pot.of(Skin::Soil, |p| {
        p.turned(
            &[
                (0.49, 0.72),
                (0.3, 0.755),
                (0.17, 0.765),
                (0.13, 0.735),
                (0.08, 0.7),
                (0.001, 0.69),
            ],
            30,
            Vec3::ZERO,
            FLAT,
        );
    });
    set.solid.push(Collider::cylinder(foot, 0.5, 0.74));

    // The post for the fire bucket, as there is one on every stage. It stands in the way.
    let mut hook = set.at(Mat4::from_translation(HOOK), Kind::Prop, When::Both);
    let floor = -HOOK.y;
    hook.of(Skin::Iron, |p| {
        p.turned(
            &[
                (0.001, 0.05),
                (0.06, 0.05),
                (0.17, 0.025),
                (0.185, 0.012),
                (0.185, 0.0),
            ]
            .map(|(r, y)| (r, y + floor))
            .into_iter()
            .rev()
            .collect::<Vec<_>>(),
            28,
            POST,
            FLAT,
        )
        .rod(POST + Vec3::Y * floor, POST + Vec3::Y * 0.92, 0.021, 14)
        .bent(
            &[
                POST + Vec3::Y * 0.36,
                POST + v(0.0, 0.41, 0.10),
                POST + v(0.0, 0.36, 0.22),
                POST + v(0.0, 0.245, 0.24),
                POST + v(0.0, 0.25, 0.29),
            ],
            0.012,
            10,
        );
        // A little shelf under it, so that it is not all on the handle.
        p.turned(
            &[
                (0.001, -0.15),
                (0.13, -0.15),
                (0.14, -0.142),
                (0.13, -0.134),
                (0.001, -0.134),
            ],
            28,
            Vec3::ZERO,
            FLAT,
        )
        .bent(
            &[
                v(0.0, -0.145, 0.02),
                POST + v(0.0, -0.17, 0.14),
                POST - Vec3::Y * 0.36,
            ],
            0.012,
            8,
        );
    });
    hook.of(Skin::Red, |p| {
        p.slab(v(0.44, 0.24, 0.02), 0.008, POST + v(0.0, 0.76, 0.008), FLAT);
    });
    hook.of(Skin::Brass, |p| {
        p.egg(Vec3::splat(0.034), POST + Vec3::Y * 0.94, FLAT);
    });
    hook.solid(v(-0.13, -0.16, -0.13), v(0.13, -0.136, 0.13));
    set.solid
        .push(Collider::cylinder((HOOK + POST).with_y(0.0), 0.19, 2.0));

    dish(set);

    // The flower box at the end of the gallery, for the palm to lie down on.
    let base = v(CROWN.x, GALLERY, CROWN.z);
    let mut stone = set.at(Mat4::from_translation(base), Kind::Shell, When::Both);
    stone.of(Skin::Marble, |p| {
        p.slab(v(1.3, 0.6, 0.62), 0.03, v(0.0, 0.34, 0.0), FLAT)
            .slab(v(1.4, 0.09, 0.72), 0.02, v(0.0, 0.66, 0.0), FLAT)
            .slab(v(1.38, 0.09, 0.7), 0.02, v(0.0, 0.045, 0.0), FLAT)
            // And a shoulder to the wall: a coconut behind it would be out of anybody's reach.
            .slab(v(0.22, 0.7, 1.08), 0.02, v(0.75, 0.35, -0.19), FLAT)
            .slab(v(1.52, 0.52, 0.42), 0.02, v(0.1, 0.26, -0.54), FLAT);
    });
    stone.of(Skin::Soil, |p| {
        p.slab(v(1.18, 0.04, 0.5), 0.015, v(0.0, 0.7, 0.0), FLAT);
    });
    stone.solid(v(-0.68, 0.0, -0.35), v(0.68, 0.72, 0.35));
    stone.solid(v(0.6, 0.0, -0.74), v(0.86, 0.7, 0.35));
    stone.solid(v(-0.66, 0.0, -0.75), v(0.86, 0.52, -0.3));

    bath(set);
    tea(set);
    cloud(set);
    corridor(set);
}

/// Where the post of the fire bucket stands from it.
const POST: Vec3 = Vec3::new(0.0, 0.0, -0.27);

/// The long silver dish on the rail, into which everybody throws back what they caught.
fn dish(set: &mut Set) {
    let mut place = set.at(Mat4::from_translation(DISH), Kind::Prop, When::Both);
    let half = v(LIES + 0.17, 0.0, 0.14);
    place.of(Skin::Enamel, |p| {
        p.block(
            v(half.x * 2.0, 0.012, half.z * 2.0),
            0.005,
            v(0.0, -0.006, 0.0),
            FLAT,
        );
        // A rolled rim, and a hollow for each.
        let rim: Vec<Vec3> = (0..=36_u8)
            .map(|k| {
                let (s, c) = (f32::from(k) / 36.0 * TAU).sin_cos();
                let square = |a: f32, e: f32| a.signum() * a.abs().powf(e);
                v(square(c, 0.35) * half.x, 0.035, square(s, 0.35) * half.z)
            })
            .collect();
        p.bent(&rim, 0.012, 8);
        for pair in rim.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            p.sheet(1, 1, |u, w| {
                let at = a.lerp(b, u) * v(1.0 - 0.06 * w, 1.0, 1.0 - 0.1 * w);
                (at.with_y(0.035 * (1.0 - w)), [u, w])
            });
        }
        for k in [-1.0_f32, 0.0, 1.0] {
            p.ring(v(k * LIES, 0.004, 0.0), Vec3::Y, 0.075, 0.006);
        }
        for x in [-0.2_f32, 0.2] {
            p.block(v(0.05, 0.05, 0.12), 0.01, v(x, -0.03, -0.02), FLAT);
        }
    });
    place.solid(-half - Vec3::Y * 0.03, half);
    for (a, b) in [
        (v(-half.x, 0.0, -half.z), v(half.x, 0.05, -half.z + 0.015)),
        (v(-half.x, 0.0, half.z - 0.015), v(half.x, 0.05, half.z)),
        (v(-half.x, 0.0, -half.z), v(-half.x + 0.015, 0.05, half.z)),
        (v(half.x - 0.015, 0.0, -half.z), v(half.x, 0.05, half.z)),
        // And low walls between the hollows, so that nothing rolls from one to the next.
        (v(-0.155, 0.0, -half.z), v(-0.145, 0.03, half.z)),
        (v(0.145, 0.0, -half.z), v(0.155, 0.03, half.z)),
    ] {
        place.solid(a, b);
    }
}

/// A tub with feet and a rolled rim, 1.7 m long.
pub fn tub(tub: &mut Place<'_>) {
    tub.of(Skin::Enamel, |p| {
        let shape = |u: f32, w: f32, inset: f32| {
            let a = u * TAU;
            let (s, c) = a.sin_cos();
            // From the bottom up to the rolled rim; one end leans further out.
            let grow = 0.72 + 0.28 * w.powf(0.6);
            let lean = if c > 0.0 { 0.07 * w } else { 0.0 };
            let x = c.signum() * c.abs().powf(0.75) * (0.80 * grow + lean - inset);
            let z = s.signum() * s.abs().powf(0.85) * (0.37 * grow - inset);
            (v(x, 0.13 + 0.48 * w + inset * (1.0 - w), z), [x, z])
        };
        p.sheet(56, 10, |u, w| shape(1.0 - u, w, 0.0));
        p.sheet(56, 10, |u, w| shape(u, w, 0.022));
        let rim: Vec<Vec3> = (0..=40)
            .map(|k| shape(k as f32 / 40.0, 1.0, 0.01).0)
            .collect();
        p.bent(&rim, 0.026, 10);
        p.sheet(1, 1, |a, b| {
            let at = v((a - 0.5) * 1.2, 0.14, (0.5 - b) * 0.5);
            (at, [a, b])
        });
    });
    tub.of(Skin::Brass, |p| {
        for (x, z) in [
            (-0.5_f32, -0.24_f32),
            (0.5, -0.24),
            (-0.5, 0.24),
            (0.5, 0.24),
        ] {
            p.bent(
                &[
                    v(x, 0.2, z),
                    v(x * 1.12, 0.12, z * 1.25),
                    v(x * 1.05, 0.03, z * 1.15),
                ],
                0.026,
                8,
            )
            .egg(v(0.05, 0.035, 0.05), v(x * 1.05, 0.032, z * 1.15), FLAT);
        }
        // The taps stand on the ceiling, as they should.
        p.rod(v(-1.02, 0.0, 0.0), v(-1.02, 0.78, 0.0), 0.02, 12)
            .bent(
                &[
                    v(-1.02, 0.76, 0.0),
                    v(-0.98, 0.84, 0.0),
                    v(-0.82, 0.84, 0.0),
                    v(-0.78, 0.76, 0.0),
                ],
                0.02,
                12,
            );
        for z in [-0.09_f32, 0.09] {
            p.rod(v(-1.02, 0.7, 0.0), v(-1.02, 0.7, z), 0.014, 10).ring(
                v(-1.02, 0.7, z),
                Vec3::Z,
                0.035,
                0.008,
            );
        }
    });
}

/// A bath on the ceiling, which to the ducks is the floor.
fn bath(set: &mut Set) {
    let world = Mat4::from_rotation_translation(Quat::from_rotation_x(PI), BATH + Vec3::Y * 0.03);
    let mut place = set.at(world, Kind::Prop, When::Both);
    tub(&mut place);
    // It has a lamp to read by, on the same floor as the bath.
    lamp(&mut place, v(0.35, 0.0, -0.85), 1.45);
    // The water lies in it as it would in any bath.
    place.only(When::Film).of(Skin::Water, |p| {
        p.sheet(6, 40, |u, w| {
            let (s, c) = (w * TAU).sin_cos();
            let x = c.signum() * c.abs().powf(0.75) * 0.79 * u;
            let z = s.signum() * s.abs().powf(0.85) * 0.35 * u;
            let y = 0.5 + 0.02 * ((x * 17.0).sin() + (z * 23.0 + x * 7.0).sin());
            (v(x, y, z), [x, z])
        });
    });
}

/// Where the standard lamp by the tea table is, in the space of those who sit there.
fn tea_lamp() -> Vec3 {
    v(-0.42, 0.0, -1.12)
}

/// Where the light over the bath comes from.
pub fn bath_light() -> Vec3 {
    BATH + v(-0.25, -1.2, 0.2)
}

/// Where its light comes from: from the lamp, but so far round the table that whoever stands in the
/// lobby sees the lit side of the china.
pub fn tea_light() -> Vec3 {
    TEA + on_east_wall() * v(-0.35, 1.7, 0.35)
}

/// On it: a cup, and another on the other side; the bowl of sugar; and how far off the cakes are.
pub const CUP: Vec3 = Vec3::new(0.24, 0.727, 0.12);
pub const BOWL: Vec3 = Vec3::new(0.0, 0.725, 0.06);
const CAKE: f32 = -0.2;

/// The tea table on the wall, laid.
fn tea(set: &mut Set) {
    let world = Mat4::from_rotation_translation(on_east_wall(), TEA);
    let mut place = set.at(world, Kind::Prop, When::Both);
    round_table(&mut place, 0.46, 0.72);
    chair(&mut place.moved(step(-0.86, 0.0, 0.0, FRAC_PI_2)));
    chair(&mut place.moved(step(0.86, 0.0, 0.0, -FRAC_PI_2)));
    lamp_of(&mut place, Skin::Wood, tea_lamp(), 1.62);
    place.of(Skin::Enamel, |p| {
        for side in [-1.0_f32, 1.0] {
            let big = Mat4::from_translation(v(side * CUP.x, CUP.y, CUP.z))
                * Mat4::from_rotation_y(0.5 * side)
                * Mat4::from_scale(Vec3::splat(1.3));
            let mut one = Parts::new();
            cup(&mut one, Vec3::ZERO);
            p.add(&one.mesh(), big);
        }
        // The sugar, in an open bowl with two ears, heaped.
        p.turned(
            &[
                (0.001, 0.0),
                (0.034, 0.0),
                (0.03, 0.012),
                (0.06, 0.035),
                (0.068, 0.062),
                (0.073, 0.066),
                (0.066, 0.066),
                (0.056, 0.04),
                (0.001, 0.03),
            ]
            .map(|(r, y)| (r, y + BOWL.y)),
            28,
            BOWL.with_y(0.0),
            FLAT,
        );
        for side in [-1.0_f32, 1.0] {
            p.ring(BOWL + v(side * 0.08, 0.045, 0.0), Vec3::Z, 0.018, 0.004);
        }
        for k in 0..17_u32 {
            let h = |s: u32| hash(k, 700 + s);
            let a = k as f32 * 2.4;
            let r = 0.043 * ((k as f32 + 0.5) / 17.0).sqrt();
            let at = BOWL + v(a.cos() * r, 0.074 - 9.0 * r * r + 0.004 * h(1), a.sin() * r);
            p.block(
                Vec3::splat(0.021),
                0.002,
                at,
                Quat::from_rotation_y(h(2) * PI) * Quat::from_rotation_x((h(3) - 0.5) * 1.4),
            );
        }
        // Cakes, on two floors.
        for (y, r) in [(0.75_f32, 0.15_f32), (0.90, 0.085)] {
            p.turned(
                &[
                    (0.001, y),
                    (r, y + 0.004),
                    (r + 0.012, y + 0.016),
                    (0.001, y + 0.01),
                ],
                24,
                v(0.0, 0.0, CAKE),
                FLAT,
            );
        }
    });
    place.of(Skin::Brass, |p| {
        p.rod(v(0.0, 0.72, CAKE), v(0.0, 1.03, CAKE), 0.006, 8)
            .ring(v(0.0, 1.05, CAKE), Vec3::Z, 0.022, 0.005);
    });
    place.of(Skin::Leather, |p| {
        for k in 0..13_u8 {
            // Nine below and four above.
            let (a, r, y) = if k < 9 {
                (f32::from(k) / 9.0 * TAU, 0.118, 0.785)
            } else {
                (f32::from(k) / 4.0 * TAU + 0.5, 0.045, 0.933)
            };
            p.egg(
                v(0.028, 0.02, 0.028),
                v(a.cos() * r, y, CAKE + a.sin() * r),
                FLAT,
            );
        }
    });
    place.only(When::Film).of(Skin::Leather, |p| {
        // Tea as deep as it gets.
        for side in [-1.0_f32, 1.0] {
            let at = v(side * CUP.x, CUP.y + 0.074, CUP.z);
            p.turned(&[(0.05, 0.0), (0.001, 0.0006)], 20, at, FLAT);
        }
    });
    // One may lean on the wall beside it, but not on the cake, and not come down on it from the
    // palm either.
    let at = TEA + v(-0.45, 0.0, 0.0);
    set.solid.push(Collider::cuboid(
        at.with_y(CEILING * 0.5),
        v(0.95, CEILING, 0.95),
    ));
}

/// A cloud of plywood on ropes over the roof.
fn cloud(set: &mut Set) {
    let top = FLOORS[3] + 1.12;
    let mut place = set.at(
        Mat4::from_translation(v(3.2, top, -5.85)),
        Kind::Prop,
        When::Both,
    );
    place.of(Skin::Linen, |p| {
        // Three cut-outs, one behind the other.
        for (n, z) in [0.86_f32, 0.0, -0.95].into_iter().enumerate() {
            let shift = n as f32 * 0.7;
            let puff = |x: f32| {
                let k = (x * 2.3 + shift).sin().abs().powf(0.6);
                let fall = 1.0 - (x / 2.45).powi(4);
                (0.10 + 0.30 * k) * fall.max(0.0)
            };
            for side in [1.0_f32, -1.0] {
                p.sheet(80, 2, |u, w| {
                    let x = (u - 0.5) * 4.9 * side;
                    // Low in front, for whoever looks up at what is on it.
                    let high = puff(x) * [0.4, 0.9, 1.8][n];
                    let low = -0.32 * (1.0 - (x / 2.45).powi(2)).max(0.0) - 0.06;
                    let y = low + (high + 0.02 - low) * w;
                    (v(x, y - 0.06, z + 0.012 * side), [x, y])
                });
            }
        }
    });
    place.of(Skin::Boards, |p| {
        p.slab(v(4.2, 0.05, 1.75), 0.01, v(0.0, -0.045, -0.02), FLAT);
    });
    place.of(Skin::Husk, |p| {
        for (x, z) in [(-1.9_f32, 0.7_f32), (1.9, 0.7), (-1.9, -0.75), (1.9, -0.75)] {
            p.rod(v(x, -0.05, z), v(x * 0.96, 2.2, z), 0.014, 6);
        }
    });
    // The harp.
    let mut harp = place.moved(step(1.02, 0.0, 0.45, -0.5));
    harp.of(Skin::Brass, |p| {
        p.bent(
            &[
                v(-0.06, 0.05, 0.0),
                v(-0.12, 0.6, 0.0),
                v(-0.22, 1.18, 0.0),
                v(-0.08, 1.32, 0.0),
                v(0.12, 1.17, 0.0),
                v(0.34, 1.22, 0.0),
                v(0.42, 1.02, 0.0),
            ],
            0.03,
            12,
        )
        .bent(
            &[v(0.42, 1.04, 0.0), v(0.24, 0.5, 0.0), v(-0.02, 0.07, 0.0)],
            0.045,
            12,
        )
        .slab(v(0.34, 0.07, 0.24), 0.02, v(0.02, 0.035, 0.0), FLAT);
        for k in 0..16_u8 {
            let t = (f32::from(k) + 1.0) / 17.0;
            let foot = v(-0.02, 0.07, 0.0).lerp(v(0.42, 1.04, 0.0), t);
            let top = v(-0.17, 1.24, 0.0).lerp(v(0.4, 1.16, 0.0), t);
            p.rod(
                foot,
                v(foot.x * 0.35 + top.x * 0.65, top.y - 0.06, 0.0),
                0.0022,
                5,
            );
        }
    });
    let mut stool = place.moved(step(1.3, 0.0, -0.1, -0.9));
    stool.of(Skin::Velvet, |p| {
        p.turned(
            &[(0.16, 0.36), (0.2, 0.4), (0.19, 0.45), (0.001, 0.46)],
            22,
            Vec3::ZERO,
            FLAT,
        );
    });
    stool.of(Skin::Wood, |p| {
        p.turned(
            &[(0.18, 0.0), (0.17, 0.02), (0.03, 0.06), (0.03, 0.37)],
            18,
            Vec3::ZERO,
            FLAT,
        );
    });
}

/// The wall that the gallery's runner goes up is a corridor to whoever lives there.
fn corridor(set: &mut Set) {
    let turn = Quat::from_rotation_z(-FRAC_PI_2);
    let world = Mat4::from_rotation_translation(turn, v(-WIDE, 8.2, 5.55));
    let mut place = set.at(world, Kind::Prop, When::Both);
    let mut stand = place.moved(step(0.2, 0.0, -1.05, 0.0));
    table(&mut stand, 0.7, 0.34, 0.76);
    lamp(&mut stand, v(0.0, 0.76, 0.0), 0.44);
    chair(&mut place.moved(step(1.35, 0.0, -1.0, 0.0)));
    parlour_palm(&mut place.moved(step(-1.0, 0.0, -1.1, 0.0)), 1.5, 900);
}
