//! What is behind the picture: a hedge, trees, flags, another slide, and the sky of the last afternoon.
//! And the wall of the drum as one sees it from in there.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::mats::{Works, glows, ground, slab};
use super::plan::{DEEP, GATE, SEAMS, TOP_AT};
use super::{hedge, lawn, outside};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::{self, buntings};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::{hash, shash};

/// How far away the sky is.
const FAR: f32 = 58.0;

/// Builds it.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let m = works.m;
    // The ground of the third part of the picture, and the lawn beyond.
    let mut paving = Parts::new();
    let right = GATE.1 + 1.6;
    slab(
        &mut paving,
        Vec3::new(SEAMS[0], -0.5, DEEP),
        Vec3::new(right, 0.0, 0.0),
    );
    works.fix(paving, m.paving, "cutting-plaza");
    works.solid(Vec3::new(SEAMS[0], -1.7, DEEP), Vec3::new(right, 0.0, 0.0));
    let mut verge = Parts::new();
    for side in [-1.0_f32, 1.0] {
        // Beside the picture as well, up to the wall of the drum.
        verge.sheet(12, 4, |u, v| {
            let edge = if side < 0.0 { GATE.0 - 1.4 } else { right };
            let u = if side < 0.0 { 1.0 - u } else { u };
            let at = Vec3::new(edge + side * 62.0 * u, -0.04, (DEEP - 0.2) * v);
            (at, ground(at.x, at.z))
        });
    }
    for side in [-1.0_f32, 1.0] {
        // And round the ends of the wall, as one looks past them from the platform of the slide.
        verge.sheet(8, 8, |u, v| {
            let u = if side < 0.0 { 1.0 - u } else { u };
            let at = Vec3::new(1.0 + side * (34.0 + 36.0 * u), -0.04, 44.0 * (1.0 - v));
            (at, ground(at.x, at.z))
        });
    }
    works.fix(verge, m.grass, "cutting-verge");

    let left = GATE.0 - 1.4;
    hedge::build(works, left, right);
    trees(works);

    // A second slide, that winds down among them.
    let mut flume = Parts::new();
    let mut posts = Parts::new();
    let way = |k: f32| {
        let a = k * TAU * 1.55 + 0.4;
        let r = 4.6 + 1.2 * (k * 5.0).sin();
        Vec3::new(-7.5 + r * a.cos(), 8.6 - 7.6 * k, -21.0 + r * a.sin())
    };
    flume.sheet(150, 14, |u, v| {
        let at = way(u);
        let ahead = (way(u + 0.004) - way(u - 0.004)).normalize_or(Vec3::X);
        let side = ahead.cross(Vec3::Y).normalize_or(Vec3::Z);
        let a = PI * (0.98 + 1.04 * v);
        let out = side * a.cos() + Vec3::Y * a.sin();
        (at + out * 0.62, [u * 44.0, v * 1.9])
    });
    for k in 0..9 {
        let at = way(k as f32 / 8.0);
        posts.rod(at.with_y(0.0), at - Vec3::Y * 0.6, 0.09, 10);
    }
    works.fix(flume, m.coral.with_double_sided(true), "cutting-flume");
    works.trinket(posts, m.white, "cutting-flume-posts");

    // Flags from the tower over the pool, through all three parts of the picture.
    let stuff = things::Stuff::new(ctx, works.scene);
    let mast = Vec3::new(TOP_AT.1.x - 0.1, 7.9, TOP_AT.0.y + 0.1);
    let far = Vec3::new(GATE.0 - 0.9, 5.0, -7.6);
    let near = Vec3::new(GATE.0 - 0.6, 5.6, -0.7);
    let nodes = buntings(
        works.scene,
        &stuff,
        &[
            (far, mast, 1.1),
            (near, Vec3::new(GATE.1 + 0.4, 6.4, -0.9), 1.0),
        ],
    );
    works.loose.extend(nodes);
    let mut masts = Parts::new();
    for at in [mast, far] {
        masts.rod(at.with_y(0.0), at + Vec3::Y * 0.2, 0.045, 12);
        masts.bead(0.07, at + Vec3::Y * 0.24, Quat::IDENTITY);
    }
    works.trinket(masts, m.white, "cutting-masts");

    // The sky: painted, warm, and once round whoever stands in the picture.
    let map = ctx.texture(works.scene, "sky.jpg", TexKind::Color)?;
    let mut sky = Parts::new();
    sky.sheet(72, 20, |u, v| {
        let a = PI * (0.86 + 1.28 * u);
        let (up, flat) = (-0.16 + 1.72 * v).sin_cos();
        let at = Vec3::new(
            1.0 + FAR * flat * a.cos(),
            1.0 + FAR * up,
            2.0 + FAR * flat * a.sin(),
        );
        // Two pictures side by side, the second one mirrored.
        let across = 1.0 - (2.0 * u - 1.0).abs();
        (
            at,
            [
                0.02 + 0.96 * across,
                (1.0 - 0.99 * ((v - 0.055) / 0.945)).min(0.998),
            ],
        )
    });
    let painted = glows(works.scene, map, 1.65).with_roughness(1.0);
    let sky = works.trinket(sky, painted, "cutting-sky");
    works.unshaded(sky);

    outside::build(works, ctx)
}

/// The five trees on the sheet: from where to where, and how high they are.
const KINDS: [(f32, f32, f32); 5] = [
    (0.0, 0.147, 15.0),
    (0.155, 0.298, 14.0),
    (0.31, 0.456, 16.0),
    (0.456, 0.704, 9.0),
    (0.704, 1.0, 9.5),
];

/// A card with leaves on it, from edge to edge `size`, seen from both sides. It is lit as the round crown that it
/// is a picture of, so that one does not see where the cards of a tree go through one another.
fn leaves(parts: &mut Parts, at: Vec3, size: (Vec3, Vec3), part: [f32; 4]) {
    let (right, up) = size;
    let pool = (Vec3::new(1.0, 0.0, -4.0) - at)
        .with_y(0.0)
        .normalize_or(Vec3::Z);
    let [x0, y0, x1, y1] = part;
    let corners = [(0.0_f32, 0.0_f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| {
        let out = right * (u - 0.5) + up * (v - 0.5);
        let normal = pool * 0.6 + Vec3::Y * 0.8 + out / up.length() * 0.7;
        Vertex::new(
            (at + out).to_array(),
            normal.normalize_or(Vec3::Y).to_array(),
            [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v],
        )
    });
    for round in [[0, 1, 2, 0, 2, 3], [2, 1, 0, 3, 2, 0]] {
        let card = MeshData::new(corners.to_vec(), round.to_vec());
        parts.add(&card, Mat4::IDENTITY);
    }
}

/// Trees, each a pair of cards, all of them behind the hedge: limes about the lawn, and at its far end
/// poplars in a row, which stand there in the light of the air.
fn trees(works: &mut Works<'_>) {
    let m = works.m;
    // Each card has a front on both of its sides.
    let green = m.trees.with_double_sided(false);
    let (mut limes, mut poplars) = ([Parts::new(), Parts::new()], Parts::new());
    let tree = |parts: &mut Parts, at: Vec3, kind: usize, grown: f32, id: u32| {
        let (from, to, high) = KINDS[kind.min(KINDS.len() - 1)];
        let high = high * grown;
        // Both cards face the pool, one a little to either side, and neither is ever seen on its edge.
        let across = (at - Vec3::new(1.0, 0.0, -2.0))
            .cross(Vec3::Y)
            .normalize_or(Vec3::X);
        // Near ones are of three, and every other one is the other way round.
        let turns: &[f32] = if at.distance(Vec3::new(1.0, 0.0, -4.0)) < 22.0 {
            &[-0.85, 0.0, 0.85]
        } else {
            &[-0.42, 0.42]
        };
        let (from, to) = if hash(id, 18) < 0.5 {
            (from, to)
        } else {
            (to, from)
        };
        let faces = turns
            .iter()
            .map(|turn| Quat::from_rotation_y(turn + shash(id, 15) * 0.12) * across);
        let wide = high * 2.0 * (to - from).abs();
        // None of them reaches through the sky that is painted on the wall.
        let deep = (faces.clone()).fold(0.0_f32, |deep, face| deep.max(face.z.abs() * wide * 0.5));
        let at = at.with_z(at.z.min(-0.45 - deep));
        for face in faces {
            leaves(
                parts,
                at + Vec3::Y * (high * 0.5 - 0.15),
                (face * wide, Vec3::Y * high),
                [from, 0.0, to, 1.0],
            );
        }
    };
    for k in 0..26 {
        let round = PI * (1.04 + 0.92 * (k as f32 + 0.5 + 0.6 * shash(k, 11)) / 26.0);
        let far = 17.0 + 17.0 * hash(k, 12);
        let at = Vec3::new(1.0 + far * round.cos(), 0.0, -4.0 + far * round.sin());
        // None over the slide, none on a path.
        if lawn::taken(at, 1.6) {
            continue;
        }
        let at = at.with_y(lawn::rise(at.x, at.z));
        let kind = 3 + (hash(k, 14) > 0.5) as usize;
        let own = &mut limes[(hash(k, 19) < 0.45) as usize];
        tree(own, at, kind, 0.72 + 0.4 * hash(k, 13), k);
    }
    // And in two rows along the wall, which hides behind them where it ends.
    for k in 0..18_u32 {
        let (side, own) = (if k % 2 == 0 { -1.0 } else { 1.0 }, (k / 2) as f32);
        let x = 1.5 + side * (13.0 + 2.9 * own + 0.7 * shash(k, 41));
        let at = Vec3::new(x, 0.0, -3.4 - 1.5 * hash(k, 42) - 0.12 * own);
        if lawn::taken(at, 1.2) {
            continue;
        }
        let at = at.with_y(lawn::rise(at.x, at.z));
        let kind = if k % 3 == 0 {
            k as usize % 3
        } else {
            3 + k as usize % 2
        };
        let own = &mut limes[(hash(k, 44) < 0.45) as usize];
        tree(own, at, kind, 0.95 + 0.35 * hash(k, 43), k + 70);
    }
    // Low ones where the wall begins, or it would stand on the lawn like a slab for all to see.
    for (k, x, z, grown) in [
        (0_u32, -10.2, -1.5, 0.66),
        (1, -12.4, -1.9, 0.82),
        (2, -15.2, -1.6, 0.90),
    ] {
        let at = Vec3::new(x, lawn::rise(x, z), z);
        tree(
            &mut limes[k as usize % 2],
            at,
            3 + k as usize % 2,
            grown,
            k + 110,
        );
    }
    for k in 0..34_u32 {
        let round = PI * (1.03 + 0.94 * k as f32 / 33.0);
        let far = 44.0 + 1.4 * shash(k, 16);
        let at = Vec3::new(1.0 + far * round.cos(), 0.0, -4.0 + far * round.sin());
        let at = at.with_y(lawn::rise(at.x, at.z));
        tree(
            &mut poplars,
            at,
            k as usize * 2 % 3,
            0.78 + 0.22 * hash(k, 17),
            k + 60,
        );
    }
    // Not all of them have the same green.
    for (limes, tint) in limes.into_iter().zip([0xffe6b8, 0xc3d6b4]) {
        let limes = works.trinket(limes, green.with_color_hex(tint), "cutting-trees");
        works.unshaded(limes);
    }
    let mut airy = green.with_color_hex(0xc4d0c0).with_emissive(0.42);
    airy.emissive = 0.42;
    works.trinket(poplars, airy, "cutting-far-trees");
}
