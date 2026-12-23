//! What the tram stop has become: a ring of columns from the second visit on.
//! What the columns carry is in `vault.rs`.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::plan::MIDDLE;
use super::set::{Set, Stick, bar, eyelet, stud};
use super::shelter::column;
use crate::interact::kit::Parts;

/// Where the columns stand, in degrees round the middle: not in the way of anything.
const COLUMNS: [f32; 14] = [
    161.2, 198.8, 234.6, 255.6, 285.0, 305.0, 325.0, 15.0, 32.0, 50.0, 66.0, 79.0, 101.5, 124.5,
];
/// How far out they stand, and how high they are.
pub const OUT: f32 = 12.15;
pub const SPRING: f32 = 12.2;
/// How high the bows between them begin.
const BOWS: f32 = 7.6;

pub fn build(set: &mut Set<'_>) {
    columns(set);
}

fn columns(set: &mut Set<'_>) {
    let mut posts = Parts::new();
    let mut post = Parts::new();
    column(&mut post, Vec3::ZERO, SPRING / 1.7);
    let post = post.mesh();
    for turn in COLUMNS.map(f32::to_radians) {
        let foot = MIDDLE + Vec3::new(turn.cos(), 0.0, turn.sin()) * OUT;
        posts.add(
            &post,
            Mat4::from_scale_rotation_translation(Vec3::splat(1.7), Quat::IDENTITY, foot),
        );
        // Four thin ones stand round it as far as the bows, tied to it by rings.
        for k in 0..4 {
            let a = turn + PI * (0.25 + 0.5 * k as f32);
            let side = foot + Vec3::new(a.cos(), 0.0, a.sin()) * 0.25;
            posts.turned(
                &[
                    (0.0, 0.0),
                    (0.09, 0.0),
                    (0.075, 0.42),
                    (0.05, 0.5),
                    (0.042, BOWS - 0.3),
                    (0.085, BOWS - 0.05),
                    (0.085, BOWS),
                    (0.0, BOWS),
                ],
                9,
                side,
                Quat::IDENTITY,
            );
        }
        for y in [2.2, 4.6, 6.6] {
            posts.turned(
                &[
                    (0.0, -0.05),
                    (0.31, -0.05),
                    (0.33, 0.0),
                    (0.31, 0.05),
                    (0.0, 0.05),
                ],
                12,
                foot + Vec3::Y * y,
                Quat::IDENTITY,
            );
        }
        set.solid(foot + Vec3::Y * 3.0, Vec3::new(0.62, 6.0, 0.62), 0.0);
    }
    let green = set.skins.iron;
    set.put(posts, green, "terminus-columns", 1);
    frieze(set);
    arcade(set);
}

/// Between which columns there is a bow, by their number: where nothing taller stands.
const BAYS: [(usize, usize); 9] = [
    (2, 3),
    (4, 5),
    (5, 6),
    (7, 8),
    (8, 9),
    (9, 10),
    (10, 11),
    (12, 13),
    (6, 7),
];

/// The bows between the columns from the third visit on: iron, with the sun coming up in leaded glass
/// under each of them.
fn arcade(set: &mut Set<'_>) {
    let (mut iron, mut glass) = (Parts::new(), Parts::new());
    for (a, b) in BAYS {
        let foot = |k: usize| {
            let turn = COLUMNS[k].to_radians();
            MIDDLE + Vec3::new(turn.cos(), 0.0, turn.sin()) * OUT
        };
        let (a, b) = (foot(a), foot(b));
        let (half, mid) = ((b - a) * 0.5, (a + b) * 0.5);
        let across = half.normalize_or(Vec3::X);
        let into = (MIDDLE - mid).with_y(0.0).normalize_or(Vec3::X);
        let reach = half.length() - 0.2;
        // A wide one is flatter, so that all of them are as high.
        let rise = reach.min(SPRING - 1.30 - BOWS);
        let on = |r: f32, turn: f32| {
            mid + Vec3::Y * (BOWS + r * rise * turn.sin()) + across * (r * reach * turn.cos())
        };
        for (r, out, thick) in [
            (1.0, 0.10, 0.055),
            (1.0, -0.10, 0.055),
            (0.955, 0.0, 0.05),
            (0.36, 0.03, 0.028),
        ] {
            let bow: Vec<Vec3> = (0..=18)
                .map(|k| on(r, k as f32 / 18.0 * PI) + into * out)
                .collect();
            bar(&mut iron, &bow, thick, 5);
        }
        iron.stick(on(1.0, 0.0), on(1.0, PI), 0.055, 7);
        for k in 1..8 {
            let turn = k as f32 / 8.0 * PI;
            iron.stick(
                on(0.36, turn) + into * 0.03,
                on(0.955, turn) + into * 0.03,
                0.022,
                5,
            );
            stud(&mut iron, on(0.955, turn) + into * 0.05, 0.06);
        }
        // Rings that grow towards the corner between the bow and the frieze.
        let under = SPRING - 1.22;
        for side in [-1.0_f32, 1.0] {
            let mut x = reach * 0.30;
            while x < reach {
                let bow = BOWS + rise * (1.0 - (x / reach).powi(2)).max(0.0).sqrt();
                let room = under - bow;
                let r = (room * 0.5 - 0.03).min((reach + 0.12 - x) * 0.9);
                if r > 0.05 {
                    let at = mid + across * side * (x + r) + Vec3::Y * (under - r);
                    eyelet(&mut iron, at, into, r, 0.018);
                    eyelet(&mut iron, at, into, r * 0.55, 0.013);
                    x += r * 2.0;
                } else {
                    x += 0.1;
                }
            }
        }
        // The picture is a quarter of a sun: it is there twice, once the other way round.
        for left in [false, true] {
            glass.sheet(10, 3, |u, v| {
                let quarter = u * FRAC_PI_2;
                let turn = if left { PI - quarter } else { quarter };
                let r = 0.02 + 0.94 * v;
                let uv = Vec2::from_angle(quarter) * r * 0.90 + Vec2::splat(0.078) * (1.0 - r);
                (on(r, turn), [0.5 + uv.x * 0.5, uv.y * 0.5])
            });
        }
    }
    let green = set.skins.iron;
    let node = set.put(iron, green, "terminus-arcade", 2);
    set.shadowless(node);
    let pane = set.skins.leaded;
    set.lit(glass, pane, "terminus-fanlights", 2);
}

/// What the columns carry: two rails with a row of small bows between them.
fn frieze(set: &mut Set<'_>) {
    let (mut iron, mut scrolls) = (Parts::new(), Parts::new());
    let lies = |y: f32| {
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), MIDDLE + Vec3::Y * y)
    };
    for (y, thick) in [
        (SPRING, 0.10),
        (SPRING - 0.16, 0.035),
        (SPRING - 1.15, 0.055),
    ] {
        iron.add(&relic::core::torus_mesh(OUT, thick, 6, 120), lies(y));
    }
    const BOWS: u32 = 60;
    let at = |a: f32, y: f32| MIDDLE + Vec3::new(a.cos() * OUT, SPRING - 1.15 + y, a.sin() * OUT);
    let step = PI * 2.0 / BOWS as f32;
    for k in 0..BOWS {
        let a = k as f32 * step;
        iron.stick(at(a, 0.0), at(a, 1.0), 0.022, 5);
        stud(&mut iron, at(a, -0.09), 0.05);
        let bow: Vec<Vec3> = (0..=8)
            .map(|j| {
                let t = j as f32 / 8.0;
                at(
                    a + step * (0.5 - 0.5 * (t * PI).cos()),
                    0.35 + 0.6 * (t * PI).sin(),
                )
            })
            .collect();
        bar(&mut iron, &bow, 0.017, 4);
        let out = (at(a + step * 0.5, 0.0) - MIDDLE)
            .with_y(0.0)
            .normalize_or(Vec3::X);
        eyelet(&mut scrolls, at(a + step * 0.5, 0.42), out, 0.24, 0.016);
        eyelet(&mut scrolls, at(a + step * 0.5, 0.42), out, 0.10, 0.012);
    }
    let green = set.skins.iron;
    for (parts, name) in [(iron, "terminus-frieze"), (scrolls, "terminus-scrolls")] {
        let node = set.put(parts, green, name, 1);
        set.shadowless(node);
    }
}
