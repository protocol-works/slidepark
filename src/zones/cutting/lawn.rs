//! The lawn behind the hedge, as one sees it from up on the deck: paths, loungers under parasols that
//! somebody has only just got up from, and flowers in the grass. Nobody gets there.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::Works;
use super::plan::DEEP;
use super::slide;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::{hash, shash};

/// How far back it goes.
const BACK: f32 = 48.0;

/// How high the lawn is over there.
fn rise(x: f32, z: f32) -> f32 {
    let v = ((DEEP - 0.2 - z) / BACK).clamp(0.0, 1.0);
    1.5 * (v * v) + 0.5 * v * (x * 0.13).sin() - 0.04
}

/// The ways over it, each a few points on the ground.
const WAYS: [[Vec2; 6]; 2] = [
    [
        Vec2::new(-22.0, -16.0),
        Vec2::new(-14.0, -13.4),
        Vec2::new(-6.0, -13.0),
        Vec2::new(1.0, -15.5),
        Vec2::new(8.0, -20.0),
        Vec2::new(22.0, -21.0),
    ],
    [
        Vec2::new(1.0, -15.5),
        Vec2::new(-0.5, -20.0),
        Vec2::new(1.5, -26.0),
        Vec2::new(-2.0, -33.0),
        Vec2::new(-1.0, -40.0),
        Vec2::new(3.0, -50.0),
    ],
];

/// A point of a line through all of `points`, without a corner.
pub fn along<const N: usize>(points: &[Vec3; N], share: f32) -> Vec3 {
    let at = share.clamp(0.0, 1.0) * (N - 1) as f32;
    let k = (at as usize).min(N - 2);
    let t = at - k as f32;
    let p = |i: usize| points[i.min(N - 1)];
    let (a, b, c, d) = (p(k.saturating_sub(1)), p(k), p(k + 1), p(k + 2));
    0.5 * (2.0 * b
        + (c - a) * t
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
        + (3.0 * b - a - 3.0 * c + d) * t * t * t)
}

/// A way with its points on the ground.
fn way(index: usize) -> [Vec3; 6] {
    WAYS[index].map(|p| Vec3::new(p.x, 0.0, p.y))
}

/// Whether something at `at` would stand in the way of the slide or on a path.
pub fn taken(at: Vec3, room: f32) -> bool {
    let flat = |p: Vec3| p.with_y(0.0).distance(at.with_y(0.0));
    (0..40).any(|k| {
        let share = k as f32 / 39.0;
        flat(slide::course(share)) < room + 0.9
            || (0..WAYS.len()).any(|w| flat(along(&way(w), share)) < room * 0.4 + 0.8)
    })
}

/// Builds it.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let m = works.m;
    let mut there = BuildCtx {
        assets: ctx.assets,
        dir: "links",
    };
    let gravel = there
        .material(works.scene, "hill_gravel", 1.6)?
        .with_color_hex(0xffe6c0)
        .with_rim(0.0);
    let meadow = there.texture(works.scene, "veg_meadow_atlas.png", TexKind::Color)?;

    let mut lawn = Parts::new();
    lawn.sheet(30, 16, |u, v| {
        let (x, z) = (1.0 + (u - 0.5) * 124.0, DEEP - 0.2 - BACK * v);
        (Vec3::new(x, rise(x, z), z), [x, z])
    });
    works.fix(lawn, m.grass, "cutting-lawn");

    let mut paths = Parts::new();
    for index in 0..WAYS.len() {
        let line = way(index);
        paths.sheet(4, 60, |u, v| {
            let at = along(&line, v);
            let ahead = along(&line, v + 0.01) - along(&line, v - 0.01);
            let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
            let wide = 1.25 + 0.14 * (v * 71.0).sin() + 0.08 * (v * 173.0).sin();
            let p = at + side * (wide * (u - 0.5));
            // It is trodden into the ground at both edges.
            let up = 0.05 - 0.05 * (2.0 * u - 1.0).powi(4);
            (p.with_y(rise(p.x, p.z) + up), [p.x, p.z])
        });
    }
    works.fix(paths, gravel, "cutting-paths");

    furniture(works);

    // Tufts and flowers, thickest where nobody walks.
    let look = m.bush.with_albedo_map(meadow).with_emissive_map(meadow);
    let mut tufts = Parts::new();
    for k in 0..420 {
        let near = hash(k, 31).powf(1.4);
        let at = Vec3::new(
            1.0 + (hash(k, 32) - 0.5) * 46.0,
            0.0,
            DEEP - 1.0 - 26.0 * near,
        );
        if taken(at, 0.0) {
            continue;
        }
        // Low grass, daisies, or the tall white ones.
        let (part, high) = match (hash(k, 33) * 5.0) as u32 {
            0 | 1 => ([0.0, 0.26, 0.248, 0.498], 0.34),
            2 | 3 => ([0.752, 0.13, 1.0, 0.498], 0.55),
            _ => ([0.252, 0.02, 0.498, 0.498], 0.75),
        };
        let high = high * (0.8 + 0.5 * hash(k, 34));
        let wide = high * 2.0 * (part[2] - part[0]) / (part[3] - part[1]);
        let base = Vec3::Y * (rise(at.x, at.z) + high * 0.48);
        for turn in [0.0_f32, 1.4] {
            let face = Quat::from_rotation_y(turn + shash(k, 35) * PI) * Vec3::X;
            tufts.card(at + base, face * wide, Vec3::Y * high, part);
        }
    }
    let tufts = works.trinket(tufts, look, "cutting-tufts");
    works.unshaded(tufts);
    Ok(())
}

/// Loungers in twos under parasols, no two pairs quite in line.
fn furniture(works: &mut Works<'_>) {
    let m = works.m;
    let (mut frames, mut cloths, mut shades) =
        (Parts::new(), Parts::new(), [Parts::new(), Parts::new()]);
    for k in 0..12_u32 {
        let (row, place) = (k / 4, k % 4);
        let at = Vec3::new(
            -9.5 + 5.6 * place as f32 + 2.4 * row as f32 + 0.6 * shash(k, 41),
            0.0,
            -11.0 - 6.2 * row as f32 + 0.5 * shash(k, 42),
        );
        if taken(at, 1.1) {
            continue;
        }
        let at = at.with_y(rise(at.x, at.z));
        let turn = Quat::from_rotation_y(0.5 + 0.22 * shash(k, 43));
        // The parasol leans a little to where the sun was at noon.
        let lean = turn * Quat::from_rotation_z(0.10 * shash(k, 44));
        let top = at + lean * (Vec3::Y * 2.35);
        frames.rod(at, top + lean * (Vec3::Y * 0.1), 0.022, 10);
        frames.turned(
            &[(0.0, 0.07), (0.12, 0.07), (0.25, 0.03), (0.26, 0.0)],
            20,
            at,
            Quat::IDENTITY,
        );
        for panel in 0..8 {
            shades[panel % 2].sheet(4, 5, |u, v| {
                let a = (panel as f32 + u) * TAU / 8.0;
                let sag = 0.05 * (PI * u).sin() * v;
                let r = 1.25 * v * (1.0 - 0.05 * (PI * u).sin());
                let p = Vec3::new(a.cos() * r, -0.42 * v.powf(1.5) - sag, a.sin() * r);
                (top + lean * p, [u, v])
            });
        }
        for side in [-1.0_f32, 1.0] {
            if hash(k * 2 + (side > 0.0) as u32, 45) < 0.18 {
                continue;
            }
            let own = turn * Quat::from_rotation_y(0.12 * shash(k + 50, 46) * side);
            let spot = at + turn * Vec3::new(0.85 * side, 0.0, 0.1);
            let to = |p: Vec3| spot + own * p;
            // How far its back is up.
            let back = 0.35 + 0.5 * hash(k * 2 + (side > 0.0) as u32, 47);
            let bend = |s: f32| {
                let up = (s - 1.25).max(0.0);
                Vec3::new(
                    0.0,
                    0.33 + up * back.sin(),
                    -0.95 + s.min(1.25) + up * back.cos(),
                )
            };
            for x in [-0.3_f32, 0.3] {
                let edge = Vec3::X * x;
                let points = [0.0, 1.25, 1.95].map(|s| to(bend(s) + edge));
                frames.bent(&points, 0.016, 8);
                for z in [-0.8, 0.22] {
                    frames.rod(
                        to(Vec3::new(x, 0.0, z)),
                        to(Vec3::new(x, 0.33, z)),
                        0.015,
                        8,
                    );
                }
            }
            cloths.sheet(4, 20, |u, v| {
                let s = 1.95 * v;
                let sag = -0.03 * (PI * u).sin();
                let p = bend(s) + Vec3::new((0.5 - u) * 0.6, sag + 0.012, 0.0);
                (to(p), [0.6 * u, s])
            });
        }
    }
    works.trinket(frames, m.white, "cutting-frames");
    works.trinket(
        cloths,
        m.canvas.with_color_hex(0xa8dce0),
        "cutting-loungers",
    );
    let [one, two] = shades;
    let plain = m.white.with_double_sided(true).with_roughness(0.9);
    let light = plain.with_translucency(0.5, 0xfff0d0);
    works.trinket(one, light, "cutting-shades");
    works.trinket(
        two,
        light
            .with_color_hex(0xf07048)
            .with_translucency(0.5, 0xff9060),
        "cutting-shades",
    );
}
