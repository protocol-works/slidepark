//! What the film is cut with: the three wheels on their stands, and the table in the middle of the
//! drum with a cup on it that cannot make up its mind.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::mats::{Works, place};
use super::plan::{Bay, HUBS, RIM, TABLE};
use super::state::Cutting;
use super::take::LONG;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zone::Collider;
use crate::zones::cinema::{hash, shash};

const LEVEL: Quat = Quat::IDENTITY;
/// How high the table is, and half its size.
pub const HIGH: f32 = 0.92;
const HALF: Vec2 = Vec2::new(1.75, 0.82);
/// Where the cup stands on it.
const CUP: Vec3 = Vec3::new(TABLE.x - 1.05, HIGH, TABLE.z + 0.42);
/// Pieces it breaks into.
const SHARDS: usize = 9;
/// The small dial in the middle of a wheel.
const DIAL: f32 = 0.150;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Desk {
    /// By part of the picture.
    pub wheels: [NodeId; 3],
    hands: [NodeId; 3],
    spools: [[NodeId; 2]; 3],
    plates: [NodeId; 2],
    shards: [NodeId; SHARDS],
}

/// Where on a dial `t` is, clockwise from the top.
fn on_dial(t: f32) -> f32 {
    (t / LONG - 0.5) * TAU * 0.86
}

/// Builds it.
pub fn build(works: &mut Works<'_>) -> Desk {
    let m = works.m;
    let mut wheels = Vec::new();
    let mut hands = Vec::new();
    let mut spools = Vec::new();
    for (bay, hub) in Bay::ALL.into_iter().zip(HUBS) {
        stand(works, hub);
        let mut rim = Parts::new();
        let ring = relic::core::torus_mesh(RIM, 0.024, 14, 72);
        rim.add(&ring, Mat4::IDENTITY);
        rim.turned(
            &[
                (0.0, -0.05),
                (0.07, -0.05),
                (0.17, 0.0),
                (0.17, 0.022),
                (0.0, 0.03),
            ],
            40,
            Vec3::ZERO,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        for k in 0..6 {
            let (s, c) = (TAU * k as f32 / 6.0).sin_cos();
            let way = Vec3::new(s, c, 0.0);
            rim.cone(way * 0.15, way * (RIM - 0.01), 0.018, 0.012, 12);
            rim.bead(0.027, way * RIM, LEVEL);
        }
        // One handle, of dark wood, so that one sees it go round.
        rim.rod(Vec3::Y * RIM, Vec3::new(0.0, RIM, 0.05), 0.012, 10);
        let wheel = works.mover(rim, m.brass, "cutting-wheel", hub);
        let mut grip = Parts::new();
        grip.turned(
            &[
                (0.0, 0.05),
                (0.020, 0.05),
                (0.028, 0.09),
                (0.024, 0.14),
                (0.0, 0.155),
            ],
            18,
            Vec3::Y * RIM,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        let grip = grip.spawn(
            works.scene,
            m.dark,
            "cutting-grip",
            Pose3::new(Vec3::ZERO, LEVEL),
        );
        works.scene.graph_mut().set_parent(grip, Some(wheel));
        works.loose.push(grip);
        wheels.push(wheel);

        // The dial: enamel, a stroke for every second, a drop of amber at what is worth stopping for.
        let face = hub + Vec3::Z * 0.034;
        let mut enamel = Parts::new();
        enamel.turned(
            &[(0.0, 0.0), (DIAL, 0.0), (DIAL, 0.004), (0.0, 0.006)],
            40,
            face,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        works.trinket(enamel, m.white, "cutting-dial");
        let mut strokes = Parts::new();
        for k in 0..=20 {
            let a = on_dial(k as f32);
            let long = if k % 5 == 0 { 0.022 } else { 0.012 };
            let turn = Quat::from_rotation_z(-a);
            strokes.cuboid(
                Vec3::new(0.0025, long, 0.002),
                face + Vec3::Z * 0.006 + turn * Vec3::Y * (DIAL - 0.008 - long * 0.5),
                turn,
            );
        }
        // A pin at either end, against which the hand knocks.
        for t in [0.0, LONG] {
            let turn = Quat::from_rotation_z(-on_dial(t) - 0.09 * (t - 1.0).signum());
            let foot = face + turn * Vec3::Y * (DIAL - 0.040);
            strokes.rod(foot, foot + Vec3::Z * 0.020, 0.0045, 10);
        }
        works.trinket(strokes, m.iron.with_color_hex(0x14110e), "cutting-strokes");
        let print = plain(PRINT, 0.6, 0.0);
        works.trinket(
            picture(bay, face + Vec3::Z * 0.0065),
            print,
            "cutting-picture",
        );
        let mut drops = Parts::new();
        for at in bay.moments() {
            let turn = Quat::from_rotation_z(-on_dial(*at));
            drops.bead(
                0.0075,
                face + Vec3::Z * 0.006 + turn * Vec3::Y * (DIAL - 0.042),
                LEVEL,
            );
        }
        let amber = plain(0xff8a1e, 0.2, 0.0).with_emissive(1.6);
        works.trinket(drops, amber, "cutting-marks");
        let mut hand = Parts::new();
        hand.cone(Vec3::Y * -0.03, Vec3::Y * (DIAL - 0.03), 0.004, 0.0015, 8);
        hand.bead(0.009, Vec3::ZERO, LEVEL);
        let red = plain(0xb3271a, 0.35, 0.1);
        hands.push(works.mover(hand, red, "cutting-hand", face + Vec3::Z * 0.012));
        spools.push([-1.0_f32, 1.0].map(|side| {
            let at = hub + Vec3::new(0.40 * side, -0.52, -0.10);
            works.mover(
                spool(0.17),
                m.iron.with_color_hex(0xb0a89c),
                "cutting-spool",
                at,
            )
        }));
    }
    let three = |nodes: Vec<NodeId>| [nodes[0], nodes[1], nodes[2]];
    let (plates, shards) = table(works);
    Desk {
        wheels: three(wheels),
        hands: three(hands),
        spools: [spools[0], spools[1], spools[2]],
        plates,
        shards,
    }
}

/// The colour of the pictures on the dials.
const PRINT: u32 = 0x1f7f8c;

/// The small picture on the dial of `bay`, whose middle is at `face`: what its wheel winds. Somebody dives, the wind
/// blows, and water falls.
fn picture(bay: Bay, face: Vec3) -> Parts {
    const FLAT: f32 = 0.0016;
    let mut parts = Parts::new();
    let at = |x: f32, y: f32| face + Vec3::new(x, y, 0.0);
    // A line of ink through `points`, each with where it goes along X and along Y.
    let line = |parts: &mut Parts, points: &[(f32, f32)], wide: f32| {
        let on = |k: f32| {
            let last = points.len() - 1;
            let low = ((k * last as f32) as usize).min(last.saturating_sub(1));
            let part = k * last as f32 - low as f32;
            let get = |n: usize| points.get(n).copied().unwrap_or_default();
            let ((a, b), (c, d)) = (get(low), get(low + 1));
            Vec2::new(a + (c - a) * part, b + (d - b) * part)
        };
        let cells = (points.len() as u32 - 1) * 2;
        parts.sheet(cells, 1, |u, v| {
            let along = (on((u + 0.02).min(1.0)) - on((u - 0.02).max(0.0))).normalize_or(Vec2::X);
            let side = Vec2::new(-along.y, along.x) * (wide * (v - 0.5));
            let spot = on(u) + side;
            (at(spot.x, spot.y) + Vec3::Z * 0.0006, [u, v])
        });
    };
    let waves = |parts: &mut Parts, y: f32, half: f32| {
        let points: Vec<(f32, f32)> = (0..=24)
            .map(|k| {
                let x = half * (k as f32 / 12.0 - 1.0);
                (x, y + 0.0055 * (x * TAU / 0.036).sin())
            })
            .collect();
        line(parts, &points, 0.0055);
    };
    match bay {
        Bay::Pool => {
            // Head down, arms first.
            line(&mut parts, &[(-0.034, 0.062), (-0.012, 0.030)], 0.011);
            line(&mut parts, &[(-0.012, 0.032), (0.012, -0.004)], 0.021);
            line(&mut parts, &[(0.010, -0.002), (0.030, -0.030)], 0.008);
            parts.egg(Vec3::new(0.0105, 0.0105, FLAT), at(0.024, -0.008), LEVEL);
            waves(&mut parts, -0.046, 0.050);
            waves(&mut parts, -0.062, 0.034);
        }
        Bay::Deck => {
            // Three gusts, two of which curl over at their end.
            for (y, from, to, curl) in [
                (0.026, -0.058, 0.026, 0.017),
                (0.0, -0.068, 0.054, 0.0),
                (-0.026, -0.050, 0.022, -0.017),
            ] {
                let mut points = vec![(from, y), (to, y)];
                if curl != 0.0 {
                    points.extend((1..=14).map(|k| {
                        let a = k as f32 / 14.0 * 1.45 * PI;
                        let r = curl * (1.0 - 0.25 * k as f32 / 14.0);
                        (to + r.abs() * a.sin(), y + curl - r * a.cos())
                    }));
                }
                line(&mut parts, &points, 0.0075);
            }
        }
        Bay::Tower => {
            // A drop, over what it falls into.
            parts.sheet(28, 6, |u, v| {
                let a = u * TAU;
                let (s, c) = a.sin_cos();
                let narrow = if c > 0.0 {
                    1.0 - 0.72 * c.powf(1.4)
                } else {
                    1.0
                };
                let tall = if c > 0.0 { 0.056 } else { 0.026 };
                let spot = at(s * 0.026 * narrow * v, 0.004 + c * tall * v);
                (spot + Vec3::Z * 0.0006, [u, v])
            });
            waves(&mut parts, -0.040, 0.046);
            waves(&mut parts, -0.056, 0.036);
        }
    }
    parts
}

/// A film spool about Z: two flanges with holes, and the film between them.
fn spool(radius: f32) -> Parts {
    let mut spool = Parts::new();
    let along = Quat::from_rotation_x(FRAC_PI_2);
    for z in [-0.022, 0.022] {
        spool.ring(Vec3::Z * z, Vec3::Z, radius, 0.006);
        for k in 0..5 {
            let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
            let way = Vec3::new(s, c, 0.0);
            let turn = Quat::from_rotation_z(-TAU * k as f32 / 5.0);
            spool.block(
                Vec3::new(radius * 0.36, radius * 0.94, 0.003),
                0.001,
                way * radius * 0.5 + Vec3::Z * z,
                turn,
            );
        }
    }
    spool.turned(
        &[
            (0.0, -0.019),
            (radius * 0.72, -0.019),
            (radius * 0.72, 0.019),
            (0.0, 0.019),
        ],
        32,
        Vec3::ZERO,
        along,
    );
    spool.turned(
        &[(0.0, -0.04), (0.018, -0.04), (0.018, 0.04), (0.0, 0.04)],
        12,
        Vec3::ZERO,
        along,
    );
    spool
}

/// The stand of a wheel: a turned column with arms for two spools.
fn stand(works: &mut Works<'_>, hub: Vec3) {
    let m = works.m;
    let foot = hub.with_y(0.0) - Vec3::Z * 0.12;
    let mut iron = Parts::new();
    iron.turned(
        &[
            (0.0, 0.0),
            (0.27, 0.0),
            (0.28, 0.03),
            (0.22, 0.06),
            (0.10, 0.10),
            (0.065, 0.20),
            (0.055, 0.45),
            (0.075, 0.60),
            (0.055, 0.66),
            (0.055, 0.74),
            (0.085, 0.80),
            (0.085, 0.92),
            (0.05, 0.95),
            (0.0, 0.955),
        ],
        36,
        foot,
        LEVEL,
    );
    for side in [-1.0_f32, 1.0] {
        let end = hub + Vec3::new(0.40 * side, -0.52, -0.16);
        iron.bent(
            &[
                foot + Vec3::new(0.03 * side, 0.52, 0.0),
                foot + Vec3::new(0.20 * side, 0.46, 0.0),
                end + Vec3::Y * 0.02,
                end,
            ],
            0.018,
            10,
        );
        iron.rod(end, end + Vec3::Z * 0.10, 0.012, 10);
    }
    works.trinket(iron, m.iron, "cutting-stand");
    let mut brass = Parts::new();
    for (y, r) in [(0.075, 0.215), (0.60, 0.085), (0.80, 0.095)] {
        brass.ring(foot + Vec3::Y * y, Vec3::Y, r, 0.009);
    }
    brass.rod(foot + Vec3::Y * 0.86, hub - Vec3::Z * 0.04, 0.03, 16);
    works.trinket(brass, m.brass, "cutting-stand-brass");
    // The film from one spool to the other, over the top of the column's foot.
    let mut film = Parts::new();
    let line: Vec<Vec3> = (0..=16)
        .map(|k| {
            let u = k as f32 / 16.0;
            let x = 0.40 * (2.0 * u - 1.0);
            hub + Vec3::new(x, -0.64 - 0.09 * (u * PI).sin(), -0.10)
        })
        .collect();
    film.strap(&line, Vec3::Z, 0.035, 0.0015);
    works.trinket(film, m.leather.with_roughness(0.25), "cutting-thread");
    works.solids.push(Collider::cuboid(
        hub.with_y(0.75) - Vec3::Z * 0.04,
        Vec3::new(RIM * 2.0, 1.5, 0.24),
    ));
}

/// The table: the one plain thing in the room. Returns its two plates and the pieces of the cup.
fn table(works: &mut Works<'_>) -> ([NodeId; 2], [NodeId; SHARDS]) {
    let m = works.m;
    let mut top = Parts::new();
    top.block(
        Vec3::new(HALF.x * 2.0, 0.05, HALF.y * 2.0),
        0.012,
        TABLE.with_y(HIGH - 0.025),
        LEVEL,
    );
    // Dull black linoleum.
    let dull = m.leather.with_color_hex(0x6d7268).with_roughness(0.95);
    works.fix(top, dull, "cutting-table");
    let mut wood = Parts::new();
    wood.block(
        Vec3::new(HALF.x * 2.0 + 0.06, 0.09, HALF.y * 2.0 + 0.06),
        0.02,
        TABLE.with_y(HIGH - 0.098),
        LEVEL,
    );
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        wood.turned(
            &[
                (0.0, 0.0),
                (0.045, 0.0),
                (0.06, 0.05),
                (0.035, 0.12),
                (0.055, 0.30),
                (0.075, 0.48),
                (0.045, 0.60),
                (0.07, 0.66),
                (0.07, 0.80),
                (0.0, 0.80),
            ],
            24,
            TABLE + Vec3::new(x * (HALF.x - 0.14), 0.0, z * (HALF.y - 0.14)),
            LEVEL,
        );
    }
    wood.block(
        Vec3::new(HALF.x * 2.0 - 0.3, 0.05, 0.10),
        0.015,
        TABLE.with_y(0.2),
        LEVEL,
    );
    works.fix(wood, m.dark.with_color_hex(0xb09070), "cutting-legs");
    works.solid(
        TABLE - Vec3::new(HALF.x, 0.0, HALF.y),
        TABLE + Vec3::new(HALF.x, HIGH, HALF.y),
    );
    // Two plates lying in it, that wind the film for the walls.
    let plates = [-1.0_f32, 1.0].map(|side| {
        let mut plate = Parts::new();
        plate.turned(
            &[
                (0.0, 0.0),
                (0.46, 0.0),
                (0.47, 0.01),
                (0.46, 0.02),
                (0.0, 0.02),
            ],
            64,
            Vec3::ZERO,
            LEVEL,
        );
        plate.turned(
            &[(0.05, 0.02), (0.36, 0.02), (0.36, 0.055), (0.05, 0.055)],
            64,
            Vec3::ZERO,
            LEVEL,
        );
        for k in 0..6 {
            let (s, c) = (TAU * k as f32 / 6.0).sin_cos();
            plate.block(
                Vec3::new(0.012, 0.004, 0.30),
                0.001,
                Vec3::new(s * 0.2, 0.0565, c * 0.2),
                Quat::from_rotation_y(TAU * k as f32 / 6.0),
            );
        }
        plate.turned(
            &[(0.0, 0.05), (0.045, 0.05), (0.04, 0.085), (0.0, 0.09)],
            20,
            Vec3::ZERO,
            LEVEL,
        );
        let at = TABLE + Vec3::new(0.62 * side, HIGH, -0.22);
        works.mover(plate, m.brass, "cutting-plate", at)
    });
    // A lamp on a bent neck, the splicer and its scissors, and a stack of tins.
    let mut lamp = Parts::new();
    let foot = TABLE + Vec3::new(1.42, HIGH, 0.45);
    let head = foot + Vec3::new(-0.42, 0.46, -0.05);
    lamp.turned(
        &[
            (0.0, 0.0),
            (0.09, 0.0),
            (0.085, 0.02),
            (0.02, 0.03),
            (0.0, 0.03),
        ],
        28,
        foot,
        LEVEL,
    );
    lamp.bent(
        &[
            foot + Vec3::Y * 0.02,
            foot + Vec3::Y * 0.34,
            foot + Vec3::new(-0.10, 0.53, -0.01),
            foot + Vec3::new(-0.30, 0.56, -0.03),
            head + Vec3::Y * 0.06,
        ],
        0.009,
        10,
    );
    lamp.turned(
        &[
            (0.02, 0.08),
            (0.035, 0.05),
            (0.115, -0.03),
            (0.119, -0.03),
            (0.04, 0.056),
            (0.02, 0.085),
        ],
        32,
        head,
        LEVEL,
    );
    works.trinket(lamp, m.brass, "cutting-desk-lamp");
    let mut bulb = Parts::new();
    bulb.egg(Vec3::new(0.032, 0.04, 0.032), head + Vec3::Y * 0.0, LEVEL);
    works.trinket(
        bulb,
        plain(0xffd9a0, 0.5, 0.0).with_emissive(6.0),
        "cutting-bulb",
    );
    works.scene.add_spot_light(
        SpotLight::new(head, Vec3::NEG_Y, 0xffc98a, 7.0, 2.4, 1.15).with_angles(0.7, 1.15),
    );
    let mut tins = Parts::new();
    for k in 0..4 {
        let id = 40 + k;
        let r = 0.155 - 0.01 * hash(id, 1);
        let at = TABLE
            + Vec3::new(
                1.38 + 0.02 * shash(id, 2),
                HIGH + 0.034 * k as f32,
                -0.42 + 0.02 * shash(id, 3),
            );
        tins.turned(
            &[
                (0.0, 0.0),
                (r, 0.0),
                (r, 0.018),
                (r + 0.004, 0.019),
                (r + 0.004, 0.031),
                (0.0, 0.033),
            ],
            40,
            at,
            LEVEL,
        );
    }
    works.trinket(tins, m.iron.with_color_hex(0xc4b8a4), "cutting-tins");
    let mut splicer = Parts::new();
    let at = TABLE + Vec3::new(0.15, HIGH, 0.52);
    splicer
        .block(
            Vec3::new(0.30, 0.022, 0.12),
            0.005,
            at + Vec3::Y * 0.011,
            LEVEL,
        )
        .block(
            Vec3::new(0.11, 0.018, 0.10),
            0.004,
            at + Vec3::new(-0.07, 0.034, 0.0),
            LEVEL,
        )
        .block(
            Vec3::new(0.12, 0.014, 0.10),
            0.004,
            at + Vec3::new(0.09, 0.066, 0.0),
            Quat::from_rotation_z(0.6),
        )
        .rod(
            at + Vec3::new(0.13, 0.095, 0.0),
            at + Vec3::new(0.20, 0.15, 0.0),
            0.006,
            8,
        );
    works.trinket(splicer, m.brass, "cutting-splicer");
    (plates, cup(works))
}

/// The pieces of a cup, each modelled where it belongs in it.
fn cup(works: &mut Works<'_>) -> [NodeId; SHARDS] {
    let look = works
        .m
        .white
        .with_color_hex(0xe9e2d2)
        .with_roughness(0.18)
        .with_double_sided(true);
    std::array::from_fn(|index| {
        let mut shard = Parts::new();
        if index + 1 == SHARDS {
            // The foot, with the handle still on it.
            shard.turned(
                &[
                    (0.0, 0.0),
                    (0.028, 0.0),
                    (0.030, 0.006),
                    (0.034, 0.016),
                    (0.0, 0.012),
                ],
                28,
                Vec3::ZERO,
                LEVEL,
            );
        } else {
            let from = TAU * index as f32 / 8.0;
            let jag = |u: f32| 0.045 * (u * 23.0 + index as f32).sin();
            for (off, side) in [(0.0, 1.0_f32), (0.0028, -1.0)] {
                shard.sheet(8, 8, |u, v| {
                    let across = if side > 0.0 { u } else { 1.0 - u };
                    let a =
                        from + TAU / 8.0 * (across + jag(v * 0.3 + (across - 0.5).signum() * 0.1));
                    let y = 0.012 + 0.068 * v;
                    let r = 0.032 + 0.012 * v.powf(0.6) - off;
                    (Vec3::new(a.sin() * r, y, a.cos() * r), [u * 0.03, y])
                });
            }
            if index == 2 {
                let (s, c) = (from + TAU / 16.0).sin_cos();
                let way = Vec3::new(s, 0.0, c);
                shard.bent(
                    &[
                        way * 0.040 + Vec3::Y * 0.068,
                        way * 0.062 + Vec3::Y * 0.064,
                        way * 0.066 + Vec3::Y * 0.042,
                        way * 0.040 + Vec3::Y * 0.026,
                    ],
                    0.0038,
                    8,
                );
            }
        }
        works.mover(shard, look, "cutting-cup", CUP)
    })
}

/// How far the cup is broken when the film has run by `run`: it goes to and fro with it.
fn broken(run: f32) -> f32 {
    let k = 0.5 - 0.5 * (run * TAU / 11.0).cos();
    super::plan::ease(k, 0.25, 0.8)
}

impl Desk {
    /// Draws it as `room` has it.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        for (index, bay) in Bay::ALL.into_iter().enumerate() {
            let turned = room.wheel(bay);
            let hub = HUBS[index];
            place(
                scene,
                self.wheels[index],
                Pose3::new(hub, Quat::from_rotation_z(-turned)),
            );
            let (at, springs) = room.needle(bay);
            let hand = Quat::from_rotation_z(-on_dial(at) - springs);
            place(
                scene,
                self.hands[index],
                Pose3::new(hub + Vec3::Z * 0.046, hand),
            );
            for (side, node) in [-1.0_f32, 1.0].into_iter().zip(self.spools[index]) {
                let at = hub + Vec3::new(0.40 * side, -0.52, -0.10);
                place(
                    scene,
                    node,
                    Pose3::new(at, Quat::from_rotation_z(-turned * 1.7)),
                );
            }
        }
        let run = room.run();
        for (side, node) in [-1.0_f32, 1.0].into_iter().zip(self.plates) {
            let at = TABLE + Vec3::new(0.62 * side, HIGH, -0.22);
            place(
                scene,
                node,
                Pose3::new(at, Quat::from_rotation_y(-run * 0.8)),
            );
        }
        let far = broken(run);
        for (index, node) in self.shards.into_iter().enumerate() {
            let id = index as u32;
            let whole = Pose3::new(CUP, LEVEL);
            if index + 1 == SHARDS || far <= 0.0 {
                place(scene, node, whole);
                continue;
            }
            // Outwards in a low bow, and onto its back.
            let a = TAU * (index as f32 + 0.5) / 8.0;
            let away = Vec3::new(a.sin(), 0.0, a.cos());
            let up = (far * PI).sin() * (0.10 + 0.07 * hash(id, 71));
            let falls = Quat::from_axis_angle(away.cross(Vec3::Y), -1.45 * far)
                * Quat::from_rotation_y(0.8 * shash(id, 72) * far);
            // It lies on its outer side in the end.
            let at = CUP + away * (0.10 + 0.09 * hash(id, 73)) * far + Vec3::Y * (up + 0.036 * far);
            place(scene, node, Pose3::new(at, falls));
        }
    }
}
