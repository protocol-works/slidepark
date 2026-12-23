//! The whale as she is drawn on the night: lines from star to star.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::super::plan::{self, HOLES, SIZE};
use super::super::hash;
use super::super::sparks::Spark;
use super::MAKE;
use crate::links::whale;
use crate::zones::whale::body;

/// A line of the drawing: places on her, `(share of her length, round her)`.
type Stroke = &'static [(f32, f32)];

const OUTLINE: [Stroke; 9] = [
    // Down her back, round her snout and along her belly to the first of the three.
    &[
        (0.42, PI),
        (0.33, PI),
        (0.23, PI),
        (0.12, PI),
        (0.03, 2.9),
        (0.004, 1.6),
        (0.05, 0.0),
        (0.12, 0.0),
        (0.188, 0.0),
        (0.28, 0.0),
        (0.38, 0.0),
        (0.47, 0.0),
        (0.55, 0.0),
        (0.64, 0.0),
        (0.665, 0.0),
        (0.74, 0.0),
        (0.83, 0.0),
        (0.90, 0.0),
        (0.965, 0.0),
    ],
    &[
        (0.42, PI),
        (0.52, PI),
        (0.62, PI),
        (0.73, PI),
        (0.84, PI),
        (0.92, PI),
        (0.965, 0.0),
    ],
    // Her mouth, up to the eye that is missing.
    &[
        (0.004, 1.6),
        (0.07, 1.40),
        (0.14, 1.33),
        (0.19, 1.50),
        (0.213, 1.62),
    ],
    &[(0.213, 1.62), (0.18, 0.90), (0.188, 0.0)],
    &[(0.213, 1.62), (0.302, 1.90), (0.42, PI)],
    // Over her flank to the one on her back.
    &[(0.302, 1.90), (0.40, 1.35), (0.55, 0.0)],
    &[(0.40, 1.35), (0.52, 1.60), (0.62, 1.35), (0.55, 0.0)],
    &[(0.62, 1.35), (0.75, 1.55), (0.84, 1.45), (0.90, 0.0)],
    &[(0.52, 1.60), (0.62, PI)],
];

/// A place on her, a little proud of her skin, in her own space.
pub fn on_her((s, a): (f32, f32)) -> Vec3 {
    body::skin(s, a) + body::normal(s.clamp(0.002, body::STUMP), a) * 0.02
}

/// The strokes of the drawing, in her own space.
pub fn drawing() -> Vec<Vec<Vec3>> {
    let mut strokes: Vec<Vec<Vec3>> = OUTLINE
        .iter()
        .map(|stroke| stroke.iter().copied().map(on_her).collect())
        .collect();
    // The flippers and the flukes, whose lines are measured on her mesh.
    let root = body::skin(body::SHOULDER.0, body::SHOULDER.1);
    for (side, held) in [(1.0_f32, MAKE.held[0]), (-1.0, MAKE.held[1])] {
        let (out, back, up) = whale::shape::flipper_axes(held);
        let at = |t: f32, over: f32| {
            let sweep = 0.06 + 0.10 * t + 0.62 * t * t;
            let p = root + out * (whale::shape::REACH * t) + back * (sweep + over)
                - up * (0.26 * t * t);
            p.with_x(p.x * side)
        };
        strokes.push(vec![
            at(0.05, -0.30),
            at(0.30, -0.44),
            at(0.58, -0.36),
            at(0.99, 0.05),
            at(0.70, 0.30),
            at(0.35, 0.48),
            at(0.05, 0.34),
        ]);
    }
    let fluke = |x: f32, z: f32| Vec3::new(x * 1.52, 0.02, z) * body::GROWN;
    for side in [1.0_f32, -1.0] {
        strokes.push(vec![
            on_her((0.94, 0.0)),
            fluke(side * 0.42, 4.02),
            fluke(side * 0.98, 4.78),
            fluke(side * 0.55, 4.66),
            fluke(side * 0.10, 4.66),
            on_her((0.965, 0.0)),
        ]);
    }
    strokes
}

/// Her stars, one at every joint of the drawing and a dusting of small ones all over her.
pub fn stars(strokes: &[Vec<Vec3>]) -> Vec<Spark> {
    let holes: Vec<Vec3> = (0..HOLES).map(|k| plan::hole(k).0).collect();
    let free = |at: Vec3, spare: f32| holes.iter().all(|hole| hole.distance(at) > spare);
    let mut stars: Vec<Spark> = Vec::new();
    for at in strokes.iter().flatten().copied() {
        let known = stars.iter().any(|star| star.at.distance(at * SIZE) < 0.3);
        if known || !free(at, 0.3) {
            continue;
        }
        let k = stars.len() as u32;
        stars.push(Spark {
            at: at * SIZE,
            size: 1.9 + 1.5 * hash(k, 501).powi(2),
            warm: hash(k, 502).powi(2),
        });
    }
    for k in 0..2600_u32 {
        let s = 0.01 + 0.95 * hash(k, 510);
        let a = TAU * hash(k, 511);
        let at = on_her((s, a));
        if free(at, 0.62) {
            stars.push(Spark {
                at: at * SIZE,
                size: 0.16 + 0.75 * hash(k, 512).powi(5),
                warm: 0.7 * hash(k, 513).powi(3),
            });
        }
    }
    stars
}

/// The stars within her, on her own scale; their sizes are in metres of the room.
pub fn fill() -> Vec<Spark> {
    (0..9000_u32)
        .map(|k| {
            let roll = |j: u32| hash(k, 530 + j);
            // No star in her mouth: whoever goes in looks down it.
            let s = 0.235 + 0.70 * roll(1).powf(0.85);
            let skin = body::skin(s, TAU * roll(2));
            let axis = Vec3::new(
                0.0,
                0.5 * (body::skin(s, 0.0).y + body::skin(s, PI).y),
                skin.z,
            );
            Spark {
                at: axis.lerp(skin, 0.94 * roll(3).powf(0.45)),
                size: 0.10 + 0.95 * roll(4).powi(7),
                warm: (s * 1.15 - 0.15 + 0.5 * (roll(5) - 0.5)).clamp(0.0, 1.0),
            }
        })
        .collect()
}
