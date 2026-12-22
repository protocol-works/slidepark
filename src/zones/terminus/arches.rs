//! The three arches with nothing behind them but the sky, the slides that go out through them, and the
//! one that comes in.

use relic::prelude::*;

use super::plan::{self, HIGH, OPENING, PIER, SPRING, THROUGH, arch};
use super::set::{Set, hewn, voussoir};
use crate::interact::kit::Parts;
use crate::zone::yaw_forward;

pub fn build(set: &mut Set<'_>) {
    let (mut stone, mut mould) = (Parts::new(), Parts::new());
    for k in 0..3 {
        raise(&mut stone, &mut mould, arch(k), THROUGH[k]);
        solids(set, arch(k), THROUGH[k]);
    }
    let (ashlar, dressed) = (set.skins.ashlar, set.skins.stone);
    set.put(stone, ashlar, "terminus-arches", 0);
    set.put(mould, dressed, "terminus-mouldings", 0);

    // Out through the first, high up, and out through the second.
    let (mut shell, mut iron) = (Parts::new(), Parts::new());
    for (k, high) in [(0, HIGH), (1, plan::exits()[1].mouth.y)] {
        let (mouth, ahead) = (arch(k) + Vec3::Y * high, THROUGH[k]);
        tube(&mut shell, &mut iron, mouth, ahead, if k == 0 { 1.0 } else { -1.0 });
        let across = ahead.cross(Vec3::Y);
        for side in [-1.0, 1.0] {
            let from = mouth + across * side * 0.98;
            let wall = arch(k) + across * side * OPENING + Vec3::Y * high;
            iron.rod(from + ahead * 0.2, wall + ahead * 0.2, 0.035, 10);
            iron.rod(from + ahead * 0.2 - Vec3::Y * 0.1, wall + ahead * 0.2 - Vec3::Y * 0.9, 0.025, 8);
            iron.cuboid(
                Vec3::new(0.05, 1.3, 0.3),
                wall + ahead * 0.2 - Vec3::Y * 0.4,
                Quat::from_rotation_arc(Vec3::X, across * side),
            );
        }
        let yaw = crate::zone::yaw_towards(Vec3::ZERO, ahead);
        set.solid(mouth + ahead * 1.25, Vec3::new(1.9, 1.9, 2.2), yaw);
    }
    // And in: a mouth on two feet.
    let come = plan::arrival();
    let ahead = yaw_forward(come.yaw);
    let lip = come.position - ahead * 1.2 + Vec3::Y;
    tube(&mut shell, &mut iron, lip, -ahead, 1.0);
    let across = ahead.cross(Vec3::Y);
    for side in [-0.75, 0.75] {
        iron.rod(
            lip - ahead * 0.35 + across * side - Vec3::Y * 0.62,
            (lip - ahead * 0.35 + across * side * 1.2).with_y(0.0),
            0.045,
            10,
        );
    }
    set.solid(lip - ahead * 1.0, Vec3::new(2.0, 2.0, 1.9), come.yaw);
    let (gelcoat, black) = (set.skins.shell, set.skins.black);
    set.put(shell, gelcoat, "terminus-slides", 0);
    set.put(iron, black, "terminus-brackets", 0);
}

/// One arch over `foot`, gone through along `ahead`.
fn raise(stone: &mut Parts, mould: &mut Parts, foot: Vec3, ahead: Vec3) {
    let right = ahead.cross(Vec3::Y);
    let turn = Quat::from_rotation_y(crate::zone::yaw_towards(Vec3::ZERO, ahead));
    let half = PIER * 0.5;
    for side in [-1.0_f32, 1.0] {
        let pier = foot + right * side * (OPENING + half);
        // Courses of blocks, each a little out of true.
        let mut y = 0.62;
        let mut course = 0;
        while y < SPRING - 0.36 {
            let high = (SPRING - 0.34 - y).min(0.62);
            let out = 0.008 * ((course as f32 + side * 3.0) * 2.1).sin();
            stone.block(
                Vec3::new(PIER + out, high - 0.012, PIER + out),
                0.018,
                pier + Vec3::Y * (y + high * 0.5),
                turn,
            );
            y += high;
            course += 1;
        }
        for (size, at) in [
            (Vec3::new(1.42, 0.36, 1.42), 0.18),
            (Vec3::new(1.30, 0.16, 1.30), 0.44),
            (Vec3::new(1.20, 0.10, 1.20), 0.57),
            (Vec3::new(1.20, 0.10, 1.20), SPRING - 0.29),
            (Vec3::new(1.32, 0.12, 1.32), SPRING - 0.18),
            (Vec3::new(1.44, 0.12, 1.44), SPRING - 0.06),
        ] {
            mould.block(size, 0.02, pier + Vec3::Y * at, turn);
        }
    }
    const STONES: u32 = 13;
    let middle = foot + Vec3::Y * SPRING;
    let frame = (right, Vec3::Y, ahead);
    for k in 0..STONES {
        let angle = |k: f32| k / STONES as f32 * std::f32::consts::PI;
        let (a, b) = (angle(k as f32 + 0.02), angle(k as f32 + 0.98));
        let key = k == STONES / 2;
        let (low, high, deep) = if key {
            (OPENING - 0.10, OPENING + 1.22, half + 0.12)
        } else {
            (OPENING, OPENING + 0.86, half - 0.04 * (k % 2) as f32)
        };
        let into = if key { &mut *mould } else { &mut *stone };
        voussoir(into, middle, frame, (low, high), (a, b), deep);
        if !key {
            // The moulding round the outside.
            let r = (OPENING + 0.86, OPENING + 1.02);
            voussoir(mould, middle, frame, r, (a - 0.005, b + 0.005), half + 0.07);
        }
    }
}

/// What of an arch is in the way.
fn solids(set: &mut Set<'_>, foot: Vec3, ahead: Vec3) {
    let right = ahead.cross(Vec3::Y);
    let yaw = crate::zone::yaw_towards(Vec3::ZERO, ahead);
    for side in [-1.0, 1.0] {
        let pier = foot + right * side * (OPENING + PIER * 0.5);
        set.solid(
            pier + Vec3::Y * SPRING * 0.5,
            Vec3::new(1.3, SPRING, 1.3),
            yaw,
        );
        set.solid(pier + Vec3::Y * 0.18, Vec3::new(1.42, 0.36, 1.42), yaw);
    }
    for k in 0..7 {
        let a = (k as f32 + 0.5) / 7.0 * std::f32::consts::PI;
        let out = right * a.cos() + Vec3::Y * a.sin();
        let along = Vec3::Y * a.cos() - right * a.sin();
        set.solids.push(crate::zone::Collider::Box {
            center: foot + Vec3::Y * SPRING + out * (OPENING + 0.52),
            half_extents: Vec3::new(0.60, 0.5, PIER * 0.5),
            rotation: Quat::from_mat3(&relic::glam::Mat3::from_cols(along, out, along.cross(out))),
        });
    }
}

/// A slide from outside: its lip at `mouth`, straight on along `ahead` as far as the rides know of, and
/// then down and aside into the cloud.
fn tube(shell: &mut Parts, iron: &mut Parts, mouth: Vec3, ahead: Vec3, side: f32) {
    let across = ahead.cross(Vec3::Y) * side;
    let path = [
        (0.0, 0.0, 0.0),
        (0.8, 0.0, 0.0),
        (1.7, 0.0, 0.0),
        (3.2, 0.25, 0.1),
        (5.2, 1.2, 0.8),
        (7.4, 3.2, 2.4),
        (9.2, 6.4, 4.6),
        (10.4, 11.0, 7.0),
    ]
    .map(|(on, down, aside)| mouth + ahead * on - Vec3::Y * down + across * aside);
    shell.bent(&path, 0.98, 28);
    shell.ring(mouth, ahead, 0.95, 0.075);
    for pair in path.windows(2).skip(1) {
        let way = (pair[1] - pair[0]).normalize_or(ahead);
        iron.ring(pair[0], way, 1.0, 0.03);
    }
    // Between the lining and the shell there is nothing to be seen.
    let (right, up) = (ahead.cross(Vec3::Y), Vec3::Y);
    for k in 0..24 {
        let a = |k: u32| k as f32 / 24.0 * std::f32::consts::TAU;
        let at = |a: f32, r: f32| mouth + right * (a.cos() * r) + up * (a.sin() * r);
        let ring = [at(a(k), 0.84), at(a(k), 1.0), at(a(k + 1), 1.0), at(a(k + 1), 0.84)];
        hewn(shell, ring, ring.map(|p| p + ahead * 0.05));
    }
}
