//! What has been screwed to the brick since: bulkhead lamps on their conduit, the rising main
//! and the ladders.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::{BELL, EAST, HIGH, NORTH, PIER, PIT, PITCH, SOUTH, SPRING, Set, WEST, geo::Plain};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// A lamp on the brick: where its back plate is, which way it looks, and how bright.
struct Lamp {
    at: Vec3,
    out: Vec3,
    power: f32,
}

/// A [`Lamp`].
const fn lamp(x: f32, y: f32, z: f32, out: Vec3, power: f32) -> Lamp {
    Lamp {
        at: Vec3::new(x, y, z),
        out,
        power,
    }
}

/// When a lamp burns.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Burns {
    /// Still, today.
    Always,
    /// When somebody throws the switch by the railings.
    Switched,
    /// Not for years.
    Once,
}

/// The lamps that still burn, the near ones first.
const LAMPS: [Lamp; 13] = [
    lamp(-1.8, 2.42, 6.75, Vec3::X, 1.0),
    lamp(4.5, 2.5, 11.5, Vec3::NEG_Z, 1.0),
    lamp(-7.0, 2.5, 2.9, Vec3::X, 1.0),
    lamp(2.25, 2.42, -1.8, Vec3::Z, 1.0),
    lamp(6.3, 2.42, -6.75, Vec3::NEG_X, 1.0),
    lamp(-6.3, 2.5, -2.25, Vec3::X, 1.0),
    // One on either side of the way out, across the face of the gate.
    lamp(-6.56, 2.42, -6.3, Vec3::Z, 1.1),
    lamp(-6.6, 2.42, -2.7, Vec3::NEG_Z, 1.1),
    // Out in the hall, where nobody has changed a bulb for decades.
    lamp(15.3, 2.3, -2.25, Vec3::NEG_X, 1.4),
    lamp(10.8, 2.3, -24.75, Vec3::NEG_X, 1.5),
    lamp(19.8, 2.3, -15.75, Vec3::NEG_X, 1.5),
    lamp(11.25, 2.3, 7.2, Vec3::NEG_Z, 1.2),
    lamp(-6.3, 2.3, -20.25, Vec3::X, 1.2),
];
/// How many of them light what moves, at runtime.
const NEAR: usize = 8;
/// The line of lamps down the middle of the hall that the switch lights, one after the other.
const LINE: [Lamp; 5] = [
    lamp(-1.8, 2.3, -15.75, Vec3::X, 1.0),
    lamp(1.8, 2.3, -20.25, Vec3::NEG_X, 1.0),
    lamp(-1.8, 2.3, -24.75, Vec3::X, 1.0),
    lamp(1.8, 2.3, -29.25, Vec3::NEG_X, 1.0),
    lamp(-1.8, 2.3, -33.75, Vec3::X, 1.0),
];
/// Lamps whose bulbs have gone.
const DEAD: [Lamp; 3] = [
    lamp(-4.5, 2.5, 11.5, Vec3::NEG_Z, 0.0),
    lamp(-2.7, 2.42, 2.25, Vec3::NEG_X, 0.0),
    lamp(2.25, 2.42, 7.2, Vec3::Z, 0.0),
];

/// A lamp as the zone plays it.
#[derive(Clone, Copy)]
pub(super) struct Bulb {
    pub(super) at: Vec3,
    pub(super) out: Vec3,
    pub(super) burns: Burns,
    /// The glass, which glows.
    pub(super) glass: NodeId,
    /// Its light at runtime, how bright that is while it burns, and at most when the bell is
    /// struck. The bake has the light of those that still burn, so theirs is only for what moves.
    pub(super) light: usize,
    pub(super) rest: f32,
    pub(super) flare: f32,
    /// How far down the switched line it is, from one.
    pub(super) place: f32,
}

/// Builds the fittings.
pub(super) fn build(set: &mut Set<'_, '_>) -> Vec<Bulb> {
    main(set);
    tie_rods(set);
    lamps(set)
}

/// Wrought-iron vault tie-rods with central forged turnbuckles and pier patress plates along the
/// arcade lines, clearing every bay interior, boat, stream and splash.
fn tie_rods(set: &mut Set<'_, '_>) {
    let mut iron = Parts::new();
    let y = SPRING - 0.33;
    let half = PIER * 0.5;
    let span = |iron: &mut Parts, a: Vec3, b: Vec3| {
        let dir = (b - a).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_arc(Vec3::Y, dir);
        let mid = (a + b) * 0.5;
        // Two rods meeting at a forged central turnbuckle.
        iron.rod(a, mid - dir * 0.13, 0.015, 10)
            .rod(mid + dir * 0.13, b, 0.015, 10)
            .turned(
                &[
                    (0.0, -0.145),
                    (0.026, -0.145),
                    (0.028, -0.115),
                    (0.022, -0.095),
                    (0.022, 0.095),
                    (0.028, 0.115),
                    (0.026, 0.145),
                    (0.0, 0.145),
                ],
                12,
                mid,
                turn,
            );
        // Cast-iron patress anchor collars seated against each pier face.
        for (end, face) in [(a, dir), (b, -dir)] {
            iron.turned(
                &[
                    (0.0, 0.0),
                    (0.072, 0.0),
                    (0.072, 0.014),
                    (0.048, 0.024),
                    (0.032, 0.042),
                    (0.024, 0.056),
                    (0.0, 0.056),
                ],
                14,
                end,
                Quat::from_rotation_arc(Vec3::Y, face),
            );
        }
    };
    // Along the two nave pier lines and the east railing arcade.
    for x in [-0.5 * PITCH, 0.5 * PITCH, EAST] {
        for j in 0..5 {
            let z0 = SOUTH - PITCH * j as f32 - half;
            let z1 = SOUTH - PITCH * (j + 1) as f32 + half;
            span(&mut iron, Vec3::new(x, y, z0), Vec3::new(x, y, z1));
        }
    }
    // Across the north railing arcade.
    for i in 0..3 {
        let x0 = WEST + PITCH * i as f32 + half;
        let x1 = WEST + PITCH * (i + 1) as f32 - half;
        span(&mut iron, Vec3::new(x0, y, NORTH), Vec3::new(x1, y, NORTH));
    }
    set.detail(iron.mesh(), set.mats.iron, "tie-rods");
}

/// A cast bulkhead fitting: an oval dish, a prismatic glass and a cage over it.
fn bulkhead(iron: &mut Parts, glass: &mut Parts, at: Vec3, out: Vec3) {
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    let place = Mat4::from_rotation_translation(turn, at);
    let oval = |r: f32| Vec3::new(0.78, 1.0, 1.0) * r;
    let face = Quat::from_rotation_arc(Vec3::Y, Vec3::Z);
    let mut body = Parts::new();
    body.turned(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.15, 0.02),
            (0.14, 0.028),
            (0.138, 0.06),
            (0.15, 0.066),
            (0.15, 0.08),
            (0.128, 0.086),
            (0.122, 0.08),
            (0.122, 0.05),
            (0.0, 0.05),
        ],
        26,
        Vec3::ZERO,
        face,
    );
    iron.add(
        &body.mesh(),
        place * Mat4::from_scale(Vec3::new(0.78, 1.0, 1.0)),
    );
    let mut lens = Parts::new();
    lens.turned(
        &[
            (0.12, 0.07),
            (0.118, 0.1),
            (0.1, 0.135),
            (0.065, 0.158),
            (0.0, 0.168),
        ],
        22,
        Vec3::ZERO,
        face,
    );
    glass.add(
        &lens.mesh(),
        place * Mat4::from_scale(Vec3::new(0.78, 1.0, 1.0)),
    );
    // The cage: two hoops and two bars, clear of the glass.
    let mut cage = Parts::new();
    for k in 0..2 {
        let a = k as f32 * FRAC_PI_2;
        let line: Vec<Vec3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0 * PI;
                let side = Vec3::new(a.cos() * 0.78, a.sin(), 0.0) * (-0.138 * t.cos());
                side + Vec3::Z * (0.075 + 0.108 * t.sin().max(0.0).powf(0.8))
            })
            .collect();
        cage.bent(&line, 0.0052, 6);
    }
    let hoop: Vec<Vec3> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * TAU;
            oval(0.098) * Vec3::new(a.cos(), a.sin(), 0.0) + Vec3::Z * 0.158
        })
        .collect();
    cage.bent(&hoop, 0.0045, 6);
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2 + 0.785;
        cage.turned(
            &[(0.011, 0.0), (0.009, 0.005), (0.0, 0.006)],
            8,
            oval(0.139) * Vec3::new(a.cos(), a.sin(), 0.0) + Vec3::Z * 0.082,
            face,
        );
    }
    iron.add(&cage.mesh(), place);
}

fn lamps(set: &mut Set<'_, '_>) -> Vec<Bulb> {
    let (mut close, mut far) = (Parts::new(), Parts::new());
    let mut bulbs = Vec::new();
    let glass = StandardMaterial::from_hex(0xffc07a)
        .with_roughness(0.35)
        .with_rim(0.0)
        .with_clearcoat(0.5, 0.15);
    let all = LAMPS
        .iter()
        .map(|l| (l, Burns::Always))
        .chain(LINE.iter().map(|l| (l, Burns::Switched)))
        .chain(DEAD.iter().map(|l| (l, Burns::Once)));
    let mut place = 0.0;
    for (k, (l, burns)) in all.enumerate() {
        let mut lens = Parts::new();
        let there = l.at.x > EAST + 0.1 || l.at.z < NORTH - 0.1;
        let iron = if there { &mut far } else { &mut close };
        bulkhead(iron, &mut lens, l.at, l.out);
        conduit(iron, l.at, l.out);
        // The further off the bell, the harder its lamp has to flare to be seen to.
        let flare = (9.0 + 1.5 * (l.at.distance(BELL) - 6.0).max(0.0)).min(44.0);
        let material = if burns == Burns::Always {
            set.baked.points.push(PointLight::new(
                l.at + l.out * 0.42,
                0xffc389,
                7.0 * l.power,
                11.0,
            ));
            glass.with_emissive(GLOW)
        } else {
            glass.with_color_hex(0x77705f)
        };
        let (rest, reach) = match burns {
            Burns::Always if k < NEAR => (1.4, 6.5),
            Burns::Always => (0.0, 9.0),
            Burns::Switched => (9.0, 9.0),
            Burns::Once => (3.0, 6.5),
        };
        let light =
            set.scene
                .add_point_light(PointLight::new(l.at + l.out * 0.36, 0xffc389, 0.0, reach));
        if burns == Burns::Switched {
            place += 1.0;
        }
        let node = set.detail(lens.mesh(), material, "lamp-glass");
        if let Some(mesh) = set.scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
        bulbs.push(Bulb {
            at: l.at,
            out: l.out,
            burns,
            glass: node,
            light,
            rest,
            flare,
            place,
        });
    }
    for iron in [close, far] {
        set.detail(iron.mesh(), set.mats.iron, "lamps");
    }
    bulbs
}

/// How bright the glass of a burning lamp is.
pub(super) const GLOW: f32 = 2.2;

/// Steel conduit from a lamp up the wall and out of sight, on its saddles.
fn conduit(iron: &mut Parts, at: Vec3, out: Vec3) {
    let wall = at + out * 0.018;
    let top = wall.with_y(SPRING - 0.27);
    iron.rod(wall + Vec3::Y * 0.14, top, 0.0125, 10);
    iron.turned(
        &[(0.0, 0.0), (0.019, 0.0), (0.019, 0.03), (0.0125, 0.036)],
        12,
        wall + Vec3::Y * 0.135,
        Quat::IDENTITY,
    );
    let side = Vec3::Y.cross(out);
    let mut y = at.y + 0.42;
    while y < top.y - 0.1 {
        let p = wall.with_y(y);
        iron.strap(
            &[
                p - side * 0.034 - out * 0.014,
                p - side * 0.016 - out * 0.013,
                p - side * 0.0135 + out * 0.006,
                p + out * 0.015,
                p + side * 0.0135 + out * 0.006,
                p + side * 0.016 - out * 0.013,
                p + side * 0.034 - out * 0.014,
            ],
            Vec3::Y,
            0.018,
            0.002,
        );
        y += 0.55;
    }
}

/// The rising main: a flanged pipe along the west wall that turns up into the water, and the
/// ladder that goes up beside it.
fn main(set: &mut Set<'_, '_>) {
    let mut pipe = Parts::new();
    let r = 0.11;
    let x = WEST - 0.25 + 0.2;
    let flange = |pipe: &mut Parts, at: Vec3, axis: Vec3| {
        let turn = Quat::from_rotation_arc(Vec3::Y, axis);
        pipe.turned(
            &[
                (0.0, -0.024),
                (0.17, -0.024),
                (0.175, -0.019),
                (0.175, -0.003),
                (0.168, 0.0),
                (0.175, 0.003),
                (0.175, 0.019),
                (0.17, 0.024),
                (0.0, 0.024),
            ],
            28,
            at,
            turn,
        );
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU + 0.2;
            let off = turn * Vec3::new(a.cos(), 0.0, a.sin()) * 0.143;
            for way in [1.0, -1.0] {
                pipe.turned(
                    &[
                        (0.0, 0.022),
                        (0.016, 0.022),
                        (0.016, 0.037),
                        (0.008, 0.039),
                        (0.008, 0.047),
                        (0.0, 0.048),
                    ],
                    6,
                    at + off,
                    Quat::from_rotation_arc(Vec3::Y, axis * way),
                );
            }
        }
    };
    let z = 9.0 + 1.35;
    let up = Vec3::new(x, 0.0, z);
    pipe.rod(up, up + Vec3::Y * (HIGH + 0.4), r, 24);
    for y in [0.5, 1.9, 3.3, 4.6] {
        flange(&mut pipe, up + Vec3::Y * y, Vec3::Y);
    }
    set.colliders.push(Collider::cylinder(up, 0.17, HIGH));
    // Brackets hold it off the wall.
    for y in [1.25, 2.7, 4.1] {
        pipe.strap(
            &(0..=12)
                .map(|k| {
                    let a = k as f32 / 12.0 * PI;
                    up + Vec3::new(a.sin() * (r + 0.006), y, -a.cos() * (r + 0.006))
                })
                .collect::<Vec<_>>(),
            Vec3::Y,
            0.05,
            0.008,
        );
        for s in [-1.0, 1.0] {
            pipe.block(
                Vec3::new(0.2, 0.05, 0.01),
                0.003,
                up + Vec3::new(-0.1, y, s * (r + 0.006)),
                Quat::IDENTITY,
            );
        }
    }
    for y in [0.5, 1.9, 3.3, 4.6] {
        let at = up + Vec3::Y * y;
        set.rust
            .round(
                &[
                    (0.17, -0.024),
                    (0.175, -0.003),
                    (0.168, 0.0),
                    (0.175, 0.003),
                    (0.175, 0.019),
                    (0.12, 0.024),
                ],
                0.09,
                at,
                Quat::IDENTITY,
            )
            .round(&[(r, -0.03), (r, -0.6)], 0.34, at, Quat::IDENTITY);
    }
    set.rust
        .round(&[(r, 0.0), (r, 0.45)], 0.3, up, Quat::IDENTITY);
    set.detail(pipe.mesh(), set.mats.iron, "main");

    let mut ladder = Parts::new();
    climb(
        &mut ladder,
        Vec3::new(WEST - 0.25, 0.0, 7.9),
        Vec3::X,
        0.0,
        HIGH + 0.7,
    );
    climb(
        &mut ladder,
        Vec3::new(-2.25, PIT, NORTH - 0.45),
        Vec3::NEG_Z,
        0.0,
        6.4,
    );
    climb(
        &mut ladder,
        Vec3::new(EAST + PITCH_EAST - 0.45, PIT, -2.25),
        Vec3::NEG_X,
        0.0,
        6.6,
    );
    set.detail(ladder.mesh(), set.mats.rust, "ladder");
    set.colliders.push(Collider::aabb(
        Vec3::new(WEST - 0.25, 0.0, 7.9 - 0.24),
        Vec3::new(WEST - 0.02, HIGH, 7.9 + 0.24),
    ));
}

const PITCH_EAST: f32 = 2.0 * super::PITCH;

/// A ladder of flat stringers and round rungs against a wall at `foot`, facing `out`.
fn climb(iron: &mut Parts, foot: Vec3, out: Vec3, from: f32, to: f32) {
    let side = Vec3::Y.cross(out);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    for s in [-1.0_f32, 1.0] {
        iron.plain(
            Vec3::new(0.012, to - from, 0.055),
            0.003,
            foot + out * 0.17 + side * (s * 0.2) + Vec3::Y * ((from + to) * 0.5),
            turn,
        );
        let mut y = from + 0.4;
        while y < to {
            iron.plain(
                Vec3::new(0.012, 0.05, 0.16),
                0.003,
                foot + out * 0.08 + side * (s * 0.2) + Vec3::Y * y,
                turn,
            );
            y += 1.4;
        }
    }
    let mut y = from + 0.3;
    while y < to - 0.1 {
        iron.rod(
            foot + out * 0.17 - side * 0.205 + Vec3::Y * y,
            foot + out * 0.17 + side * 0.205 + Vec3::Y * y,
            0.011,
            8,
        );
        y += 0.28;
    }
}
