//! Decay and growth: ivy at the windows, weeds in the cracks, leaf litter and run-off stains
//! on the brickwork. The yard outside is in `yard.rs`, the marks on the floor in `ground.rs`.

use std::f32::consts::PI;

use relic::prelude::*;

use super::cracks::{CRACKS, TILE};
use super::floor::{PIT_DEPTH, PITS, PUDDLES};
use super::kit::{Emit, Part, Rng, Stage};
use super::shell::{OCULUS, Openings, WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::{DOOR_HALF, EAVES, HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS};

/// The plants on the weed sheet: `[u0, v0, u1, v1]` and width over height. The sheet has two
/// rows of the same five plants, green above and dried out below; [`weed`] picks the row.
const WEEDS: [([f32; 4], f32); 5] = [
    ([0.02, 0.17, 0.235, 1.0], 0.46),
    ([0.215, 0.5, 0.43, 1.0], 0.76),
    ([0.415, 0.55, 0.625, 1.0], 0.83),
    ([0.61, 0.42, 0.78, 1.0], 0.52),
    ([0.775, 0.17, 0.985, 1.0], 0.45),
];
/// The sapling on the weed sheet.
pub(super) const SAPLING: usize = 4;

/// The four kinds of wall stain on the stain sheet.
const SOOT: [f32; 4] = [0.01, 0.01, 0.49, 0.49];
const SALT: [f32; 4] = [0.51, 0.01, 0.99, 0.49];
const ALGAE: [f32; 4] = [0.01, 0.51, 0.49, 0.99];
const DAMP: [f32; 4] = [0.51, 0.51, 0.99, 0.99];

/// One plant as two crossed cards rooted at `at`, green or dried out, never quite the same
/// width twice.
pub(super) fn weed(part: &mut Part, at: Vec3, height: f32, kind: usize, rng: &mut Rng) {
    let (uv, aspect) = WEEDS[kind % WEEDS.len()];
    let row = if rng.chance(0.38) { 0.5 } else { 0.0 };
    let uv = [uv[0], uv[1] * 0.5 + row, uv[2], uv[3] * 0.5 + row - 0.002];
    let yaw = rng.f() * PI;
    let lean = Vec3::new(rng.jitter(0.16), 1.0, rng.jitter(0.16)).normalize() * (height * 0.5);
    let width = height * aspect * 0.5 * rng.range(0.8, 1.3);
    for turn in [0.0, PI * 0.5] {
        let (s, c) = (yaw + turn).sin_cos();
        let right = Vec3::new(c, 0.0, s) * width * if rng.chance(0.5) { -1.0 } else { 1.0 };
        part.card(at + lean - Vec3::Y * 0.02, right, lean, uv);
    }
}

/// A clump: one plant at `at` with smaller ones of its kind crowding round it.
pub(super) fn clump(part: &mut Part, at: Vec3, height: f32, kind: usize, rng: &mut Rng) {
    weed(part, at, height, kind, rng);
    if kind == SAPLING {
        return;
    }
    for _ in 0..(rng.f() * 3.4) as u32 {
        let off = Vec3::new(rng.jitter(0.22), 0.0, rng.jitter(0.22)) * (0.6 + height);
        let other = if rng.chance(0.7) {
            kind
        } else {
            (rng.f() * 4.0) as usize
        };
        weed(part, at + off, height * rng.range(0.4, 0.85), other, rng);
    }
}

/// Builds the ivy, weeds, litter and stains inside the shed.
pub(super) fn growth(stage: &mut Stage, mats: &Mats, openings: &Openings) {
    let mut ivy = Part::new();
    let mut weeds = Part::new();
    let mut litter = Part::new();
    let mut stain = Part::new();
    let mut rng = Rng::new(1234);
    let full = [0.0, 0.0, 1.0, 1.0];

    // Ivy pouring in through the windows, heaviest where panes are gone.
    for (i, (z, side)) in openings.windows.iter().enumerate() {
        let x = side * (HALF_W - 0.07);
        let along = Vec3::Z * *side;
        if rng.chance(0.7) || i == 2 {
            let size = rng.range(1.5, 2.4);
            let top = WINDOW_SPRING + WINDOW_HALF * rng.range(0.55, 1.0);
            let dz = rng.jitter(0.9);
            ivy.card(
                Vec3::new(x - side * 0.05, top - size, z + dz),
                along * size * if rng.chance(0.5) { 1.0 } else { -1.0 },
                Vec3::new(-side * 0.1, 1.0, 0.0) * size,
                full,
            );
            if rng.chance(0.5) {
                // A second curtain over the sill and down the wall; keep clear of the east workbench/drums.
                let over_bench = *side > 0.0 && *z > 3.0 && *z < 10.0;
                let s2 = if over_bench {
                    rng.range(0.45, 0.65)
                } else {
                    rng.range(1.0, 1.6)
                };
                ivy.card(
                    Vec3::new(
                        x - side * 0.09,
                        WINDOW_SILL + 0.25 - s2,
                        z + rng.jitter(0.8),
                    ),
                    along * s2,
                    Vec3::new(-side * 0.06, 1.0, 0.0) * s2,
                    full,
                );
            }
        }
        // Run-off under every sill, and damp rising from the floor between the piers.
        let h = rng.range(1.1, 1.9);
        stain.card(
            Vec3::new(x + side * 0.04, WINDOW_SILL - 0.1 - h * 0.5, *z),
            along * (WINDOW_HALF + 0.1),
            Vec3::Y * h * 0.5,
            if rng.chance(0.45) { ALGAE } else { SOOT },
        );
        let h = rng.range(1.1, 2.0);
        stain.card(
            Vec3::new(x + side * 0.03, h * 0.5, z + rng.jitter(1.0)),
            along * rng.range(1.6, 2.6),
            Vec3::Y * h * 0.5,
            DAMP,
        );
        // Streaks from the eaves down the pier line.
        let h = rng.range(2.0, 3.4);
        stain.card(
            Vec3::new(
                x + side * 0.04,
                EAVES - h * 0.5 - 0.3,
                z + 2.5 - side * 0.0 - 1.1,
            ),
            along * 0.7,
            Vec3::Y * h * 0.5,
            SOOT,
        );
        // Salt blooming out of the brickwork here and there.
        if rng.chance(0.7) {
            let (w, h) = (rng.range(0.8, 1.8), rng.range(0.7, 1.5));
            stain.card(
                Vec3::new(
                    x + side * 0.035,
                    rng.range(1.9, 7.0),
                    z + 1.6 + rng.jitter(0.7),
                ),
                along * w,
                Vec3::Y * h,
                SALT,
            );
        }
    }
    // Ivy round the oculus and over the door heads, and hanging from two skylights.
    let end = -HALF_L + 0.06;
    ivy.card(
        Vec3::new(1.1, OCULUS.0 - 1.3, end),
        Vec3::X * 1.5,
        Vec3::new(0.0, 1.0, 0.06) * 1.5,
        full,
    );
    ivy.card(
        Vec3::new(TRACKS[0] - 1.0, 5.6, end + 0.05),
        Vec3::X * 1.7,
        Vec3::new(0.0, 1.0, 0.08) * 1.7,
        full,
    );
    ivy.card(
        Vec3::new(-6.0, 6.2, end + 0.03),
        Vec3::X * -1.4,
        Vec3::Y * 1.4,
        full,
    );
    ivy.card(
        Vec3::new(TRACKS[1] + 2.4, 4.9, end + 0.04),
        Vec3::X * 1.3,
        Vec3::Y * 1.3,
        full,
    );
    for (side, z) in [(1.0_f32, -2.5_f32), (-1.0, 2.5)] {
        let top = super::roof::slope(side, 0.6, z, -0.05);
        ivy.card(
            top - Vec3::Y * 1.1,
            Vec3::Z * 1.1,
            Vec3::new(side * 0.15, 1.0, 0.0) * 1.1,
            full,
        );
        ivy.card(
            top - Vec3::Y * 0.8 + Vec3::Z * 0.4,
            Vec3::new(0.7, 0.0, 0.5),
            Vec3::Y * 0.8,
            full,
        );
    }
    // Stains on the end walls.
    for end in [-1.0_f32, 1.0] {
        for k in 0..6 {
            let x = -6.0 + k as f32 * 2.4 + rng.jitter(0.5);
            let h = rng.range(2.0, 4.0);
            let y = EAVES + (3.2 * (1.0 - x.abs() / HALF_W)) - h * 0.5 - 0.3;
            stain.card(
                Vec3::new(x, y, end * (HALF_L - 0.03)),
                Vec3::X * -end * rng.range(0.6, 1.2),
                Vec3::Y * h * 0.5,
                SOOT,
            );
            let (w, h) = (rng.range(0.9, 1.8), rng.range(0.8, 1.6));
            stain.card(
                Vec3::new(
                    x + rng.jitter(0.8),
                    rng.range(0.4, 6.5),
                    end * (HALF_L - 0.035),
                ),
                Vec3::X * -end * w,
                Vec3::Y * h,
                if k % 2 == 0 { SALT } else { ALGAE },
            );
            if x.abs() > 5.3 || x.abs() < 1.2 {
                stain.card(
                    Vec3::new(x, 0.8, end * (HALF_L - 0.04)),
                    Vec3::X * -end * 1.2,
                    Vec3::Y * 0.8,
                    DAMP,
                );
            }
        }
    }

    // Weeds: thick by the doors, thinning into the shed; along the rails, round the pits and
    // at the foot of the walls.
    let mut spots: Vec<(Vec3, f32)> = Vec::new();
    for track in TRACKS {
        let mut z = -HALF_L - 0.4;
        while z < 15.0 {
            let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
            let x = track + side * (HALF_GAUGE + rng.range(-0.12, 0.2));
            let reach = ((z + HALF_L) / 30.0).clamp(0.0, 1.0);
            spots.push((
                Vec3::new(x, 0.0, z),
                rng.range(0.25, 0.75) * (1.2 - reach * 0.5),
            ));
            z += rng.range(0.25, 0.9) + reach * 2.4;
        }
    }
    for pit in &PITS {
        let x = TRACKS[pit.track];
        for _ in 0..9 {
            let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
            spots.push((
                Vec3::new(
                    x + side * rng.range(0.56, 0.68),
                    0.0,
                    rng.range(pit.z0, pit.z1),
                ),
                rng.range(0.25, 0.6),
            ));
        }
        // And one sapling that found the light from the bottom of the pit.
        spots.push((Vec3::new(x + 0.15, -PIT_DEPTH, pit.z0 + 1.2), 2.1));
    }
    for _ in 0..70 {
        let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
        let z = -HALF_L + rng.f().powf(1.8) * 38.0;
        spots.push((
            Vec3::new(side * (HALF_W - rng.range(0.12, 0.45)), 0.0, z),
            rng.range(0.3, 0.9),
        ));
    }
    for _ in 0..60 {
        // Scattered in the cracks of the open floor, mostly near the doors.
        let z = -HALF_L + rng.f().powf(2.2) * 30.0;
        let x = rng.jitter(HALF_W - 0.6);
        spots.push((Vec3::new(x, 0.0, z), rng.range(0.2, 0.55)));
    }
    let mut rooted: Vec<(Vec3, f32)> = Vec::new();
    // Cracks: growth rooted in the cracks of the slab themselves, wherever the floor tile
    // repeats them, thickest in the wide ones and towards the doors.
    for i in -2..2 {
        for j in -4..4 {
            let origin = Vec3::new(i as f32 * TILE, 0.0, j as f32 * TILE);
            for crack in CRACKS {
                if rng.chance(0.4) {
                    continue;
                }
                for pair in crack.windows(2) {
                    let a = origin + Vec3::new(pair[0][0], 0.0, pair[0][1]);
                    let b = origin + Vec3::new(pair[1][0], 0.0, pair[1][1]);
                    let wide = (pair[0][2] / 14.0).clamp(0.25, 1.0);
                    let steps = ((b - a).length() / 0.13) as u32;
                    for k in 0..steps {
                        let at = a.lerp(b, (k as f32 + rng.f()) / steps as f32);
                        if at.x.abs() > HALF_W - 0.25 || at.z.abs() > HALF_L - 0.25 {
                            continue;
                        }
                        let reach = ((at.z + HALF_L) / 40.0).clamp(0.0, 1.0);
                        if rng.chance(0.42 * wide * (1.2 - reach * 0.6)) {
                            let height = rng.range(0.07, 0.3) * (0.6 + wide) * (1.1 - reach * 0.4);
                            rooted.push((at, height));
                        }
                    }
                }
            }
        }
    }
    // A thicket pushing in over each doorsill.
    for track in TRACKS {
        for _ in 0..26 {
            let x = track + rng.jitter(DOOR_HALF + 0.5);
            let z = -HALF_L - 0.3 + rng.f().powf(1.6) * 3.2;
            let on_rail = ((x - track).abs() - HALF_GAUGE).abs() < 0.1;
            if !on_rail {
                spots.push((Vec3::new(x, 0.0, z), rng.range(0.3, 1.0)));
            }
        }
    }
    // Keep the puddles, pit openings, office interior, and arrival trough clear.
    let blocked = |at: Vec3, height: f32| {
        let in_pit = PITS.iter().any(|p| {
            (at.x - TRACKS[p.track]).abs() < 0.52 && at.z > p.z0 && at.z < p.z1 && at.y > -0.5
        });
        let in_puddle = PUDDLES
            .iter()
            .any(|p| (at.x - p.x).abs() < p.hx * 0.8 && (at.z - p.z).abs() < p.hz * 0.8);
        let in_office = at.x > 3.8 && at.z > 13.75;
        let in_trough = at.x > -1.7 && at.x < 0.5 && at.z > 11.8 && at.z < 16.6;
        let tall_under_car = height > 0.65
            && (((at.x - TRACKS[0]).abs() < 1.15 && at.z > -6.6 && at.z < 4.2)
                || ((at.x - TRACKS[1]).abs() < 1.15 && at.z > -17.6 && at.z < -6.8));
        in_pit || in_puddle || in_office || in_trough || tall_under_car
    };
    for (at, height) in spots {
        if blocked(at, height) {
            continue;
        }
        let kind = if height > 1.2 {
            SAPLING
        } else {
            (rng.f() * 4.0) as usize
        };
        clump(&mut weeds, at, height, kind, &mut rng);
    }
    for (at, height) in rooted {
        let on_rail = TRACKS
            .iter()
            .any(|t| ((at.x - t).abs() - HALF_GAUGE).abs() < 0.12);
        if !blocked(at, height) && !on_rail {
            let kind = (rng.f() * 4.0) as usize;
            weed(&mut weeds, at, height, kind, &mut rng);
        }
    }

    // Leaf litter blown in through the doors and banked against things.
    let clear_for_litter = |x: f32, z: f32, size: f32| {
        let wet = PUDDLES
            .iter()
            .any(|p| (x - p.x).abs() < p.hx + 0.9 && (z - p.z).abs() < p.hz + 0.9);
        let in_pit = PITS.iter().any(|p| {
            (x - TRACKS[p.track]).abs() < 0.56 + size
                && z > p.z0 - size
                && z < p.z1 + size
        });
        let in_office = x > 3.8 - size && z > 13.75 - size;
        let in_trough = x > -1.7 - size && x < 0.5 + size && z > 11.8 - size && z < 16.6 + size;
        !(wet || in_pit || in_office || in_trough)
    };
    let drift = |litter: &mut Part, x: f32, z: f32, size: f32, rng: &mut Rng| {
        if !clear_for_litter(x, z, size) {
            return;
        }
        let (s, c) = (rng.f() * 2.0 * PI).sin_cos();
        let right = Vec3::new(c, 0.0, s) * size;
        let up = Vec3::new(s, 0.0, -c) * size;
        litter.card(Vec3::new(x, 0.014 + rng.f() * 0.006, z), right, up, full);
    };
    for _ in 0..46 {
        let z = -HALF_L + rng.f().powf(1.7) * 36.0;
        let x = rng.jitter(HALF_W - 0.9);
        drift(&mut litter, x, z, rng.range(0.5, 1.2), &mut rng);
    }
    for k in 0..22 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        drift(
            &mut litter,
            side * (HALF_W - 0.85),
            rng.jitter(HALF_L - 1.0),
            rng.range(0.6, 1.0),
            &mut rng,
        );
    }

    for (part, material, how) in [
        (ivy, mats.ivy, Emit::PROP),
        (weeds, mats.weeds, Emit::GHOST.no_mirror()),
        (litter, mats.leaves, Emit::GHOST.no_mirror()),
    ] {
        let nodes = stage.emit(part, material, how);
        stage.overgrowth.extend(nodes);
    }
    stage.emit(stain, mats.stain, Emit::GHOST.no_mirror());
}
