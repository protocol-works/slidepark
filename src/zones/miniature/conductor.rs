//! The conductor of the tram: a coat with brass buttons, white gloves, a cap, and nobody. He sits on
//! the edge of the bay with what he has brought on his knees, holds it out through the window, and
//! lifts his cap once it is taken. There is a tiny one on the table who does the same.

use std::f32::consts::PI;

use relic::prelude::*;

use super::board::put;
use super::myself::{coloured, fore, skin, upper};
use super::paints::Paints;
use super::scale::TIMES;
use super::small::{Small, Swatch, woven};
use super::state::FLOOR;
use crate::zones::guests::{Act, Bearing, Manner};

const LEVEL: Quat = Quat::IDENTITY;
/// The floor under his seat, in the frame of the tram in metres of the set. He looks along `-X`.
const FEET: Vec3 = Vec3::new(-0.22, FLOOR - 0.45, -0.22);
/// How much lower everything is of somebody who sits.
const SITS: f32 = 0.44;
/// How far over the middle of a wheel the gloves have to be that hold its rim.
const GRIPS: f32 = 0.195;

/// What he is doing; all of it in the frame of the tram.
#[derive(Clone, Copy, Debug)]
pub struct Conductor {
    pub manner: Manner,
    holds: bool,
}

impl Default for Conductor {
    fn default() -> Self {
        Self {
            manner: Manner::new(FEET, PI * 0.5, Bearing::Seated),
            holds: true,
        }
    }
}

impl Conductor {
    /// Moves on: `wheel` is what he brings, as long as it is his to give, and `sees` what he looks
    /// at.
    pub fn step(&mut self, dt: f32, wheel: Option<Vec3>, sees: Vec3) {
        self.manner.watch(Some(sees));
        match wheel {
            Some(wheel) => {
                // The further out he has to hold it, the more he leans; and his arms lean with him.
                let bow = ((FEET.x - 0.36 - wheel.x) * 0.8).clamp(0.0, 0.24);
                let rim = wheel + Vec3::new(0.02, GRIPS, 0.0) - FEET;
                let rim = FEET + Quat::from_rotation_z(-bow) * rim;
                self.manner.act(Act::Raise(rim));
                self.manner.bow(bow);
            }
            None => {
                if self.holds {
                    self.manner.tip();
                }
                self.manner.act(Act::Rest);
                self.manner.bow(0.0);
            }
        }
        self.holds = wheel.is_some();
        self.manner.step(dt);
    }
}

/// His meshes, for both sizes.
pub struct Shapes([Geometry; 6]);

/// His nodes at one size.
#[derive(Clone, Copy, Debug)]
pub struct Nodes([NodeId; 6]);

impl Shapes {
    pub fn new() -> Self {
        let coat = Swatch::Navy;
        let glove = Swatch::White;
        Self(
            [
                body(),
                cap(),
                upper(coat),
                fore(1.0, coat, glove),
                upper(coat),
                fore(-1.0, coat, glove),
            ]
            .map(|parts| Geometry::custom(parts.mesh())),
        )
    }

    /// Seats him in `tram`, `size` times as large as on the table.
    pub fn seat(&self, scene: &mut Scene, tram: Group, paints: &Paints, size: f32) -> Nodes {
        let metre = Transform::IDENTITY.with_uniform_scale(1.0 / TIMES);
        let root = scene.add_group_to(tram, "conductor", metre);
        let paint = paints.painted(size).with_double_sided(true);
        Nodes(std::array::from_fn(|k| {
            put(scene, root, &self.0[k], paint, "conductor")
        }))
    }
}

impl Nodes {
    pub fn draw(&self, scene: &mut Scene, conductor: &Conductor) {
        let posture = conductor.manner.posture();
        let left = conductor.manner.left();
        let places = [
            posture.body,
            posture.hat,
            posture.upper,
            posture.fore,
            left.upper,
            left.fore,
        ];
        for (node, (at, turn)) in self.0.into_iter().zip(places) {
            if let Some(node) = scene.transform_mut(node) {
                (node.position, node.rotation) = (at, turn);
            }
        }
    }
}

/// Coat, collar, bag and legs of somebody who sits on an edge; the origin is under the seat.
fn body() -> crate::interact::kit::Parts {
    let mut coat = Small::new();
    let rings = [
        [0.900, 0.236, 0.190, -0.01],
        [0.905, 0.246, 0.200, -0.01],
        [0.980, 0.228, 0.180, 0.0],
        [1.060, 0.212, 0.162, 0.0],
        [1.150, 0.222, 0.166, 0.0],
        [1.250, 0.234, 0.166, 0.0],
        [1.340, 0.238, 0.156, 0.0],
        [1.400, 0.224, 0.138, 0.0],
        [1.445, 0.178, 0.116, 0.0],
        [1.475, 0.110, 0.092, 0.0],
        [1.500, 0.082, 0.082, 0.0],
        [1.535, 0.080, 0.080, 0.0],
        [1.530, 0.070, 0.070, 0.0],
        [1.440, 0.062, 0.062, 0.0],
    ]
    .map(|[y, x, z, off]| [y - SITS, x, z, off]);
    let folds = |a: f32, y: f32| {
        let low = ((0.66 - y) / 0.2).clamp(0.0, 1.0);
        0.030 * low * (a * 9.0).sin() + 0.007 * (y * 46.0 + (a * 2.0).sin() * 2.0).sin()
    };
    coat.add(&skin(&rings, 40, folds), Mat4::IDENTITY);
    // The skirts of it lie over his knees.
    for side in [-1.0, 1.0] {
        coat.through(
            &[
                Vec3::new(side * 0.10, 0.535, 0.02),
                Vec3::new(side * 0.11, 0.545, -0.12),
                Vec3::new(side * 0.115, 0.530, -0.25),
            ],
            0.092,
            12,
        );
    }
    let mut dark = Small::new();
    // Dark where a neck would be.
    dark.rod(
        Vec3::Y * (1.470 - SITS),
        Vec3::Y * (1.488 - SITS),
        0.068,
        16,
    );
    for side in [-1.0, 1.0] {
        dark.through(
            &[
                Vec3::new(side * 0.115, 0.525, -0.24),
                Vec3::new(side * 0.115, 0.500, -0.335),
                Vec3::new(side * 0.115, 0.400, -0.360),
                Vec3::new(side * 0.115, 0.100, -0.345),
            ],
            0.066,
            12,
        );
        dark.egg(
            Vec3::new(0.052, 0.048, 0.125),
            Vec3::new(side * 0.115, 0.050, -0.400),
            LEVEL,
        );
    }
    let mut brass = Small::new();
    for k in 0..4 {
        for side in [-1.0, 1.0] {
            let y = 0.66 + 0.085 * k as f32;
            let x = side * (0.045 + 0.012 * k as f32);
            let z = -0.158 - 0.004 * (k as f32 - 1.0).abs();
            brass.egg(Vec3::new(0.013, 0.013, 0.007), Vec3::new(x, y, z), LEVEL);
        }
    }
    // A badge with a number on his collar.
    brass.egg(
        Vec3::new(0.022, 0.012, 0.006),
        Vec3::new(0.0, 1.512 - SITS, -0.080),
        LEVEL,
    );
    let mut leather = Small::new();
    // The bag for the fares, on a strap from his shoulder.
    let strap: Vec<Vec3> = (0..=10)
        .map(|k| {
            let u = k as f32 / 10.0;
            let x = 0.15 - 0.37 * u;
            let bulge = (1.0 - (x / 0.26).powi(2)).max(0.0).sqrt();
            Vec3::new(x, 0.975 - 0.36 * u, -0.05 - 0.128 * bulge)
        })
        .collect();
    leather.through(&strap, 0.012, 5);
    leather.block(
        Vec3::new(0.09, 0.15, 0.19),
        0.02,
        Vec3::new(-0.265, 0.575, -0.05),
        LEVEL,
    );
    coloured([
        (coat, Swatch::Navy),
        (dark, Swatch::Dark),
        (brass, Swatch::Gold),
        (leather, Swatch::Bark),
    ])
}

/// His cap: a stiff top wider than its band, a badge, and a peak of patent leather. The origin is in
/// the middle of its lower edge.
fn cap() -> crate::interact::kit::Parts {
    let mut cloth = Small::new();
    let rings = [
        [0.000, 0.094, 0.110, 0.0],
        [0.002, 0.103, 0.119, 0.0],
        [0.052, 0.104, 0.120, 0.0],
        [0.072, 0.128, 0.142, -0.004],
        [0.082, 0.136, 0.150, -0.006],
        [0.092, 0.130, 0.144, -0.006],
        [0.100, 0.070, 0.080, -0.006],
        [0.102, 0.002, 0.002, -0.006],
    ];
    cloth.add(&skin(&rings, 36, |_, _| 0.0), Mat4::IDENTITY);
    let mut dark = Small::new();
    let band = [
        [0.006, 0.104, 0.120, 0.0],
        [0.007, 0.107, 0.123, 0.0],
        [0.044, 0.107, 0.123, 0.0],
        [0.045, 0.104, 0.120, 0.0],
    ];
    dark.add(&skin(&band, 36, |_, _| 0.0), Mat4::IDENTITY);
    let peak = woven(16, 4, |i, j| {
        let a = PI + (f32::from(i) / 16.0 * 0.84 + 0.08) * PI;
        let out = f32::from(j) / 4.0;
        let brow = 0.062 * (-a.sin()).max(0.0) * out;
        let at = Vec3::new(
            a.cos() * 0.105,
            0.010 - 0.030 * out * (-a.sin()).max(0.0),
            a.sin() * 0.120 - brow,
        );
        (at, [f32::from(i) * 0.01, out * 0.06])
    });
    dark.add(&peak, Mat4::IDENTITY);
    dark.egg(Vec3::new(0.090, 0.004, 0.105), Vec3::Y * 0.012, LEVEL);
    let mut brass = Small::new();
    brass.egg(
        Vec3::new(0.020, 0.024, 0.007),
        Vec3::new(0.0, 0.050, -0.126),
        LEVEL,
    );
    let cord: Vec<Vec3> = (0..=8)
        .map(|k| {
            let a = PI * (1.10 + 0.80 * k as f32 / 8.0);
            Vec3::new(a.cos() * 0.110, 0.014, a.sin() * 0.128)
        })
        .collect();
    brass.through(&cord, 0.0045, 5);
    coloured([
        (cloth, Swatch::Navy),
        (dark, Swatch::Dark),
        (brass, Swatch::Gold),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_holds_the_rim_of_what_he_brings_and_then_lifts_his_cap() {
        let mut he = Conductor::default();
        let wheel = Vec3::new(-0.89, 0.70, -0.25);
        let sees = Vec3::new(-1.8, 1.1, 0.0);
        for _ in 0..240 {
            he.step(1.0 / 60.0, Some(wheel), sees);
        }
        for palm in [he.manner.posture().palm, he.manner.left().palm] {
            let off = palm.distance(wheel);
            assert!((off - super::super::loose::WHEEL_R).abs() < 0.04, "{off}");
            assert!(palm.y > wheel.y + 0.12, "{palm}");
        }
        he.step(1.0 / 60.0, None, sees);
        assert!(matches!(he.manner.doing(), Act::Tip(_)));
        for _ in 0..240 {
            he.step(1.0 / 60.0, None, sees);
        }
        assert_eq!(he.manner.doing(), Act::Rest);
    }
}
