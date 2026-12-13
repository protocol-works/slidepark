//! Decay and growth: ivy at the windows, weeds in the cracks, leaf litter, run-off stains on
//! the brickwork, and the yard outside the doors with the valley beyond.

use std::f32::consts::PI;

use relic::prelude::*;

use super::floor::{PIT_DEPTH, PITS, PUDDLES};
use super::kit::{Emit, Part, Rng, Stage};
use super::shell::{OCULUS, Openings, WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::{DOOR_HALF, EAVES, HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS, WALL_T};

/// The plants on the weed sheet: `[u0, v0, u1, v1]` and width over height.
const WEEDS: [([f32; 4], f32); 5] = [
    ([0.02, 0.17, 0.235, 1.0], 0.46),
    ([0.215, 0.5, 0.43, 1.0], 0.76),
    ([0.415, 0.55, 0.625, 1.0], 0.83),
    ([0.61, 0.42, 0.78, 1.0], 0.52),
    ([0.775, 0.17, 0.985, 1.0], 0.45),
];

/// The four kinds of wall stain on the stain sheet.
const SOOT: [f32; 4] = [0.01, 0.01, 0.49, 0.49];
const SALT: [f32; 4] = [0.51, 0.01, 0.99, 0.49];
const ALGAE: [f32; 4] = [0.01, 0.51, 0.49, 0.99];
const DAMP: [f32; 4] = [0.51, 0.51, 0.99, 0.99];

/// One plant as two crossed cards rooted at `at`.
fn weed(part: &mut Part, at: Vec3, height: f32, kind: usize, rng: &mut Rng) {
    let (uv, aspect) = WEEDS[kind % WEEDS.len()];
    let yaw = rng.f() * PI;
    let lean = Vec3::new(rng.jitter(0.12), 1.0, rng.jitter(0.12)).normalize() * (height * 0.5);
    for turn in [0.0, PI * 0.5] {
        let (s, c) = (yaw + turn).sin_cos();
        let right = Vec3::new(c, 0.0, s) * (height * aspect * 0.5);
        part.card(at + lean - Vec3::Y * 0.02, right, lean, uv);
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
                // A second curtain over the sill and down the wall.
                let s2 = rng.range(1.0, 1.6);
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
    for (at, height) in spots {
        // Keep the puddles and the pit openings clear.
        let in_pit = PITS.iter().any(|p| {
            (at.x - TRACKS[p.track]).abs() < 0.52 && at.z > p.z0 && at.z < p.z1 && at.y > -0.5
        });
        let in_puddle = PUDDLES
            .iter()
            .any(|p| (at.x - p.x).abs() < p.hx * 0.8 && (at.z - p.z).abs() < p.hz * 0.8);
        if in_pit || in_puddle {
            continue;
        }
        let kind = if height > 1.2 {
            4
        } else {
            (rng.f() * 4.0) as usize
        };
        weed(&mut weeds, at, height, kind, &mut rng);
    }

    // Leaf litter blown in through the doors and banked against things.
    let drift = |litter: &mut Part, x: f32, z: f32, size: f32, rng: &mut Rng| {
        let (s, c) = (rng.f() * 2.0 * PI).sin_cos();
        let right = Vec3::new(c, 0.0, s) * size;
        let up = Vec3::new(s, 0.0, -c) * size;
        litter.card(Vec3::new(x, 0.014 + rng.f() * 0.006, z), right, up, full);
    };
    for _ in 0..46 {
        let z = -HALF_L + rng.f().powf(1.7) * 36.0;
        let x = rng.jitter(HALF_W - 0.9);
        let wet = PUDDLES
            .iter()
            .any(|p| (x - p.x).abs() < p.hx + 0.9 && (z - p.z).abs() < p.hz + 0.9);
        if wet {
            continue;
        }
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

    stage.emit(ivy, mats.ivy, Emit::PROP);
    stage.emit(weeds, mats.weeds, Emit::GHOST);
    stage.emit(litter, mats.leaves, Emit::GHOST);
    stage.emit(stain, mats.stain, Emit::GHOST);
}

/// Builds the yard outside the doors: setts, the tracks running on, tram poles, a thicket,
/// and the valley as a painted backdrop. Also closes the doorways to the player.
pub(super) fn yard(stage: &mut Stage, mats: &Mats) {
    let mut ground = Part::new();
    let mut weeds = Part::new();
    let mut rust = Part::new();
    let mut wire = Part::new();
    let mut backdrop = Part::new();
    let mut rng = Rng::new(808);
    let z0 = -HALF_L - WALL_T;
    ground.quad(
        [
            Vec3::new(-60.0, -0.004, z0 + 0.02),
            Vec3::new(60.0, -0.004, z0 + 0.02),
            Vec3::new(60.0, -0.004, -95.0),
            Vec3::new(-60.0, -0.004, -95.0),
        ],
        [
            Vec2::new(-60.0, z0),
            Vec2::new(60.0, z0),
            Vec2::new(60.0, -95.0),
            Vec2::new(-60.0, -95.0),
        ],
    );
    // Tall grass and saplings closing in on the tracks; a wall of it straight outside so the
    // doorway reads as overgrown rather than barred.
    for _ in 0..760 {
        let z = z0 - 0.3 - rng.f().powf(1.6) * 50.0;
        let x = rng.jitter(26.0);
        let on_track = TRACKS.iter().any(|t| (x - t).abs() < 0.95);
        let near = z > z0 - 9.0;
        if on_track && !near && rng.chance(0.75) {
            continue;
        }
        let tall = rng.chance(0.14);
        let height = if tall {
            rng.range(2.4, 5.5)
        } else {
            rng.range(0.5, 1.5)
        };
        let kind = if tall { 4 } else { (rng.f() * 4.0) as usize };
        if on_track && height > 1.2 {
            continue;
        }
        weed(&mut weeds, Vec3::new(x, 0.0, z), height, kind, &mut rng);
    }
    // Tram poles with bracket arms.
    for (x, z, lean) in [
        (-5.6_f32, -27.0_f32, 0.03_f32),
        (5.9, -36.0, -0.06),
        (-5.4, -45.0, 0.1),
    ] {
        let foot = Vec3::new(x, 0.0, z);
        let top = foot + Vec3::new(lean * 7.0, 7.2, 0.0);
        rust.tube(foot, top, 0.11, 0.07, 10, true);
        let arm = top - Vec3::Y * 0.9;
        let reach = Vec3::new(-x.signum() * 3.4, 0.25, 0.0);
        rust.rod(arm, arm + reach, 0.03, 6);
        rust.rod(top - Vec3::Y * 0.1, arm + reach * 0.8, 0.012, 5);
        wire.rod(arm + reach, arm + reach - Vec3::Y * 0.9, 0.012, 5);
    }
    // The valley: a curved backdrop far beyond, lit by its own picture.
    let centre = Vec3::new(0.0, 0.0, -HALF_L);
    let radius = 88.0;
    let (height, horizon) = (58.0, 0.46);
    let sweep = 1.25;
    // The sun in the picture sits right of centre; turn the arc so it lies under the real one.
    let turn = 0.05;
    const STEPS: u32 = 24;
    for i in 0..STEPS {
        let a = |k: u32| -sweep * 0.5 + sweep * k as f32 / STEPS as f32 + turn;
        let at = |k: u32, y: f32| centre + Vec3::new(a(k).sin() * radius, y, -a(k).cos() * radius);
        let top = 1.5 + height * horizon;
        let bottom = top - height;
        let u = |k: u32| k as f32 / STEPS as f32;
        backdrop.quad(
            [at(i, bottom), at(i + 1, bottom), at(i + 1, top), at(i, top)],
            [
                Vec2::new(u(i), 1.0),
                Vec2::new(u(i + 1), 1.0),
                Vec2::new(u(i + 1), 0.0),
                Vec2::new(u(i), 0.0),
            ],
        );
    }
    // Leaf mould and moss over the setts, thickest against the shed.
    let mut litter = Part::new();
    for _ in 0..150 {
        let z = z0 - 0.2 - rng.f().powf(1.5) * 34.0;
        let x = rng.jitter(13.0);
        let size = rng.range(0.8, 2.2);
        let (s, c) = (rng.f() * 2.0 * PI).sin_cos();
        litter.card(
            Vec3::new(x, 0.012 + rng.f() * 0.01, z),
            Vec3::new(c, 0.0, s) * size,
            Vec3::new(s, 0.0, -c) * size,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    stage.emit(litter, mats.leaves, Emit::GHOST);
    // Nobody walks out: the way on is the tram.
    for track in TRACKS {
        stage.solid(
            Vec3::new(track - DOOR_HALF - 0.2, 0.0, z0 - 0.3),
            Vec3::new(track + DOOR_HALF + 0.2, 7.0, z0 + 0.12),
        );
    }
    stage.emit(ground, mats.setts, Emit::GHOST);
    stage.emit(weeds, mats.weeds, Emit::GHOST);
    stage.emit(rust, mats.rust, Emit::GHOST);
    stage.emit(wire, mats.wire, Emit::GHOST);
    stage.emit(backdrop, mats.valley, Emit::GHOST);
}
