//! What is behind the picture: a hedge, trees, flags, another slide, and the sky of the last afternoon.
//! And the wall of the drum as one sees it from in there.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::lawn;
use super::mats::{Works, glows, slab};
use super::plan::{DEEP, GATE, SEAMS, TOP_AT};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::{self, buntings};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::{hash, shash};

/// How far away the sky is.
const FAR: f32 = 58.0;

/// How high the wall of the drum goes.
const TALL: f32 = 58.0;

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
            (at, [at.x, at.z])
        });
    }
    for side in [-1.0_f32, 1.0] {
        // And round the ends of the wall, as one looks past them from the platform of the slide.
        verge.sheet(8, 8, |u, v| {
            let u = if side < 0.0 { 1.0 - u } else { u };
            let at = Vec3::new(1.0 + side * (34.0 + 36.0 * u), -0.04, 44.0 * (1.0 - v));
            (at, [at.x, at.z])
        });
    }
    works.fix(verge, m.grass, "cutting-verge");

    // The hedge round the picture. Nobody gets through it.
    let mut hedge = Parts::new();
    let mut bushes = Parts::new();
    let left = GATE.0 - 1.4;
    let mut run = |a: Vec3, b: Vec3, high: f32| {
        let along = (b - a).normalize_or(Vec3::X);
        let out = along.cross(Vec3::Y);
        let long = a.distance(b);
        hedge.sheet((long * 2.0) as u32, 8, |u, v| {
            // Up the front, over the top and down the back.
            let round = PI * v;
            let bulge = 0.10 * (u * long * 2.3).sin() + 0.06 * (u * long * 5.1 + v * 9.0).sin();
            let wide = 0.45 + bulge;
            let at = a + along * (u * long) + out * (-round.cos() * wide);
            let y = (high + bulge) * round.sin().max(0.0).powf(0.35);
            (at.with_y(y), [u * long, v * (2.0 * high + 0.9)])
        });
        let count = (long / 0.16) as u32;
        for k in 0..count {
            let id = k + (a.x * 7.0 + a.z * 13.0).abs() as u32;
            let at = a + along * ((k as f32 + hash(id, 3)) / count as f32 * long);
            let size = 0.55 + 0.35 * hash(id, 4);
            let y = 0.2 + (high - 0.15) * hash(id, 5).sqrt();
            let turn = Quat::from_rotation_y(shash(id, 6) * 0.5);
            let face = turn * -along;
            bushes.card(
                at.with_y(y) - out * (0.42 + 0.1 * hash(id, 7)),
                face * -size,
                Vec3::Y * size,
                [0.0, 0.0, 1.0, 1.0],
            );
        }
        works.solids.push(crate::zone::Collider::aabb(
            a.min(b) - Vec3::new(0.35, 0.0, 0.35),
            a.max(b) + Vec3::new(0.35, 9.0, 0.35),
        ));
    };
    let back = DEEP - 0.35;
    run(
        Vec3::new(left - 0.4, 0.0, back),
        Vec3::new(5.0, 0.0, back),
        1.9,
    );
    run(
        Vec3::new(7.0, 0.0, back),
        Vec3::new(right + 0.9, 0.0, back),
        1.9,
    );
    run(
        Vec3::new(left - 0.3, 0.0, 0.0),
        Vec3::new(left - 0.3, 0.0, back),
        2.1,
    );
    run(
        Vec3::new(right + 0.5, 0.0, back),
        Vec3::new(right + 0.5, 0.0, 0.0),
        2.1,
    );
    works.solid(
        Vec3::new(5.0, 0.0, DEEP - 0.7),
        Vec3::new(7.0, 4.0, DEEP - 0.3),
    );
    works.fix(hedge, m.leaves.with_double_sided(true), "cutting-hedge");
    let bushes = works.trinket(bushes, m.bush, "cutting-bushes");
    works.unshaded(bushes);

    // Trees, each a pair of cards, all of them behind the hedge.
    let mut trees = Parts::new();
    for k in 0..34 {
        let round = PI * (1.06 + 0.88 * (k as f32 + 0.5 + 0.6 * shash(k, 11)) / 34.0);
        let far = 17.0 + 21.0 * hash(k, 12);
        let at = Vec3::new(1.0 + far * round.cos(), 0.0, -4.0 + far * round.sin());
        // None over the slide, none on a path.
        if lawn::taken(at, 1.6) {
            continue;
        }
        let high = 6.5 + 4.5 * hash(k, 13);
        // The four trees on the sheet, from where to where.
        const KINDS: [(f32, f32); 4] = [
            (0.002, 0.368),
            (0.376, 0.584),
            (0.592, 0.772),
            (0.784, 0.99),
        ];
        let (from, to) = KINDS[(hash(k, 14) * 3.99) as usize];
        let part = [from, 0.0, to, 1.0];
        // Both cards face the pool, one a little to either side, and neither is ever seen on its edge.
        let across = (at - Vec3::new(1.0, 0.0, -2.0))
            .cross(Vec3::Y)
            .normalize_or(Vec3::X);
        for turn in [-0.42_f32, 0.42] {
            let face = Quat::from_rotation_y(turn + shash(k, 15) * 0.12) * across;
            trees.card(
                at + Vec3::Y * (high * 0.5 - 0.3 + 0.03 * far),
                face * high * 2.0 * (to - from),
                Vec3::Y * high,
                part,
            );
        }
    }
    let trees = works.trinket(trees, m.trees, "cutting-trees");
    works.unshaded(trees);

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
    let painted = glows(works.scene, map, 0.78).with_roughness(1.0);
    let sky = works.trinket(sky, painted, "cutting-sky");
    works.unshaded(sky);

    // The outside of the drum, round the gate, and as high as the sun must not look over it.
    let mut wall = Parts::new();
    let over = GATE.2 + 0.75;
    let (left, right) = (GATE.0 - 0.7, GATE.1 + 0.7);
    for (a, b) in [
        (Vec3::new(-34.0, -0.5, -0.25), Vec3::new(left, TALL, 0.25)),
        (Vec3::new(right, -0.5, -0.25), Vec3::new(36.0, TALL, 0.25)),
        // The wall bulges out over the picture, as the inside of it is round.
        (
            Vec3::new(left - 0.01, over, -2.45),
            Vec3::new(right + 0.01, TALL, -1.95),
        ),
        (
            Vec3::new(left - 0.01, over, -2.0),
            Vec3::new(right + 0.01, over + 0.08, 0.25),
        ),
    ] {
        slab(&mut wall, a, b);
    }
    works.fix(wall, m.stucco, "cutting-outside");
    Ok(())
}
