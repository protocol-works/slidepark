//! What people left behind and what the damp has done since: iron railings, the rusted
//! watering system with its tank, pendant lamps, terracotta pots, fallen glazing, and the
//! algae line and moss the flood has drawn on the masonry.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::geo::{Builder, Rng, arc};
use super::shell::{
    COPING_W, COPING_Y, PLATFORM_Y, POOL, Rect, WALL_T, beds, columns, stepping_stones,
};
use super::{BAY, COL_X, Gh, HALF_L, HALF_W, SPRING_Y, VAULT_R, WALL_H, WATER_Y};

/// An iron railing from `a` to `c`, a metre high, leaning by `lean` at the top.
fn railing(b: &mut Builder, rng: &mut Rng, a: Vec3, c: Vec3, lean: Vec3) {
    let length = (c - a).length();
    let posts = (length / 1.15).ceil().max(1.0) as i32;
    let up = Vec3::Y * 0.98 + lean;
    for i in 0..=posts {
        let p = a.lerp(c, i as f32 / posts as f32);
        b.beam(p, p + up * 1.06, 0.045, 0.045, Vec3::X);
        b.cube(p + up * 1.1, Vec3::splat(0.07));
    }
    for h in [0.12, 0.98] {
        b.beam(a + up * h, c + up * h, 0.03, 0.045, Vec3::Y);
    }
    let bars = (length / 0.13) as i32;
    for i in 1..bars {
        if rng.chance(0.05) {
            continue;
        }
        let p = a.lerp(c, i as f32 / bars as f32);
        b.beam(p + up * 0.12, p + up * 0.98, 0.018, 0.018, Vec3::X);
    }
}

/// A terracotta pot of rim radius `r` standing at `base` along `axis`.
fn pot(b: &mut Builder, base: Vec3, axis: Vec3, r: f32) {
    let h = r * 1.75;
    b.lathe_along(
        base,
        axis,
        &[
            (r * 0.62, 0.0),
            (r * 0.93, h * 0.8),
            (r * 1.02, h * 0.82),
            (r * 1.02, h),
            (r * 0.9, h),
            (r * 0.84, h * 0.84),
        ],
        12,
    );
    b.disc(base + axis.normalize() * (h * 0.84), axis, r * 0.85, 12);
    b.disc(base, -axis, r * 0.62, 12);
}

/// A handwheel valve on a pipe at `at`, its spindle along `axis`.
fn valve(b: &mut Builder, at: Vec3, axis: Vec3) {
    let axis = axis.normalize();
    b.rod(at, at + axis * 0.16, 0.014, 6);
    b.cube(at, Vec3::splat(0.085));
    let hub = at + axis * 0.16;
    b.ring(hub, axis, 0.075, 0.011, 12);
    let pick = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(pick).normalize();
    let v = axis.cross(u);
    for spoke in [u, v] {
        b.beam(hub - spoke * 0.075, hub + spoke * 0.075, 0.012, 0.012, axis);
    }
}

/// Vertical strips of the waterline texture along the wall from `a` to `c`, facing `normal`.
fn tide(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3, height: f32) {
    let length = (c - a).length();
    let (lo, hi) = (WATER_Y - 0.01, WATER_Y + height);
    let off = normal * 0.006;
    let u0 = a.x * 0.37 + a.z * 0.41;
    b.quad(
        [
            Vec3::new(a.x, lo, a.z) + off,
            Vec3::new(c.x, lo, c.z) + off,
            Vec3::new(c.x, hi, c.z) + off,
            Vec3::new(a.x, hi, a.z) + off,
        ],
        [
            Vec2::new(u0, 1.0),
            Vec2::new(u0 + length / 2.6, 1.0),
            Vec2::new(u0 + length / 2.6, 0.02),
            Vec2::new(u0, 0.02),
        ],
        normal,
    );
}

/// The waterline around the outside of `r`.
fn tide_around(b: &mut Builder, r: Rect, height: f32) {
    let (x0, z0, x1, z1) = (r.min.x, r.min.y, r.max.x, r.max.y);
    tide(
        b,
        Vec3::new(x0, 0.0, z0),
        Vec3::new(x1, 0.0, z0),
        Vec3::NEG_Z,
        height,
    );
    tide(
        b,
        Vec3::new(x1, 0.0, z1),
        Vec3::new(x0, 0.0, z1),
        Vec3::Z,
        height,
    );
    tide(
        b,
        Vec3::new(x0, 0.0, z1),
        Vec3::new(x0, 0.0, z0),
        Vec3::NEG_X,
        height,
    );
    tide(
        b,
        Vec3::new(x1, 0.0, z0),
        Vec3::new(x1, 0.0, z1),
        Vec3::X,
        height,
    );
}

/// A flat moss patch of `size` on a surface at `at`.
fn moss_patch(b: &mut Builder, yaw: f32, at: Vec3, size: Vec2) {
    let (s, c) = yaw.sin_cos();
    let corner = |x: f32, z: f32| {
        at + Vec3::new(
            (x * c - z * s) * size.x * 0.5,
            0.005,
            (x * s + z * c) * size.y * 0.5,
        )
    };
    b.card(
        [
            corner(-1.0, -1.0),
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
        ],
        Vec2::ZERO,
        Vec2::ONE,
    );
}

/// Builds the props.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let mut rng = Rng::new(905);
    let mut iron = Builder::new();
    let mut pipes = Builder::new();
    let mut pots = Builder::new();
    let mut lamp_glass = Builder::new();
    let mut tides = Builder::new();
    let mut moss = Builder::new();
    let mut shards = Builder::new();

    // Railings: round the exit platform, and along the nave side of some aisle beds.
    let (px, pz) = (3.0, -12.25);
    let y = Vec3::Y * PLATFORM_Y;
    for s in [-1.0_f32, 1.0] {
        railing(
            &mut iron,
            &mut rng,
            Vec3::new(s * (px - 0.06), 0.0, -HALF_L + 0.1) + y,
            Vec3::new(s * (px - 0.06), 0.0, pz + 0.06) + y,
            Vec3::new(s * 0.03, 0.0, 0.0),
        );
        railing(
            &mut iron,
            &mut rng,
            Vec3::new(s * (px - 0.06), 0.0, pz + 0.06) + y,
            Vec3::new(s * 1.42, 0.0, pz + 0.06) + y,
            Vec3::new(0.0, 0.0, 0.04),
        );
        gh.block(
            Vec3::new((s * px).min(s * (px - 0.14)), PLATFORM_Y, -HALF_L),
            Vec3::new((s * px).max(s * (px - 0.14)), PLATFORM_Y + 1.1, pz),
        );
        gh.block(
            Vec3::new((s * 1.38).min(s * px), PLATFORM_Y, pz),
            Vec3::new((s * 1.38).max(s * px), PLATFORM_Y + 1.1, pz + 0.14),
        );
    }
    for (i, bed) in beds().iter().enumerate() {
        let r = bed.rect;
        if r.center().x.abs() < COL_X || i % 3 == 1 {
            continue;
        }
        let x = if r.center().x < 0.0 {
            r.max.x - 0.12
        } else {
            r.min.x + 0.12
        };
        let lean = Vec3::new(rng.jitter(0.1), 0.0, rng.jitter(0.03));
        let (z0, z1) = (r.min.y + 0.15, r.max.y - 0.15);
        // One bed's railing has lost its far half.
        let z1 = if i % 4 == 2 {
            z0 + (z1 - z0) * 0.55
        } else {
            z1
        };
        railing(
            &mut iron,
            &mut rng,
            Vec3::new(x, bed.height, z0),
            Vec3::new(x, bed.height, z1),
            lean,
        );
    }

    // The watering system: a main along each column row, drops with valves, sprinkler heads.
    for side in [-1.0_f32, 1.0] {
        let x = side * (COL_X - 0.24);
        let main_y = 3.72;
        let path: Vec<Vec3> = (0..=40)
            .map(|i| {
                let z = -HALF_L + 0.5 + i as f32 * (2.0 * HALF_L - 1.0) / 40.0;
                // It sags between its hangers.
                let sag = ((z + HALF_L) / BAY * PI).sin().abs() * 0.035;
                Vec3::new(x + rng.jitter(0.006), main_y - sag, z)
            })
            .collect();
        pipes.pipe(&path, 0.034, 8, true);
        for (k, base) in columns().iter().filter(|c| c.x * side > 0.0).enumerate() {
            let at = Vec3::new(x, main_y, base.z);
            // Hanger back to the column.
            pipes.beam(
                at + Vec3::Y * 0.04,
                Vec3::new(base.x, main_y + 0.04, base.z),
                0.03,
                0.012,
                Vec3::Y,
            );
            pipes.pipe(&[at - Vec3::Z * 0.05, at + Vec3::Z * 0.05], 0.045, 8, true);
            if k % 2 == 1 {
                let drop_x = base.x - side * 0.14;
                let foot = Vec3::new(drop_x, 0.95, base.z + 0.1);
                pipes.pipe(
                    &[
                        Vec3::new(x, main_y, base.z + 0.1),
                        Vec3::new(drop_x, main_y - 0.02, base.z + 0.1),
                        Vec3::new(drop_x, main_y - 0.12, base.z + 0.1),
                        foot,
                        foot + Vec3::new(-side * 0.12, -0.03, 0.0),
                    ],
                    0.022,
                    7,
                    true,
                );
                valve(
                    &mut pipes,
                    foot + Vec3::Y * 0.35,
                    Vec3::new(-side, 0.0, 0.0),
                );
            }
        }
        let mut z = -HALF_L + 1.4;
        while z < HALF_L - 1.0 {
            let at = Vec3::new(x, main_y - 0.03, z);
            pipes.rod(at, at - Vec3::Y * 0.2, 0.012, 6);
            pipes.lathe(
                at - Vec3::Y * 0.27,
                &[(0.012, 0.0), (0.05, 0.03), (0.012, 0.07)],
                8,
            );
            z += 1.5;
        }
    }
    // A cross main over the nave, hung on rods from the vault, and one broken length of pipe
    // hanging down from it.
    let cross_z = -8.9;
    let cross: Vec<Vec3> = (0..=16)
        .map(|i| {
            let x = -COL_X + 0.24 + i as f32 * (2.0 * COL_X - 0.48) / 16.0;
            Vec3::new(
                x,
                3.72 - (x / COL_X * PI).cos().abs() * 0.05 + 0.05,
                cross_z,
            )
        })
        .collect();
    pipes.pipe(&cross[..12], 0.034, 8, true);
    let snapped = cross[11];
    pipes.pipe(
        &[
            snapped,
            snapped + Vec3::new(0.5, -0.5, 0.1),
            snapped + Vec3::new(0.7, -1.5, 0.25),
        ],
        0.034,
        8,
        true,
    );
    pipes.pipe(&cross[14..], 0.034, 8, true);
    for x in [-2.6_f32, 0.2] {
        let top = SPRING_Y + ((VAULT_R - 0.5).powi(2) - x * x).sqrt();
        pipes.rod(
            Vec3::new(x, 3.76, cross_z),
            Vec3::new(x, top, cross_z),
            0.012,
            6,
        );
    }

    // The header tank by the near gable, on a brick stand, with its feed pipe.
    let tank = Vec3::new(4.05, 0.0, 13.3);
    let stand_top = 0.62;
    pipes.lathe(
        tank + Vec3::Y * stand_top,
        &[
            (0.66, 0.0),
            (0.7, 0.04),
            (0.7, 1.52),
            (0.73, 1.54),
            (0.73, 1.6),
            (0.3, 1.72),
            (0.0, 1.74),
        ],
        20,
    );
    for h in [0.3, 0.9, 1.4] {
        pipes.lathe(
            tank + Vec3::Y * (stand_top + h),
            &[(0.7, -0.04), (0.715, -0.03), (0.715, 0.03), (0.7, 0.04)],
            20,
        );
    }
    pipes.pipe(
        &[
            tank + Vec3::new(0.0, stand_top + 1.2, -0.7),
            tank + Vec3::new(0.0, stand_top + 1.2, -1.0),
            tank + Vec3::new(0.3, 3.4, -1.1),
            Vec3::new(COL_X - 0.24, 3.72, tank.z - 1.2),
        ],
        0.03,
        8,
        true,
    );
    valve(
        &mut pipes,
        tank + Vec3::new(0.0, stand_top + 1.2, -0.86),
        Vec3::X,
    );
    gh.block(
        tank + Vec3::new(-0.75, 0.0, -0.75),
        tank + Vec3::new(0.75, 2.5, 0.75),
    );

    // Pendant lamps on long rods from the ridge.
    for z in [-10.5, -4.5, 1.5, 10.5] {
        let top = Vec3::new(0.0, SPRING_Y + VAULT_R - 0.5, z);
        let lamp = Vec3::new(0.0, 7.05, z);
        iron.rod(top, lamp + Vec3::Y * 0.3, 0.013, 6);
        iron.lathe(
            lamp,
            &[
                (0.3, 0.0),
                (0.27, 0.05),
                (0.09, 0.2),
                (0.05, 0.24),
                (0.035, 0.32),
            ],
            14,
        );
        lamp_glass.lathe(
            lamp - Vec3::Y * 0.16,
            &[
                (0.02, 0.0),
                (0.09, 0.03),
                (0.12, 0.1),
                (0.1, 0.17),
                (0.07, 0.2),
            ],
            10,
        );
    }

    // Terracotta pots: on copings and sills, in a stack by the tank, and tipped into the water.
    for bed in beds() {
        let r = bed.rect;
        let aisle = r.center().x.abs() > COL_X;
        let count = if aisle { 4 } else { 5 };
        for _ in 0..count {
            let radius = rng.range(0.09, 0.17);
            let t = rng.f();
            let (x, z) = if aisle {
                let x = if r.center().x < 0.0 {
                    r.max.x - 0.14
                } else {
                    r.min.x + 0.14
                };
                (x, r.min.y + 0.2 + t * (r.size().y - 0.4))
            } else {
                (r.min.x + 0.2 + t * (r.size().x - 0.4), r.min.y + 0.14)
            };
            let base = Vec3::new(x, bed.height, z);
            if rng.chance(0.25) {
                // On its side.
                let roll = rng.range(0.0, TAU);
                pot(
                    &mut pots,
                    base + Vec3::Y * (radius * 0.98),
                    Vec3::new(roll.cos(), rng.jitter(0.08), roll.sin()),
                    radius,
                );
            } else {
                pot(
                    &mut pots,
                    base,
                    Vec3::new(rng.jitter(0.03), 1.0, rng.jitter(0.03)),
                    radius,
                );
            }
        }
    }
    for i in 0..7 {
        let base = tank
            + Vec3::new(
                -1.15 - (i % 3) as f32 * 0.36,
                0.0,
                0.5 + (i / 3) as f32 * 0.38,
            );
        let radius = rng.range(0.14, 0.19);
        pot(
            &mut pots,
            base + Vec3::Y * 0.02,
            Vec3::new(rng.jitter(0.05), 1.0, rng.jitter(0.05)),
            radius,
        );
        if i % 3 == 0 {
            pot(
                &mut pots,
                base + Vec3::Y * (radius * 1.2),
                Vec3::new(rng.jitter(0.1), 1.0, rng.jitter(0.1)),
                radius * 0.94,
            );
        }
    }
    for (x, z) in [
        (4.6, -5.2),
        (-4.8, 0.9),
        (4.4, 4.4),
        (-4.7, -6.3),
        (3.3, -11.6),
        (-1.7, -4.4),
    ] {
        let roll = rng.range(0.0, TAU);
        let radius = rng.range(0.13, 0.2);
        pot(
            &mut pots,
            Vec3::new(x, radius * 0.72, z),
            Vec3::new(roll.cos(), rng.range(0.05, 0.3), roll.sin()),
            radius,
        );
    }
    for _ in 0..12 {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let z = rng.range(-HALF_L + 0.6, HALF_L - 0.6);
        let radius = rng.range(0.08, 0.13);
        pot(
            &mut pots,
            Vec3::new(side * (HALF_W + 0.16), WALL_H + 0.08, z),
            Vec3::new(rng.jitter(0.03), 1.0, rng.jitter(0.03)),
            radius,
        );
    }

    // Glazing bars and panes that came down with the roof: on the island bed, across the pool
    // edge and in the water below the hole.
    let fallen = [
        (Vec3::new(-3.6, 0.62, 7.4), Vec3::new(-1.4, 0.95, 8.9)),
        (Vec3::new(-4.3, 0.2, 8.2), Vec3::new(-2.2, 1.5, 6.4)),
        (Vec3::new(-2.9, 0.16, 9.4), Vec3::new(-0.6, 0.2, 9.9)),
        (Vec3::new(-1.6, 0.18, 9.0), Vec3::new(-1.1, 0.17, 10.9)),
        (Vec3::new(1.4, 0.31, 2.4), Vec3::new(3.3, 0.16, 3.6)),
    ];
    for (a, c) in fallen {
        iron.beam(a, c, 0.036, 0.05, Vec3::Y);
    }
    let cell = |b: &mut Builder, corners: [Vec3; 4], cell: usize| {
        let (cx, cy) = ((cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.25);
        b.card(
            corners,
            Vec2::new(cx + 0.01, cy + 0.24),
            Vec2::new(cx + 0.24, cy + 0.01),
        );
    };
    for (at, yaw, tilt, kind) in [
        (Vec3::new(-2.6, 0.17, 9.3), 0.4_f32, 0.02_f32, 5),
        (Vec3::new(-1.3, 0.17, 9.9), 1.3, 0.03, 4),
        (Vec3::new(-3.7, 0.6, 7.6), 2.2, 0.5, 3),
        (Vec3::new(2.2, 0.32, 2.85), 0.9, 0.04, 4),
        (Vec3::new(-4.2, 0.17, 2.6), 2.6, 0.02, 5),
        (Vec3::new(1.9, 0.17, -5.9), 0.2, 0.02, 3),
    ] {
        let q = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tilt);
        let p = |x: f32, z: f32| at + q * Vec3::new(x * 0.3, 0.0, z * 0.33);
        cell(
            &mut shards,
            [p(-1.0, -1.0), p(-1.0, 1.0), p(1.0, 1.0), p(1.0, -1.0)],
            kind,
        );
    }

    // The waterline: an algae band on everything that stands in the flood.
    let h = 0.34;
    tide(
        &mut tides,
        Vec3::new(-HALF_W, 0.0, -HALF_L),
        Vec3::new(-HALF_W, 0.0, HALF_L),
        Vec3::X,
        h,
    );
    tide(
        &mut tides,
        Vec3::new(HALF_W, 0.0, HALF_L),
        Vec3::new(HALF_W, 0.0, -HALF_L),
        Vec3::NEG_X,
        h,
    );
    tide(
        &mut tides,
        Vec3::new(HALF_W, 0.0, -HALF_L),
        Vec3::new(-HALF_W, 0.0, -HALF_L),
        Vec3::Z,
        h,
    );
    tide(
        &mut tides,
        Vec3::new(-HALF_W, 0.0, HALF_L),
        Vec3::new(HALF_W, 0.0, HALF_L),
        Vec3::NEG_Z,
        h,
    );
    for bed in beds() {
        tide_around(&mut tides, bed.rect, h);
    }
    for base in columns() {
        tide_around(
            &mut tides,
            Rect::new(base.x - 0.25, base.z - 0.25, base.x + 0.25, base.z + 0.25),
            0.26,
        );
    }
    tide_around(
        &mut tides,
        Rect::new(
            POOL.min.x - COPING_W,
            POOL.min.y - COPING_W,
            POOL.max.x + COPING_W,
            POOL.max.y + COPING_W,
        ),
        COPING_Y - WATER_Y - 0.02,
    );
    tide_around(&mut tides, Rect::new(-px, -HALF_L - 0.5, px, pz), h);
    tide_around(&mut tides, Rect::new(-1.3, -11.88, 1.3, -11.5), 0.2);
    tide_around(
        &mut tides,
        Rect::new(tank.x - 0.62, tank.z - 0.62, tank.x + 0.62, tank.z + 0.62),
        h,
    );

    // Moss on the stone: sills, copings, plinths, stepping stones, steps.
    for _ in 0..70 {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let size = Vec2::new(rng.range(0.3, 0.9), rng.range(0.25, 0.5));
        let at = if rng.chance(0.75) {
            Vec3::new(
                side * (HALF_W + WALL_T * 0.35),
                WALL_H + 0.08,
                rng.range(-HALF_L, HALF_L),
            )
        } else {
            Vec3::new(
                rng.range(-HALF_W, HALF_W),
                WALL_H + 0.08,
                side * (HALF_L + WALL_T * 0.35),
            )
        };
        moss_patch(&mut moss, rng.range(0.0, TAU), at, size);
    }
    for bed in beds() {
        let r = bed.rect;
        for _ in 0..7 {
            let t = rng.f();
            let at = match rng.index(4) {
                0 => Vec3::new(r.min.x + 0.12, bed.height, r.min.y + t * r.size().y),
                1 => Vec3::new(r.max.x - 0.12, bed.height, r.min.y + t * r.size().y),
                2 => Vec3::new(r.min.x + t * r.size().x, bed.height, r.min.y + 0.12),
                _ => Vec3::new(r.min.x + t * r.size().x, bed.height, r.max.y - 0.12),
            };
            let size = Vec2::new(rng.range(0.3, 0.7), rng.range(0.22, 0.36));
            moss_patch(&mut moss, rng.range(0.0, TAU), at + Vec3::Y * 0.012, size);
        }
    }
    for base in columns() {
        if rng.chance(0.7) {
            let off = Vec3::new(rng.jitter(0.12), 0.6, rng.jitter(0.12));
            moss_patch(
                &mut moss,
                rng.range(0.0, TAU),
                base + off,
                Vec2::splat(rng.range(0.25, 0.4)),
            );
        }
    }
    for stone in stepping_stones() {
        let off = Vec3::new(rng.jitter(0.15), 0.235, rng.jitter(0.12));
        moss_patch(
            &mut moss,
            rng.range(0.0, TAU),
            stone + off,
            Vec2::splat(rng.range(0.3, 0.55)),
        );
    }
    for _ in 0..16 {
        let t = rng.range(0.0, TAU);
        let (c, s) = (
            POOL.center(),
            POOL.size() * 0.5 + Vec2::splat(COPING_W * 0.5),
        );
        // A point on the coping's centre line.
        let (dx, dz) = (t.cos(), t.sin());
        let k = (s.x / dx.abs().max(1e-3)).min(s.y / dz.abs().max(1e-3));
        let at = Vec3::new(c.x + dx * k, COPING_Y, c.y + dz * k);
        moss_patch(
            &mut moss,
            rng.range(0.0, TAU),
            at,
            Vec2::new(rng.range(0.3, 0.8), rng.range(0.25, 0.4)),
        );
    }
    for _ in 0..14 {
        let at = Vec3::new(
            rng.range(-2.9, 2.9),
            PLATFORM_Y,
            rng.range(-HALF_L + 0.2, pz - 0.2),
        );
        if at.x.abs() < 1.2 && rng.chance(0.8) {
            continue;
        }
        moss_patch(
            &mut moss,
            rng.range(0.0, TAU),
            at,
            Vec2::splat(rng.range(0.4, 1.0)),
        );
    }
    for (top, z) in [(0.36, -11.69), (0.68, -12.06)] {
        for _ in 0..3 {
            let at = Vec3::new(rng.range(-1.2, 1.2), top, z + rng.jitter(0.08));
            moss_patch(
                &mut moss,
                rng.range(0.0, TAU),
                at,
                Vec2::new(rng.range(0.3, 0.6), 0.28),
            );
        }
    }

    // A round arch of the same ironwork over the steps, for the eye to pass under.
    let gate = arc(
        Vec3::new(0.0, PLATFORM_Y + 1.06, pz + 0.06),
        Vec3::X,
        Vec3::Y,
        1.4,
        0.0,
        PI,
        14,
    );
    for pair in gate.windows(2) {
        iron.beam(pair[0], pair[1], 0.03, 0.045, Vec3::Z);
    }

    let iron_mat = gh
        .material("iron", 0.9)?
        .with_color_hex(0x9aa090)
        .with_normal_scale(0.8);
    let rust = gh.material("rust", 0.7)?.with_metallic(0.3);
    let terracotta = gh.material("terracotta", 0.5)?;
    let milk = StandardMaterial::from_hex(0xcfd0c0).with_roughness(0.25);
    gh.add_probe_lit("railings", iron.finish(), iron_mat, true);
    gh.add_probe_lit("pipes", pipes.finish(), rust, true);
    gh.add_probe_lit("pots", pots.finish(), terracotta, true);
    gh.add_probe_lit("lamp-glass", lamp_glass.finish(), milk, true);
    gh.block(
        tank + Vec3::new(-0.62, 0.0, -0.62),
        tank + Vec3::new(0.62, stand_top, 0.62),
    );

    // The tank's brick stand is masonry: it takes a lightmap.
    let brick = gh.material("brick", 2.0)?;
    let mut stand = Builder::new();
    stand.cube(
        tank + Vec3::Y * (stand_top * 0.5),
        Vec3::new(1.24, stand_top, 1.24),
    );
    gh.add_baked("tank-stand", stand.finish(), brick);

    let tide_map = gh.ctx.texture(&mut gh.scene, "tide.png", TexKind::Color)?;
    let moss_map = gh.ctx.texture(&mut gh.scene, "moss.png", TexKind::Color)?;
    let glass_map = gh.ctx.texture(&mut gh.scene, "glass.png", TexKind::Color)?;
    let decal = |map| {
        StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(map)
            .with_roughness(0.95)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
    };
    let shard = decal(glass_map)
        .with_roughness(0.15)
        .with_double_sided(true);
    for (name, builder, material) in [
        ("tide-line", tides, decal(tide_map)),
        ("moss", moss, decal(moss_map).with_color_hex(0x70784f)),
        ("fallen-glass", shards, shard),
    ] {
        for mesh in builder.finish() {
            gh.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }
    Ok(())
}
