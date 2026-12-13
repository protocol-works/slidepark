//! The skylines of the hills round the park: long strips of tree line, crowns against the sky,
//! standing along each crest of the canopy that covers those hills.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::hash1;
use super::terrain::far_point;
use super::veg;
use crate::zone::{BuildCtx, BuildResult};

/// The tree line is eight times as long as it is tall.
const ASPECT: f32 = 8.0;

/// One strip of tree line through `feet` (points on the ground), `height` tall, facing `face`.
fn strip(mesh: &mut MeshData, feet: &[Option<Vec3>], height: f32, face: Vec3, row: u32) {
    let normal = (face * 0.55 + Vec3::Y * 0.8).normalize().to_array();
    let slide = hash1(row, 91);
    let mut along = 0.0;
    for pair in feet.windows(2) {
        let (Some(a), Some(b)) = (pair[0], pair[1]) else {
            continue;
        };
        let length = Vec2::new(b.x - a.x, b.z - a.z).length();
        let (u0, u1) = (
            slide + along / (height * ASPECT),
            slide + (along + length) / (height * ASPECT),
        );
        along += length;
        if mesh.vertices.len() + 4 > 65_000 {
            return;
        }
        let first = mesh.vertices.len() as u16;
        let sink = Vec3::Y * height * 0.12;
        for (p, uv) in [
            (a - sink, [u0, 1.0]),
            (b - sink, [u1, 1.0]),
            (b - sink + Vec3::Y * height, [u1, 0.0]),
            (a - sink + Vec3::Y * height, [u0, 0.0]),
        ] {
            mesh.vertices.push(Vertex::new(p.to_array(), normal, uv));
        }
        mesh.indices.extend(
            [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]
                .iter()
                .map(|i| first + i),
        );
    }
}

/// Adds the tree lines along the crests of the hills round the site: the canopy drawn over
/// those hills (`canopy.rs`) is smooth, and these give its skylines the teeth of a forest.
pub(super) fn add_ridges(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let line = veg::atlas(scene, ctx, "veg_treeline", (1, 1), 0.06)?;
    let mut far = veg::empty();
    const RINGS: u32 = 3;
    const AROUND: u32 = 120;
    for ring in 0..RINGS {
        let t = 0.62 + 0.36 * ring as f32 / (RINGS - 1) as f32;
        let feet: Vec<Option<Vec3>> = (0..=AROUND)
            .map(|i| {
                let angle = i as f32 / AROUND as f32 * TAU;
                let p = far_point(angle, t + 0.02 * hash1(i % AROUND + ring * 131, 94));
                Some(p + Vec3::Y * 5.0)
            })
            .collect();
        // Strips of a ring face inward; one facing serves the shading of all of them.
        strip(&mut far, &feet, 20.0 + 14.0 * t, Vec3::ZERO, 100 + ring);
    }
    scene.add(
        Mesh::new(Geometry::custom(far), line.material)
            .with_name("forest-rings")
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );
    Ok(())
}
