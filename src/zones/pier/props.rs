//! What stands about: the boat, the boards on the path of the moon, the pot of paint, the post of
//! the lifebuoy, the wind machine, the sheet of thunder and the crate of fish.

mod toys;

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::{BOARD, BOARDS, BOAT, CRATE, DRIED, FLOOR, HOOK, POT, RAFT, STAIR};
use super::shell::Set;
use super::state::GUESTS;
use super::tower::plank;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, tiny, unshadowed};
use crate::zone::Collider;
pub use toys::fish;
use toys::{reel, thunder, wind};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn at(position: Vec3) -> Pose3 {
    Pose3::new(position, Quat::IDENTITY)
}

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Props {
    /// The boat's hull, its planks and its lantern.
    pub boat: [NodeId; 3],
    pub boards: [NodeId; BOARDS.len()],
    pub drum: NodeId,
    pub sheet: [NodeId; 2],
    pub coin: NodeId,
    /// The rope of the boat, a metre of it along `X` that sags by a metre, and those across the
    /// top landing, from their post along `Z`.
    pub rope: NodeId,
    pub gate: [NodeId; 2],
    /// The lost reel.
    pub reel: NodeId,
    /// What floats up with the tide, and where it stands.
    pub floats: Vec<(NodeId, Vec3, f32)>,
    /// The rain, and where it hits.
    pub rain: NodeId,
    pub rings: NodeId,
}

/// Builds them.
pub fn build(set: &mut Set<'_>, stuff: &Stuff, steel: StandardMaterial) -> Props {
    let boat = boat(set, stuff);
    let boards = std::array::from_fn(|index| {
        let index = index as u32;
        let mut parts = Parts::new();
        for k in 0..5_u8 {
            let wide = 2.0 * BOARD.x / 5.0;
            let x = (f32::from(k) - 2.0) * wide;
            let long = 2.0 * BOARD.y - 0.10 * (f32::from(k) * 2.4 + index as f32).sin().abs();
            let turn = Quat::from_rotation_y(FRAC_PI_2);
            plank(
                &mut parts,
                v(long, 0.05, wide - 0.012),
                v(x, -0.025, 0.0),
                turn,
                index * 5 + u32::from(k),
            );
        }
        for z in [-0.6_f32, 0.6] {
            parts.cuboid(
                v(2.0 * BOARD.x - 0.06, 0.07, 0.12),
                v(0.0, -0.085, z),
                Quat::IDENTITY,
            );
        }
        // Bleached: the moon has been on them.
        let skin = set.skins.jetty.with_color_hex(0xf2f3f4);
        let node = parts.spawn(set.scene, skin, "board", at(Vec3::NEG_Y * 60.0));
        set.loose.push(node);
        node
    });
    post(set, stuff);
    let drum = wind(set);
    let sheet = thunder(set, steel);
    let coin = {
        let mut parts = Parts::new();
        parts.turned(
            &[
                (0.001, -0.004),
                (0.066, -0.004),
                (0.099, 0.010),
                (0.103, 0.014),
                (0.099, 0.015),
                (0.066, 0.001),
                (0.001, 0.001),
            ],
            32,
            Vec3::ZERO,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        parts.spawn(
            set.scene,
            stuff.metal(0xd9dce0, 0.25),
            "film-coin",
            at(Vec3::ZERO),
        )
    };
    tiny(set.scene, coin);
    set.loose.push(coin);
    let far = at(Vec3::NEG_Y * 60.0);
    let rope = {
        let mut parts = Parts::new();
        let line: Vec<Vec3> = (0..=12)
            .map(|k| {
                let k = k as f32 / 12.0;
                v(k, -k * (1.0 - k), 0.0)
            })
            .collect();
        parts.bent(&line, 0.013, 7);
        parts.spawn(set.scene, stuff.matt(0xb39a6c), "boat-rope", far)
    };
    let gate = [0, 1].map(|_| {
        // A hook at the end of each.
        let long = (1.0 - 0.58) * (STAIR.1 - 0.05);
        let mut parts = Parts::new();
        let line: Vec<Vec3> = (0..=8)
            .map(|k| {
                let k = k as f32 / 8.0;
                v(0.0, -0.22 * k * (1.0 - k), long * k)
            })
            .collect();
        parts
            .bent(&line, 0.016, 7)
            .ring(v(0.0, 0.0, long + 0.01), Vec3::X, 0.024, 0.006);
        parts.spawn(set.scene, stuff.matt(0xa98d5e), "gate-rope", far)
    });
    let reel = reel(set, stuff, far);
    for node in gate.into_iter().chain([rope, reel]) {
        unshadowed(set.scene, node);
        set.loose.push(node);
    }
    let mut floats = floats(set, stuff);
    floats.extend(pot(set, stuff));
    let [rain, rings] = super::rain::build(set.scene);
    Props {
        boat,
        boards,
        drum,
        sheet,
        coin,
        rope,
        gate,
        reel,
        floats,
        rain,
        rings,
    }
}

/// A flat-bottomed red punt with a lantern at its bow. Its origin is the middle of its deck.
fn hull(parts: &mut Parts) {
    let (hx, hz) = (BOAT.x, BOAT.y);
    // The bow and the stern rise and draw in.
    let shape = |k: f32, u: f32, out: f32| {
        let z = (k - 0.5) * 2.0;
        let end = z.abs().powi(4);
        let half = (hx + out) * (1.0 - 0.20 * end);
        // Round the hull from gunwale to gunwale.
        let a = u * std::f32::consts::PI;
        let x = -a.cos();
        let x = x.signum() * x.abs().powf(0.55) * half;
        let deep = a.sin().powf(0.6);
        let y = 0.10 + 0.17 * end - deep * (0.42 - 0.28 * end);
        v(x, y, z * (hz + out))
    };
    parts.sheet(22, 28, |u, k| (shape(k, u, 0.0), [u * 1.6, k * 2.6]));
    parts.sheet(22, 28, |u, k| {
        (
            shape(k, 1.0 - u, -0.035) + Vec3::Y * 0.012,
            [u * 1.6, k * 2.6],
        )
    });
    for side in [0.0_f32, 1.0] {
        let rail: Vec<Vec3> = (0..=14)
            .map(|k| shape(k as f32 / 14.0, side, -0.015) + Vec3::Y * 0.01)
            .collect();
        parts.bent(&rail, 0.026, 8);
    }
    for end in [0.0_f32, 1.0] {
        let rail: Vec<Vec3> = (0..=8)
            .map(|k| shape(end, k as f32 / 8.0, -0.01).with_y(0.28))
            .collect();
        parts.bent(&rail, 0.026, 8);
        let z = (end - 0.5) * 2.0 * (hz - 0.03);
        parts.cuboid(v(1.15, 0.2, 0.03), v(0.0, 0.17, z), Quat::IDENTITY);
    }
}

fn boat(set: &mut Set<'_>, stuff: &Stuff) -> [NodeId; 3] {
    let red = set.skins.tower.with_color_hex(0xc23b28);
    let mut shell = Parts::new();
    hull(&mut shell);
    let mut deck = Parts::new();
    for k in 0..6_u8 {
        let wide = 1.34 / 6.0;
        let x = (f32::from(k) - 2.5) * wide;
        plank(
            &mut deck,
            v(2.36, 0.03, wide - 0.012),
            v(x, -0.015, 0.0),
            Quat::from_rotation_y(FRAC_PI_2),
            60 + u32::from(k),
        );
    }
    let mut lamp = Parts::new();
    let foot = v(0.52, 0.05, -1.12);
    lamp.rod(foot, foot + Vec3::Y * 1.5, 0.018, 8)
        .bent(
            &[
                foot + Vec3::Y * 1.5,
                foot + v(-0.05, 1.62, 0.0),
                foot + v(-0.16, 1.6, 0.0),
            ],
            0.013,
            8,
        )
        .ring(foot + v(-0.17, 1.56, 0.0), Vec3::Z, 0.022, 0.005)
        .turned(
            &[
                (0.001, 0.0),
                (0.06, 0.0),
                (0.06, 0.02),
                (0.045, 0.03),
                (0.045, 0.17),
                (0.065, 0.18),
                (0.03, 0.23),
                (0.001, 0.24),
            ],
            12,
            foot + v(-0.17, 1.3, 0.0),
            Quat::IDENTITY,
        );
    let mut wreck = Parts::new();
    hull(&mut wreck);
    let below = at(Vec3::NEG_Y * 60.0);
    let nodes = [
        shell.spawn(set.scene, red.with_double_sided(false), "boat", below),
        deck.spawn(set.scene, set.skins.jetty, "boat-deck", below),
        lamp.spawn(
            set.scene,
            stuff.metal(0x9a7a3c, 0.35).with_emissive(0.25),
            "boat-lamp",
            below,
        ),
    ];
    set.loose.extend(nodes);
    // Today it lies in a corner of the tank with its paint gone.
    let lies = Pose3::new(
        WRECKED,
        Quat::from_rotation_y(0.9) * Quat::from_rotation_z(0.34),
    );
    let faded = set.skins.tower.with_color_hex(0x9a7268);
    let node = wreck.spawn(set.scene, faded, "today-boat", lies);
    set.loose.push(node);
    nodes
}

/// Where the wreck of the boat lies.
const WRECKED: Vec3 = Vec3::new(5.7, FLOOR + 0.42, 6.2);

/// What is solid about it.
pub fn wreck() -> Collider {
    Collider::cuboid_yaw(WRECKED - Vec3::Y * 0.2, v(1.5, 0.44, 2.5), 0.9)
}

/// A tin for paint.
fn tin(at: Pose3) -> Parts {
    let mut tin = Parts::new();
    tin.turned(
        &[
            (0.001, 0.0),
            (0.105, 0.0),
            (0.11, 0.01),
            (0.11, 0.2),
            (0.116, 0.205),
            (0.11, 0.21),
            (0.1, 0.2),
            (0.1, 0.17),
            (0.001, 0.17),
        ],
        28,
        at.position,
        at.rotation,
    );
    tin
}

/// What is left of it.
fn dried(set: &mut Set<'_>, stuff: &Stuff) {
    let lies = Pose3::new(
        DRIED + Vec3::Y * 0.112,
        Quat::from_rotation_y(2.2) * Quat::from_rotation_x(FRAC_PI_2 + 0.04),
    );
    let rust = stuff.metal(0x6b5a4a, 0.85);
    let node = tin(lies).spawn(set.scene, rust, "today-pot", at(Vec3::ZERO));
    let mut crust = Parts::new();
    // It ran out of it once, and has cracked since.
    let mouth = DRIED + (lies.rotation * Vec3::Y * 0.21).with_y(0.0);
    let way = (lies.rotation * Vec3::Y).with_y(0.0).normalize_or(Vec3::Z);
    crust.sheet(32, 3, |u, k| {
        let turn = -u * TAU;
        let r = k * (0.13 + 0.03 * (turn * 3.0).sin() + 0.02 * (turn * 7.0 + 1.0).sin());
        let p = way * (turn.cos() * r * 1.5 + 0.12) + Vec3::Y.cross(way) * (turn.sin() * r);
        let up = 0.012 * (1.0 - k) + 0.002;
        (mouth + p + Vec3::Y * up, [p.x * 4.0, p.z * 4.0])
    });
    let crust = crust.spawn(
        set.scene,
        plain(0x4f2d27, 0.95, 0.0),
        "today-pot-crust",
        at(Vec3::ZERO),
    );
    set.loose.extend([node, crust]);
}

/// Paint, left between the waves of 1936, still dripping: as grey as everything there. It floats. Today
/// it lies on its side, next to the wave that came down on its place, with a crust in it.
fn pot(set: &mut Set<'_>, stuff: &Stuff) -> [(NodeId, Vec3, f32); 3] {
    let base = Vec3::ZERO;
    let home = POT.with_y(FLOOR);
    let mut tin = tin(Pose3::new(base, Quat::IDENTITY));
    tin.bent(
        &[
            base + v(-0.11, 0.18, 0.0),
            base + v(-0.1, 0.3, 0.05),
            base + v(0.0, 0.35, 0.08),
            base + v(0.1, 0.3, 0.05),
            base + v(0.11, 0.18, 0.0),
        ],
        0.004,
        6,
    );
    let tin = tin.spawn(set.scene, stuff.metal(0xa9a59b, 0.45), "film-pot", at(home));
    let mut paint = Parts::new();
    paint.turned(
        &[(0.1, 0.17), (0.1, 0.178), (0.001, 0.178)],
        28,
        base,
        Quat::IDENTITY,
    );
    for k in 0..7_u8 {
        let a = f32::from(k) * 0.52 + 0.4;
        let long = 0.06 + 0.12 * (f32::from(k) * 2.7).sin().abs();
        let (s, c) = a.sin_cos();
        let top = base + v(c * 0.112, 0.207, s * 0.112);
        paint.rod(top, top - Vec3::Y * long, 0.009, 6).egg(
            v(0.012, 0.017, 0.012),
            top - Vec3::Y * long,
            Quat::IDENTITY,
        );
    }
    let brush = base + v(0.05, 0.2, 0.02);
    paint.cuboid(
        v(0.05, 0.05, 0.015),
        brush + v(0.08, 0.07, 0.0),
        Quat::from_rotation_z(-0.7),
    );
    let red = plain(0xb01710, 0.34, 0.0).with_clearcoat(0.25, 0.3);
    let paint = paint.spawn(set.scene, red, "film-pot-paint", at(home));
    unshadowed(set.scene, paint);
    let mut handle = Parts::new();
    handle.cuboid(
        v(0.18, 0.025, 0.012),
        brush + v(0.17, 0.145, 0.0),
        Quat::from_rotation_z(0.68),
    );
    let handle = handle.spawn(set.scene, stuff.timber(0xb08a55), "film-pot", at(home));
    set.colliders.push(Collider::cylinder(home, 0.12, 0.2));
    dried(set, stuff);
    set.loose.extend([tin, paint, handle]);
    [tin, paint, handle].map(|node| (node, home, 0.12))
}

/// The post with the hook of the lifebuoy, and the outline it left on the board behind it.
fn post(set: &mut Set<'_>, stuff: &Stuff) {
    let foot = v(HOOK.x, 0.0, HOOK.z - 0.142);
    let mut post = Parts::new();
    post.block(
        v(2.0, 0.13, 0.11),
        0.012,
        foot + v(0.0, 1.0 - 0.3, 0.0),
        // On its end, for the grain.
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
    );
    set.trim(post, set.skins.timber, "buoy-post");
    let mut board = Parts::new();
    board.block(
        v(0.84, 0.84, 0.03),
        0.01,
        foot + v(0.0, HOOK.y, 0.06),
        Quat::IDENTITY,
    );
    set.trim(board, set.skins.tower, "buoy-board");
    let mut ghost = Parts::new();
    ghost.sheet(48, 1, |a, b| {
        let turn = a * TAU;
        let r = 0.35 - 0.14 * b;
        (
            foot + v(turn.cos() * r, HOOK.y + turn.sin() * r, 0.0765),
            [a, b],
        )
    });
    set.trim(ghost, stuff.matt(0x8f877a), "buoy-ghost");
    let mut iron = Parts::new();
    let top = foot + v(0.0, HOOK.y + 0.235, 0.075);
    iron.bent(
        &[
            top,
            top + v(0.0, -0.015, 0.07),
            top + v(0.0, 0.01, 0.12),
            top + v(0.0, 0.05, 0.125),
        ],
        0.011,
        8,
    );
    // The ring stands on two brackets with their ends turned up; the hook only keeps it upright.
    let ledge = foot + v(0.0, HOOK.y - 0.35, 0.075);
    for x in [-0.13_f32, 0.13] {
        let a = ledge + v(x, 0.0, 0.0);
        iron.cuboid(
            v(0.035, 0.012, 0.17),
            a + v(0.0, 0.0, 0.085),
            Quat::IDENTITY,
        )
        .cuboid(
            v(0.035, 0.05, 0.012),
            a + v(0.0, 0.025, 0.165),
            Quat::IDENTITY,
        )
        .cuboid(
            v(0.035, 0.09, 0.012),
            a + v(0.0, -0.045, 0.003),
            Quat::IDENTITY,
        );
    }
    set.trim(iron, set.skins.iron, "buoy-hook");
    set.colliders.push(Collider::cuboid(
        ledge + v(0.0, -0.022, 0.085),
        v(0.5, 0.05, 0.17),
    ));
    set.colliders.push(Collider::cuboid(
        ledge + v(0.0, 0.02, 0.17),
        v(0.5, 0.06, 0.02),
    ));
    set.colliders.push(Collider::cuboid(
        foot + v(0.0, HOOK.y, 0.058),
        v(0.84, 0.84, 0.032),
    ));
    set.colliders.push(Collider::cuboid(
        foot + v(0.0, 0.85, 0.0),
        v(0.14, 1.7, 0.12),
    ));
}

/// How wide, deep and high the crate of fish is.
const CRATE_SIZE: (f32, f32, f32) = (0.78, 0.5, 0.34);

/// What is solid about it, while it is there.
pub fn fish_crate() -> Collider {
    let (w, d, _) = CRATE_SIZE;
    Collider::cuboid(CRATE + Vec3::Y * 0.1, v(w, 0.2, d))
}

/// Beach things that stand about on the floor and float when the sea comes up to them.
fn floats(set: &mut Set<'_>, stuff: &Stuff) -> Vec<(NodeId, Vec3, f32)> {
    let mut all = Vec::new();
    // The crate of fish: low, open and full of straw.
    let mut crate_ = Parts::new();
    let (w, d, h) = CRATE_SIZE;
    for y in [0.06_f32, 0.17, 0.28] {
        for side in [-1.0_f32, 1.0] {
            crate_.cuboid(
                v(w, 0.085, 0.018),
                v(0.0, y, side * d * 0.5),
                Quat::IDENTITY,
            );
            crate_.cuboid(
                v(0.018, 0.085, d),
                v(side * w * 0.5, y, 0.0),
                Quat::IDENTITY,
            );
        }
    }
    for (x, z) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        crate_.cuboid(
            v(0.04, h, 0.04),
            v(x * (w * 0.5 - 0.03), h * 0.5, z * (d * 0.5 - 0.03)),
            Quat::IDENTITY,
        );
    }
    crate_.cuboid(v(w, 0.02, d), v(0.0, 0.012, 0.0), Quat::IDENTITY);
    let node = crate_.spawn(set.scene, set.skins.ply, "film-crate", at(CRATE));
    all.push((node, CRATE, 0.2));
    // What the guests stand on: an apple box each, which floats.
    for (home, _) in GUESTS {
        let (half, high) = RAFT;
        let mut raft = Parts::new();
        for k in 0..4_u8 {
            let deep = 2.0 * half / 4.0;
            let z = (f32::from(k) - 1.5) * deep;
            plank(
                &mut raft,
                v(2.0 * half, 0.022, deep - 0.01),
                v(0.0, high - 0.011, z),
                Quat::IDENTITY,
                u32::from(k) + 21,
            );
        }
        for (size, off) in [
            (
                v(2.0 * half - 0.02, high - 0.03, 0.02),
                v(0.0, 0.0, half - 0.015),
            ),
            (
                v(0.02, high - 0.03, 2.0 * half - 0.02),
                v(half - 0.015, 0.0, 0.0),
            ),
        ] {
            for side in [-1.0_f32, 1.0] {
                raft.cuboid(
                    size,
                    off * side + v(0.0, (high - 0.03) * 0.5, 0.0),
                    Quat::IDENTITY,
                );
            }
        }
        let node = raft.spawn(set.scene, set.skins.jetty, "film-raft", at(home));
        all.push((node, home, 0.08));
    }
    // Two deck chairs and a parasol, folded.
    for (x, z, yaw, stripe) in [
        (-7.6_f32, 17.2_f32, 0.5_f32, 0x8fa9b5_u32),
        (7.6, 17.0, -0.6, 0xc08a5e),
    ] {
        let mut chair = Parts::new();
        let turn = Quat::from_rotation_y(yaw);
        let mut bar = |a: Vec3, b: Vec3| {
            chair.rod(turn * a, turn * b, 0.02, 6);
        };
        for side in [-0.27_f32, 0.27] {
            bar(v(side, 0.02, 0.5), v(side, 1.0, -0.42));
            bar(v(side, 0.02, -0.45), v(side, 0.52, 0.42));
        }
        for (y, z) in [(1.0, -0.42), (0.5, 0.4), (0.02, 0.5), (0.02, -0.45)] {
            bar(v(-0.29, y, z), v(0.29, y, z));
        }
        chair.sheet(6, 18, |a, b| {
            let (p, q) = (v(0.0, 0.52, 0.4), v(0.0, 1.0, -0.42));
            let sag = 0.24 * (b * std::f32::consts::PI).sin();
            let at = p.lerp(q, b) - Vec3::Y * sag + Vec3::X * ((a - 0.5) * 0.5);
            (turn * at, [a, b * 2.0])
        });
        let home = v(x, 0.0, z);
        let node = chair.spawn(
            set.scene,
            stuff.matt(stripe).with_double_sided(true),
            "deck-chair",
            at(home),
        );
        all.push((node, home, 0.12));
        set.colliders.push(Collider::cuboid_yaw(
            home + Vec3::Y * 0.27,
            v(0.6, 0.54, 0.9),
            yaw,
        ));
    }
    // A barrel, for the rope of the boat.
    let mut barrel = Parts::new();
    barrel.turned(
        &[
            (0.001, 0.0),
            (0.22, 0.0),
            (0.27, 0.2),
            (0.29, 0.4),
            (0.27, 0.6),
            (0.22, 0.8),
            (0.2, 0.8),
            (0.2, 0.77),
            (0.001, 0.77),
        ],
        24,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let home = v(8.7, 0.0, 12.9);
    let node = barrel.spawn(set.scene, set.skins.timber, "barrel", at(home));
    all.push((node, home, 0.5));
    set.colliders.push(Collider::cylinder(home, 0.29, 0.8));
    set.loose.extend(all.iter().map(|(node, ..)| *node));
    all
}
