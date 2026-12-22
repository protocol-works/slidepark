//! What the tram stop has become: a ring of columns from the second visit on, and on the last one the
//! great clock.
//! What the columns carry is in `vault.rs`.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::plan::{CLOCK, CLOCK_RADIUS, DAIS, DAIS_DEEP, DAIS_HALF, MIDDLE};
use super::set::Set;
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
        set.solid(foot + Vec3::Y * 3.0, Vec3::new(0.42, 6.0, 0.42), 0.0);
    }
    let green = set.skins.iron;
    set.put(posts, green, "terminus-columns", 1);
    frieze(set);
}

/// What the columns carry: two rails with a row of small bows between them.
fn frieze(set: &mut Set<'_>) {
    let mut iron = Parts::new();
    let lies = |y: f32| {
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), MIDDLE + Vec3::Y * y)
    };
    for (y, thick) in [(SPRING, 0.10), (SPRING - 0.16, 0.035), (SPRING - 1.15, 0.055)] {
        iron.add(&relic::core::torus_mesh(OUT, thick, 8, 128), lies(y));
    }
    const BOWS: u32 = 60;
    let at = |a: f32, y: f32| MIDDLE + Vec3::new(a.cos() * OUT, SPRING - 1.15 + y, a.sin() * OUT);
    let step = PI * 2.0 / BOWS as f32;
    for k in 0..BOWS {
        let a = k as f32 * step;
        iron.rod(at(a, 0.0), at(a, 1.0), 0.022, 6);
        iron.bead(0.05, at(a, -0.09), Quat::IDENTITY);
        let bow: Vec<Vec3> = (0..=8)
            .map(|j| {
                let t = j as f32 / 8.0;
                at(a + step * (0.5 - 0.5 * (t * PI).cos()), 0.35 + 0.6 * (t * PI).sin())
            })
            .collect();
        iron.bent(&bow, 0.017, 5);
        let out = (at(a + step * 0.5, 0.0) - MIDDLE).with_y(0.0).normalize_or(Vec3::X);
        iron.ring(at(a + step * 0.5, 0.42), out, 0.24, 0.016);
        iron.ring(at(a + step * 0.5, 0.42), out, 0.10, 0.012);
    }
    let green = set.skins.iron;
    let node = set.put(iron, green, "terminus-frieze", 1);
    set.shadowless(node);
}

/// The clock that is a door.
fn great_clock(set: &mut Set<'_>) {
    let at = CLOCK + Vec3::Y * HEART;
    let (mut face, mut marks) = (Parts::new(), Parts::new());
    dial(&mut face, &mut marks, at + Vec3::Z * 0.06, Vec3::Z, CLOCK_RADIUS, HOLE);
    let mut iron = Parts::new();
    for (r, thick) in [(CLOCK_RADIUS + 0.06, 0.13), (CLOCK_RADIUS - 0.5, 0.02), (HOLE + 0.03, 0.055)] {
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
        iron.rod(outer, at + Vec3::new(a.cos() * r, a.sin() * r, 0.1), 0.022, 6);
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
        let size = Vec3::new(DAIS_HALF * 2.0 + reach * 0.9, DAIS - 0.3 * k, DAIS_DEEP + reach + 0.6);
        Collider::cuboid(CLOCK + Vec3::new(0.0, size.y * 0.5, size.z * 0.5 - 0.6), size)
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
