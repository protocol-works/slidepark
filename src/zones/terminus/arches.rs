//! The three arches, the slides that go out through them, and the one that comes in. What is to be seen
//! through an arch is in `niches.rs`.

use relic::prelude::*;

use super::plan::{self, HIGH, OPENING, PIER, SPRING, THROUGH, arch};
use super::set::{Set, Stick, voussoir};
use crate::interact::kit::Parts;
use crate::zone::yaw_forward;

pub fn build(set: &mut Set<'_>) {
    let (mut stone, mut mould) = (Parts::new(), Parts::new());
    for (k, through) in THROUGH.into_iter().enumerate() {
        raise(&mut stone, &mut mould, arch(k), through);
        solids(set, arch(k), through);
    }
    let (ashlar, dressed) = (set.skins.ashlar, set.skins.stone);
    set.put(stone, ashlar, "terminus-arches", 0);
    set.put(mould, dressed, "terminus-mouldings", 0);

    // Out through the first, high up, and out through the second.
    let (mut shell, mut iron) = (Parts::new(), Parts::new());
    for (k, high) in [(0, HIGH), (1, plan::exits()[1].mouth.y)] {
        let (mouth, ahead) = (arch(k) + Vec3::Y * high, THROUGH[k]);
        tube(
            set,
            &mut shell,
            &mut iron,
            (mouth, ahead),
            if k == 0 { 1.0 } else { -1.0 },
        );
        let across = ahead.cross(Vec3::Y);
        for side in [-1.0, 1.0] {
            let from = mouth + across * side * 0.98;
            let wall = arch(k) + across * side * OPENING + Vec3::Y * high;
            iron.stick(from + ahead * 0.2, wall + ahead * 0.2, 0.035, 10);
            iron.stick(
                from + ahead * 0.2 - Vec3::Y * 0.1,
                wall + ahead * 0.2 - Vec3::Y * 0.9,
                0.025,
                8,
            );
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
    // The hoops of this one are part of what whoever comes down it passes through.
    let mut hoops = Parts::new();
    tube(set, &mut shell, &mut hoops, (lip, -ahead), 1.0);
    let across = ahead.cross(Vec3::Y);
    for side in [-0.75, 0.75] {
        iron.stick(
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
    set.put(hoops, black, "terminus-slide-hoops", 0);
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
            // Every one of them is cut from another place in the rock.
            let own = foot.z * 0.37 + course as f32 * 0.618 + side * 0.31;
            super::set::cut(
                stone,
                Vec3::new(PIER + out, high - 0.012, PIER + out),
                pier + Vec3::Y * (y + high * 0.5),
                turn,
                own,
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
            super::set::block(mould, size, 0.02, pier + Vec3::Y * at, turn);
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

/// The way a slide takes out of sight: from its lip at `mouth` straight on along `ahead` as far as the
/// rides know of, and then down and aside into the cloud.
pub fn course(mouth: Vec3, ahead: Vec3, side: f32) -> Vec<Vec3> {
    let across = ahead.cross(Vec3::Y) * side;
    let path = [
        (0.0, 0.0, 0.0),
        (0.9, 0.0, 0.0),
        (1.9, 0.02, 0.0),
        (3.3, 0.35, 0.15),
        (5.2, 1.3, 0.85),
        (7.4, 3.3, 2.4),
        (9.2, 6.5, 4.6),
        (10.4, 11.0, 7.0),
    ]
    .map(|(on, down, aside)| mouth + ahead * on - Vec3::Y * down + across * aside);
    // Rounded off between those.
    let last = path.len() - 1;
    (0..=last * 4)
        .map(|k| {
            let (i, t) = ((k / 4).min(last - 1), k as f32 / 4.0);
            let t = t - i as f32;
            let at = |j: i32| path[(i as i32 + j).clamp(0, last as i32) as usize];
            let (p, a, b, n) = (at(-1), at(0), at(1), at(2));
            ((a * 2.0)
                + (b - p) * t
                + (p * 2.0 - a * 5.0 + b * 4.0 - n) * t * t
                + (a * 3.0 - p - b * 3.0 + n) * t * t * t)
                * 0.5
        })
        .collect()
}

/// The wall of a pipe of radius `r` along `path`, seen from `within` or from without.
pub fn pipe(parts: &mut Parts, path: &[Vec3], r: f32, within: bool) {
    let last = path.len() - 1;
    let along = last as u32;
    let frame = |i: usize| {
        let way = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec3::X);
        let right = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        (right, right.cross(way))
    };
    // Its picture shows two lengths of it, once round, from the line along the bottom.
    let mut run = vec![0.0; path.len()];
    for k in 1..path.len() {
        run[k] = run[k - 1] + path[k].distance(path[k - 1]);
    }
    parts.sheet(32, along, |u, v| {
        let k = v * last as f32;
        let i = (k as usize).min(last - 1);
        let t = k - i as f32;
        let ((r0, u0), (r1, u1)) = (frame(i), frame(i + 1));
        let (right, up) = (
            r0.lerp(r1, t).normalize_or(r0),
            u0.lerp(u1, t).normalize_or(u0),
        );
        let a = if within { u } else { 1.0 - u } * std::f32::consts::TAU;
        let at = path[i].lerp(path[i + 1], t) + (right * a.cos() + up * a.sin()) * r;
        let on = run[i] + (run[i + 1] - run[i]) * t;
        (at, [on / 3.8, if within { u + 0.25 } else { u - 0.25 }])
    });
}

/// A slide from outside, open at its lip.
fn tube(
    set: &mut Set<'_>,
    shell: &mut Parts,
    iron: &mut Parts,
    (mouth, ahead): (Vec3, Vec3),
    side: f32,
) {
    let path = course(mouth, ahead, side);
    pipe(shell, &path, 0.98, false);
    shell.ring(mouth, ahead, 0.95, 0.075);
    for pair in path.windows(2).step_by(4).skip(1) {
        let way = (pair[1] - pair[0]).normalize_or(ahead);
        // Two flanges, bolted together.
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        iron.turned(
            &[
                (0.97, -0.034),
                (1.055, -0.034),
                (1.06, -0.004),
                (1.05, 0.0),
                (1.06, 0.004),
                (1.055, 0.034),
                (0.97, 0.034),
            ],
            36,
            pair[0],
            turn,
        );
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            let at = pair[0] + turn * Vec3::new(a.cos() * 1.022, 0.0, a.sin() * 1.022);
            iron.stick(at - way * 0.052, at + way * 0.052, 0.013, 6);
        }
    }
    lining(set, &path, 0);
}

/// The inside of a slide: lit at the lip, darker from length to length, and shut where nobody can see any
/// more, as what is behind it is no part of it.
pub fn lining(set: &mut Set<'_>, path: &[Vec3], since: usize) {
    let coat = set.skins.shell.with_roughness(0.5);
    // The first ends where the ride through it begins to be its own.
    for (from, to, hex) in [(0, 6, 0x6a60b8), (6, 9, 0x352f60), (9, 12, 0x14122a)] {
        let mut inside = Parts::new();
        pipe(&mut inside, &path[from..=to], 0.90, true);
        set.lit(inside, coat.with_color_hex(hex), "terminus-lining", since);
    }
    let mut end = Parts::new();
    let way = (path[12] - path[10]).normalize_or(Vec3::X);
    end.turned(
        &[(0.0, 0.0), (0.93, 0.0), (0.93, 0.02), (0.0, 0.02)],
        32,
        path[11],
        Quat::from_rotation_arc(Vec3::Y, way),
    );
    let dark = StandardMaterial::from_hex(0x000000)
        .with_roughness(1.0)
        .with_rim(0.0);
    set.lit(end, dark, "terminus-lining", since);
}
