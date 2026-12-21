//! Offline macOS VR procedural baker (`--bake-vr <dir>`) and optional runtime ASTC/PNG texture
//! loader (`VrBakedTextures`).
//!
//! Pre-evaluates expensive multi-octave static noise fields and periodic Voronoi / Jacobian water
//! caustic lattices on Mac into seamless tileable RGBA8 images (`caustic_lut.png` and
//! `deep_end_grime.png`) under git-ignored `cache/vr-bake/`, which `quest/transcode_astc.py`
//! compresses into ASTC `.ktx2` textures inside the Quest APK. When those textures are absent in
//! [`Files`] (such as desktop `cargo test --release`), [`VrBakedTextures::load_optional`] returns
//! `None`s and [`super::VrConfig`] falls back cleanly to procedural VR WGSL.

use std::f32::consts::TAU;
use std::path::Path;

use relic::prelude::*;

use crate::assets::{Assets, TexKind};
use crate::clock::Stopwatch;
use crate::files::Files;
use crate::zone::BuildResult;

/// Default resolution of `vr/caustic_lut.{png,ktx2}` (`512 × 512` seamless RGBA8 linear).
pub const CAUSTIC_LUT_SIZE: u32 = 512;
/// Default resolution of `vr/deep_end_grime.{png,ktx2}` (`1024 × 1024` seamless RGBA8 linear).
pub const DEEP_END_GRIME_SIZE: u32 = 1024;

/// Optional pre-baked VR lookup textures loaded from `vr/*` in [`Files`].
#[derive(Clone, Debug, Default)]
pub struct VrBakedTextures {
    /// `vr/caustic_lut.{ktx2,png}`: R/G = crossing 9-cell Voronoi `exp(-d * 4.6)`, B = 5-wave
    /// 3-iteration Jacobian caustic (`val / 3.0`), A = seamless 2-octave FBM warp.
    pub caustic_lut: Option<Texture2D>,
    /// `vr/deep_end_grime.{ktx2,png}`: R/G/B = 3-octave seamless `big`/`mid`/`fine` tile & basin
    /// grime layers over a `4 m × 4 m` repeat, A = anisotropic vertical wall-drip streaks.
    pub deep_end_grime: Option<Texture2D>,
}

impl VrBakedTextures {
    /// Probes `files` for `vr/caustic_lut.{ktx2,png}` and `vr/deep_end_grime.{ktx2,png}`. Missing
    /// textures yield `None` without error so builds without `astcenc` / `cache/vr-bake` fall back
    /// cleanly to procedural VR shaders.
    pub fn load_optional(files: &Files) -> Self {
        let mut assets = Assets::with_files(files.clone()).with_anisotropy(4);
        let load = |assets: &mut Assets, name: &str| -> Option<Texture2D> {
            let rel = assets.find("vr", name, "")?;
            assets.texture(&rel, TexKind::Data).ok()
        };
        let caustic_lut = load(&mut assets, "caustic_lut");
        let deep_end_grime = load(&mut assets, "deep_end_grime");
        Self {
            caustic_lut,
            deep_end_grime,
        }
    }

    /// Whether at least one pre-baked VR lookup texture is available.
    pub const fn has_any(&self) -> bool {
        self.caustic_lut.is_some() || self.deep_end_grime.is_some()
    }
}

/// Bakes `caustic_lut.png` (`512×512`) and `deep_end_grime.png` (`1024×1024`) into `out_dir`.
#[cfg(not(target_arch = "wasm32"))]
pub fn export_vr_bakes(out_dir: &Path) -> BuildResult<()> {
    let started = Stopwatch::start();
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;

    let caustic = bake_caustic_lut_rgba(CAUSTIC_LUT_SIZE);
    let caustic_path = out_dir.join("caustic_lut.png");
    write_rgba_png(&caustic_path, CAUSTIC_LUT_SIZE, CAUSTIC_LUT_SIZE, &caustic)?;

    let grime = bake_deep_end_grime_rgba(DEEP_END_GRIME_SIZE);
    let grime_path = out_dir.join("deep_end_grime.png");
    write_rgba_png(
        &grime_path,
        DEEP_END_GRIME_SIZE,
        DEEP_END_GRIME_SIZE,
        &grime,
    )?;

    println!(
        "vr-bake: wrote {} ({CAUSTIC_LUT_SIZE}x{CAUSTIC_LUT_SIZE}) and {} ({DEEP_END_GRIME_SIZE}x{DEEP_END_GRIME_SIZE}) in {:.2} s",
        caustic_path.display(),
        grime_path.display(),
        started.seconds(),
    );
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn write_rgba_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> BuildResult<()> {
    let file = std::fs::File::create(path)
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = encoder
        .write_header()
        .map_err(|e| format!("png header {}: {e}", path.display()))?;
    png_writer
        .write_image_data(rgba)
        .map_err(|e| format!("png data {}: {e}", path.display()))?;
    Ok(())
}

/// Deterministic `[0, 1)` hash of periodic integer lattice cell `(ix, iy, seed)`.
fn hash_cell(ix: i32, iy: i32, period: i32, seed: u32) -> [f32; 2] {
    let wx = ix.rem_euclid(period) as u32;
    let wy = iy.rem_euclid(period) as u32;
    let mix = |mut h: u32| -> f32 {
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb_352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846c_a68b);
        h ^= h >> 16;
        (h >> 8) as f32 * (1.0 / 16_777_216.0)
    };
    let base = wx
        .wrapping_mul(0x9e37_79b1)
        .wrapping_add(wy.wrapping_mul(0x85eb_ca77))
        .wrapping_add(seed.wrapping_mul(0xc2b2_ae35));
    [mix(base), mix(base ^ 0x27d4_eb2f)]
}

/// Seamless periodic quintic value noise over `[0, 1)²` with integer `period_x × period_y` cells.
fn periodic_noise(u: f32, v: f32, period_x: i32, period_y: i32, seed: u32) -> f32 {
    let px = u.rem_euclid(1.0) * period_x as f32;
    let py = v.rem_euclid(1.0) * period_y as f32;
    let ix = px.floor() as i32;
    let iy = py.floor() as i32;
    let fx = px - ix as f32;
    let fy = py - iy as f32;
    let quintic = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let ux = quintic(fx);
    let uy = quintic(fy);
    let n = |dx: i32, dy: i32| -> f32 {
        let wx = (ix + dx).rem_euclid(period_x) as u32;
        let wy = (iy + dy).rem_euclid(period_y) as u32;
        let mut h = wx
            .wrapping_mul(374_761_393)
            .wrapping_add(wy.wrapping_mul(668_265_263))
            .wrapping_add(seed.wrapping_mul(2_246_822_519));
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) >> 8) as f32 * (1.0 / 16_777_216.0)
    };
    let a = n(0, 0) + (n(1, 0) - n(0, 0)) * ux;
    let b = n(0, 1) + (n(1, 1) - n(0, 1)) * ux;
    a + (b - a) * uy
}

fn periodic_layers(u: f32, v: f32, base_period: i32, seed: u32) -> f32 {
    let p0 = base_period.max(1);
    let p1 = (base_period * 2).max(2);
    let p2 = (base_period * 5).max(4);
    0.56 * periodic_noise(u, v, p0, p0, seed)
        + 0.29 * periodic_noise(u, v, p1, p1, seed.wrapping_add(17))
        + 0.15 * periodic_noise(u, v, p2, p2, seed.wrapping_add(53))
}

/// Seamless periodic 9-neighbor Voronoi filament `exp(-(next - near) * 4.6)` over `period × period`.
fn periodic_voronoi_filament(u: f32, v: f32, period: i32, phase: f32, seed: u32) -> f32 {
    let px = u.rem_euclid(1.0) * period as f32;
    let py = v.rem_euclid(1.0) * period as f32;
    let ix = px.floor() as i32;
    let iy = py.floor() as i32;
    let fx = px - ix as f32;
    let fy = py - iy as f32;
    let mut near = 8.0_f32;
    let mut next = 8.0_f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let h = hash_cell(ix + dx, iy + dy, period, seed);
            let ox = 0.5 + 0.42 * (phase * (0.7 + 0.6 * h[0]) + TAU * h[0]).sin();
            let oy = 0.5 + 0.42 * (phase * (0.7 + 0.6 * h[0]) + TAU * h[1]).sin();
            let rx = dx as f32 + ox - fx;
            let ry = dy as f32 + oy - fy;
            let d = (rx * rx + ry * ry).sqrt();
            if d < near {
                next = near;
                near = d;
            } else if d < next {
                next = d;
            }
        }
    }
    (-(next - near) * 4.6).exp().clamp(0.0, 1.0)
}

/// Periodic 5-wave 3-iteration Jacobian caustic matching `src/zones/deep_end/water.rs` on a
/// seamless `[0, TAU)²` integer-harmonic lattice (`val / 3.0` clamped to `0.0..=1.0`).
fn periodic_jacobian_caustic(u: f32, v: f32) -> f32 {
    // Integer wave numbers `(kx, ky, amp, phase)` over `[0, TAU)²` so boundaries tile seamlessly.
    const WAVES: [(f32, f32, f32, f32); 5] = [
        (3.0, 1.0, 0.082, 0.0),
        (-2.0, 3.0, 0.068, 1.9),
        (4.0, -3.0, 0.052, 3.8),
        (1.0, 5.0, 0.041, 5.7),
        (-5.0, -2.0, 0.033, 7.6),
    ];
    let px = u.rem_euclid(1.0) * TAU;
    let py = v.rem_euclid(1.0) * TAU;
    let (mut sx, mut sy) = (px, py);
    for _ in 0..3 {
        let (mut dx, mut dy) = (0.0_f32, 0.0_f32);
        for &(kx, ky, amp, ph) in &WAVES {
            let c = amp * (kx * sx + ky * sy + ph).cos();
            dx += kx * c;
            dy += ky * c;
        }
        sx = px - dx * 0.88;
        sy = py - dy * 0.88;
    }
    let (mut hxx, mut hxy, mut hyy) = (0.0_f32, 0.0_f32, 0.0_f32);
    for &(kx, ky, amp, ph) in &WAVES {
        let s = amp * (kx * sx + ky * sy + ph).sin();
        hxx -= kx * kx * s;
        hxy -= kx * ky * s;
        hyy -= ky * ky * s;
    }
    let det = (1.0 - hxx) * (1.0 - hyy) - hxy * hxy;
    let focus = (1.0 / det.abs().max(0.16)).clamp(0.0, 3.0);
    (focus / 3.0).clamp(0.0, 1.0)
}

/// Generates the seamless `size × size` RGBA8 linear `caustic_lut` image.
pub fn bake_caustic_lut_rgba(size: u32) -> Vec<u8> {
    let n = size.max(4) as usize;
    let inv = 1.0 / n as f32;
    let mut out = vec![0_u8; n * n * 4];
    for y in 0..n {
        let v = (y as f32 + 0.5) * inv;
        for x in 0..n {
            let u = (x as f32 + 0.5) * inv;
            let la = periodic_voronoi_filament(u, v, 8, 1.1, 11);
            let lb = periodic_voronoi_filament(u, v, 8, 2.7, 97);
            let jac = periodic_jacobian_caustic(u, v);
            let warp =
                0.65 * periodic_noise(u, v, 4, 4, 31) + 0.35 * periodic_noise(u, v, 8, 8, 73);
            let idx = (y * n + x) * 4;
            out[idx] = (la * 255.0).round() as u8;
            out[idx + 1] = (lb * 255.0).round() as u8;
            out[idx + 2] = (jac * 255.0).round() as u8;
            out[idx + 3] = (warp.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    out
}

/// Generates the seamless `size × size` RGBA8 linear `deep_end_grime` multi-band lookup image.
pub fn bake_deep_end_grime_rgba(size: u32) -> Vec<u8> {
    let n = size.max(4) as usize;
    let inv = 1.0 / n as f32;
    let mut out = vec![0_u8; n * n * 4];
    for y in 0..n {
        let v = (y as f32 + 0.5) * inv;
        for x in 0..n {
            let u = (x as f32 + 0.5) * inv;
            let big = periodic_layers(u, v, 3, 101);
            let mid = periodic_layers(u, v, 10, 211);
            let fine = periodic_layers(u, v, 40, 307);
            let drip =
                0.70 * periodic_noise(u, v, 44, 2, 409) + 0.30 * periodic_noise(u, v, 88, 4, 503);
            let idx = (y * n + x) * 4;
            out[idx] = (big.clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 1] = (mid.clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 2] = (fine.clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 3] = (drip.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baked_caustic_and_grime_luts_tile_seamlessly_and_load_gracefully() {
        // Absent bakes return empty `VrBakedTextures` without error.
        let empty = Files::memory(Default::default());
        let none = VrBakedTextures::load_optional(&empty);
        assert!(!none.has_any());

        let lut = bake_caustic_lut_rgba(32);
        let grime = bake_deep_end_grime_rgba(32);
        assert_eq!(lut.len(), 32 * 32 * 4);
        assert_eq!(grime.len(), 32 * 32 * 4);

        // Verify non-degenerate dynamic range across channels and seamless boundary continuity.
        let max_r = lut
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0])
            .max()
            .unwrap_or(0);
        let max_b = lut
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[2])
            .max()
            .unwrap_or(0);
        assert!(max_r > 180 && max_b > 140, "max_r={max_r}, max_b={max_b}");

        for row in 0..32 {
            let left = grime[(row * 32) * 4];
            let right = grime[(row * 32 + 31) * 4];
            assert!(
                left.abs_diff(right) <= 45,
                "expected seamless wraparound at row {row}: left={left}, right={right}"
            );
        }
    }
}
