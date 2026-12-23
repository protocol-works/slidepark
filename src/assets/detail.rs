//! Surface detail: a finely tiled grain over a material's own textures, and parallax occlusion
//! from its height map.
//!
//! Up close, a texture that covers a metre or more of wall or floor is soft and repeats. A
//! [`Grain`] is a small tiling texture laid over it at its own, unrelated scale: it breaks up
//! the repeat and adds grain where the base texture runs out of texels. Relief makes the joints
//! of brick, stone, tile and setts look recessed by marching the view ray through the height
//! map, which is packed into the normal map's alpha when the material loads.
//!
//! The grains are drawn here, at load, from a deterministic hash: nothing is downloaded for
//! them. Every channel is authored around [`DETAIL_NEUTRAL`], so a grain leaves a surface as
//! bright as it was on average.

use relic::core::DETAIL_NEUTRAL;
use relic::core::math::hash;
use relic::prelude::*;

/// Side in texels of every grain texture.
pub const GRAIN_SIDE: u32 = 256;

/// How much a grain of `strength`, `0.0..=1.0`, brightens a surface at most. Where a grain is drawn
/// as an ordinary picture instead, the colour under the picture is so much brighter.
pub fn headroom(strength: f32) -> f32 {
    1.0 + (255.0 / f32::from(DETAIL_NEUTRAL) - 1.0) * strength
}

/// The shared detail textures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grain {
    /// Mineral grain: broad blotches, fine speckle and shallow pits. Stone, brick, concrete,
    /// plaster and ground.
    Stone,
    /// Wood fibre: streaks along `u`. Boards and planks whose grain runs along `u`.
    Wood,
}

impl Grain {
    /// The packed detail texture (see [`DetailMap`]): linear, repeating, mip-mapped.
    pub fn texture(self) -> Texture2D {
        let n = GRAIN_SIDE;
        let mut greys = Vec::with_capacity((n * n) as usize);
        let mut height = Vec::with_capacity((n * n) as usize);
        for y in 0..n {
            for x in 0..n {
                let (grey, h) = match self {
                    Self::Stone => {
                        let broad = fbm(x, y, (4, 4), 3, 41) - 0.5;
                        let fine = fbm(x, y, (64, 64), 2, 43) - 0.5;
                        (broad * 130.0 + fine * 80.0, fbm(x, y, (32, 32), 3, 47))
                    }
                    Self::Wood => {
                        let streak = fbm(x, y, (2, 32), 3, 51) - 0.5;
                        let fibre = fbm(x, y, (8, 128), 2, 53) - 0.5;
                        (
                            streak * 120.0 + fibre * 70.0,
                            fbm(x, y, (4, 96), 2, 57) * 0.7 + fbm(x, y, (16, 16), 2, 59) * 0.3,
                        )
                    }
                };
                greys.push(grey);
                height.push(h);
            }
        }
        // Centred on its own mean, so the grain neither darkens nor lightens on average.
        let mean = greys.iter().sum::<f32>() / greys.len() as f32;
        let albedo: Vec<u8> = greys
            .iter()
            .flat_map(|g| {
                let grey = (f32::from(DETAIL_NEUTRAL) + g - mean)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                [grey, grey, grey, 255]
            })
            .collect();
        let albedo = Texture2D::from_linear_rgba8(n, n, albedo);
        let normal = normal_map(&height, n, 2.5);
        Texture2D::pack_detail_map(&albedo, &normal)
            .unwrap_or_else(|| {
                Texture2D::solid_rgba8([DETAIL_NEUTRAL, DETAIL_NEUTRAL, DETAIL_NEUTRAL, 255], false)
            })
            .with_wrap(TextureWrap::Repeat)
            .with_filter(TextureFilter::Linear)
            .with_anisotropy(8)
    }
}

/// How much surface detail a material gets, in metres, for meshes whose UVs are in metres (see
/// [`super::uv`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// The grain, the metres one repeat of it covers, and its albedo and normal strengths.
    pub grain: Option<(Grain, f32, f32, f32)>,
    /// Depth in metres of the lowest point of the height map below the highest; `0.0` is none.
    pub relief_m: f32,
}

impl Surface {
    /// No detail.
    pub const NONE: Self = Self {
        grain: None,
        relief_m: 0.0,
    };

    /// `grain`, one repeat per `metres`, with `albedo` and `normal` strength (`0.0..=1.0`).
    pub const fn grain(grain: Grain, metres: f32, albedo: f32, normal: f32) -> Self {
        Self {
            grain: Some((grain, metres, albedo, normal)),
            relief_m: 0.0,
        }
    }

    /// Recesses the low parts of the height map `depth_m` metres below the high ones.
    pub const fn with_relief(mut self, depth_m: f32) -> Self {
        self.relief_m = depth_m;
        self
    }

    /// Whether the normal map needs the height in its alpha.
    pub fn wants_height(&self) -> bool {
        self.relief_m > 0.0
    }

    /// `material` with `grain` (the registered grain texture) as its detail map, and both it
    /// and the parallax scaled to the material's [`StandardMaterial::uv_scale`] (repeats per
    /// metre). Without a normal map there is no parallax.
    pub fn fit(&self, material: StandardMaterial, grain: Option<TextureId>) -> StandardMaterial {
        let [su, sv] = material.uv_scale.map(|s| s.abs().max(1e-6));
        let mut out = material;
        out.detail_map = grain.map(DetailMap::new);
        self.fit_to(out, [1.0 / su, 1.0 / sv], [0.0, 0.0])
    }

    /// [`Self::fit`] again, keeping the grain texture already on `material`: after its UV
    /// scale changed.
    pub fn refit(&self, material: StandardMaterial) -> StandardMaterial {
        self.fit(material, material.detail_map.map(|d| d.texture))
    }

    /// `material`, keeping the grain texture of its detail map, with the grain and parallax
    /// scaled for a mesh on which one repeat of the base maps covers `repeat_m` metres (along
    /// `u`, along `v`) and whose UV origin lies `origin_m` metres from the world's, so the
    /// grain lines up with the same surface on a neighbouring mesh in metre UVs.
    pub fn fit_to(
        &self,
        material: StandardMaterial,
        repeat_m: [f32; 2],
        origin_m: [f32; 2],
    ) -> StandardMaterial {
        let [ru, rv] = repeat_m.map(|r| r.abs().max(1e-6));
        let mut out = material;
        let texture = out.detail_map.take().map(|d| d.texture);
        out.parallax = None;
        if let (Some((_, metres, albedo, normal)), Some(texture)) = (self.grain, texture) {
            let metres = metres.max(1e-3);
            out.detail_map = Some(
                DetailMap::new(texture)
                    .with_uv_scale(ru / metres, rv / metres)
                    .with_uv_offset(origin_m[0] / metres, origin_m[1] / metres)
                    .with_albedo_strength(albedo)
                    .with_normal_strength(normal),
            );
        }
        if self.wants_height() && material.normal_map.is_some() {
            // Parallax depth is in repeats, a repeat being the geometric mean of its sides.
            out.parallax = Some(
                Parallax::new(self.relief_m / (ru * rv).sqrt())
                    .with_steps(6, 24)
                    .with_fade(5.0, 11.0),
            );
        }
        out
    }
}

/// `height` stretched so its low end (the 1st percentile) reads `0` and its high end (the
/// 99th) `255`, resampled to `width` x `height_px`: the height a normal map of that size keeps
/// in its alpha for [`Parallax`].
pub fn height_for_alpha(height: &Texture2D, width: u32, height_px: u32) -> Texture2D {
    let (sw, sh) = (height.width().max(1), height.height().max(1));
    let src = height.rgba();
    let red = |x: u32, y: u32| f32::from(src[((y % sh) * sw + (x % sw)) as usize * 4]);
    let mut counts = [0_u32; 256];
    for px in src.as_chunks::<4>().0 {
        counts[usize::from(px[0])] += 1;
    }
    let percentile = |share: f32| {
        let target = (share * (sw * sh) as f32) as u32;
        let mut seen = 0;
        for (value, count) in counts.iter().enumerate() {
            seen += count;
            if seen > target {
                return value as f32;
            }
        }
        255.0
    };
    let (low, high) = (percentile(0.01), percentile(0.99));
    let span = (high - low).max(1.0);
    let mut out = Vec::with_capacity((width * height_px * 4) as usize);
    for y in 0..height_px {
        for x in 0..width {
            // Bilinear, wrapping, at the texel centre.
            let fx = ((x as f32 + 0.5) * sw as f32 / width as f32 - 0.5).rem_euclid(sw as f32);
            let fy = ((y as f32 + 0.5) * sh as f32 / height_px as f32 - 0.5).rem_euclid(sh as f32);
            let (x0, y0) = (fx.floor() as u32, fy.floor() as u32);
            let (tx, ty) = (fx.fract(), fy.fract());
            let top = red(x0, y0) + (red(x0 + 1, y0) - red(x0, y0)) * tx;
            let bottom = red(x0, y0 + 1) + (red(x0 + 1, y0 + 1) - red(x0, y0 + 1)) * tx;
            let v = top + (bottom - top) * ty;
            let byte = ((v - low) / span * 255.0).round().clamp(0.0, 255.0) as u8;
            out.extend_from_slice(&[byte, byte, byte, 255]);
        }
    }
    Texture2D::from_linear_rgba8(width, height_px, out)
}

/// Smooth value noise at `(x, y)` on a lattice that wraps every `period` cells.
fn value_noise(x: f32, y: f32, period: (i32, i32), seed: i32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let corner = |dx: i32, dy: i32| {
        let cx = (ix + dx).rem_euclid(period.0);
        let cy = (iy + dy).rem_euclid(period.1);
        hash(cx + cy * period.0, seed)
    };
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let top = corner(0, 0) + (corner(1, 0) - corner(0, 0)) * sx;
    let bottom = corner(0, 1) + (corner(1, 1) - corner(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// Fractal value noise in `0.0..1.0` at texel `(x, y)`, tiling every [`GRAIN_SIDE`] texels,
/// from `cells` (along `x`, along `y`) per side over `octaves` octaves.
fn fbm(x: u32, y: u32, cells: (i32, i32), octaves: u32, seed: i32) -> f32 {
    let (mut sum, mut weight, mut total) = (0.0, 1.0, 0.0);
    for octave in 0..octaves {
        let (cu, cv) = (cells.0 << octave, cells.1 << octave);
        let (scale_u, scale_v) = (cu as f32 / GRAIN_SIDE as f32, cv as f32 / GRAIN_SIDE as f32);
        sum += value_noise(
            x as f32 * scale_u,
            y as f32 * scale_v,
            (cu, cv),
            seed + octave as i32,
        ) * weight;
        total += weight;
        weight *= 0.5;
    }
    sum / total
}

/// A tangent-space normal map (engine convention, `+v` down the image) of a tiling height
/// field `side` texels square.
fn normal_map(height: &[f32], side: u32, strength: f32) -> Texture2D {
    let s = side as i64;
    let at = |x: i64, y: i64| height[(y.rem_euclid(s) * s + x.rem_euclid(s)) as usize];
    let encode = |v: f32| ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut rgba = Vec::with_capacity(height.len() * 4);
    for y in 0..s {
        for x in 0..s {
            let du = (at(x + 1, y) - at(x - 1, y)) * strength;
            let dv = (at(x, y + 1) - at(x, y - 1)) * strength;
            let n = Vec3::new(-du, -dv, 1.0).normalize();
            rgba.extend_from_slice(&[encode(n.x), encode(n.y), encode(n.z), 255]);
        }
    }
    Texture2D::from_linear_rgba8(side, side, rgba)
}

/// Checks for the zones' tests that `material`, drawn in `scene`, carries a grain whose texture
/// is linear and neutral on average (a mean of [`DETAIL_NEUTRAL`] in every channel), and
/// parallax over a height in its normal map's alpha exactly when `relief` is set.
#[cfg(test)]
pub fn check_detailed(scene: &Scene, material: &StandardMaterial, relief: bool) {
    let detail = material.detail_map.expect("a detail map");
    let grain = scene.texture(detail.texture).expect("a registered grain");
    assert!(!grain.srgb(), "the grain is read as data");
    let px = grain.rgba().as_chunks::<4>().0;
    for channel in 0..3 {
        let mean = px.iter().map(|p| f64::from(p[channel])).sum::<f64>() / px.len() as f64;
        assert!(
            (mean - f64::from(DETAIL_NEUTRAL)).abs() < 3.0,
            "grain channel {channel} averages {mean:.1}"
        );
    }
    assert!(detail.albedo_strength > 0.0 && detail.albedo_strength <= 0.5);
    check_relief(scene, material, relief);
}

/// Checks for the zones' tests that `material` has parallax over a height in its normal map's
/// alpha exactly when `relief` is set.
#[cfg(test)]
pub fn check_relief(scene: &Scene, material: &StandardMaterial, relief: bool) {
    assert_eq!(material.parallax.is_some(), relief, "parallax");
    if let Some(parallax) = material.parallax {
        assert!(parallax.is_active());
        let normal = scene
            .texture(material.normal_map.expect("a normal map"))
            .expect("a registered normal map");
        let alpha = normal.rgba().as_chunks::<4>().0;
        let (low, high) = alpha
            .iter()
            .fold((255, 0), |(lo, hi), p| (p[3].min(lo), p[3].max(hi)));
        assert!(low < 30 && high > 225, "height spans {low}..={high}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel_mean(texture: &Texture2D, channel: usize) -> f64 {
        let px = texture.rgba().as_chunks::<4>().0;
        px.iter().map(|p| f64::from(p[channel])).sum::<f64>() / px.len() as f64
    }

    #[test]
    fn grains_are_linear_and_neutral_on_average() {
        for grain in [Grain::Stone, Grain::Wood] {
            let texture = grain.texture();
            assert_eq!(texture.width(), GRAIN_SIDE);
            // Read as data: an sRGB flag would have darkened the albedo to about a third.
            assert!(!texture.srgb(), "{grain:?} must be linear");
            assert_eq!(texture.wrap(), TextureWrap::Repeat);
            let neutral = f64::from(DETAIL_NEUTRAL);
            for channel in 0..3 {
                let mean = channel_mean(&texture, channel);
                assert!(
                    (mean - neutral).abs() < 3.0,
                    "{grain:?} channel {channel} averages {mean:.1}, not about {neutral}"
                );
            }
            // ...and it is not flat: it does change the surface.
            let spread = texture
                .rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| p[0])
                .fold((255, 0), |(lo, hi), r| (lo.min(r), hi.max(r)));
            assert!(spread.1 - spread.0 > 40, "{grain:?} spans {spread:?}");
        }
    }

    #[test]
    fn fit_scales_the_grain_and_the_relief_to_metres() {
        let material = StandardMaterial::default()
            .with_normal_map(TextureId::from_raw(1))
            .with_uv_scale(0.25, 0.5);
        let surface = Surface::grain(Grain::Stone, 0.5, 0.6, 0.8).with_relief(0.02);
        let fitted = surface.fit(material, Some(TextureId::from_raw(2)));
        let detail = fitted.detail_map.expect("a detail map");
        // A base repeat is 4 m by 2 m: 8 by 4 grain repeats of half a metre.
        assert_eq!(detail.uv_scale, [8.0, 4.0]);
        assert_eq!((detail.albedo_strength, detail.normal_strength), (0.6, 0.8));
        let parallax = fitted.parallax.expect("parallax");
        // 2 cm in a repeat whose sides average sqrt(4 * 2) m.
        assert!((parallax.scale - 0.02 / 8.0_f32.sqrt()).abs() < 1e-6);

        // No normal map, no parallax; no grain texture, no detail map.
        let flat = surface.fit(StandardMaterial::default(), None);
        assert!(flat.detail_map.is_none() && flat.parallax.is_none());

        // A 4 m by 2 m card with 0..1 UVs whose corner is at (1, -3) m lines its grain up with
        // the metre-UV mesh beside it: half-metre grain, offset by the corner.
        let card = surface.fit_to(fitted.with_uv_scale(1.0, 1.0), [4.0, 2.0], [1.0, -3.0]);
        let detail = card.detail_map.expect("a detail map");
        assert_eq!(
            (detail.uv_scale, detail.uv_offset),
            ([8.0, 4.0], [2.0, -6.0])
        );
        assert_eq!(card.parallax, fitted.parallax);
    }

    #[test]
    fn height_for_alpha_stretches_and_resamples() {
        let ramp: Vec<u8> = (0..4_u8).flat_map(|i| [60 + i * 20, 0, 0, 255]).collect();
        let height = Texture2D::from_linear_rgba8(4, 1, ramp);
        let same = height_for_alpha(&height, 4, 1);
        let reds: Vec<u8> = same
            .rgba()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0])
            .collect();
        assert_eq!(reds, [0, 85, 170, 255]);
        let larger = height_for_alpha(&height, 8, 2);
        assert_eq!((larger.width(), larger.height()), (8, 2));
    }
}
