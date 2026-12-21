//! Straight-alpha (unpremultiplied) sRGB RGBA8 drawing canvas and embedded `Inter-SemiBold.ttf`
//! SDF glyph renderer shared by [`super::VrHud`], [`super::banner::VrBanner`],
//! [`super::pins::VrPins`], and [`crate::menu::VrMenu`].

use std::sync::{Arc, OnceLock};

use relic::core::{Font, SdfAtlasConfig, SdfFontAtlas};
use relic::prelude::*;
use slidepark::zone::BuildResult;

/// Enamel white: primary lettering (`0xf3ead6`).
pub(crate) const CREAM: [u8; 3] = [243, 234, 214];
/// Polished brass: rules, rims, and small labels (`0xd8b56a`).
pub(crate) const BRASS: [u8; 3] = [216, 181, 106];
/// Verdigris: oxidised copper-roof accent (`0x7fc4b4`).
pub(crate) const VERDIGRIS: [u8; 3] = [127, 196, 180];
/// Deep fired enamel teal plate (`0x103a3a`).
pub(crate) const ENAMEL: [u8; 3] = [16, 58, 58];
/// Hovered enamel button fill (`0x1c5c5a`).
pub(crate) const ENAMEL_HOVER: [u8; 3] = [28, 92, 90];
/// Active / selected brass-warmed enamel fill (`0x3b4d38`).
pub(crate) const ENAMEL_ACTIVE: [u8; 3] = [59, 77, 56];
/// Near-black teal for halos, drop shadows, and recessed wells (`0x061616`).
pub(crate) const INK: [u8; 3] = [6, 22, 22];
/// Warm 1988 cathode-amber accent (`0xf5c26b`).
pub(crate) const AMBER_1988: [u8; 3] = [245, 194, 107];
/// Pale VCR camcorder phosphor green (`0xc8ffd2`, matches desktop `hud::viewer::phosphor`).
pub(crate) const PHOSPHOR_1988: [u8; 3] = [200, 255, 210];
/// Pasted paper slip over forgotten stop names (`0xe6d8ba`).
pub(crate) const PASTED_SLIP: [u8; 3] = [230, 216, 186];

const EXTRA_SYMBOLS: [char; 10] = ['°', '×', '→', '—', '–', '·', '•', '▶', '↑', '↓'];

static EMBEDDED_FONT: OnceLock<Result<Arc<UiFont>, String>> = OnceLock::new();

/// Shared baked SDF glyph atlas built directly from [`slidepark::title::FONT_BYTES`]
/// (`Inter-SemiBold.ttf`) with zero runtime disk or APK asset dependency.
pub struct UiFont {
    atlas: SdfFontAtlas,
    em_px: f32,
    spread_px: f32,
}

impl UiFont {
    /// Returns the process-wide cached SDF glyph atlas baked from [`slidepark::title::FONT_BYTES`].
    pub fn try_embedded() -> BuildResult<Arc<Self>> {
        let cached = EMBEDDED_FONT.get_or_init(|| {
            let font = Font::from_bytes(slidepark::title::FONT_BYTES)
                .map_err(|e| format!("embedded Inter-SemiBold.ttf parse failed: {e}"))?;
            Ok(Arc::new(Self::from_font(&font)))
        });
        match cached {
            Ok(font) => Ok(Arc::clone(font)),
            Err(err) => Err(err.clone().into()),
        }
    }

    /// Bakes an SDF UI font from `font`, including all printable ASCII and every supported symbol
    /// in `EXTRA_SYMBOLS`.
    pub fn from_font(font: &Font) -> Self {
        let config = SdfAtlasConfig::default()
            .with_em_px(46)
            .with_spread_px(6)
            .with_max_size(1024);
        let notdef = font.glyph_id('\0');
        let chars = ('!'..='~').chain(
            EXTRA_SYMBOLS
                .into_iter()
                .filter(|&ch| font.glyph_id(ch) != notdef),
        );
        let atlas = SdfFontAtlas::build(font, chars, &config);
        Self {
            atlas,
            em_px: 46.0,
            spread_px: 6.0,
        }
    }

    /// Number of requested glyphs that did not fit into the baked SDF texture (`0` expected).
    pub fn omitted_glyphs(&self) -> usize {
        self.atlas.omitted()
    }

    /// Stamps a crisp top-left enamel-and-brass title pill onto a `width × height` sRGB `RGBA8`
    /// image buffer (used by headless `GraspPose` visual inspection contact sheets).
    pub fn stamp_label(&self, rgba: &mut [u8], width: u32, height: u32, label: &str) {
        if rgba.len() != (width * height * 4) as usize {
            return;
        }
        let mut cv = UiCanvas {
            width,
            height,
            pixels: std::mem::take(&mut Vec::from(&*rgba)),
        };
        let pill_w = (UiCanvas::measure_text(self, label, 15.0, 0.8) + 24.0).min(width as f32 - 8.0);
        cv.fill_rounded_rect([6.0, 6.0, pill_w, 26.0], 6.0, INK, 0.82);
        cv.stroke_rounded_rect([6.0, 6.0, pill_w, 26.0], 6.0, 1.0, BRASS, 0.72);
        cv.draw_text(self, label, 16.0, 24.0, 15.0, 0.8, CREAM, 0.98, false);
        rgba.copy_from_slice(cv.pixels());
    }
}

/// Straight-alpha sRGB RGBA8 drawing canvas shared across all VR OpenXR quad overlays.
pub(crate) struct UiCanvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl UiCanvas {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![0_u8; (width * height * 4) as usize],
        }
    }

    pub(crate) const fn dimensions(&self) -> [u32; 2] {
        [self.width, self.height]
    }

    pub(crate) fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub(crate) fn clear(&mut self) {
        self.pixels.fill(0);
    }

    #[inline]
    fn blend_pixel(&mut self, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || alpha <= 0.002 {
            return;
        }
        let sa = alpha.clamp(0.0, 1.0);
        let idx = ((y as u32 * self.width + x as u32) * 4) as usize;
        let da = f32::from(self.pixels[idx + 3]) / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-5 {
            return;
        }
        let w_src = sa / out_a;
        let w_dst = 1.0 - w_src;
        self.pixels[idx] = (f32::from(rgb[0]) * w_src + f32::from(self.pixels[idx]) * w_dst)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.pixels[idx + 1] =
            (f32::from(rgb[1]) * w_src + f32::from(self.pixels[idx + 1]) * w_dst)
                .round()
                .clamp(0.0, 255.0) as u8;
        self.pixels[idx + 2] =
            (f32::from(rgb[2]) * w_src + f32::from(self.pixels[idx + 2]) * w_dst)
                .round()
                .clamp(0.0, 255.0) as u8;
        self.pixels[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    pub(crate) fn fill_rounded_rect(
        &mut self,
        [x, y, w, h]: [f32; 4],
        radius: f32,
        rgb: [u8; 3],
        alpha: f32,
    ) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.002 {
            return;
        }
        let r = radius.clamp(0.0, 0.5 * w.min(h));
        let (cx, cy) = (x + 0.5 * w, y + 0.5 * h);
        let (hx, hy) = (0.5 * w - r, 0.5 * h - r);
        let x0 = (x.floor() as i32 - 1).max(0);
        let y0 = (y.floor() as i32 - 1).max(0);
        let x1 = ((x + w).ceil() as i32 + 1).min(self.width as i32);
        let y1 = ((y + h).ceil() as i32 + 1).min(self.height as i32);
        for py in y0..y1 {
            let dy = (py as f32 + 0.5 - cy).abs() - hy;
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - hx;
                let outside = Vec2::new(dx.max(0.0), dy.max(0.0)).length();
                let dist = outside + dx.max(dy).min(0.0) - r;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, rgb, alpha * cov);
                }
            }
        }
    }

    /// Fills an anti-aliased rounded rectangle centered at `(cx, cy)` and rotated by `angle_rad`
    /// (used for crooked pasted paper slips and rotated brass diamonds).
    pub(crate) fn fill_tilted_rect(
        &mut self,
        [cx, cy, w, h]: [f32; 4],
        angle_rad: f32,
        radius: f32,
        rgb: [u8; 3],
        alpha: f32,
    ) {
        if w <= 0.0 || h <= 0.0 || alpha <= 0.002 {
            return;
        }
        let r = radius.clamp(0.0, 0.5 * w.min(h));
        let (hx, hy) = (0.5 * w - r, 0.5 * h - r);
        let (sin_a, cos_a) = angle_rad.sin_cos();
        let bound_x = 0.5 * (w * cos_a.abs() + h * sin_a.abs()) + 2.0;
        let bound_y = 0.5 * (w * sin_a.abs() + h * cos_a.abs()) + 2.0;
        let x0 = ((cx - bound_x).floor() as i32).max(0);
        let y0 = ((cy - bound_y).floor() as i32).max(0);
        let x1 = ((cx + bound_x).ceil() as i32).min(self.width as i32);
        let y1 = ((cy + bound_y).ceil() as i32).min(self.height as i32);
        for py in y0..y1 {
            let vy = py as f32 + 0.5 - cy;
            for px in x0..x1 {
                let vx = px as f32 + 0.5 - cx;
                let lx = (vx * cos_a + vy * sin_a).abs() - hx;
                let ly = (-vx * sin_a + vy * cos_a).abs() - hy;
                let outside = Vec2::new(lx.max(0.0), ly.max(0.0)).length();
                let dist = outside + lx.max(ly).min(0.0) - r;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, rgb, alpha * cov);
                }
            }
        }
    }

    pub(crate) fn stroke_rounded_rect(
        &mut self,
        [x, y, w, h]: [f32; 4],
        radius: f32,
        thickness: f32,
        rgb: [u8; 3],
        alpha: f32,
    ) {
        if w <= 0.0 || h <= 0.0 || thickness <= 0.0 || alpha <= 0.002 {
            return;
        }
        let r = radius.clamp(0.0, 0.5 * w.min(h));
        let half_t = 0.5 * thickness;
        let (cx, cy) = (x + 0.5 * w, y + 0.5 * h);
        let (hx, hy) = (0.5 * w - r, 0.5 * h - r);
        let x0 = (x.floor() as i32 - 2).max(0);
        let y0 = (y.floor() as i32 - 2).max(0);
        let x1 = ((x + w).ceil() as i32 + 2).min(self.width as i32);
        let y1 = ((y + h).ceil() as i32 + 2).min(self.height as i32);
        for py in y0..y1 {
            let dy = (py as f32 + 0.5 - cy).abs() - hy;
            for px in x0..x1 {
                let dx = (px as f32 + 0.5 - cx).abs() - hx;
                let outside = Vec2::new(dx.max(0.0), dy.max(0.0)).length();
                let dist = (outside + dx.max(dy).min(0.0) - r + half_t).abs() - half_t;
                let cov = (0.6 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, rgb, alpha * cov);
                }
            }
        }
    }

    /// Draws an anti-aliased capsule segment from `p0` to `p1`.
    pub(crate) fn draw_line(
        &mut self,
        p0: [f32; 2],
        p1: [f32; 2],
        thickness: f32,
        rgb: [u8; 3],
        alpha: f32,
    ) {
        if thickness <= 0.0 || alpha <= 0.002 {
            return;
        }
        let a = Vec2::from(p0);
        let b = Vec2::from(p1);
        let ab = b - a;
        let len_sq = ab.length_squared();
        let half_t = 0.5 * thickness;
        let pad = half_t + 1.5;
        let x0 = ((a.x.min(b.x) - pad).floor() as i32).max(0);
        let y0 = ((a.y.min(b.y) - pad).floor() as i32).max(0);
        let x1 = ((a.x.max(b.x) + pad).ceil() as i32).min(self.width as i32);
        let y1 = ((a.y.max(b.y) + pad).ceil() as i32).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                let p = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);
                let t = if len_sq > 1e-6 {
                    ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let dist = p.distance(a + ab * t) - half_t;
                let cov = (0.55 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, rgb, alpha * cov);
                }
            }
        }
    }

    /// Fills a right-pointing VCR play triangle (`▶`) centered vertically around `cy`.
    fn fill_play_triangle(
        &mut self,
        x_left: f32,
        cy: f32,
        size: f32,
        rgb: [u8; 3],
        alpha: f32,
        halo: bool,
    ) {
        let h = size * 0.66;
        let w = size * 0.58;
        let p0 = Vec2::new(x_left, cy - 0.5 * h);
        let p1 = Vec2::new(x_left + w, cy);
        let p2 = Vec2::new(x_left, cy + 0.5 * h);
        let x0 = ((x_left - 3.0).floor() as i32).max(0);
        let y0 = ((cy - 0.5 * h - 3.0).floor() as i32).max(0);
        let x1 = ((x_left + w + 3.0).ceil() as i32).min(self.width as i32);
        let y1 = ((cy + 0.5 * h + 3.0).ceil() as i32).min(self.height as i32);
        let edge_sd = |a: Vec2, b: Vec2, p: Vec2| -> f32 {
            let e = b - a;
            let n = Vec2::new(-e.y, e.x).normalize_or(Vec2::X);
            (p - a).dot(n)
        };
        for py in y0..y1 {
            for px in x0..x1 {
                let p = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);
                let inside = edge_sd(p0, p1, p).min(edge_sd(p1, p2, p)).min(edge_sd(p2, p0, p));
                if halo {
                    let h_cov = (inside + 2.2).clamp(0.0, 1.0);
                    if h_cov > 0.004 {
                        self.blend_pixel(px, py, INK, alpha * 0.68 * h_cov);
                    }
                }
                let cov = (inside + 0.5).clamp(0.0, 1.0);
                if cov > 0.003 {
                    self.blend_pixel(px, py, rgb, alpha * cov);
                }
            }
        }
    }

    pub(crate) fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], alpha: f32) {
        self.fill_rounded_rect([cx - r, cy - r, 2.0 * r, 2.0 * r], r, rgb, alpha);
    }

    pub(crate) fn stroke_circle(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        thickness: f32,
        rgb: [u8; 3],
        alpha: f32,
    ) {
        self.stroke_rounded_rect([cx - r, cy - r, 2.0 * r, 2.0 * r], r, thickness, rgb, alpha);
    }

    pub(crate) fn draw_hline(&mut self, x: f32, y: f32, w: f32, rgb: [u8; 3], alpha: f32) {
        self.fill_rounded_rect([x, y, w, 1.3], 0.5, rgb, alpha);
    }

    /// Soft horizontal band of vertical feathered gradient (`alpha` peaks across the middle band).
    pub(crate) fn fill_feathered_band(
        &mut self,
        y_top: f32,
        height: f32,
        rgb: [u8; 3],
        peak_alpha: f32,
    ) {
        if height <= 1.0 || peak_alpha <= 0.002 {
            return;
        }
        let y0 = (y_top.floor() as i32).max(0);
        let y1 = ((y_top + height).ceil() as i32).min(self.height as i32);
        for py in y0..y1 {
            let t = ((py as f32 + 0.5 - y_top) / height).clamp(0.0, 1.0);
            let env = smoothstep(0.0, 0.30, t) * (1.0 - smoothstep(0.70, 1.0, t));
            let a = peak_alpha * env;
            if a > 0.002 {
                for px in 0..self.width as i32 {
                    self.blend_pixel(px, py, rgb, a);
                }
            }
        }
    }

    pub(crate) fn measure_text(font: &UiFont, text: &str, size_px: f32, tracking_px: f32) -> f32 {
        let atlas = &font.atlas;
        let face = atlas.font();
        let mut width = 0.0_f32;
        let mut prev = None;
        for (idx, ch) in text.chars().enumerate() {
            if idx > 0 {
                width += tracking_px;
            }
            if ch == ' ' {
                width += face.advance(face.glyph_id(' ')) * size_px;
                prev = None;
                continue;
            }
            let gid = face.glyph_id(ch);
            if ch == '▶' && atlas.glyph(gid).is_none() {
                width += size_px * 0.66;
                prev = None;
                continue;
            }
            if let Some(p) = prev {
                width += face.kerning(p, gid) * size_px;
            }
            width += face.advance(gid) * size_px;
            prev = Some(gid);
        }
        width
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "text draw helper takes font, string, baseline coords, scale, tracking, color, and halo toggle"
    )]
    pub(crate) fn draw_text(
        &mut self,
        font: &UiFont,
        text: &str,
        x: f32,
        y_baseline: f32,
        size_px: f32,
        tracking_px: f32,
        rgb: [u8; 3],
        alpha: f32,
        halo: bool,
    ) -> f32 {
        if text.is_empty() || alpha <= 0.002 {
            return x;
        }
        let atlas = &font.atlas;
        let face = atlas.font();
        let tex = atlas.texture();
        let (tw, th) = (tex.width() as f32, tex.height() as f32);
        let tex_rgba = tex.rgba();
        let aa = (0.65 * font.em_px / (size_px.max(6.0) * 2.0 * font.spread_px)).clamp(0.03, 0.22);

        let mut pen = x;
        let mut prev = None;
        for (idx, ch) in text.chars().enumerate() {
            if idx > 0 {
                pen += tracking_px;
            }
            if ch == ' ' {
                pen += face.advance(face.glyph_id(' ')) * size_px;
                prev = None;
                continue;
            }
            let gid = face.glyph_id(ch);
            if ch == '▶' && atlas.glyph(gid).is_none() {
                self.fill_play_triangle(
                    pen + size_px * 0.04,
                    y_baseline - size_px * 0.34,
                    size_px,
                    rgb,
                    alpha,
                    halo,
                );
                pen += size_px * 0.66;
                prev = None;
                continue;
            }
            if let Some(p) = prev {
                pen += face.kerning(p, gid) * size_px;
            }
            if let Some(glyph) = atlas.glyph(gid) {
                let gx0 = pen + glyph.plane_min.x * size_px;
                let gx1 = pen + glyph.plane_max.x * size_px;
                let gy0 = y_baseline - glyph.plane_max.y * size_px;
                let gy1 = y_baseline - glyph.plane_min.y * size_px;
                let gw = (gx1 - gx0).max(1e-3);
                let gh = (gy1 - gy0).max(1e-3);

                let px0 = (gx0.floor() as i32).max(0);
                let py0 = (gy0.floor() as i32).max(0);
                let px1 = (gx1.ceil() as i32).min(self.width as i32);
                let py1 = (gy1.ceil() as i32).min(self.height as i32);

                for py in py0..py1 {
                    let ty = ((py as f32 + 0.5 - gy0) / gh).clamp(0.0, 1.0);
                    let v = glyph.uv_min.y + (glyph.uv_max.y - glyph.uv_min.y) * ty;
                    for px in px0..px1 {
                        let tx = ((px as f32 + 0.5 - gx0) / gw).clamp(0.0, 1.0);
                        let u = glyph.uv_min.x + (glyph.uv_max.x - glyph.uv_min.x) * tx;
                        let sdf = sample_alpha_bilinear(
                            tex_rgba,
                            tex.width(),
                            tex.height(),
                            u * tw,
                            v * th,
                        );
                        if halo {
                            let h_cov = smoothstep(0.18, 0.50, sdf);
                            if h_cov > 0.004 {
                                self.blend_pixel(px, py, INK, alpha * 0.72 * h_cov);
                            }
                        }
                        let cov = smoothstep(0.50 - aa, 0.50 + aa, sdf);
                        if cov > 0.003 {
                            self.blend_pixel(px, py, rgb, alpha * cov);
                        }
                    }
                }
            }
            pen += face.advance(gid) * size_px;
            prev = Some(gid);
        }
        pen
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "centered text draw helper forwards baseline, scale, tracking, color, and halo toggle"
    )]
    pub(crate) fn draw_text_centered(
        &mut self,
        font: &UiFont,
        text: &str,
        cx: f32,
        y_baseline: f32,
        size_px: f32,
        tracking_px: f32,
        rgb: [u8; 3],
        alpha: f32,
        halo: bool,
    ) {
        let w = Self::measure_text(font, text, size_px, tracking_px);
        self.draw_text(
            font,
            text,
            cx - 0.5 * w,
            y_baseline,
            size_px,
            tracking_px,
            rgb,
            alpha,
            halo,
        );
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "right-aligned text draw helper forwards baseline, scale, tracking, color, and halo toggle"
    )]
    pub(crate) fn draw_text_right(
        &mut self,
        font: &UiFont,
        text: &str,
        x_right: f32,
        y_baseline: f32,
        size_px: f32,
        tracking_px: f32,
        rgb: [u8; 3],
        alpha: f32,
        halo: bool,
    ) {
        let w = Self::measure_text(font, text, size_px, tracking_px);
        self.draw_text(
            font,
            text,
            x_right - w,
            y_baseline,
            size_px,
            tracking_px,
            rgb,
            alpha,
            halo,
        );
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-5)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn sample_alpha_bilinear(rgba: &[u8], w: u32, h: u32, fx: f32, fy: f32) -> f32 {
    let x = (fx - 0.5).clamp(0.0, (w.saturating_sub(1)) as f32);
    let y = (fy - 0.5).clamp(0.0, (h.saturating_sub(1)) as f32);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(w.saturating_sub(1));
    let y1 = (y0 + 1).min(h.saturating_sub(1));
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let at = |ix: u32, iy: u32| f32::from(rgba[((iy * w + ix) * 4 + 3) as usize]) / 255.0;
    let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
    let bot = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
    top + (bot - top) * ty
}
