//! What moves on the table, and what grows on it: the tram, the fallen tree, the paper boats, the
//! sponge trees and the flowers. All of it is modelled in the table's size.

use std::f32::consts::{PI, TAU};

use relic::glam::Vec4;
use relic::prelude::*;

use super::crew;
use super::ground::{self, CINEMA, CINEMA_HALF, DEPOT, DEPOT_HALF, DOME, GLASS, GLASS_HALF};
use super::park::{Kind, Pile, Track, slides};
use super::scale::{TABLE_MAX, TABLE_MIN, TIMES};
use super::small::{Small, Swatch, paint, woven};
use super::state::FLOOR;
use crate::interact::kit::Parts;
use crate::zones::cinema::hash;

const LEVEL: Quat = Quat::IDENTITY;

/// The tram: two cabs under one roof, and an open bay between them. It drives along `-Z`, and its
/// origin is on the rails under its middle.
pub fn tram() -> Vec<(Option<Kind>, MeshData)> {
    let mut pile = Pile::new();
    let floor = FLOOR / TIMES;
    let (half, long) = (0.034, 0.105);
    let roof = 0.118;
    let bay = 0.040;
    // The frame, the wheels, and the floor of the bay.
    pile.of(Kind::Iron)
        .block(Vec3::new(0.050, 0.008, 0.18), 0.002, Vec3::Y * 0.013, LEVEL);
    for z in [-0.062, -0.044, 0.044, 0.062] {
        for x in [-0.021, 0.021] {
            let hub = Vec3::new(x, 0.0085, z);
            pile.of(Kind::Iron)
                .rod(hub - Vec3::X * 0.002, hub + Vec3::X * 0.002, 0.0085, 16);
        }
    }
    pile.of(Kind::Timber).block(
        Vec3::new(half * 2.0, 0.005, long * 2.0),
        0.001,
        Vec3::Y * (floor - 0.0025),
        LEVEL,
    );
    for end in [-1.0, 1.0] {
        let z0 = end * bay;
        let z1 = end * long;
        let mid = (z0 + z1) * 0.5;
        let deep = (z1 - z0).abs();
        // Panels up to the sill, posts, and dark windows between them.
        pile.of(Kind::Plush).block(
            Vec3::new(half * 2.0, 0.034, deep),
            0.004,
            Vec3::new(0.0, floor + 0.016, mid),
            LEVEL,
        );
        pile.of(Kind::Dark).block(
            Vec3::new(half * 1.88, 0.034, deep * 0.94),
            0.003,
            Vec3::new(0.0, floor + 0.050, mid),
            LEVEL,
        );
        pile.of(Kind::White).block(
            Vec3::new(half * 2.0, 0.010, deep),
            0.003,
            Vec3::new(0.0, floor + 0.070, mid),
            LEVEL,
        );
        for x in [-1.0, 1.0] {
            for k in 0..4 {
                let z = z0 + (z1 - z0) * k as f32 / 3.0;
                let at = Vec3::new(x * half * 0.96, floor + 0.05, z - end * 0.0022);
                pile.of(Kind::White)
                    .block(Vec3::new(0.004, 0.036, 0.004), 0.0008, at, LEVEL);
            }
            // Two panels, each with a line round it.
            for k in [-1.0, 1.0] {
                let at = Vec3::new(x * (half + 0.0001), floor + 0.0165, mid + k * deep * 0.235);
                panel(&mut pile, at, Vec3::Z, Vec2::new(deep * 0.40, 0.022));
            }
        }
        pile.of(Kind::White).block(
            Vec3::new(0.004, 0.036, 0.004),
            0.0008,
            Vec3::new(0.0, floor + 0.05, z1 - end * 0.002),
            LEVEL,
        );
        for x in [-1.0, 1.0] {
            let at = Vec3::new(x * 0.0205, floor + 0.0165, z1 + end * 0.0001);
            panel(&mut pile, at, Vec3::X, Vec2::new(0.0185, 0.022));
        }
        // Where it goes: a board over the front windows, with a line of dark writing on it.
        let board = Vec3::new(0.0, floor + 0.0705, z1 + end * 0.0012);
        pile.of(Kind::Dark)
            .cuboid(Vec3::new(0.040, 0.0088, 0.0016), board, LEVEL);
        let mut x = -0.0165;
        for (k, wide) in [2.2, 1.4, 1.8, 1.0, 2.4, 0.0, 1.6, 2.0, 1.2, 1.8]
            .into_iter()
            .enumerate()
        {
            let wide = wide * 0.001;
            if wide > 0.0 {
                let tall = if k % 3 == 1 { 0.0036 } else { 0.0046 };
                pile.of(Kind::White).cuboid(
                    Vec3::new(wide, tall, 0.0018),
                    board + Vec3::X * (x + wide * 0.5),
                    LEVEL,
                );
            }
            x += wide + 0.0014;
        }
        // Lamp, buffer beam and dash.
        let lamp = Vec3::new(0.0, floor + 0.022, z1);
        pile.of(Kind::White)
            .rod(lamp, lamp + Vec3::Z * (end * 0.004), 0.0065, 16);
        pile.of(Kind::Iron)
            .ring(lamp + Vec3::Z * (end * 0.004), Vec3::Z, 0.0065, 0.0012);
        pile.of(Kind::Iron).block(
            Vec3::new(0.056, 0.007, 0.006),
            0.002,
            Vec3::new(0.0, 0.014, z1 + end * 0.004),
            LEVEL,
        );
    }
    // The posts of the bay, its low rail on the far side, the roof and the pole.
    for x in [-1.0, 1.0] {
        for z in [-bay, bay] {
            pile.of(Kind::Iron).rod(
                Vec3::new(x * half * 0.94, floor, z),
                Vec3::new(x * half * 0.94, roof - 0.004, z),
                0.0014,
                6,
            );
        }
    }
    for y in [0.016, 0.030] {
        pile.of(Kind::Iron).rod(
            Vec3::new(half * 0.94, floor + y, -bay),
            Vec3::new(half * 0.94, floor + y, bay),
            0.0009,
            5,
        );
    }
    pile.of(Kind::Slate).sheet(10, 1, |u, v| {
        let a = (1.0 - u) * PI;
        let z = (0.5 - v) * 2.0 * (long + 0.006);
        (
            Vec3::new((half + 0.004) * a.cos(), roof - 0.006 + 0.012 * a.sin(), z),
            [u * 0.08, z],
        )
    });
    pile.of(Kind::White).block(
        Vec3::new(half * 2.0 + 0.008, 0.004, long * 2.0 + 0.012),
        0.001,
        Vec3::Y * (roof - 0.007),
        LEVEL,
    );
    let foot = Vec3::new(0.0, roof + 0.004, 0.02);
    pile.of(Kind::Iron)
        .rod(foot, foot + Vec3::new(0.0, 0.034, 0.075), 0.0011, 5);
    pile.finish()
}

/// The glass of its two headlamps, that glows by itself.
pub fn headlamps() -> MeshData {
    let mut glass = Small::new();
    for end in [-1.0, 1.0] {
        let lamp = Vec3::new(0.0, FLOOR / TIMES + 0.022, end * 0.105);
        glass.rod(lamp, lamp + Vec3::Z * (end * 0.0046), 0.0060, 16);
    }
    glass.mesh()
}

/// A thin gold line round a panel `size` big in the middle `at`, which runs `along`.
fn panel(pile: &mut Pile, at: Vec3, along: Vec3, size: Vec2) {
    const LINE: f32 = 0.0009;
    let half = size * 0.5;
    let flat = |long: Vec3| long.max(Vec3::splat(LINE * 0.7));
    for side in [-1.0, 1.0] {
        let gold = pile.of(Kind::Yellow);
        let rail = along * size.x + Vec3::Y * LINE;
        gold.cuboid(flat(rail), at + Vec3::Y * side * half.y, LEVEL);
        let stile = along * LINE + Vec3::Y * size.y;
        gold.cuboid(flat(stile), at + along * side * half.x, LEVEL);
    }
}

/// The tree that lies across the track, along `Z`, with its roots up: the origin is in its trunk.
pub fn fallen() -> MeshData {
    let mut bark = Small::new();
    bark.bent(
        &[
            Vec3::new(0.0, 0.0, 0.115),
            Vec3::new(0.004, 0.0, 0.05),
            Vec3::new(-0.003, 0.002, -0.02),
            Vec3::new(0.0, 0.006, -0.10),
        ],
        0.0105,
        12,
    );
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU;
        let out = Vec3::new(a.cos(), a.sin(), 0.35);
        let root = Vec3::new(0.0, 0.0, 0.108);
        bark.cone(root, root + out * 0.026, 0.0045, 0.001, 6);
    }
    let mut leaves = Small::new();
    for k in 0..16 {
        let a = k as f32 * 2.4;
        let along = -0.025 - (k as f32 / 16.0) * 0.10;
        let r = 0.017 + 0.012 * hash(k, 3);
        let off = 0.018 * (1.0 - (along + 0.075).abs() * 5.0).max(0.3);
        leaves.egg(
            Vec3::new(r, r * 0.85, r),
            Vec3::new(a.cos() * off, (a.sin() * off).max(-0.005) + 0.006, along),
            Quat::from_rotation_y(a),
        );
    }
    painted([(bark, Swatch::Bark), (leaves, Swatch::Leaf)])
}

/// One sponge tree of about a metre by a metre and a half, to be scaled.
pub fn sponge(kind: u32) -> MeshData {
    let mut crown = Small::new();
    let lumps = if kind == 0 { 6 } else { 5 };
    for k in 0..lumps {
        let a = k as f32 * 2.399;
        let up = k as f32 / lumps as f32;
        // The one is round, the other a poplar.
        let (r, off, y) = if kind == 0 {
            (0.34 - 0.10 * up, 0.24 * (1.0 - up), 0.72 + 0.52 * up)
        } else {
            (0.24 - 0.11 * up, 0.07 * (1.0 - up), 0.45 + 1.35 * up)
        };
        let ball = lump(r, k + kind * 31);
        let at = Vec3::new(a.cos() * off, y, a.sin() * off);
        crown.add(&ball, Mat4::from_translation(at));
    }
    let mut trunk = Small::new();
    trunk.cone(Vec3::NEG_Y * 0.1, Vec3::Y * 0.7, 0.05, 0.03, 6);
    crown.add(&trunk.mesh(), Mat4::IDENTITY);
    crown.mesh()
}

/// A ragged ball of sponge.
fn lump(r: f32, seed: u32) -> MeshData {
    let mut mesh = relic::core::sphere_mesh(1.0, 3, 7);
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        let cell = (p * 2.6 + Vec3::splat(9.0)).as_uvec3();
        let ragged = hash(cell.x * 7 + cell.y * 57 + seed, cell.z * 13 + seed);
        v.pos = (p * r * (0.84 + 0.30 * ragged)).to_array();
        v.uv = [v.uv[0] * 1.2, v.uv[1] * 0.8];
    }
    mesh
}

/// Where the trees stand: position on the table, height, and turn.
pub fn grove(track: &Track, kind: u32) -> Vec<Mat4> {
    let mut trees = Vec::new();
    let size = TABLE_MAX - TABLE_MIN;
    for k in 0..800_u32 {
        let h = |c: u32| hash(k * 3 + kind * 977, c * 31 + 5);
        let at = TABLE_MIN + size * Vec2::new(h(1), h(2));
        if !grows(at, track) {
            continue;
        }
        // In woods, not evenly.
        let wood = (at.x * 4.3 + 1.3).sin() * (at.y * 5.1 - 0.4).sin();
        let slope = ground::height(at.x, at.y) - 0.8;
        if h(3) > 0.20 + 0.38 * wood + 0.9 * slope {
            continue;
        }
        let high = 0.034 + 0.034 * h(4);
        let foot = ground::on(at);
        trees.push(Mat4::from_scale_rotation_translation(
            Vec3::new(high * (0.9 + 0.3 * h(5)), high, high * (0.9 + 0.3 * h(6))),
            Quat::from_rotation_y(h(7) * TAU),
            foot,
        ));
    }
    trees
}

/// Whether a tree may stand at `at`: not on a building, a track or a slide, nor where things roll.
fn grows(at: Vec2, track: &Track) -> bool {
    let clear = |middle: Vec2, half: Vec2, by: f32| {
        ((at - middle).abs() - half).max(Vec2::ZERO).length() > by
    };
    let edge = (at - TABLE_MIN).min(TABLE_MAX - at).min_element();
    let valley = at.y > 0.20 && at.x > -1.45;
    let near = |p: Vec3, r: f32| Vec2::new(p.x, p.z).distance(at) < r;
    edge > 0.03
        && !valley
        && at.distance(DOME) > 0.225
        && clear(GLASS, GLASS_HALF, 0.035)
        && clear(CINEMA, CINEMA_HALF, 0.05)
        && clear(DEPOT, DEPOT_HALF, 0.035)
        && clear(crew::PLACE, crew::HALF, 0.02)
        && !(0..60).any(|i| near(track.at(track.length() * i as f32 / 60.0).0, 0.06))
        && !(slides().iter()).any(|(_, way)| {
            way.windows(2)
                .any(|pair| (0..5).any(|i| near(pair[0].lerp(pair[1], i as f32 / 5.0), 0.045)))
        })
}

/// A flower, one unit high, with its face up and petals of the colour `swatch`; in the model it is
/// too small for more than its outline, outside it is `fine`.
pub fn flower(swatch: Swatch, fine: bool) -> MeshData {
    let round = if fine { 6 } else { 3 };
    let mut petals = Small::new();
    for k in 0..6 {
        let turn = Quat::from_rotation_y(k as f32 / 6.0 * TAU);
        // A petal is a bent leaf: broad in the middle, its tip curling down.
        if !fine {
            petals.sheet(1, 1, |u, v| {
                let wide = 0.10 + 0.16 * v;
                let lift = 0.16 * (v * 2.4).sin() + 0.10 * (u - 0.5).abs();
                let at = Vec3::new((0.5 - u) * wide, 0.92 + lift, 0.04 + 0.46 * v);
                (turn * at, [u * 0.1, v * 0.12])
            });
            continue;
        }
        // Outside it is two sheets of crepe paper with a wire between them: a cushion, creased
        // along its middle, its edge not quite even.
        let own = hash(k, 71) - 0.5;
        petals.add(
            &woven(4, 2, |i, j| {
                let v: f32 = [0.0, 0.52, 1.0][usize::from(j)];
                let wide = [0.08, 0.38, 0.07][usize::from(j)] * (1.0 + 0.22 * own);
                let (x, y): (f32, f32) = [
                    (-0.5, 0.0),
                    (0.0, -0.028),
                    (0.5, 0.0),
                    (0.0, 0.030),
                    (-0.5, 0.0),
                ][usize::from(i)];
                let lift = 0.17 * (v * 2.5).sin() + 0.10 * x.abs() + 0.05 * own * v;
                let at = Vec3::new(
                    x * wide,
                    0.92 + lift + y * (v * PI).sin().max(0.15),
                    0.04 + 0.47 * v,
                );
                (turn * at, [0.03 + f32::from(i) * 0.022, v * 0.10])
            }),
            Mat4::IDENTITY,
        );
    }
    let mut heart = Small::new();
    heart.cone(Vec3::Y * 0.90, Vec3::Y * 1.02, 0.11, 0.05, round);
    let mut stalk = Small::new();
    stalk.cone(Vec3::ZERO, Vec3::Y * 0.92, 0.030, 0.020, 3);
    for side in [-1.0, 1.0].into_iter().filter(|_| fine) {
        stalk.sheet(1, 2, |u, v| {
            let wide = 0.13 * (v * PI).sin().max(0.02);
            let at = Vec3::new(
                side * 0.34 * v,
                0.10 + 0.5 * v * (1.0 - 0.4 * v),
                (u - 0.5) * wide,
            );
            (at, [u * 0.1, v * 0.1])
        });
    }
    painted([
        (petals, swatch),
        (
            heart,
            if swatch == Swatch::Gold {
                Swatch::Bark
            } else {
                Swatch::Gold
            },
        ),
        (stalk, Swatch::Leaf),
    ])
}

/// One mesh of differently painted parts.
fn painted<const N: usize>(parts: [(Small, Swatch); N]) -> MeshData {
    let mut all = Parts::new();
    for (part, swatch) in parts {
        all.add(&paint(part.mesh(), swatch), Mat4::IDENTITY);
    }
    all.mesh()
}

/// Where the flowers come up when there is colour: a meadow over all the open ground. The first
/// stands under the can.
pub fn meadow(track: &Track, colour: u32) -> Vec<Vec4> {
    let size = TABLE_MAX - TABLE_MIN;
    (0..720_u32)
        .filter_map(|k| {
            let h = |c: u32| hash(k * 5 + colour * 1499 + 11, c * 17 + 3);
            let at = TABLE_MIN + size * Vec2::new(h(1), h(2));
            let open = at.y > 0.20 && at.y < 0.60;
            // They stand together in patches, and leave the grass between them alone.
            let patch = (at.x * 7.1 + colour as f32 * 1.3).sin() + (at.y * 8.3 - at.x * 2.1).sin();
            if patch * 0.5 + 1.1 * h(6) < 0.45 {
                return None;
            }
            if !(grows(at, track) || open && h(4) > 0.35) {
                return None;
            }
            let p = ground::on(at);
            Some(p.extend(0.017 + 0.026 * h(3)))
        })
        .collect()
}

/// A folded paper boat, sailing along `X`.
pub fn boat() -> Small {
    let mut paper = Small::new();
    let (l, w, h) = (0.034, 0.0135, 0.014);
    let bow = Vec3::new(l, h, 0.0);
    let stern = Vec3::new(-l, h, 0.0);
    let keel = [
        Vec3::new(l * 0.62, 0.0, 0.0),
        Vec3::new(-l * 0.62, 0.0, 0.0),
    ];
    for side in [-1.0, 1.0] {
        let gunwale = Vec3::new(0.0, h * 0.82, side * w);
        let mut face = |a: Vec3, b: Vec3, c: Vec3| {
            for flip in [false, true] {
                let (b, c) = if flip { (c, b) } else { (b, c) };
                let normal = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
                let corner = |p: Vec3| {
                    relic::core::Vertex::new(p.to_array(), normal, [p.x * 8.0, p.y * 8.0])
                };
                let data = MeshData::new(vec![corner(a), corner(b), corner(c)], vec![0, 1, 2]);
                paper.add(&data, Mat4::IDENTITY);
            }
        };
        face(bow, gunwale, keel[0]);
        face(gunwale, keel[1], keel[0]);
        face(gunwale, stern, keel[1]);
        // The sail folded up in the middle.
        face(
            Vec3::new(l * 0.5, h * 0.55, 0.0),
            Vec3::new(0.0, h * 2.15, 0.0),
            Vec3::new(-l * 0.5, h * 0.55, side * 0.002),
        );
    }
    paper
}
