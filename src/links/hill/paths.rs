//! The park's old paths: rolled gravel between stone kerbs, silted, mossed and half grown
//! over, the kerbs heaved by roots and frost and some of them gone.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, fbm, hash1};
use super::cover::PATHS;
use super::terrain::{self, ground};
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the gravel.
const HALF: f32 = 1.05;

/// A path's corners rounded off: points about a metre apart with the direction of travel.
pub(super) fn centreline(path: &[[f32; 2]]) -> Vec<(Vec2, Vec2)> {
    let curve = CatmullRomCurve::new(path.iter().map(|p| Vec3::new(p[0], 0.0, p[1])).collect());
    let points = curve.spaced_points(curve.length().ceil().max(2.0) as u32);
    (0..points.len())
        .map(|i| {
            let (a, b) = (
                points[i.saturating_sub(1)],
                points[(i + 1).min(points.len() - 1)],
            );
            (
                Vec2::new(points[i].x, points[i].z),
                Vec2::new(b.x - a.x, b.z - a.z).normalize_or(Vec2::Y),
            )
        })
        .collect()
}

/// Adds the gravel and the kerbs.
pub(super) fn add_paths(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let mut gravel = MeshData::new(Vec::new(), Vec::new());
    let mut kerbs = Batch::new();
    for (n, path) in PATHS.iter().enumerate() {
        let line = centreline(path);
        let first = gravel.vertices.len() as u16;
        const ACROSS: usize = 5;
        let mut rows = 0_u16;
        for (i, (at, dir)) in line.iter().enumerate() {
            // The path stops at a building's terrace: there it is the terrace's own paving.
            if terrain::terrace_weight(at.x, at.y) > 0.97 {
                if rows > 0 {
                    break;
                }
                continue;
            }
            let side = dir.perp();
            // Ragged edges: the gravel has spread here and been swallowed there.
            let width = |sign: f32| {
                HALF * (1.0 + 0.22 * fbm(at.x / 3.0 + sign * 9.0, at.y / 3.0, 601 + n as u32))
            };
            for a in 0..ACROSS {
                let f = a as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0;
                let p = *at + side * f * width(f.signum());
                // Cambered, and sunk into the turf at its edges.
                let lift = 0.05 + 0.05 * (1.0 - f * f) - 0.06 * f.abs().powi(4);
                let y = ground(p.x, p.y) + lift;
                gravel.vertices.push(Vertex::new(
                    [p.x, y, p.y],
                    [0.0, 1.0, 0.0],
                    [f * HALF, i as f32],
                ));
            }
            rows += 1;
            // Kerb stones down both edges, where they are still there.
            for sign in [-1.0_f32, 1.0] {
                let seed = (n * 4000 + i * 2) as u32 + u32::from(sign > 0.0);
                if hash1(seed / 6, 602) < 0.3 || hash1(seed, 603) < 0.12 {
                    continue;
                }
                let p = *at + side * sign * (HALF + 0.16 + 0.05 * hash1(seed, 604));
                let heave =
                    Quat::from_rotation_y(-dir.y.atan2(dir.x) + (hash1(seed, 605) - 0.5) * 0.2)
                        * Quat::from_rotation_x((hash1(seed, 606) - 0.5) * 0.3)
                        * Quat::from_rotation_z((hash1(seed, 607) - 0.5) * 0.12);
                kerbs.cuboid(
                    Vec3::new(p.x, ground(p.x, p.y) + 0.02 - 0.06 * hash1(seed, 608), p.y),
                    Vec3::new(0.47, 0.1, 0.075),
                    heave,
                );
            }
        }
        for row in 0..rows.saturating_sub(1) {
            for a in 0..ACROSS as u16 - 1 {
                let i = first + row * ACROSS as u16 + a;
                let (b, c, d) = (i + 1, i + ACROSS as u16, i + ACROSS as u16 + 1);
                gravel.indices.extend([i, b, c, b, d, c]);
            }
        }
    }
    let mut stones = ctx.material(scene, "hill_gravel", 2.0)?;
    stones.roughness = 1.0;
    stones.rim = 0.0;
    scene.add(
        Mesh::new(Geometry::custom(gravel), stones)
            .with_name("paths")
            .with_cast_shadow(false),
    );
    let mut kerb = ctx.material(scene, "concrete", 1.2)?;
    kerb.color = [0.62, 0.6, 0.55];
    kerb.rim = 0.0;
    add_batch(scene, kerbs, kerb, "kerbs", false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_centreline_runs_from_one_end_of_its_path_to_the_other() {
        for path in PATHS {
            let line = centreline(path);
            let (first, last) = (line[0].0, line[line.len() - 1].0);
            assert!(first.distance(Vec2::from(path[0])) < 0.1);
            assert!(last.distance(Vec2::from(path[path.len() - 1])) < 0.1);
            for pair in line.windows(2) {
                let step = pair[0].0.distance(pair[1].0);
                assert!(step > 0.3 && step < 1.6, "{step}");
            }
        }
    }
}
