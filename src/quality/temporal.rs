//! Temporal anti-aliasing as the player sets it, and what a frame is drawn with: a preset's
//! settings under that choice.

use relic::prelude::{PostProcessConfig, SmaaConfig, TaaConfig};

#[cfg(test)]
use super::QualityPreset;
use super::QualitySettings;

/// Share of TAA's history a pixel keeps while it moves (Relic's default is `0.9`).
///
/// Riding a slide, the tube wall streams past a pixel or more a frame, and every frame the
/// history is resampled where it moved to, so a long history smears the wall's texture. Measured
/// on the first slide at Low with upscaling (gradient energy of the wall in motion, frames drawn
/// at 60 Hz): `0.9` kept 2.20, `0.75` 2.66, SMAA without TAA 2.57; the round opening's edge,
/// stepped on the low-resolution grid in motion, steps less too (0.96 to 0.77 pixels from row
/// to row). Still frames are unaffected: they average the whole jitter sequence either way.
pub const MOTION_FEEDBACK: f32 = 0.75;

/// Temporal anti-aliasing, as the pause panel's two switches set it. Upscaling is a way of
/// running TAA, so it cannot be on while TAA is off. The choice is the player's: presets and
/// the governor leave it alone, and each preset renders at the scale that suits it
/// ([`Rendering::render_scale`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TemporalAa {
    /// SMAA on each frame alone.
    Off,
    /// TAA at the render scale, stretched to the view like any other frame.
    Native,
    /// TAA rebuilding the view's full resolution from a lower render scale.
    #[default]
    Upscaled,
}

impl TemporalAa {
    /// Every mode, in the order `--taa` and the tests name them.
    pub const ALL: [Self; 3] = [Self::Off, Self::Native, Self::Upscaled];

    /// The mode's name for `--taa` and the page's `?taa=`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Native => "native",
            Self::Upscaled => "upscaled",
        }
    }

    /// Reads a mode name as [`Self::label`] spells it.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.label().eq_ignore_ascii_case(name.trim()))
    }

    /// The TAA switch is on.
    pub const fn taa(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// The upscaling switch is on.
    pub const fn upscaling(self) -> bool {
        matches!(self, Self::Upscaled)
    }

    /// The TAA switch flipped: on at native resolution, or off, taking upscaling with it.
    #[must_use]
    pub const fn toggle_taa(self) -> Self {
        match self {
            Self::Off => Self::Native,
            Self::Native | Self::Upscaled => Self::Off,
        }
    }

    /// The upscaling switch flipped: on turns TAA on too, off leaves TAA on at native
    /// resolution.
    #[must_use]
    pub const fn toggle_upscaling(self) -> Self {
        match self {
            Self::Off | Self::Native => Self::Upscaled,
            Self::Upscaled => Self::Native,
        }
    }

    /// `post` anti-aliased as this asks. With TAA on, SMAA and FXAA go off: TAA already
    /// resolves the edges, and either would only soften its image. `Off` leaves `post` alone.
    /// TAA keeps [`MOTION_FEEDBACK`] of its history while the view moves.
    pub fn apply(self, post: PostProcessConfig) -> PostProcessConfig {
        if !self.taa() {
            return post;
        }
        post.with_fxaa(false)
            .with_smaa(SmaaConfig::new().with_enabled(false))
            .with_taa(
                TaaConfig::new()
                    .with_feedback(MOTION_FEEDBACK)
                    .with_upscaling(self.upscaling()),
            )
    }
}

/// What one frame is drawn with: a preset's settings under the player's [`TemporalAa`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rendering {
    /// The preset's settings.
    pub settings: QualitySettings,
    /// How edges are smoothed.
    pub temporal: TemporalAa,
}

impl Rendering {
    /// `preset` drawn with `temporal`.
    #[cfg(test)]
    pub const fn of(preset: QualityPreset, temporal: TemporalAa) -> Self {
        Self {
            settings: preset.settings(),
            temporal,
        }
    }

    /// Fraction of the pixel budget the scene renders at, on each axis.
    pub const fn render_scale(&self) -> f32 {
        if self.temporal.upscaling() {
            self.settings.upscaled_scale
        } else {
            self.settings.render_scale
        }
    }

    /// MSAA samples for the scene pass.
    pub const fn samples(&self) -> u32 {
        if self.settings.msaa && !self.temporal.taa() {
            4
        } else {
            1
        }
    }

    /// A scene's `post` as this frame draws it: the effects the preset switches off removed,
    /// anti-aliased as [`Self::temporal`] asks.
    pub fn post(&self, post: PostProcessConfig) -> PostProcessConfig {
        self.temporal.apply(self.settings.mask(post))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switches_keep_upscaling_a_way_of_running_taa() {
        use TemporalAa::{Native, Off, Upscaled};
        assert_eq!(Off.toggle_taa(), Native);
        assert_eq!(Native.toggle_taa(), Off);
        // TAA off takes upscaling with it; upscaling on brings TAA.
        assert_eq!(Upscaled.toggle_taa(), Off);
        assert_eq!(Off.toggle_upscaling(), Upscaled);
        assert_eq!(Native.toggle_upscaling(), Upscaled);
        assert_eq!(Upscaled.toggle_upscaling(), Native);
        for mode in TemporalAa::ALL {
            assert!(!mode.upscaling() || mode.taa());
            assert_eq!(TemporalAa::parse(mode.label()), Some(mode));
        }
        assert_eq!(TemporalAa::parse("on"), None);
        assert_eq!(TemporalAa::default(), Upscaled);
    }

    #[test]
    fn taa_replaces_smaa_and_upscaling_renders_fewer_pixels() {
        let scene = crate::look::base();
        for preset in QualityPreset::ALL {
            let off = Rendering::of(preset, TemporalAa::Off);
            let native = Rendering::of(preset, TemporalAa::Native);
            let upscaled = Rendering::of(preset, TemporalAa::Upscaled);
            // Off is the look as it was: SMAA, no TAA, the preset's own scale and MSAA.
            let post = off.post(scene);
            assert!(post.smaa.enabled && !post.taa.enabled);
            assert_eq!(post, preset.settings().mask(scene));
            assert_eq!(off.render_scale(), preset.settings().render_scale);
            assert_eq!(off.samples(), if preset.settings().msaa { 4 } else { 1 });
            // TAA instead of SMAA and FXAA, without MSAA, which it makes redundant.
            for (rendering, upscales) in [(native, false), (upscaled, true)] {
                let post = rendering.post(scene);
                assert!(post.taa.enabled && !post.smaa.enabled && !post.fxaa);
                assert_eq!(post.taa.upscale, upscales);
                assert_eq!(post.taa.feedback, MOTION_FEEDBACK);
                assert_eq!(rendering.samples(), 1);
                // Everything else is the preset's.
                assert_eq!(post.bloom, off.post(scene).bloom);
                assert_eq!(post.ssao, off.post(scene).ssao);
            }
            assert_eq!(native.render_scale(), off.render_scale());
            assert!(upscaled.render_scale() <= native.render_scale());
        }
        // Upscaled from half and two thirds, where the stretch drew 60 and 80 percent.
        let scale = |preset| Rendering::of(preset, TemporalAa::Upscaled).render_scale();
        assert_eq!(scale(QualityPreset::Low), 0.5);
        assert_eq!(scale(QualityPreset::Balanced), 0.67);
        assert_eq!(scale(QualityPreset::High), 1.0);
    }
}
