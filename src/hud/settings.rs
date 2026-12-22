//! User-configurable graphics, control, and audio settings and the Rune Settings Overlay view.

use relic::prelude::{PostProcessConfig, SmaaConfig, TaaConfig};
use rune::{El, col, el, row, text};

use crate::app::shell::Host;
use crate::hud::Layout;
use crate::hud::model::{QualityView, SettingsView};
use crate::hud::narration;
use crate::hud::overlay::{QUALITY_CHOICES, QUALITY_KEYS, TEMPORAL_KEYS, TEMPORAL_TOGGLES};
use crate::hud::theme::{SETTLE, body, brass, cream, enamel, ink, label, sign, verdigris};
use crate::hud_state::Narration;
use crate::quality::{MOTION_FEEDBACK, QualityPreset, QualitySettings, Rendering, TemporalAa};

/// Default vertical field of view in degrees (matches `player::FOV_Y = 1.082 rad`).
pub const DEFAULT_FOV_DEG: f32 = 62.0;
/// Minimum vertical field of view in degrees.
pub const MIN_FOV_DEG: f32 = 60.0;
/// Maximum vertical field of view in degrees.
pub const MAX_FOV_DEG: f32 = 100.0;

/// Minimum mouse sensitivity multiplier.
pub const MIN_SENSITIVITY: f32 = 0.25;
/// Maximum mouse sensitivity multiplier.
pub const MAX_SENSITIVITY: f32 = 2.50;

/// Render-scale choices offered in the Settings Overlay.
pub const RENDER_SCALES: [f32; 4] = [0.50, 0.67, 0.85, 1.00];

const LEFT_COL_W: f32 = 352.0;
const RIGHT_COL_W: f32 = 313.0;
const COL_GAP: f32 = 22.0;
const DIVIDER_W: f32 = 1.0;

/// Exact width of [`settings_body`], used by the pause panel to keep left and right padding equal.
pub const SETTINGS_BODY_W: f32 = LEFT_COL_W + COL_GAP + DIVIDER_W + COL_GAP + RIGHT_COL_W;

/// Active tab inside the pause / settings overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PauseTab {
    /// Live graphics, controls, and audio settings.
    #[default]
    Settings,
    /// Keyboard, controller, or touch control reference.
    Controls,
}

/// Anti-aliasing mode selectable in the Settings Overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AaMode {
    /// No post-process anti-aliasing.
    Off,
    /// Fast approximate anti-aliasing.
    Fxaa,
    /// Subpixel morphological anti-aliasing.
    Smaa,
    /// Temporal anti-aliasing.
    Taa,
}

impl AaMode {
    /// All modes in display order.
    pub const ALL: [Self; 4] = [Self::Off, Self::Fxaa, Self::Smaa, Self::Taa];

    /// Short uppercase-ready label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Fxaa => "FXAA",
            Self::Smaa => "SMAA",
            Self::Taa => "TAA",
        }
    }
}

/// Live user settings owned by [`crate::app::shell::Shell`].
///
/// `None` on a graphics override means "follow the active [`QualityPreset`] / [`TemporalAa`]".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserSettings {
    /// Explicit anti-aliasing override, or `None` to follow [`TemporalAa`].
    pub aa: Option<AaMode>,
    /// Explicit render-scale override in `0.5..=1.0`, or `None` to follow the active preset.
    pub render_scale: Option<f32>,
    /// Explicit SSAO / VBGI override (`None` = preset default).
    pub ssao_vbgi: Option<bool>,
    /// Explicit wet-floor SSR override (`None` = preset default).
    pub ssr: Option<bool>,
    /// Explicit volumetric light-shafts override (`None` = preset default).
    pub light_shafts: Option<bool>,
    /// Explicit bloom override (`None` = preset default).
    pub bloom: Option<bool>,
    /// Film grain and subtle lens vignette.
    pub grain_vignette: bool,
    /// Vertical field of view in degrees (`60..=100`).
    pub fov_deg: f32,
    /// Mouse-look sensitivity multiplier (`0.25..=2.50`).
    pub mouse_sensitivity: f32,
    /// Invert vertical mouse look.
    pub invert_y: bool,
    /// Master audio volume (`0.0..=1.0`).
    pub volume: f32,
    /// What the player wants of the narrator.
    pub narration: Narration,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            aa: None,
            render_scale: None,
            ssao_vbgi: None,
            ssr: None,
            light_shafts: None,
            bloom: None,
            grain_vignette: true,
            fov_deg: DEFAULT_FOV_DEG,
            mouse_sensitivity: 1.0,
            invert_y: false,
            volume: 1.0,
            narration: Narration::default(),
        }
    }
}

impl UserSettings {
    /// Clears per-feature graphics overrides when the player chooses a quality preset.
    pub fn reset_graphics_overrides(&mut self) {
        self.aa = None;
        self.render_scale = None;
        self.ssao_vbgi = None;
        self.ssr = None;
        self.light_shafts = None;
        self.bloom = None;
    }

    /// Resolved anti-aliasing mode given `temporal`.
    pub const fn effective_aa(&self, temporal: TemporalAa) -> AaMode {
        match self.aa {
            Some(mode) => mode,
            None if temporal.taa() => AaMode::Taa,
            None => AaMode::Smaa,
        }
    }

    /// Resolved render scale given `rendering`.
    pub const fn effective_render_scale(&self, rendering: &Rendering) -> f32 {
        match self.render_scale {
            Some(scale) => scale,
            None => rendering.render_scale(),
        }
    }

    /// Resolved SSAO / VBGI state given `settings`.
    pub const fn effective_ssao_vbgi(&self, settings: &QualitySettings) -> bool {
        match self.ssao_vbgi {
            Some(on) => on,
            None => settings.ssao,
        }
    }

    /// Resolved wet-floor SSR state given `settings`.
    pub const fn effective_ssr(&self, settings: &QualitySettings) -> bool {
        match self.ssr {
            Some(on) => on,
            None => settings.ssr,
        }
    }

    /// Resolved light-shafts state given `settings`.
    pub const fn effective_light_shafts(&self, settings: &QualitySettings) -> bool {
        match self.light_shafts {
            Some(on) => on,
            None => settings.light_shafts,
        }
    }

    /// Resolved bloom state given `settings`.
    pub const fn effective_bloom(&self, settings: &QualitySettings) -> bool {
        match self.bloom {
            Some(on) => on,
            None => settings.bloom,
        }
    }

    /// Applies user graphics overrides on top of the scene's `post` and active `rendering`.
    pub fn apply_post(
        &self,
        mut post: PostProcessConfig,
        rendering: &Rendering,
    ) -> PostProcessConfig {
        let mut settings = rendering.settings;
        if let Some(on) = self.ssao_vbgi {
            settings.ssao = on;
            settings.vbgi = on;
        }
        if let Some(on) = self.ssr {
            settings.ssr = on;
        }
        if let Some(on) = self.light_shafts {
            settings.light_shafts = on;
        }
        if let Some(on) = self.bloom {
            settings.bloom = on;
        }
        post = settings.mask(post);
        if !self.grain_vignette {
            post.film_grain.enabled = false;
            post.vignette.enabled = false;
        }
        match self.effective_aa(rendering.temporal) {
            AaMode::Off => post
                .with_fxaa(false)
                .with_smaa(SmaaConfig::new().with_enabled(false))
                .with_taa(TaaConfig::disabled()),
            AaMode::Fxaa => post
                .with_fxaa(true)
                .with_smaa(SmaaConfig::new().with_enabled(false))
                .with_taa(TaaConfig::disabled()),
            AaMode::Smaa => post
                .with_fxaa(false)
                .with_smaa(SmaaConfig::new())
                .with_taa(TaaConfig::disabled()),
            AaMode::Taa => post
                .with_fxaa(false)
                .with_smaa(SmaaConfig::new().with_enabled(false))
                .with_taa(
                    TaaConfig::new()
                        .with_feedback(MOTION_FEEDBACK)
                        .with_upscaling(rendering.temporal.upscaling()),
                ),
        }
    }
}

fn section_header(title: &'static str, note: &'static str) -> El {
    row()
        .justify_between()
        .items_center()
        .child(text(title).font(label(9.5)).color(brass(1.0)))
        .child(text(note).font(body(10.5, 420.0)).color(cream(0.58)))
}

pub(super) fn pill_button<H: Host>(
    key: &'static str,
    words: &'static str,
    width: f32,
    height: f32,
    chosen: bool,
    active: bool,
    on_press: impl Fn(&mut H) + 'static,
) -> El {
    let face = row()
        .key(key)
        .h(height)
        .w(width)
        .center()
        .radius(3.0)
        .focusable(true)
        .role("button")
        .label(words)
        .press_scale(0.97)
        .focus_ring(2.0, 2.0, verdigris(1.0))
        .motion(SETTLE)
        .on_press(on_press);
    let lettering = text(words.to_uppercase()).font(sign(9.5, 700.0));
    if chosen {
        face.fill(cream(0.96))
            .border(1.0, brass(1.0))
            .child(lettering.color(enamel(1.0)))
    } else {
        face.fill(ink(0.0))
            .hover_fill(cream(0.1))
            .border(1.0, brass(if active { 1.0 } else { 0.45 }))
            .hover_border(brass(1.0))
            .child(lettering.color(cream(0.92)))
    }
}

fn lamp_toggle<H: Host>(
    key: &'static str,
    words: &'static str,
    width: f32,
    height: f32,
    on: bool,
    on_press: impl Fn(&mut H) + 'static,
) -> El {
    let face = row()
        .key(key)
        .h(height)
        .w(width)
        .center()
        .gap(7.0)
        .radius(3.0)
        .focusable(true)
        .role("button")
        .label(words)
        .press_scale(0.97)
        .focus_ring(2.0, 2.0, verdigris(1.0))
        .motion(SETTLE)
        .on_press(on_press);
    let lamp = el()
        .size(7.0, 7.0)
        .radius(3.5)
        .fill(if on { verdigris(1.0) } else { ink(0.0) })
        .border(1.0, if on { verdigris(1.0) } else { cream(0.5) });
    let lettering = text(words.to_uppercase()).font(sign(9.0, 700.0));
    let face = face.child(lamp);
    if on {
        face.fill(cream(0.12))
            .border(1.0, brass(1.0))
            .child(lettering.color(cream(1.0)))
    } else {
        face.fill(ink(0.0))
            .hover_fill(cream(0.1))
            .border(1.0, brass(0.45))
            .hover_border(brass(1.0))
            .child(lettering.color(cream(0.72)))
    }
}

#[allow(clippy::too_many_arguments)]
fn stepped_slider<H: Host>(
    key_dec: &'static str,
    key_inc: &'static str,
    title: &'static str,
    readout: String,
    fraction: f32,
    width: f32,
    height: f32,
    on_dec: impl Fn(&mut H) + 'static,
    on_inc: impl Fn(&mut H) + 'static,
) -> El {
    let frac = fraction.clamp(0.0, 1.0);
    let track_w = (width - height * 2.0 - 16.0).max(40.0);
    let fill_w = ((track_w - 2.0) * frac).max(0.0);
    let step_btn = |key: &'static str, glyph: &'static str, action: Box<dyn Fn(&mut H)>| {
        row()
            .key(key)
            .size(height, height)
            .center()
            .radius(3.0)
            .focusable(true)
            .role("button")
            .label(glyph)
            .press_scale(0.95)
            .focus_ring(2.0, 2.0, verdigris(1.0))
            .fill(ink(0.0))
            .hover_fill(cream(0.12))
            .border(1.0, brass(0.5))
            .hover_border(brass(1.0))
            .motion(SETTLE)
            .on_press(move |h: &mut H| action(h))
            .child(text(glyph).font(sign(13.0, 700.0)).color(cream(0.95)))
    };
    let track = el()
        .w(track_w)
        .h(8.0)
        .radius(4.0)
        .fill(ink(0.55))
        .border(1.0, brass(0.5))
        .padding(1.0)
        .child(el().h_full().w(fill_w).radius(3.0).fill(verdigris(0.95)));
    col()
        .gap(5.0)
        .child(
            row()
                .justify_between()
                .items_center()
                .child(text(title).font(body(12.0, 480.0)).color(cream(0.9)))
                .child(text(readout).font(label(10.0)).color(brass(1.0))),
        )
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(step_btn(key_dec, "−", Box::new(on_dec)))
                .child(track)
                .child(step_btn(key_inc, "+", Box::new(on_inc))),
        )
}

/// The two-column Settings tab inside the pause overlay: Graphics on the left,
/// Controls & Audio on the right.
pub fn settings_body<H: Host>(
    quality: &QualityView,
    settings: &SettingsView,
    touch: bool,
    layout: &Layout,
) -> El {
    let compact = layout.compact;
    let row_h = if compact {
        22.0
    } else if touch {
        layout.thumb(28.0)
    } else {
        28.0
    };
    let gap_y = if compact { 4.0 } else { 8.0 };
    let right_gap = if compact { 5.0 } else { 10.0 };
    let half_w = 173.0;
    let quarter_w = 83.5;

    // 1. Quality presets (preserves QUALITY_KEYS for pad/tests).
    let preset_row = row().gap(6.0).children((0..QUALITY_KEYS.len()).map(|i| {
        let words = QUALITY_CHOICES[i].map_or("Auto", QualityPreset::label);
        let choice = QUALITY_CHOICES[i];
        let chosen = match choice {
            None => quality.auto,
            Some(preset) => !quality.auto && quality.active == Some(preset),
        };
        let active = quality.auto && choice.is_some_and(|p| quality.active == Some(p));
        pill_button::<H>(
            QUALITY_KEYS[i],
            words,
            quarter_w,
            row_h,
            chosen,
            active,
            move |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.choose_quality(choice);
                }
            },
        )
    }));

    // 2. Temporal AA switches (preserves TEMPORAL_KEYS for pad/tests).
    let temporal_row = row().gap(6.0).children((0..TEMPORAL_KEYS.len()).map(|i| {
        let (words, on) = match i {
            0 => ("TAA", quality.temporal.taa()),
            _ => ("Upscaling", quality.temporal.upscaling()),
        };
        let toggle = TEMPORAL_TOGGLES[i];
        lamp_toggle::<H>(
            TEMPORAL_KEYS[i],
            words,
            half_w,
            row_h,
            on,
            move |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.set_temporal(toggle(s.temporal()));
                }
            },
        )
    }));

    // 3. Anti-aliasing mode (Off / FXAA / SMAA / TAA).
    const AA_KEYS: [&str; 4] = ["set-aa-off", "set-aa-fxaa", "set-aa-smaa", "set-aa-taa"];
    let aa_row = row()
        .gap(6.0)
        .children(AaMode::ALL.iter().enumerate().map(|(i, &mode)| {
            pill_button::<H>(
                AA_KEYS[i],
                mode.label(),
                quarter_w,
                row_h,
                settings.aa == mode,
                false,
                move |h: &mut H| {
                    if let Some(s) = h.shell_mut() {
                        s.set_aa_mode(mode);
                    }
                },
            )
        }));

    // 4. Render scale (50% / 67% / 85% / 100%).
    const SCALE_KEYS: [&str; 4] = [
        "set-scale-50",
        "set-scale-67",
        "set-scale-85",
        "set-scale-100",
    ];
    const SCALE_LABELS: [&str; 4] = ["50%", "67%", "85%", "100%"];
    let scale_row = row()
        .gap(6.0)
        .children(RENDER_SCALES.iter().enumerate().map(|(i, &scale)| {
            let chosen = (settings.render_scale - scale).abs() < 0.04;
            pill_button::<H>(
                SCALE_KEYS[i],
                SCALE_LABELS[i],
                quarter_w,
                row_h,
                chosen,
                false,
                move |h: &mut H| {
                    if let Some(s) = h.shell_mut() {
                        s.set_render_scale(scale);
                    }
                },
            )
        }));

    // 5. Feature toggles.
    let fx_row_1 = row()
        .gap(6.0)
        .child(lamp_toggle::<H>(
            "set-ssao",
            "SSAO / VBGI",
            half_w,
            row_h,
            settings.ssao_vbgi,
            |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.toggle_ssao_vbgi();
                }
            },
        ))
        .child(lamp_toggle::<H>(
            "set-ssr",
            "Wet Floor SSR",
            half_w,
            row_h,
            settings.ssr,
            |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.toggle_ssr();
                }
            },
        ));
    let fx_row_2 = row()
        .gap(6.0)
        .child(lamp_toggle::<H>(
            "set-shafts",
            "Light Shafts",
            half_w,
            row_h,
            settings.light_shafts,
            |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.toggle_light_shafts();
                }
            },
        ))
        .child(lamp_toggle::<H>(
            "set-bloom",
            "Bloom",
            half_w,
            row_h,
            settings.bloom,
            |h: &mut H| {
                if let Some(s) = h.shell_mut() {
                    s.toggle_bloom();
                }
            },
        ));
    let fx_row_3 = lamp_toggle::<H>(
        "set-grain",
        "Film Grain & Vignette",
        LEFT_COL_W,
        row_h,
        settings.grain_vignette,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.toggle_grain_vignette();
            }
        },
    );

    // 6. Field of View slider (60..=100°).
    let fov_slider = stepped_slider::<H>(
        "set-fov-dec",
        "set-fov-inc",
        "Field of View",
        format!("{:.0}°", settings.fov_deg),
        (settings.fov_deg - MIN_FOV_DEG) / (MAX_FOV_DEG - MIN_FOV_DEG),
        LEFT_COL_W,
        row_h,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_fov(-2.0);
            }
        },
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_fov(2.0);
            }
        },
    );

    let (w, h) = quality.render;
    let mut device_line = if quality.device.is_empty() {
        String::from("Detecting the GPU")
    } else {
        quality.device.clone()
    };
    if w > 0 && h > 0 {
        device_line.push_str(&format!(" · {w} × {h}"));
        if quality.temporal.upscaling() && quality.upscaled_to != (w, h) {
            let (uw, uh) = quality.upscaled_to;
            device_line.push_str(&format!(" → {uw} × {uh}"));
        }
    }

    let graphics_col = col()
        .w(LEFT_COL_W)
        .gap(gap_y)
        .child(section_header(
            "GRAPHICS",
            if quality.auto {
                "auto preset"
            } else {
                "custom"
            },
        ))
        .child(preset_row)
        .child(temporal_row)
        .child(section_header("ANTI-ALIASING", ""))
        .child(aa_row)
        .child(section_header("RENDER SCALE", ""))
        .child(scale_row)
        .child(section_header("EFFECTS", ""))
        .child(fx_row_1)
        .child(fx_row_2)
        .child(fx_row_3)
        .child(fov_slider)
        .child(text(device_line).font(body(11.0, 420.0)).color(cream(0.65)));

    // Right column: Controls & Audio.
    let sens_slider = stepped_slider::<H>(
        "set-sens-dec",
        "set-sens-inc",
        "Mouse Sensitivity",
        format!("{:.2}×", settings.mouse_sensitivity),
        (settings.mouse_sensitivity - MIN_SENSITIVITY) / (MAX_SENSITIVITY - MIN_SENSITIVITY),
        RIGHT_COL_W,
        row_h,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_mouse_sensitivity(-0.15);
            }
        },
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_mouse_sensitivity(0.15);
            }
        },
    );

    let vol_slider = stepped_slider::<H>(
        "set-vol-dec",
        "set-vol-inc",
        "Master Volume",
        format!("{:.0}%", settings.volume * 100.0),
        settings.volume,
        RIGHT_COL_W,
        row_h,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_volume(-0.10);
            }
        },
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.adjust_volume(0.10);
            }
        },
    );

    let invert_btn = lamp_toggle::<H>(
        "set-invert-y",
        "Invert Y-Axis",
        RIGHT_COL_W,
        row_h,
        settings.invert_y,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.toggle_invert_y();
            }
        },
    );

    let mute_btn = lamp_toggle::<H>(
        "set-mute",
        if settings.muted {
            "Audio Muted (M)"
        } else {
            "Audio Enabled (M)"
        },
        RIGHT_COL_W,
        row_h,
        !settings.muted,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.toggle_mute();
            }
        },
    );

    let stats_btn = lamp_toggle::<H>(
        "set-stats",
        "Perf Overlay / Timings (F1)",
        RIGHT_COL_W,
        row_h,
        settings.stats,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.toggle_stats();
            }
        },
    );

    let reset_btn = pill_button::<H>(
        "set-reset",
        "Reset Defaults",
        RIGHT_COL_W,
        row_h,
        false,
        false,
        |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.reset_settings();
            }
        },
    );

    let controls_audio_col = col()
        .w(RIGHT_COL_W)
        .gap(right_gap)
        .child(section_header("CONTROLS", ""))
        .child(sens_slider)
        .child(invert_btn)
        .child(el().h(1.0).fill(brass(0.25)))
        .child(section_header("AUDIO", ""))
        .child(mute_btn)
        .child(vol_slider)
        .child(section_header("NARRATOR", "N"))
        .child(narration::choices::<H>(
            settings.narration,
            RIGHT_COL_W,
            row_h,
        ))
        .child(el().h(1.0).fill(brass(0.25)))
        .child(section_header("DISPLAY", ""))
        .child(stats_btn)
        .child(el().h(1.0).fill(brass(0.25)))
        .child(reset_btn);

    row()
        .w(SETTINGS_BODY_W)
        .gap(COL_GAP)
        .child(graphics_col)
        .child(el().w(DIVIDER_W).h_full().fill(brass(0.3)))
        .child(controls_audio_col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_settings_overrides_apply_cleanly_to_post_and_scale() {
        let base = crate::look::with_wet_reflections(crate::look::base(), 0.35);
        let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
        let mut s = UserSettings::default();

        // Default follows preset & TAA.
        let p = s.apply_post(base, &rendering);
        assert!(p.taa.enabled && !p.fxaa && !p.smaa.enabled);
        assert!(p.ssao.enabled && p.ssao.vbgi && p.ssr.enabled && p.bloom.enabled);
        assert!(p.film_grain.enabled && p.vignette.enabled);
        assert_eq!(s.effective_render_scale(&rendering), 1.0);

        // Explicit overrides take effect immediately.
        s.aa = Some(AaMode::Fxaa);
        s.render_scale = Some(0.67);
        s.ssao_vbgi = Some(false);
        s.ssr = Some(false);
        s.bloom = Some(false);
        s.grain_vignette = false;
        let p = s.apply_post(base, &rendering);
        assert!(p.fxaa && !p.taa.enabled && !p.smaa.enabled);
        assert!(!p.ssao.enabled && !p.ssao.vbgi && !p.ssr.enabled && !p.bloom.enabled);
        assert!(!p.film_grain.enabled && !p.vignette.enabled);
        assert!((s.effective_render_scale(&rendering) - 0.67).abs() < 1e-6);
    }
}
