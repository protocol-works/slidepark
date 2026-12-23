//! What people left on the hill: the fence along the tramway, the lamp posts, benches, railings
//! and hedges of the park's paths, its notice boards, and timber nobody came back for.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1, tint};
use super::KeepClear;
use super::cover::PATHS;
use super::terrain::{self, ground, track};
use super::veg::Plant;
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// Points `step` metres apart along a path given in plan, with the direction of travel.
pub(super) fn along_path(path: &[[f32; 2]], step: f32) -> Vec<(Vec2, Vec2)> {
    let mut out = Vec::new();
    let mut carry = 0.0;
    for pair in path.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let length = (b - a).length();
        let dir = (b - a) / length.max(1e-3);
        let mut s = carry;
        while s < length {
            out.push((a + dir * s, dir));
            s += step;
        }
        carry = s - length;
    }
    out
}

/// Where the lamp posts stand, and the number each is made from.
fn lamp_posts(clear: &KeepClear<'_>) -> Vec<(Vec3, u32)> {
    let mut posts = Vec::new();
    // The park's paths: a lamp post every so often on alternate sides.
    for path in PATHS {
        for (j, (at, dir)) in along_path(path, 2.3).into_iter().enumerate() {
            let side = Vec2::new(-dir.y, dir.x);
            if j % 6 == 2 {
                let p = at + side * if (j / 6) % 2 == 0 { 2.2 } else { -2.2 };
                if terrain::terrace_weight(p.x, p.y) < 0.9
                    && clear.tube_distance(p.x, p.y, 6.0) > 2.0
                {
                    let foot = Vec3::new(p.x, ground(p.x, p.y), p.y);
                    posts.push((foot, posts.len() as u32));
                }
            }
        }
    }
    // Lamps by the line too: at the depot yard, on the embankment and at the top.
    let line = track();
    for (i, index) in [20_usize, 44, 96, 128, 300, 352].into_iter().enumerate() {
        let Some(pair) = line.get(index..index + 2) else {
            continue;
        };
        let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
        let at = pair[0] + along.cross(Vec3::Y).normalize_or(Vec3::X) * -4.6;
        posts.push((Vec3::new(at.x, ground(at.x, at.z), at.z), 100 + i as u32));
    }
    posts
}

/// How a lamp post made from `seed` leans.
fn lean(seed: u32) -> Quat {
    Quat::from_rotation_z((hash1(seed, 1) - 0.5) * 0.12)
        * Quat::from_rotation_x((hash1(seed, 2) - 0.5) * 0.12)
}

/// The middle of the lantern on every lamp post.
pub(in super::super) fn lanterns(clear: &KeepClear<'_>) -> Vec<Vec3> {
    (lamp_posts(clear).into_iter())
        .map(|(foot, seed)| foot + lean(seed) * Vec3::Y * 3.38)
        .collect()
}

/// A cast-iron lamp post standing at `foot`, leaning a little: fluted base, slender column,
/// ladder bar and a four-sided lantern whose glass went long ago.
fn lamp_post(iron: &mut Batch, foot: Vec3, seed: u32) {
    let lean = lean(seed);
    let p = |x: f32, y: f32, z: f32| foot + lean * Vec3::new(x, y, z);
    iron.cone(p(0.0, -0.45, 0.0), p(0.0, 0.5, 0.0), 0.15, 0.11, 10);
    iron.cone(p(0.0, 0.5, 0.0), p(0.0, 0.95, 0.0), 0.11, 0.055, 10);
    iron.cone(p(0.0, 0.95, 0.0), p(0.0, 3.05, 0.0), 0.055, 0.04, 8);
    iron.cone(p(0.0, 0.92, 0.0), p(0.0, 1.0, 0.0), 0.085, 0.085, 10);
    iron.rod(p(-0.3, 2.72, 0.0), p(0.3, 2.72, 0.0), 0.014, 5);
    iron.cone(p(0.0, 3.05, 0.0), p(0.0, 3.16, 0.0), 0.04, 0.13, 8);
    // The lantern: four bars widening upward, a ring, a peaked cap and a finial.
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2 + 0.785;
        let (c, s) = (a.cos(), a.sin());
        iron.rod(
            p(c * 0.13, 3.16, s * 0.13),
            p(c * 0.21, 3.6, s * 0.21),
            0.011,
            4,
        );
        let b = a + FRAC_PI_2;
        iron.rod(
            p(c * 0.21, 3.6, s * 0.21),
            p(b.cos() * 0.21, 3.6, b.sin() * 0.21),
            0.012,
            4,
        );
    }
    iron.cone(p(0.0, 3.6, 0.0), p(0.0, 3.82, 0.0), 0.26, 0.05, 4);
    iron.cone(p(0.0, 3.82, 0.0), p(0.0, 3.98, 0.0), 0.02, 0.0, 5);
}

/// A notice board 2.6 m wide on two posts at `foot`, facing `facing`.
fn notice_board(posts: &mut Batch, face: &mut Batch, foot: Vec3, facing: Vec3, seed: u32) {
    let right = Vec3::Y.cross(facing).normalize_or(Vec3::X);
    let tilt = Quat::from_axis_angle(facing, (hash1(seed, 3) - 0.5) * 0.14)
        * Quat::from_axis_angle(right, -0.06);
    let p = |x: f32, y: f32, z: f32| foot + tilt * (right * x + Vec3::Y * y + facing * z);
    for side in [-1.0_f32, 1.0] {
        posts.beam(
            p(side * 1.12, -0.75, -0.07),
            p(side * 1.12, 2.75, -0.07),
            0.11,
            0.11,
        );
    }
    posts.beam(p(-1.4, 2.7, -0.02), p(1.4, 2.7, -0.02), 0.2, 0.05);
    for (n, z) in [(facing, 0.0), (-facing, -0.05)] {
        let n = tilt * n;
        let (l, r) = if z == 0.0 { (-1.3, 1.3) } else { (1.3, -1.3) };
        face.quad(
            [p(l, 1.3, z), p(r, 1.3, z), p(r, 2.6, z), p(l, 2.6, z)],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            n,
        );
    }
}

/// Adds the fence, the lamps, the hedges, the boards and the logs.
pub(super) fn add_props(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
) -> BuildResult<()> {
    let mut timber = Batch::new();
    let mut iron = Batch::new();
    let mut boards = Batch::new();
    let mut logs = Batch::new();

    // The tramway fence: split posts and two strands of wire down the side the park is on,
    // with lengths of it fallen. It starts beyond the depot yard and stops short of the top.
    let line = track();
    let mut previous: Option<Vec3> = None;
    for (i, pair) in line.windows(2).enumerate().skip(26).step_by(3) {
        if i + 16 > line.len() {
            break;
        }
        let run = i as u32 / 3;
        let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
        let left = Vec3::Y.cross(along).normalize_or(Vec3::X);
        let at = pair[0] + left * (3.3 + 0.25 * hash1(run, 11));
        let foot = Vec3::new(at.x, ground(at.x, at.z), at.z);
        // A stretch is down wherever this slow noise says so.
        let standing = hash1(run / 9, 12) > 0.28;
        if !standing || clear.tube_distance(foot.x, foot.z, 4.0) < 2.5 {
            previous = None;
            continue;
        }
        let lean = Quat::from_axis_angle(along, (hash1(run, 13) - 0.4) * 0.3)
            * Quat::from_axis_angle(left, (hash1(run, 14) - 0.5) * 0.16);
        let top = foot + lean * Vec3::Y * (1.15 + 0.12 * hash1(run, 15));
        timber.beam(foot - Vec3::Y * 0.3, top, 0.1, 0.085);
        if let Some(before) = previous {
            for (f, sag) in [(0.92, 0.05), (0.55, 0.09)] {
                let (a, b) = (before.lerp(top, 0.0), top);
                let a = a - (a - Vec3::new(a.x, ground(a.x, a.z), a.z)) * (1.0 - f);
                let b = b - (b - foot) * (1.0 - f);
                let mid = a.lerp(b, 0.5) - Vec3::Y * sag;
                iron.rod(a, mid, 0.006, 3);
                iron.rod(mid, b, 0.006, 3);
            }
        }
        previous = Some(top);
    }

    for (foot, seed) in lamp_posts(clear) {
        lamp_post(&mut iron, foot, seed);
    }

    // Notice boards where the line leaves the yard, on the embankment facing the park, and
    // where the summit path meets the line.
    for (i, (index, off)) in [(34_usize, 6.5_f32), (118, 7.5), (318, 6.0)]
        .into_iter()
        .enumerate()
    {
        let Some(pair) = line.get(index..index + 2) else {
            continue;
        };
        let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
        let left = Vec3::Y.cross(along).normalize_or(Vec3::X);
        let at = pair[0] + left * off;
        let facing = (-left + along * -0.35).normalize();
        notice_board(
            &mut timber,
            &mut boards,
            Vec3::new(at.x, ground(at.x, at.z), at.z),
            facing,
            i as u32,
        );
    }

    // Felled trunks beside the line and stumps where they stood; a stack of old sleepers.
    let mut ends = Batch::new();
    for (i, index) in [58_usize, 150, 176, 232, 262, 286, 330]
        .into_iter()
        .enumerate()
    {
        let Some(pair) = line.get(index..index + 2) else {
            continue;
        };
        let seed = 200 + i as u32;
        let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
        let left = Vec3::Y.cross(along).normalize_or(Vec3::X);
        let side = if hash1(seed, 1) < 0.7 { 1.0 } else { -1.0 };
        let at = pair[0] + left * side * (5.0 + 3.0 * hash1(seed, 2));
        super::timber::fallen_log(&mut logs, &mut ends, Vec2::new(at.x, at.z), seed);
        let stump =
            at + left * side * (1.5 + hash1(seed, 6)) + along * (2.5 + 2.0 * hash1(seed, 7));
        super::timber::stump(&mut logs, &mut ends, Vec2::new(stump.x, stump.z), seed + 50);
    }
    // More of both in the park, where the camera of this scene will pass them.
    for i in 0..46_u32 {
        let (x, z) = (-70.0 + 200.0 * hash1(i, 41), -10.0 + 220.0 * hash1(i, 42));
        if terrain::terrace_weight(x, z) > 0.05
            || terrain::track_near(x, z).0 < 5.0
            || clear.tube_distance(x, z, 5.0) < 3.0
            || clear.blocks_a_view(x, z, 2.0)
            || super::cover::path_distance(x, z) < 2.5
        {
            continue;
        }
        if i % 3 == 0 {
            super::timber::fallen_log(&mut logs, &mut ends, Vec2::new(x, z), 300 + i);
        } else {
            super::timber::stump(&mut logs, &mut ends, Vec2::new(x, z), 300 + i);
        }
    }
    super::furniture::add_benches_and_railings(&mut timber, &mut iron, clear);
    if let Some(pair) = line.get(70..72) {
        let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
        let left = Vec3::Y.cross(along).normalize_or(Vec3::X);
        let at = pair[0] - left * 4.2;
        let foot = Vec3::new(at.x, ground(at.x, at.z), at.z);
        let turn = Quat::from_rotation_arc(Vec3::X, along);
        for layer in 0..4 {
            for n in 0..(5 - layer) {
                let across = (n as f32 - (4 - layer) as f32 * 0.5) * 0.27;
                timber.cuboid(
                    foot + turn * Vec3::new(0.0, 0.08 + layer as f32 * 0.15, across)
                        + Vec3::Y * 0.0,
                    Vec3::new(1.07, 0.065, 0.12),
                    turn * Quat::from_rotation_y((hash1(layer * 7 + n, 31) - 0.5) * 0.08),
                );
            }
        }
    }

    let wood = ctx.material(scene, "hill_sleeper", 1.4)?;
    let bark = super::flora::bark(scene, ctx)?;
    let mut rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.5);
    rust.color = tint(0x6a6660, 1.0);
    add_batch(scene, timber, wood, "fence-posts", false);
    add_batch(scene, iron, rust, "lamp-posts", false);
    add_batch(scene, logs, bark, "logs", false);
    let mut heartwood = ctx.material(scene, "wood_plain", 0.8)?;
    heartwood.color = tint(0xb09a78, 1.0);
    add_batch(scene, ends, heartwood, "log-ends", false);
    super::paths::add_paths(scene, ctx)?;
    let lettering = ctx.texture(scene, "hill_board_albedo.jpg", TexKind::Color)?;
    let board = StandardMaterial::new([0.9, 0.9, 0.9], 0.0, 0.8).with_albedo_map(lettering);
    add_batch(scene, boards, board, "notice-boards", false);
    Ok(())
}

/// What is left of the hedges that ran beside the paths: a broken line of thickets.
pub(super) fn hedge(clear: &KeepClear<'_>) -> Vec<Plant> {
    let mut hedge = Vec::new();
    for (n, path) in PATHS.iter().enumerate() {
        for (j, (at, dir)) in along_path(path, 2.3).into_iter().enumerate() {
            let side = Vec2::new(-dir.y, dir.x);
            let seed = (n * 1000 + j) as u32;
            if hash1(seed, 21) < 0.62 {
                let p = at - side * (3.1 + 0.8 * hash1(seed, 22));
                if terrain::terrace_weight(p.x, p.y) > 0.5
                    || clear.tube_distance(p.x, p.y, 5.0) < 3.0
                {
                    continue;
                }
                // The bush is built three metres tall.
                let h = 0.6 + 0.55 * hash1(seed, 23);
                let shade = 0.8 + 0.3 * hash1(seed, 24);
                hedge.push(Plant {
                    at: Vec3::new(p.x, ground(p.x, p.y) - 0.1, p.y),
                    up: Vec3::Y,
                    yaw: hash1(seed, 25) * TAU,
                    width: h * 1.2,
                    height: h,
                    tint: [shade, shade * 0.97, shade * 0.92],
                });
            }
        }
    }
    hedge
}
