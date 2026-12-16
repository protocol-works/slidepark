//! What decades of work and neglect left on the floor: oil, rust wash, trolley tracks, worn
//! hazard paint along the pits, scrapes, rubble and bird lime, as flat cards from one sheet.

use std::f32::consts::PI;

use relic::prelude::*;

use super::floor::{PITS, PUDDLES};
use super::kit::{Emit, Part, Rng, Stage};
use super::{HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS, TRAM_Z, WRECK_Z};

/// A slot of the marks sheet (four across, two down) as `[u0, v0, u1, v1]`.
const fn slot(i: u32) -> [f32; 4] {
    let (c, r) = ((i % 4) as f32, (i / 4) as f32);
    [
        c * 0.25 + 0.002,
        r * 0.5 + 0.002,
        c * 0.25 + 0.248,
        r * 0.5 + 0.498,
    ]
}
const OIL: [f32; 4] = slot(0);
const DRIPS: [f32; 4] = slot(1);
const WHEELS: [f32; 4] = slot(2);
const RUST: [f32; 4] = slot(3);
const HAZARD: [f32; 4] = slot(4);
const SCRAPES: [f32; 4] = slot(5);
const RUBBLE: [f32; 4] = slot(6);
const LIME: [f32; 4] = slot(7);

/// Half the width of a pit plus the kerb the hazard stripe is painted on.
const PIT_EDGE: f32 = 0.52 + 0.19;

/// Lays the marks on the shed floor.
pub(super) fn marks(stage: &mut Stage, mats: &Mats) {
    let mut part = Part::new();
    let mut rng = Rng::new(4711);
    let mut height = 0.006;
    // A card flat on the floor: `len` along `yaw`, `wide` across, each a full extent.
    let mut lay = |x: f32, z: f32, yaw: f32, len: f32, wide: f32, uv: [f32; 4]| {
        let wet = PUDDLES
            .iter()
            .any(|p| (x - p.x).abs() < p.hx * 0.9 && (z - p.z).abs() < p.hz * 0.9);
        let open = PITS.iter().any(|p| {
            (x - TRACKS[p.track]).abs() < 0.52 + wide * 0.3 && z > p.z0 - 0.2 && z < p.z1 + 0.2
        });
        if wet || open || x.abs() > HALF_W - wide * 0.3 {
            return;
        }
        // Each card a hair above the last, so overlapping ones never fight.
        height += 0.000_04;
        let (s, c) = yaw.sin_cos();
        part.card(
            Vec3::new(x, height, z),
            Vec3::new(c, 0.0, -s) * wide * 0.5,
            Vec3::new(s, 0.0, c) * len * 0.5,
            uv,
        );
    };

    // Hazard paint along both edges of each pit.
    for pit in &PITS {
        let x = TRACKS[pit.track];
        for side in [-1.0_f32, 1.0] {
            let mut z = pit.z0 - 0.3;
            while z < pit.z1 + 0.3 {
                let len = 1.3;
                // The stripe runs along the sheet's u, so the card is turned a quarter.
                lay(
                    x + side * (PIT_EDGE + 0.08),
                    z + len * 0.5,
                    PI * 0.5 * side,
                    0.44,
                    len,
                    HAZARD,
                );
                z += len;
            }
        }
    }
    // Oil where the cars stood for years: between the rails, heaviest under the motors.
    for (track, mid) in [(TRACKS[0], WRECK_Z), (TRACKS[1], TRAM_Z)] {
        for _ in 0..9 {
            let z = mid + rng.jitter(5.6);
            let size = rng.range(0.7, 1.7);
            let kind = if rng.chance(0.6) { OIL } else { DRIPS };
            lay(
                track + rng.jitter(HALF_GAUGE * 0.7),
                z,
                rng.f() * 2.0 * PI,
                size,
                size * rng.range(0.7, 1.1),
                kind,
            );
        }
    }
    for _ in 0..16 {
        let size = rng.range(0.5, 1.5);
        let kind = if rng.chance(0.5) { OIL } else { DRIPS };
        lay(
            rng.jitter(HALF_W - 1.2),
            rng.jitter(HALF_L - 1.5),
            rng.f() * 2.0 * PI,
            size,
            size,
            kind,
        );
    }
    // Rust bleeding out of the rails.
    for track in TRACKS {
        for side in [-1.0_f32, 1.0] {
            let mut z = -HALF_L + rng.f() * 2.0;
            while z < 14.0 {
                let len = rng.range(1.2, 2.8);
                lay(
                    track + side * (HALF_GAUGE + rng.jitter(0.08)),
                    z,
                    rng.jitter(0.06),
                    len,
                    rng.range(0.35, 0.7),
                    RUST,
                );
                z += len * rng.range(0.9, 2.2);
            }
        }
    }
    // The run of the parts trolley up and down the aisle, and off to the benches.
    let mut at = Vec2::new(-0.9, 13.0);
    let mut yaw = PI;
    for _ in 0..13 {
        let len = 2.6;
        yaw += rng.jitter(0.12);
        yaw = yaw.clamp(PI - 0.3, PI + 0.3);
        let next = at + Vec2::new(yaw.sin(), yaw.cos()) * len;
        let mid = (at + next) * 0.5;
        lay(mid.x, mid.y, yaw, len * 1.04, 0.62, WHEELS);
        at = next;
    }
    for (x, z, yaw) in [
        (-3.4_f32, -9.6_f32, 1.1_f32),
        (-5.0, -11.0, 0.9),
        (2.0, 9.4, -1.0),
        (4.2, 8.2, -1.25),
    ] {
        lay(x, z, yaw, 2.6, 0.62, WHEELS);
    }
    // Scrapes where heavy things were dragged; rubble along the walls and under the broken
    // skylights; bird lime under the trusses.
    for _ in 0..12 {
        lay(
            rng.jitter(HALF_W - 1.5),
            rng.jitter(HALF_L - 2.0),
            rng.f() * PI,
            rng.range(1.0, 2.2),
            rng.range(0.6, 1.2),
            SCRAPES,
        );
    }
    for k in 0..34 {
        let size = rng.range(0.7, 1.8);
        let x = if k % 3 == 0 {
            rng.jitter(HALF_W - 1.0)
        } else {
            let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
            side * (HALF_W - rng.range(0.4, 1.3))
        };
        lay(
            x,
            rng.jitter(HALF_L - 0.8),
            rng.f() * 2.0 * PI,
            size,
            size,
            RUBBLE,
        );
    }
    for _ in 0..18 {
        let size = rng.range(0.5, 1.2);
        // The trusses stand every four metres; the pigeons sit on their bottom chords.
        let bay = ((rng.f() * 10.0).floor() - 4.5) * 4.0;
        lay(
            rng.jitter(HALF_W - 1.0),
            bay + rng.jitter(0.25),
            rng.f() * 2.0 * PI,
            size,
            size,
            LIME,
        );
    }
    stage.emit(part, mats.marks, Emit::GHOST.no_mirror());
}
