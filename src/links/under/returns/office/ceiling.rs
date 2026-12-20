//! The ceiling of the office, what is over it, and what has come down from it.

use std::f32::consts::PI;

use relic::prelude::*;

use super::LAMPS;
use super::shell::{CEILING, DEEP, LONG, PANEL, at};
use super::stock::{Set, Stuff, Swatch};
use crate::links::meshkit::{hash1, hash2, noise};

/// The ceiling: tiles in a steel grid, some stained, some hanging, some on the floor.
pub(super) fn build(set: &mut Set) {
    let across = ((LONG.1 - LONG.0) / PANEL).round() as i32;
    let deep = ((DEEP.1 - DEEP.0) / PANEL).round() as i32;
    let cell = |pick: i32, u: f32, v: f32| {
        let inset = |t: f32| 0.02 + 0.96 * t;
        [(pick % 4) as f32 + inset(u), (pick / 4) as f32 + inset(v)].map(|c| c / 4.0)
    };
    for j in 0..deep {
        for i in 0..across {
            let lit = LAMPS
                .iter()
                .any(|(a, b)| *b == j && (*a == i || a + 1 == i));
            if lit {
                continue;
            }
            let (x, d) = (LONG.0 + i as f32 * PANEL, DEEP.0 + j as f32 * PANEL);
            let fate = hash2(i, j, 41);
            let pick = (hash2(i, j, 42) * 16.0) as i32;
            if fate < 0.045 || matches!((i, j), (10, 6) | (9, 6) | (10, 11) | (4, 8)) {
                continue;
            }
            let sag = if fate < 0.20 {
                0.035 * hash2(i, j, 43)
            } else {
                0.0
            };
            let cuts = if sag > 0.0 { 4 } else { 1 };
            set.of(Stuff::Ceiling).sheet(cuts, cuts, |u, v| {
                let belly = sag * (u * PI).sin() * (v * PI).sin();
                let y = CEILING + 0.0015 - belly;
                (
                    at(x + PANEL * u, y, d + PANEL * (1.0 - v)),
                    cell(pick, u, v),
                )
            });
        }
    }
    // The grid they lie in.
    let bar = |set: &mut Set, from: Vec3, to: Vec3, wide: Vec3| {
        let run = to - from;
        set.of(Stuff::Steel).sheet(1, 1, |u, v| {
            (
                from + wide * (v - 0.5) + run * u,
                [run.length() * u, wide.length() * v],
            )
        });
    };
    let y = CEILING;
    for i in 0..=across {
        let x = LONG.0 + i as f32 * PANEL;
        bar(set, at(x, y, DEEP.0), at(x, y, DEEP.1), Vec3::X * 0.024);
    }
    for j in 0..=deep {
        let d = DEEP.0 + j as f32 * PANEL;
        bar(
            set,
            at(LONG.0, y + 0.0004, d),
            at(LONG.1, y + 0.0004, d),
            Vec3::Z * 0.024,
        );
    }
    // One that hangs by an edge, and pieces of what fell.
    let loose = set.of(Stuff::Loose);
    for (x, d, drop, pick) in [(0.9, 5.80, 1.15, 9), (-2.7, 3.4, 0.8, 5)] {
        loose.sheet(4, 4, |u, v| {
            let turn = drop + 0.35 * v;
            let p = at(
                x + PANEL * u,
                CEILING - PANEL * v * turn.sin(),
                d - PANEL * v * turn.cos(),
            );
            (p, cell(pick, u, v))
        });
    }
    for (k, (x, d, turn, size)) in [
        (1.30, 2.60, 0.5, 0.56),
        (0.95, 2.25, 1.4, 0.30),
        (1.10, 3.20, 2.2, 0.22),
        (-2.5, 3.0, 0.9, 0.44),
        (-2.1, 2.6, 2.6, 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        let spin = Quat::from_rotation_y(turn);
        let lean = 0.03 * hash1(k as u32, 51);
        for (y, flip) in [(0.020, 1.0_f32), (0.004, -1.0)] {
            loose.sheet(3, 3, |u, v| {
                let ragged = 0.04 * (noise(u * 7.0 + k as f32, v * 7.0, 52) - 0.5);
                let p = Vec3::new((u - 0.5) * flip + ragged, 0.0, 0.5 - v + ragged) * size;
                let up = y + lean * (u + v);
                (
                    at(x, up, d) + spin * p,
                    cell(k as i32 + 2, u * size / PANEL, v * size / PANEL),
                )
            });
        }
    }
    // What is over it: a duct, and cables that have come down through the holes.
    set.slab(
        Stuff::Steel,
        Vec3::new(0.42, 0.30, 8.8),
        at(1.16, CEILING + 0.36, 3.1),
    );
    set.dab(Swatch::Black, |p| {
        for (x, d, low, swing) in [
            (1.16, 2.62, 1.78, 0.14),
            (0.62, 2.45, 2.05, -0.10),
            (-2.5, 3.65, 1.9, 0.12),
        ] {
            let spots: Vec<Vec3> = (0..6)
                .map(|k| {
                    let t = k as f32 / 5.0;
                    let y = CEILING + 0.4 - (CEILING + 0.4 - low) * t;
                    at(x + swing * t * t, y, d + 0.05 * (t * 5.0).sin())
                })
                .collect();
            p.bent(&spots, 0.0055, 6);
        }
    });
}
