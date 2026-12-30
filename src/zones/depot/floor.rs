//! The floor of the shed: the slab with its rails, inspection pits and puddles.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Emit, Part, Stage};
use super::{HALF_GAUGE, HALF_L, HALF_W, Mats, TRACKS, WALL_T};

/// Depth of the inspection pits.
pub(super) const PIT_DEPTH: f32 = 1.35;
/// Half the width of an inspection pit.
pub(super) const PIT_HALF: f32 = 0.52;

/// An inspection pit between the rails of `track`, from `z0` to `z1` (`z0 < z1`), with steps
/// at the `z1` end.
#[derive(Clone, Copy)]
pub(super) struct Pit {
    pub(super) track: usize,
    pub(super) z0: f32,
    pub(super) z1: f32,
}

/// The two pits.
pub(super) const PITS: [Pit; 2] = [
    Pit {
        track: 0,
        z0: 6.5,
        z1: 14.0,
    },
    Pit {
        track: 1,
        z0: -4.5,
        z1: 4.0,
    },
];

/// A puddle: a star-shaped hole in the floor over the mirror plane.
#[derive(Clone, Copy)]
pub(super) struct Puddle {
    pub(super) x: f32,
    pub(super) z: f32,
    /// Half extents of the floor cell that is cut out and rebuilt around the water.
    pub(super) hx: f32,
    pub(super) hz: f32,
    /// Phases of the lobes of the waterline; the painted shore in `puddles_albedo` uses the
    /// same ones.
    pub(super) phases: [f32; 4],
}

/// The puddles, all in the aisle between the tracks so one mirror serves them.
pub(super) const PUDDLES: [Puddle; 5] = [
    Puddle {
        x: -0.35,
        z: 6.6,
        hx: 1.25,
        hz: 2.1,
        phases: [0.4, 2.1, 4.4, 1.0],
    },
    Puddle {
        x: 0.5,
        z: 1.6,
        hx: 0.9,
        hz: 1.3,
        phases: [3.3, 0.7, 5.2, 2.6],
    },
    Puddle {
        x: -0.6,
        z: -3.4,
        hx: 1.0,
        hz: 2.3,
        phases: [1.9, 4.9, 0.3, 3.8],
    },
    Puddle {
        x: 0.55,
        z: -9.0,
        hx: 0.85,
        hz: 1.5,
        phases: [5.6, 3.0, 2.2, 0.5],
    },
    Puddle {
        x: -0.2,
        z: -14.6,
        hx: 1.3,
        hz: 2.0,
        phases: [2.7, 1.3, 3.9, 5.1],
    },
];

/// The rectangle the mirror under the puddles covers: `(min x, min z, max x, max z)`.
pub(super) const MIRROR: [f32; 4] = [-1.95, -17.0, 1.75, 9.0];

/// The cells of the rectangle `(x0, z0)..(x1, z1)` left after cutting out `holes`.
pub(super) fn cells(bounds: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut xs = vec![bounds[0], bounds[2]];
    let mut zs = vec![bounds[1], bounds[3]];
    for h in holes {
        xs.extend([h[0], h[2]]);
        zs.extend([h[1], h[3]]);
    }
    for v in [&mut xs, &mut zs] {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    }
    let mut out = Vec::new();
    for x in xs.windows(2) {
        // Merge runs of free cells along z into one rectangle.
        let mut run: Option<(f32, f32)> = None;
        for z in zs.windows(2) {
            let (cx, cz) = ((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
            let inside = cx > bounds[0] && cx < bounds[2] && cz > bounds[1] && cz < bounds[3];
            let holed = holes
                .iter()
                .any(|h| cx > h[0] && cx < h[2] && cz > h[1] && cz < h[3]);
            if inside && !holed {
                run = Some(run.map_or((z[0], z[1]), |r| (r.0, z[1])));
            } else if let Some(r) = run.take() {
                out.push([x[0], r.0, x[1], r.1]);
            }
        }
        if let Some(r) = run {
            out.push([x[0], r.0, x[1], r.1]);
        }
    }
    out
}

/// The outline of a puddle: points around its centre, counter-clockwise seen from above.
pub(super) fn puddle_outline(puddle: &Puddle, grow: f32) -> Vec<(f32, Vec2)> {
    // Rays through the corners of the cell, so the collar can be stitched to its edge.
    let corner = puddle.hz.atan2(puddle.hx);
    let mut angles: Vec<f32> = (0..64).map(|i| i as f32 / 64.0 * 2.0 * PI).collect();
    angles.extend([corner, PI - corner, PI + corner, 2.0 * PI - corner]);
    angles.sort_by(f32::total_cmp);
    angles
        .into_iter()
        .map(|a| {
            let (s, c) = a.sin_cos();
            // The hole follows the painted waterline a hand's breadth outside it.
            let ph = puddle.phases;
            let lobes = 0.10 * (a * 2.0 + ph[0]).sin()
                + 0.08 * (a * 3.0 + ph[1]).sin()
                + 0.05 * (a * 5.0 + ph[2]).sin()
                + 0.03 * (a * 8.0 + ph[3]).sin();
            let r =
                (0.69 - lobes) * grow / ((c / puddle.hx).powi(2) + (s / puddle.hz).powi(2)).sqrt();
            let limit = 0.94 / (c.abs() / puddle.hx).max(s.abs() / puddle.hz);
            (
                a,
                Vec2::new(puddle.x + c * r.min(limit), puddle.z + s * r.min(limit)),
            )
        })
        .collect()
}

/// Builds the floor, the pits and the rails, with their colliders. Returns the meshes of the concrete, and those of
/// the rails with their grooves.
pub(super) fn build(stage: &mut Stage, mats: &Mats) -> [Vec<NodeId>; 2] {
    let mut slab = Part::new();
    let mut pit_wall = Part::new();
    let mut steel = Part::new();
    let mut dark = Part::new();
    let uv = |x: f32, z: f32| Vec2::new(x + 64.0, z + 64.0);
    let top = |part: &mut Part, r: [f32; 4], y: f32| {
        part.quad_facing(
            [
                Vec3::new(r[0], y, r[1]),
                Vec3::new(r[2], y, r[1]),
                Vec3::new(r[2], y, r[3]),
                Vec3::new(r[0], y, r[3]),
            ],
            [
                uv(r[0], r[1]),
                uv(r[2], r[1]),
                uv(r[2], r[3]),
                uv(r[0], r[3]),
            ],
            Vec3::Y,
        );
    };

    let mut holes: Vec<[f32; 4]> = PITS
        .iter()
        .map(|p| {
            let x = TRACKS[p.track];
            [x - PIT_HALF, p.z0, x + PIT_HALF, p.z1]
        })
        .collect();
    let pit_count = holes.len();
    holes.extend(
        PUDDLES
            .iter()
            .map(|p| [p.x - p.hx, p.z - p.hz, p.x + p.hx, p.z + p.hz]),
    );
    let bounds = [-HALF_W, -HALF_L - WALL_T, HALF_W, HALF_L];
    for cell in cells(bounds, &holes) {
        top(&mut slab, cell, 0.0);
    }
    for cell in cells(bounds, &holes[..pit_count]) {
        stage.solid(
            Vec3::new(cell[0], -PIT_DEPTH - 0.5, cell[1]),
            Vec3::new(cell[2], 0.0, cell[3]),
        );
    }

    // Puddles: floor up to the water, in two rings so the hole follows the waterline; the damp
    // around it is painted on the shore card.
    for puddle in &PUDDLES {
        let water = puddle_outline(puddle, 1.0);
        let damp = puddle_outline(puddle, 1.32);
        let n = water.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let edge = |a: f32| {
                let (s, c) = a.sin_cos();
                let t = 1.0 / (c.abs() / puddle.hx).max(s.abs() / puddle.hz);
                Vec2::new(puddle.x + c * t, puddle.z + s * t)
            };
            let ring = |part: &mut Part, a: [Vec2; 2], b: [Vec2; 2]| {
                let p = |v: Vec2| Vec3::new(v.x, 0.0, v.y);
                part.quad_facing(
                    [p(a[0]), p(a[1]), p(b[1]), p(b[0])],
                    [
                        uv(a[0].x, a[0].y),
                        uv(a[1].x, a[1].y),
                        uv(b[1].x, b[1].y),
                        uv(b[0].x, b[0].y),
                    ],
                    Vec3::Y,
                );
            };
            ring(&mut slab, [water[i].1, water[j].1], [damp[i].1, damp[j].1]);
            ring(
                &mut slab,
                [damp[i].1, damp[j].1],
                [edge(water[i].0), edge(water[j].0)],
            );
        }
    }

    // What the puddles look like is painted: a card over each one carries the ragged
    // waterline, the soaked concrete round it and the silt showing through the shallows, and
    // hides the plain edge of the hole.
    let mut shore = Part::new();
    for (i, puddle) in PUDDLES.iter().enumerate() {
        const GROW: f32 = 1.6;
        let (x0, x1) = (puddle.x - puddle.hx * GROW, puddle.x + puddle.hx * GROW);
        let (z0, z1) = (puddle.z - puddle.hz * GROW, puddle.z + puddle.hz * GROW);
        let (u0, u1) = (i as f32 / 5.0 + 0.001, (i as f32 + 1.0) / 5.0 - 0.001);
        // Neighbouring cards overlap a little: each lies a hair above the last.
        let y = 0.004 + i as f32 * 0.0007;
        shore.quad(
            [
                Vec3::new(x0, y, z1),
                Vec3::new(x1, y, z1),
                Vec3::new(x1, y, z0),
                Vec3::new(x0, y, z0),
            ],
            [
                Vec2::new(u0, 0.999),
                Vec2::new(u1, 0.999),
                Vec2::new(u1, 0.001),
                Vec2::new(u0, 0.001),
            ],
        );
    }
    stage.emit(shore, mats.puddles, Emit::GHOST.no_mirror());

    // Pits: four walls, a floor and steps at the far end.
    for pit in &PITS {
        let x = TRACKS[pit.track];
        let (x0, x1) = (x - PIT_HALF, x + PIT_HALF);
        let side = |part: &mut Part, a: Vec3, b: Vec3, towards: Vec3| {
            let len = (b - a).length();
            part.quad_facing(
                [a, b, b - Vec3::Y * PIT_DEPTH, a - Vec3::Y * PIT_DEPTH],
                [
                    Vec2::new(0.0, 0.0),
                    Vec2::new(len, 0.0),
                    Vec2::new(len, PIT_DEPTH),
                    Vec2::new(0.0, PIT_DEPTH),
                ],
                towards,
            );
        };
        let c = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        side(&mut pit_wall, c(x0, pit.z0), c(x0, pit.z1), Vec3::X);
        side(&mut pit_wall, c(x1, pit.z0), c(x1, pit.z1), Vec3::NEG_X);
        side(&mut pit_wall, c(x0, pit.z0), c(x1, pit.z0), Vec3::Z);
        side(&mut pit_wall, c(x0, pit.z1), c(x1, pit.z1), Vec3::NEG_Z);
        top(&mut slab, [x0, pit.z0, x1, pit.z1], -PIT_DEPTH);
        stage.solid(
            Vec3::new(x0, -PIT_DEPTH - 0.5, pit.z0),
            Vec3::new(x1, -PIT_DEPTH, pit.z1),
        );
        const STEPS: u32 = 4;
        let rise = PIT_DEPTH / STEPS as f32;
        for k in 0..STEPS - 1 {
            let h = rise * (STEPS - 1 - k) as f32;
            let z_far = pit.z1 - 0.32 * k as f32;
            let a = Vec3::new(x0, -PIT_DEPTH, z_far - 0.32);
            let b = Vec3::new(x1, -PIT_DEPTH + h, z_far);
            pit_wall.span(a, b);
            stage.solid(a, b);
        }
        // Brick coping curb along the pit rim (flush between the pit opening and rail check-rail)
        // plus steel angle nosing and a cast-iron drain channel with grating bars on the pit floor.
        let pit_len = pit.z1 - pit.z0;
        let pit_mid = (pit.z0 + pit.z1) * 0.5;
        for (edge, sign) in [(x0, -1.0_f32), (x1, 1.0)] {
            pit_wall.bx(
                Vec3::new(edge + sign * 0.055, -0.025, pit_mid),
                Vec3::new(0.11, 0.062, pit_len + 0.22),
            );
            steel.bx(
                Vec3::new(edge, -0.014, pit_mid),
                Vec3::new(0.055, 0.06, pit_len + 0.08),
            );
        }
        // End coping curbs at the z0 and z1 pit heads.
        pit_wall.bx(
            Vec3::new(x, -0.025, pit.z0 - 0.055),
            Vec3::new(PIT_HALF * 2.0 + 0.22, 0.062, 0.11),
        );
        pit_wall.bx(
            Vec3::new(x, -0.025, pit.z1 + 0.055),
            Vec3::new(PIT_HALF * 2.0 + 0.22, 0.062, 0.11),
        );
        dark.bx(
            Vec3::new(x, -PIT_DEPTH + 0.005, pit_mid - 0.6),
            Vec3::new(0.16, 0.02, pit_len - 1.6),
        );
        // Transverse iron grating slats over the pit floor drain channel.
        let grate_z0 = pit.z0 + 0.25;
        let grate_z1 = pit.z1 - 1.45;
        let mut gz = grate_z0;
        while gz <= grate_z1 {
            steel.bx(
                Vec3::new(x, -PIT_DEPTH + 0.016, gz),
                Vec3::new(0.18, 0.012, 0.024),
            );
            gz += 0.16;
        }
    }

    // Rails: the head stands a centimetre proud, with the groove as a dark strip beside it,
    // tied together by recessed iron gauge tie-bars outside the inspection pits.
    let ends = [(-46.0, 16.2), (-46.0, 11.0)];
    for (ti, (track, (z0, z1))) in TRACKS.iter().zip(ends).enumerate() {
        for side in [-1.0_f32, 1.0] {
            let x = track + side * HALF_GAUGE;
            steel.bx(
                Vec3::new(x, -0.008, (z0 + z1) * 0.5),
                Vec3::new(0.062, 0.04, z1 - z0),
            );
            dark.bx(
                Vec3::new(x - side * 0.052, -0.014, (z0 + z1) * 0.5),
                Vec3::new(0.04, 0.04, z1 - z0),
            );
            steel.bx(
                Vec3::new(x - side * 0.084, -0.012, (z0 + z1) * 0.5),
                Vec3::new(0.022, 0.03, z1 - z0),
            );
        }
        // Gauge tie-bars every 2.5 m inside the shed, skipping the pit openings.
        let mut tz = -18.5_f32;
        while tz < z1 - 0.5 {
            let in_pit = PITS
                .iter()
                .any(|p| p.track == ti && tz > p.z0 - 0.35 && tz < p.z1 + 0.35);
            if !in_pit {
                steel.bx(
                    Vec3::new(*track, -0.012, tz),
                    Vec3::new(HALF_GAUGE * 2.0 - 0.04, 0.026, 0.038),
                );
            }
            tz += 2.5;
        }
    }

    let floor = stage.emit(slab, mats.floor, Emit::BAKED);
    stage.emit(pit_wall, mats.brickw, Emit::BAKED);
    let mut rails = stage.emit(steel, mats.rail, Emit::GHOST.no_mirror());
    rails.extend(stage.emit(dark, mats.black, Emit::GHOST.no_mirror()));

    // The mirror under the puddle holes.
    let centre = Vec3::new(
        (MIRROR[0] + MIRROR[2]) * 0.5,
        -0.012,
        (MIRROR[1] + MIRROR[3]) * 0.5,
    );
    stage.scene.add_reflector(
        Reflector::new(MIRROR[2] - MIRROR[0], MIRROR[3] - MIRROR[1])
            .with_position(centre)
            .with_color_hex(0xb8b4a8)
            .with_reflectivity(0.85)
            .with_roughness(0.02)
            .with_resolution_scale(0.6)
            .with_clip_bias(0.02)
            .with_ripples(0.0045, 6.5, 0.7),
    );
    [floor, rails]
}
