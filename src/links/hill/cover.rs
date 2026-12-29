//! What covers the ground. No two patches of an old meadow are the same: grass bleaches where
//! the soil is thin, stays dark in the hollows, gives way to nettles and clover where it was
//! once fed, to bare earth where feet and water wore it, to leaf litter under the trees. All
//! of that is one description of the site, [`Biome`], which colours the ground here and
//! decides in `meadow.rs` what grows on it, so the plants and the ground under them agree and
//! the meadow has no edge where the planting stops.
//!
//! The ground's colour is painted into one site-wide map and laid over the terrain on a second
//! skin. The map spends most of its pixels on the park itself: its texture coordinates are
//! stretched there ([`map_uv`]).

use std::sync::Mutex;

use relic::prelude::*;

use super::super::meshkit::{fbm, noise, smooth, tint};
use super::depot::{ANNEX, HALF_Z, MAIN};
use super::observatory::RADIUS as DRUM_RADIUS;

/// The depot's footprint, half its length and half its depth, from the exterior's own ends.
const DEPOT_HALF: (f32, f32) = ((MAIN.x1 - ANNEX.x0) * 0.5, HALF_Z);
use super::flora::woodland;
use super::terrain::{self, BOUNDS};
use super::{CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};
use crate::assets::shrink::to_budget;

/// Side of the cover map in pixels.
const SIZE: usize = 2048;

/// The park proper, which gets most of the map: west, east, north, south.
pub(super) const CORE: (f32, f32, f32, f32) = (-90.0, 150.0, -60.0, 240.0);
/// The share of the map's width and height the core takes, and where it starts.
const CORE_UV: (f32, f32) = (0.1, 0.9);
const CORE_UV_Z: (f32, f32) = (0.06, 0.9);

/// Whether `(x, z)` is inside a building, or within `margin` of its walls.
pub(super) fn built(x: f32, z: f32, margin: f32) -> bool {
    let inside = |site: Vec3, (half_x, half_z): (f32, f32)| {
        (x - site.x).abs() < half_x + margin && (z - site.z).abs() < half_z + margin
    };
    Vec2::new(x - OBSERVATORY.x, z - OBSERVATORY.z).length() < DRUM_RADIUS + 1.6 + margin
        || inside(GREENHOUSE, (15.0, 8.0))
        || inside(CINEMA, (7.0, 11.0))
        || inside(DEPOT, DEPOT_HALF)
}

/// The way to the evening sun in plan (see `sky.rs`): shadows lie the other way.
const SUNWARD: Vec2 = Vec2::new(-0.66, 0.751);

/// The overgrown paths that once joined the buildings, in plan.
pub(super) const PATHS: [&[[f32; 2]]; 3] = [
    &[[4.0, 10.0], [16.0, 24.0], [14.0, 40.0], [24.0, 50.0]],
    &[[20.0, 72.0], [4.0, 84.0], [2.0, 100.0], [-12.0, 108.0]],
    &[[-14.0, 140.0], [-2.0, 154.0], [0.0, 170.0], [12.0, 182.0]],
];

/// Distance in plan from `(x, z)` to the nearest path.
pub(super) fn path_distance(x: f32, z: f32) -> f32 {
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

/// One axis of [`map_uv`]: `v` within `low..high`, whose `core` stretch maps to `uv`.
fn stretch(v: f32, (low, high): (f32, f32), core: (f32, f32), uv: (f32, f32)) -> f32 {
    if v < core.0 {
        uv.0 * (v - low) / (core.0 - low)
    } else if v < core.1 {
        uv.0 + (uv.1 - uv.0) * (v - core.0) / (core.1 - core.0)
    } else {
        uv.1 + (1.0 - uv.1) * (v - core.1) / (high - core.1)
    }
}

/// The inverse of [`stretch`].
fn unstretch(t: f32, (low, high): (f32, f32), core: (f32, f32), uv: (f32, f32)) -> f32 {
    if t < uv.0 {
        low + (core.0 - low) * t / uv.0
    } else if t < uv.1 {
        core.0 + (core.1 - core.0) * (t - uv.0) / (uv.1 - uv.0)
    } else {
        core.1 + (high - core.1) * (t - uv.1) / (1.0 - uv.1)
    }
}

/// Where `(x, z)` lies on the cover map.
pub(super) fn map_uv(x: f32, z: f32) -> [f32; 2] {
    let (west, east, north, south) = BOUNDS;
    [
        stretch(x, (west, east), (CORE.0, CORE.1), CORE_UV),
        stretch(z, (north, south), (CORE.2, CORE.3), CORE_UV_Z),
    ]
}

/// What the ground is like at one place. Every field is `0.0..=1.0`.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Biome {
    /// Thin dry soil: bleached, seeding grass.
    pub dry: f32,
    /// A damp hollow: dark, lush, short.
    pub damp: f32,
    /// Fed ground: nettles, docks, clover.
    pub rank: f32,
    /// Worn to bare earth.
    pub bare: f32,
    /// Under trees: leaf litter, bracken.
    pub wood: f32,
    /// An old path.
    pub path: f32,
    /// The marsh on the valley floor.
    pub marsh: f32,
    /// By a wall, a fence or the line: where nobody mowed even when somebody did.
    pub edge: f32,
}

/// The biome at `(x, z)`.
pub(super) fn biome(x: f32, z: f32) -> Biome {
    let wood = smooth(
        0.22,
        0.6,
        woodland(x, z) + fbm(x / 6.0, z / 6.0, 304) * 0.18,
    );
    let marsh = smooth(198.0, 212.0, z) * smooth(270.0, 256.0, z);
    // Dry on the humps and the upper slope, damp in the hollows: the same noise the terrain's
    // small relief is made of, so the colour follows the ground.
    let relief = terrain::relief(x, z);
    let dry = smooth(0.1, 0.55, fbm(x / 41.0 + 7.0, z / 41.0, 311) + relief * 1.6)
        * (1.0 - marsh)
        * (1.0 - 0.7 * wood);
    let damp = (smooth(
        0.12,
        0.5,
        fbm(x / 29.0 + 40.0, z / 29.0, 302) - relief * 2.0,
    ) * (1.0 - dry))
        .max(marsh * 0.8);
    let terrace = terrain::terrace_weight(x, z);
    let line = terrain::track_near(x, z).0;
    let edge = smooth(0.02, 0.3, terrace)
        .max(smooth(9.0, 3.5, line))
        .max(smooth(5.5, 2.5, path_distance(x, z)) * 0.7);
    let rank = (smooth(0.25, 0.6, fbm(x / 15.0 - 9.0, z / 15.0, 312)) * 0.6 + edge * 0.6).min(1.0)
        * (1.0 - dry * 0.7);
    let path = smooth(
        1.5,
        0.7,
        path_distance(x, z) + fbm(x / 2.5, z / 2.5, 306) * 0.35,
    );
    // Worn ground: round the buildings' doors and in scattered scrapes.
    let mut bare = smooth(
        0.7,
        0.86,
        fbm(x / 9.0 + 3.0, z / 9.0, 313) * 0.5 + 0.5 + dry * 0.1,
    ) * (1.0 - wood)
        * (1.0 - marsh);
    for site in [OBSERVATORY, GREENHOUSE, CINEMA, DEPOT] {
        let d = Vec2::new(x - site.x, z - site.z).length();
        bare = bare.max(smooth(26.0, 12.0, d) * smooth(0.5, 0.75, noise(x / 5.0, z / 5.0, 314)));
    }
    Biome {
        dry,
        damp,
        rank,
        bare: bare * (1.0 - path),
        wood,
        path,
        marsh,
        edge,
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

impl Biome {
    /// The colour of the sward itself, linear: what grass looks like here from far enough off
    /// that blades are not seen.
    pub(super) fn sward(&self) -> [f32; 3] {
        let mut c = tint(0x5f7236, 1.0);
        c = mix(c, tint(0x3f5f2a, 1.0), self.damp * 0.85);
        c = mix(c, tint(0x47662c, 1.0), self.rank * 0.6);
        c = mix(c, tint(0x9c8c54, 1.0), self.dry * 0.8);
        mix(c, tint(0x4c6a34, 1.0), self.marsh * 0.6)
    }

    /// The colour of the ground as a whole, linear.
    pub(super) fn ground(&self) -> [f32; 3] {
        // Lighter than the sward seen through standing grass: the tufts planted on it catch
        // the sun on their sides, and the ground between them must not read as holes.
        let mut c = self.sward().map(|v| v * 1.3);
        c = mix(c, tint(0x5e4a34, 1.0), self.wood * 0.9);
        c = mix(c, tint(0x74604a, 1.0), self.bare * 0.85);
        mix(c, tint(0x80766a, 1.0), self.path)
    }

    /// How much grass there is: none on a path or bare earth, little under trees.
    pub(super) fn grass(&self) -> f32 {
        (1.0 - self.path) * (1.0 - self.bare * 0.9) * (1.0 - self.wood * 0.75)
    }
}

/// The cover map, with the most texels it was asked to have: the same for every ride, and a few seconds'
/// work, so it is painted once.
static MAP: Mutex<Option<(Option<u32>, Texture2D)>> = Mutex::new(None);

/// Lets go of the pixels of the cover map if it is painted and `keep` keeps a copy of it.
pub(super) fn release_textures(keep: &mut dyn FnMut(&mut Texture2D) -> bool) {
    if let Ok(mut map) = MAP.lock()
        && let Some((_, map)) = map.as_mut()
    {
        keep(map);
    }
}

/// The cover map, of no more than `max_texels`: sRGB colour with the strength of the cover in alpha.
/// The photograph of forest floor is no longer sampled: under trees the ground is litter-coloured and
/// the litter itself is scattered as cards.
pub(super) fn cover_map(max_texels: Option<u32>) -> Texture2D {
    let mut held = match MAP.lock() {
        Ok(held) => held,
        Err(poisoned) => poisoned.into_inner(),
    };
    match &*held {
        Some((texels, map)) if *texels == max_texels => map.clone(),
        _ => {
            let map = match max_texels {
                Some(texels) => to_budget(paint(), texels).0,
                None => paint(),
            };
            *held = Some((max_texels, map.clone()));
            map
        }
    }
}

/// Paints it, on every core.
fn paint() -> Texture2D {
    let mut rgba = vec![0_u8; SIZE * SIZE * 4];
    // The browser build has one thread.
    #[cfg(target_arch = "wasm32")]
    paint_rows(&mut rgba, 0);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let threads = std::thread::available_parallelism().map_or(4, usize::from);
        let band = SIZE.div_ceil(threads);
        std::thread::scope(|scope| {
            for (index, rows) in rgba.chunks_mut(band * SIZE * 4).enumerate() {
                scope.spawn(move || paint_rows(rows, index * band));
            }
        });
    }
    Texture2D::from_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::ClampToEdge)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(8)
}

/// Paints the rows of the cover map held in `rows`, the first of which is row `first`.
fn paint_rows(rows: &mut [u8], first: usize) {
    let (west, east, north, south) = BOUNDS;
    for (offset, row) in rows
        .as_chunks_mut::<{ SIZE * 4 }>()
        .0
        .iter_mut()
        .enumerate()
    {
        let z = unstretch(
            ((first + offset) as f32 + 0.5) / SIZE as f32,
            (north, south),
            (CORE.2, CORE.3),
            CORE_UV_Z,
        );
        for (px, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = unstretch(
                (px as f32 + 0.5) / SIZE as f32,
                (west, east),
                (CORE.0, CORE.1),
                CORE_UV,
            );
            let b = biome(x, z);
            let mut c = b.ground();
            // The long shadow of the woods across the meadow at their edge: trees too far off
            // to cast a real one still stand between the low sun and the grass.
            let shadow = (1..=6)
                .map(|step| {
                    let reach = step as f32 * 9.0;
                    smooth(
                        0.25,
                        0.7,
                        woodland(x + SUNWARD.x * reach, z + SUNWARD.y * reach),
                    ) * (1.0 - reach / 70.0)
                })
                .fold(0.0, f32::max)
                * (1.0 - b.wood);
            let lit = 1.0 - 0.45 * shadow * (0.7 + 0.3 * fbm(x / 4.0, z / 4.0, 324));
            c = [c[0] * lit, c[1] * lit, c[2] * (lit + 0.04 * shadow)];
            // Mottle at the scale of tussocks and of single plants, so a lawn it is not.
            let coarse = fbm(x / 3.1, z / 3.1, 321);
            let fine = fbm(x / 0.7, z / 0.7, 322);
            let speck = noise(x / 0.19, z / 0.19, 323) - 0.5;
            let light = 1.0 + 0.2 * coarse + 0.16 * fine + 0.16 * speck;
            // Tussocks are yellower on top, the gaps between them browner.
            let warm = 0.05 * coarse + 0.04 * fine;
            c = [c[0] * (light + warm), c[1] * light, c[2] * (light - warm)];
            for k in 0..3 {
                pixel[k] = (c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            }
            // Earth and litter hide the grass below entirely; sward lets some of its
            // blade texture through, which is what the eye reads as grass between the tufts.
            let solid = b.path.max(b.bare).max(b.wood);
            pixel[3] = (255.0 * (0.68 + 0.32 * solid)) as u8;
        }
    }
}

/// The skin the cover map is drawn on: `terrain` lifted a few centimetres, more with distance
/// from the park so it never fights the ground for depth.
pub(super) fn cover_mesh(terrain: &MeshData) -> MeshData {
    let mut mesh = terrain.clone();
    for v in &mut mesh.vertices {
        let [x, y, z] = v.pos;
        let away = Vec2::new(x - 4.0, z - 110.0).length();
        v.pos[1] = y + 0.035 + 0.3 * smooth(90.0, 300.0, away);
        v.uv = map_uv(x, z);
        // Under trees the ground is in their shade whatever the sun does: its shading is
        // turned from the sun, or the floor of a wood seen against the light glares.
        let wood = smooth(0.25, 0.6, woodland(x, z));
        let sun = Vec3::new(SUNWARD.x, 0.2, SUNWARD.y).normalize();
        let n = Vec3::from(v.normal);
        let facing = n.dot(sun);
        if wood > 0.0 && facing > -0.2 {
            v.normal = (n - sun * (facing + 0.2) * wood).normalize_or(n).to_array();
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_stretch_is_continuous_and_inverts() {
        let (west, east, north, south) = BOUNDS;
        for i in 0..=200 {
            let x = west + (east - west) * i as f32 / 200.0;
            let z = north + (south - north) * i as f32 / 200.0;
            let [u, v] = map_uv(x, z);
            assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
            let back = (
                unstretch(u, (west, east), (CORE.0, CORE.1), CORE_UV),
                unstretch(v, (north, south), (CORE.2, CORE.3), CORE_UV_Z),
            );
            assert!((back.0 - x).abs() < 1e-2 && (back.1 - z).abs() < 1e-2);
        }
        // The park gets several times the resolution of the edges.
        let core = map_uv(1.0, 100.0)[0] - map_uv(0.0, 100.0)[0];
        let edge = map_uv(-199.0, 100.0)[0] - map_uv(-200.0, 100.0)[0];
        assert!(core > 4.0 * edge);
    }

    #[test]
    fn a_path_is_a_path_and_woodland_is_woodland() {
        let on_path = biome(15.0, 32.0);
        assert!(on_path.path > 0.6 && on_path.grass() < 0.4, "{on_path:?}");
        let woods = biome(-200.0, 60.0);
        assert!(woods.path < 0.01);
        for (x, z) in [(40.0, 100.0), (-200.0, 300.0), (10.0, 230.0)] {
            let b = biome(x, z);
            for v in [
                b.dry, b.damp, b.rank, b.bare, b.wood, b.path, b.marsh, b.edge,
            ] {
                assert!((0.0..=1.0).contains(&v), "{b:?}");
            }
        }
    }
}
