//! What stands in the long grass: drifts of grass gone to seed, whose pale heads catch the low
//! sun, and the tall stems of hogweed and cow parsley along the verges and the wood's edge.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{fbm, hash2, smooth};
use super::flora::{Plant, cutout, ground_cards, instanced, woodland};
use super::terrain::{self, ground};
use super::{Hour, KeepClear};
use crate::zone::{BuildCtx, BuildResult};

/// Plants the seed grass and the umbellifers.
pub(super) fn add_meadow(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
    hour: &Hour,
) -> BuildResult<()> {
    let (west, east, north, south) = terrain::BOUNDS;
    let mut seed = Vec::new();
    let mut umbels = Vec::new();
    const STEP: f32 = 1.7;
    let (cols, rows) = (
        ((east - west) / STEP) as i32,
        ((south - north) / STEP) as i32,
    );
    for k in 0..rows {
        for i in 0..cols {
            let x = west + (i as f32 + hash2(i, k, 401)) * STEP;
            let z = north + (k as f32 + hash2(i, k, 402)) * STEP;
            if z > 300.0 || x.abs() > 160.0 || z < -60.0 {
                continue;
            }
            let near = clear.ride_distance(x, z);
            if near > 75.0
                || terrain::terrace_weight(x, z) > 0.5
                || terrain::track_near(x, z).0 < 2.2
                || clear.tube_distance(x, z, 3.0) < 2.0
            {
                continue;
            }
            let wood = woodland(x, z);
            // Seed grass grows in drifts in the open; further from a ride only the heart of
            // each drift is planted, larger, so the hillside keeps its pattern for less.
            let drift = fbm(x / 13.0, z / 13.0, 403) + 0.25 * fbm(x / 3.0, z / 3.0, 404);
            let thin = smooth(25.0, 75.0, near);
            let roll = hash2(i, k, 405);
            if wood < 0.45 && drift > 0.5 + 0.12 * thin && roll > 0.55 * thin {
                let h = (0.8 + 0.5 * hash2(i, k, 406)) * (1.0 + 0.2 * thin);
                let glow = 0.7 + 0.35 * hash2(i, k, 407);
                seed.push(Plant {
                    at: Vec3::new(x, ground(x, z) - 0.05, z),
                    yaw: hash2(i, k, 408) * TAU,
                    width: h * 1.05,
                    height: h,
                    tint: [glow * 1.08, glow, glow * 0.86],
                });
                continue;
            }
            // Umbellifers like an edge: the verge of the line, the foot of the wood.
            let verge = smooth(9.0, 3.0, terrain::track_near(x, z).0);
            let edge = smooth(0.15, 0.4, wood) * smooth(0.75, 0.5, wood);
            if near < 70.0 && hash2(i, k, 409) < 0.012 + 0.16 * verge + 0.14 * edge {
                let h = 1.0 + 0.9 * hash2(i, k, 410);
                let shade = 0.6 + 0.35 * hash2(i, k, 411);
                umbels.push(Plant {
                    at: Vec3::new(x, ground(x, z) - 0.04, z),
                    yaw: hash2(i, k, 412) * TAU,
                    width: h,
                    height: h,
                    tint: [shade; 3],
                });
            }
        }
    }
    // Shaded like the rest of the meadow: the sun only grazes it.
    let lie = (Vec3::Y - hour.sun_dir * (hour.sun_dir.y - 0.07)).normalize_or(Vec3::Y);
    for (file, plants) in [("hill_seedgrass", &seed), ("hill_umbel", &umbels)] {
        let (mut material, aspect) = cutout(scene, ctx, file)?;
        material.color = [hour.ground.max(0.85); 3];
        material.alpha_cutoff = 0.4;
        instanced(
            scene,
            ground_cards(aspect, 2, 0.0, lie),
            material,
            plants,
            file,
            false,
        );
    }
    Ok(())
}
