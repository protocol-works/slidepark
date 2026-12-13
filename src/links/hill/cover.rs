//! What covers the ground. The terrain itself is sharp, tiling meadow grass; over it lies one
//! site-wide map of everything that is not grass: leaf litter under the woods, the old paths
//! between the buildings, bare soil, marsh on the valley floor, and broad patches where the
//! grass has dried or stayed damp. The map is blended over the terrain on a second skin.

use relic::prelude::*;

use super::super::meshkit::{fbm, smooth};
use super::flora::woodland;
use super::terrain::BOUNDS;
use super::{CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};

/// Side of the cover map in pixels.
const SIZE: usize = 2048;

/// The overgrown paths that once joined the buildings, in plan.
pub(super) const PATHS: [&[[f32; 2]]; 3] = [
    &[[4.0, 10.0], [16.0, 24.0], [14.0, 40.0], [24.0, 50.0]],
    &[[20.0, 72.0], [4.0, 84.0], [2.0, 100.0], [-12.0, 108.0]],
    &[[-14.0, 140.0], [-2.0, 154.0], [0.0, 170.0], [12.0, 182.0]],
];

/// Distance in plan from `(x, z)` to the nearest path.
fn path_distance(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);
    let mut best = f32::MAX;
    for path in PATHS {
        for pair in path.windows(2) {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            best = best.min((a + (b - a) * t - p).length());
        }
    }
    best
}

/// A linear-light RGBA layer laid over what is below it.
fn over(base: &mut [f32; 4], color: [f32; 3], alpha: f32) {
    let a = alpha.clamp(0.0, 1.0);
    let out = a + base[3] * (1.0 - a);
    if out > 1e-4 {
        for i in 0..3 {
            base[i] = (color[i] * a + base[i] * base[3] * (1.0 - a)) / out;
        }
    }
    base[3] = out;
}

/// The cover map: sRGB colour with the strength of the cover in alpha. `litter` is the
/// photographed forest floor, sampled coarsely for the ground under the trees.
pub(super) fn cover_map(litter: &Texture2D) -> Texture2D {
    let (west, east, north, south) = BOUNDS;
    let (lw, lh) = (litter.width() as usize, litter.height() as usize);
    let photo = |x: f32, z: f32| {
        // One repeat every 9 m, read from a coarse grid so it does not alias.
        let (u, v) = ((x / 9.0).rem_euclid(1.0), (z / 9.0).rem_euclid(1.0));
        let (px, py) = (
            ((u * lw as f32) as usize).min(lw - 1),
            ((v * lh as f32) as usize).min(lh - 1),
        );
        let i = (py * lw + px) * 4;
        let p = &litter.rgba()[i..i + 3];
        [
            f32::from(p[0]) / 255.0,
            f32::from(p[1]) / 255.0,
            f32::from(p[2]) / 255.0,
        ]
    };
    let mut rgba = vec![0_u8; SIZE * SIZE * 4];
    for py in 0..SIZE {
        let z = north + (south - north) * (py as f32 + 0.5) / SIZE as f32;
        for px in 0..SIZE {
            let x = west + (east - west) * (px as f32 + 0.5) / SIZE as f32;
            let mut c = [0.0_f32; 4];

            // Broad tonal patches in the grass, where it has stayed damp.
            let damp = smooth(0.48, 0.8, fbm(x / 31.0 + 40.0, z / 31.0, 302));
            over(&mut c, [0.04, 0.07, 0.02], damp * 0.45);
            let fine = smooth(0.5, 0.75, fbm(x / 4.0, z / 4.0, 301));
            over(&mut c, [0.05, 0.08, 0.03], fine * 0.3);
            // The valley floor is marsh: rank, dark and green.
            let marsh = smooth(198.0, 212.0, z) * smooth(270.0, 256.0, z);
            over(
                &mut c,
                [0.1, 0.17, 0.06],
                marsh * (0.3 + 0.3 * fbm(x / 9.0, z / 9.0, 303)),
            );

            // Leaf litter under the trees, breaking up at the edge of the woods.
            let wood = woodland(x, z) + (fbm(x / 6.0, z / 6.0, 304) - 0.5) * 0.4;
            let p = photo(x, z);
            over(
                &mut c,
                [p[0] * 0.8, p[1] * 0.78, p[2] * 0.75],
                smooth(0.2, 0.55, wood) * 0.93,
            );

            // The paths: trodden earth, mostly grown over.
            let path = smooth(
                1.3,
                0.4,
                path_distance(x, z) + (fbm(x / 2.5, z / 2.5, 306) - 0.5) * 1.6,
            );
            over(
                &mut c,
                [0.24, 0.2, 0.14],
                path * (0.3 + 0.5 * fbm(x / 1.7, z / 1.7, 307)),
            );
            for site in [OBSERVATORY, GREENHOUSE, CINEMA, DEPOT] {
                // Damp shadow at the foot of the walls.
                let d = Vec2::new(x - site.x, z - site.z).length();
                over(&mut c, [0.05, 0.05, 0.04], smooth(30.0, 6.0, d) * 0.12);
            }

            // Grain from the photograph keeps broad covers from reading as flat paint.
            let grain = 0.62 + 1.1 * (p[0] + p[1] + p[2]) / 3.0;
            let i = (py * SIZE + px) * 4;
            for k in 0..3 {
                rgba[i + k] = ((c[k] * grain).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            }
            rgba[i + 3] = (c[3].clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    Texture2D::from_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::ClampToEdge)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(8)
}

/// The skin the cover map is drawn on: `terrain` lifted a few centimetres, more with distance
/// from the park so it never fights the ground for depth, with UVs spanning the site once.
pub(super) fn cover_mesh(terrain: &MeshData) -> MeshData {
    let (west, east, north, south) = BOUNDS;
    let mut mesh = terrain.clone();
    for v in &mut mesh.vertices {
        let [x, y, z] = v.pos;
        let away = Vec2::new(x - 4.0, z - 110.0).length();
        v.pos[1] = y + 0.035 + 0.3 * smooth(90.0, 300.0, away);
        v.uv = [(x - west) / (east - west), (z - north) / (south - north)];
    }
    mesh
}
