//! What the tram stop has become: a ring of columns from the second visit on, and on the last one the
//! great clock.
//! What the columns carry is in `vault.rs`.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::plan::{CLOCK, CLOCK_RADIUS, DAIS, DAIS_DEEP, DAIS_HALF, MIDDLE};
use super::set::{Set, bar, eyelet, stud};
use super::shelter::{column, dial};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// Where the columns stand, in degrees round the middle: not in the way of anything.
const COLUMNS: [f32; 14] = [
    161.2, 198.8, 234.6, 255.6, 285.0, 305.0, 325.0, 15.0, 32.0, 50.0, 66.0, 79.0, 101.5, 124.5,
];
/// How far out they stand, and how high they are.
pub const OUT: f32 = 12.15;
pub const SPRING: f32 = 12.2;
/// How high the bows between them begin.
const BOWS: f32 = 7.6;

/// Radius of the hole the iris leaves, and of the ring round it.
pub const HOLE: f32 = 1.04;
/// How high the middle of the clock is.
pub const HEART: f32 = DAIS + 1.12;

pub fn build(set: &mut Set<'_>) {
    columns(set);
    great_clock(set);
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
            let bow: Vec<Vec3> = (0..=20)
                .map(|k| on(r, k as f32 / 20.0 * PI) + into * out)
                .collect();
            bar(&mut iron, &bow, thick, 7);
        }
        iron.rod(on(1.0, 0.0), on(1.0, PI), 0.055, 7);
        for k in 1..8 {
            let turn = k as f32 / 8.0 * PI;
            iron.rod(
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
    let mut iron = Parts::new();
    let lies = |y: f32| {
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), MIDDLE + Vec3::Y * y)
    };
    for (y, thick) in [
        (SPRING, 0.10),
        (SPRING - 0.16, 0.035),
        (SPRING - 1.15, 0.055),
    ] {
        iron.add(&relic::core::torus_mesh(OUT, thick, 8, 128), lies(y));
    }
    const BOWS: u32 = 60;
    let at = |a: f32, y: f32| MIDDLE + Vec3::new(a.cos() * OUT, SPRING - 1.15 + y, a.sin() * OUT);
    let step = PI * 2.0 / BOWS as f32;
    for k in 0..BOWS {
        let a = k as f32 * step;
        iron.rod(at(a, 0.0), at(a, 1.0), 0.022, 6);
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
        bar(&mut iron, &bow, 0.017, 5);
        let out = (at(a + step * 0.5, 0.0) - MIDDLE)
            .with_y(0.0)
            .normalize_or(Vec3::X);
        eyelet(&mut iron, at(a + step * 0.5, 0.42), out, 0.24, 0.016);
        eyelet(&mut iron, at(a + step * 0.5, 0.42), out, 0.10, 0.012);
    }
    let green = set.skins.iron;
    let node = set.put(iron, green, "terminus-frieze", 1);
    set.shadowless(node);
}

/// The clock that is a door.
fn great_clock(set: &mut Set<'_>) {
    let at = CLOCK + Vec3::Y * HEART;
    let (mut face, mut marks) = (Parts::new(), Parts::new());
    dial(
        &mut face,
        &mut marks,
        at + Vec3::Z * 0.06,
        Vec3::Z,
        CLOCK_RADIUS,
        HOLE,
    );
    let mut iron = Parts::new();
    for (r, thick) in [
        (CLOCK_RADIUS + 0.06, 0.13),
        (CLOCK_RADIUS - 0.5, 0.02),
        (HOLE + 0.03, 0.055),
    ] {
        ring(&mut iron, at + Vec3::Z * 0.06, r, thick);
    }
    // The back of it, two columns beside it and a bow over it.
    for side in [-1.0_f32, 1.0] {
        let foot = CLOCK + Vec3::new(side * 2.95, 0.0, 0.1);
        column(&mut iron, foot, 4.9);
        let curl: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0 * FRAC_PI_2;
                CLOCK + Vec3::new(side * 2.95 * t.cos(), 4.9 + 1.0 * t.sin(), 0.1)
            })
            .collect();
        iron.bent(&curl, 0.07, 8);
    }
    for k in 1..10 {
        let t = k as f32 / 10.0 * PI;
        let outer = CLOCK + Vec3::new(2.95 * t.cos(), 4.9 + t.sin(), 0.1);
        let r = CLOCK_RADIUS + 0.1;
        let a = PI * 0.18 + t * 0.64;
        iron.rod(
            outer,
            at + Vec3::new(a.cos() * r, a.sin() * r, 0.1),
            0.022,
            6,
        );
    }
    let way = super::arches::course(at + Vec3::Z * 0.02, Vec3::NEG_Z, 1.0);
    super::arches::lining(set, &way, 3);
    let mut stone = Parts::new();
    let mut steps = |y: f32, reach: f32| {
        let size = Vec3::new(DAIS_HALF * 2.0 + reach * 0.9, 0.3, DAIS_DEEP + reach + 0.6);
        stone.block(
            size,
            0.02,
            CLOCK + Vec3::new(0.0, y - 0.15, size.z * 0.5 - 0.6),
            Quat::IDENTITY,
        );
    };
    for k in 0..4 {
        steps(DAIS - 0.3 * k as f32, 0.38 * k as f32);
    }
    let (white, black, green, dressed) = (
        set.skins.dial,
        set.skins.black,
        set.skins.iron,
        set.skins.stone,
    );
    set.lit(face, white, "terminus-great-dial", 3);
    set.lit(marks, black, "terminus-great-strokes", 3);
    set.put(iron, green, "terminus-great-clock", 3);
    set.put(stone, dressed, "terminus-dais", 3);
}

/// A round of iron in the plane of the clock, smoother than a small one has to be.
fn ring(iron: &mut Parts, at: Vec3, radius: f32, thick: f32) {
    let mesh = relic::core::torus_mesh(radius, thick, 10, 72);
    iron.add(&mesh, Mat4::from_translation(at));
}

/// What of the clock is in the way, once it is there: four steps, and the wall round its iris.
pub fn solids() -> [Collider; super::state::DAIS_PARTS as usize] {
    let step = |k: f32| {
        let reach = 0.38 * k;
        let size = Vec3::new(
            DAIS_HALF * 2.0 + reach * 0.9,
            DAIS - 0.3 * k,
            DAIS_DEEP + reach + 0.6,
        );
        Collider::cuboid(
            CLOCK + Vec3::new(0.0, size.y * 0.5, size.z * 0.5 - 0.6),
            size,
        )
    };
    let wall = |x: (f32, f32), y: (f32, f32)| {
        Collider::cuboid(
            CLOCK + Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, -0.1),
            Vec3::new(x.1 - x.0, y.1 - y.0, 0.3),
        )
    };
    let (low, high) = (0.0, HEART + CLOCK_RADIUS);
    [
        step(0.0),
        step(1.0),
        step(2.0),
        step(3.0),
        wall((-3.1, -HOLE + 0.1), (low, high)),
        wall((HOLE - 0.1, 3.1), (low, high)),
        wall((-3.1, 3.1), (HEART + HOLE, high)),
    ]
}
