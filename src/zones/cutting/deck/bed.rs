//! An airbed, and how it glows once it has come down on the pool.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::gust::BED;
use super::LEVEL;
use crate::interact::kit::Parts;

/// How brightly it glows at its brightest while it calls.
const CALLS: f32 = 0.55;

/// What it is made of, of this cloth.
pub fn look(cloth: StandardMaterial) -> StandardMaterial {
    let look = cloth
        .with_double_sided(true)
        .with_roughness(0.4)
        .with_clearcoat(0.4, 0.3)
        .with_emissive(0.0);
    // It glows in its own stripes.
    match look.albedo_map {
        Some(map) => look.with_emissive_map(map),
        None => look,
    }
}

/// Lets the airbed made of `nodes` glow, `0.0..=1.0`.
pub fn calls(scene: &mut Scene, nodes: &[NodeId], bright: f32) {
    for node in nodes {
        if let Some(look) = scene.material_mut(*node) {
            look.emissive = CALLS * bright;
        }
    }
}

/// An airbed: so many patches along each of its tubes, and round it.
pub fn airbed(along: u32, round: u32) -> Parts {
    let mut bed = Parts::new();
    const TUBES: usize = 6;
    let wide = BED.y * 2.0 / TUBES as f32;
    for k in 0..TUBES {
        let z = -BED.y + wide * (k as f32 + 0.5);
        // A tube, pinched at both ends where it is welded shut.
        bed.sheet(along, round, |u, v| {
            let x = (u - 0.5) * 2.0 * BED.x;
            let full = (1.0 - (2.0 * u - 1.0).abs().powi(8)).max(0.0).sqrt();
            let (s, c) = (TAU * v).sin_cos();
            let at = Vec3::new(
                x,
                -0.062 + 0.062 * full * c,
                z + wide * (0.42 + 0.12 * full) * s,
            );
            (at, [x, z + 0.12 * v])
        });
    }
    bed.block(
        // Over the ends of all its tubes.
        Vec3::new(0.34, 0.16, BED.y * 2.06),
        0.07,
        Vec3::new(-BED.x + 0.15, -0.04, 0.0),
        LEVEL,
    );
    bed
}
