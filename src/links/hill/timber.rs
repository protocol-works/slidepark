//! Dead wood: trunks that fell or were felled and left, and the stumps they left behind.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, hash1};
use super::terrain::ground;
use super::tree::{self, Kind};

/// A disc of end grain at `centre` facing `facing`, its edge `radius` out and a little ragged.
fn end_grain(ends: &mut Batch, centre: Vec3, facing: Vec3, radius: f32, seed: u32) {
    let side = facing.cross(Vec3::Y).normalize_or(Vec3::X);
    let over = side.cross(facing);
    const AROUND: u32 = 10;
    let rim = |k: u32| {
        let a = k as f32 / AROUND as f32 * TAU;
        let r = radius * (0.93 + 0.1 * hash1(k % AROUND, seed));
        (side * a.cos() + over * a.sin()) * r
    };
    for k in 0..AROUND {
        let (a, b) = (rim(k), rim(k + 1));
        ends.quad(
            [centre, centre + a, centre + b, centre + (a + b) * 0.02],
            [
                [0.5, 0.5],
                [0.5 + a.dot(side), 0.5 + a.dot(over)],
                [0.5 + b.dot(side), 0.5 + b.dot(over)],
                [0.5, 0.5],
            ],
            facing,
        );
    }
}

/// Splinters standing out of a broken end: the tree tore before it fell.
fn splinters(ends: &mut Batch, centre: Vec3, facing: Vec3, radius: f32, seed: u32) {
    let side = facing.cross(Vec3::Y).normalize_or(Vec3::X);
    let over = side.cross(facing);
    for k in 0..9_u32 {
        let a = hash1(k, seed) * TAU;
        let out = (side * a.cos() + over * a.sin()) * radius * (0.35 + 0.55 * hash1(k, seed + 1));
        let long = radius * (0.6 + 1.6 * hash1(k, seed + 2));
        let lean = (facing + out.normalize_or(side) * (hash1(k, seed + 3) - 0.3) * 0.4).normalize();
        ends.cone(
            centre + out,
            centre + out + lean * long,
            radius * (0.1 + 0.1 * hash1(k, seed + 4)),
            0.004,
            3,
        );
    }
}

/// A fallen trunk lying across the slope at `at` (plan): bowed, tapering, sunk a little into
/// the ground, with the stubs of its limbs, one sawn end and one broken one.
pub(super) fn fallen_log(bark: &mut Batch, ends: &mut Batch, at: Vec2, seed: u32) {
    let h = |k: u32| hash1(seed, 700 + k);
    let turn = h(0) * TAU;
    let dir = Vec2::new(turn.cos(), turn.sin());
    let length = 4.0 + 5.0 * h(1);
    let radius = 0.2 + 0.2 * h(2);
    let kind = if h(3) < 0.3 { Kind::Birch } else { Kind::Oak };
    const RINGS: usize = 9;
    let mut path = Vec::with_capacity(RINGS + 1);
    for i in 0..=RINGS {
        let t = i as f32 / RINGS as f32;
        // Bowed a little sideways; it lies on the ground wherever the ground is.
        let p = at + dir * (t - 0.5) * length + dir.perp() * (t - 0.5).powi(2) * (h(4) - 0.5) * 2.4;
        let r = radius * (1.0 - 0.38 * t) * (1.0 + 0.07 * hash1(seed + i as u32, 705));
        path.push((Vec3::new(p.x, ground(p.x, p.y) + r * 0.72, p.y), r));
    }
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    tree::log(&mut mesh, &path, 10, kind);
    // Stubs of limbs, snapped off short.
    for k in 0..4_u32 {
        let i = 2 + (k as usize * 2) % (RINGS - 2);
        let (p, r) = path[i];
        let a = hash1(seed + k, 706) * TAU;
        let out = (Vec3::Y * a.sin().abs().max(0.25) + Vec3::new(-dir.y, 0.0, dir.x) * a.cos())
            .normalize();
        let reach = 0.3 + 0.9 * hash1(seed + k, 707);
        let stub = [
            (p + out * r * 0.6, r * 0.34),
            (p + out * (r + reach * 0.5), r * 0.26),
            (p + out * (r + reach) + Vec3::Y * 0.08, r * 0.2),
        ];
        tree::log(&mut mesh, &stub, 5, kind);
        end_grain(ends, stub[2].0, out, r * 0.2, seed + k);
    }
    bark.append(&mesh, Mat4::IDENTITY);
    let (butt, top) = (path[0], path[RINGS]);
    let along = Vec3::new(dir.x, 0.0, dir.y);
    end_grain(ends, butt.0, -along, butt.1, seed);
    splinters(ends, butt.0, -along, butt.1, seed + 9);
    end_grain(ends, top.0, along, top.1, seed + 1);
}

/// A stump at `at` (plan): flared at the root, cut off at knee height or snapped higher.
pub(super) fn stump(bark: &mut Batch, ends: &mut Batch, at: Vec2, seed: u32) {
    let h = |k: u32| hash1(seed, 720 + k);
    let radius = 0.22 + 0.3 * h(0);
    let height = 0.35 + 0.9 * h(1) * h(1);
    let foot = Vec3::new(at.x, ground(at.x, at.y), at.y);
    let lean = Vec3::new(h(2) - 0.5, 0.0, h(3) - 0.5) * 0.12;
    let path = [
        (foot - Vec3::Y * 0.3, radius * 1.9),
        (foot + Vec3::Y * 0.08, radius * 1.45),
        (foot + Vec3::Y * 0.3 + lean * 0.3, radius * 1.08),
        (foot + Vec3::Y * height + lean * height, radius),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let kind = if h(4) < 0.25 { Kind::Birch } else { Kind::Oak };
    tree::log(&mut mesh, &path, 10, kind);
    bark.append(&mesh, Mat4::IDENTITY);
    let top = path[3].0;
    let facing = (Vec3::Y + lean).normalize();
    end_grain(ends, top, facing, radius, seed);
    if height > 0.7 {
        splinters(ends, top, facing, radius, seed + 3);
    }
}
