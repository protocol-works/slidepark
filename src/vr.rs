//! VR headset configuration: dedicated presets and composable levers for standalone mobile VR
//! (Meta Quest 3) that adapt loaded scenes, textures, and stereo rendering without altering the
//! desktop or browser [`crate::quality::QualityPreset`] path.
//!
//! Apply [`VrConfig::apply_to_load_options`] before loading the [`crate::world::World`], then
//! call [`VrConfig::apply_to_world`] once the world finishes building so every zone and link
//! receives the same policy.

mod apply;
mod shaders;

use crate::assets::shrink::MOBILE_TEXELS;
use crate::quality::QualityPreset;
use crate::world::LoadOptions;

/// Default texel budget for non-color data maps on Quest 3 Performance (256 × 256).
pub const VR_DATA_TEXELS: u32 = 256 * 256;

/// Named VR headset presets, from highest frame rate to highest visual fidelity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VrPreset {
    /// Smooth / Quest 3S & 80 Hz target: `0.65` scale, 1× MSAA + single-pass `VK_KHR_multiview`,
    /// `40→80 Hz` AppSW, `aniso=8`, Direct AgX + `SHADER_F16`, glossy puddles, env-only water.
    Quest3Performance,
    /// Default Quest 3 profile: `0.72` scale (`~1210×1268`/eye) + `FFR HighTop`, 1× MSAA +
    /// single-pass `VK_KHR_multiview`, `45→90 Hz` AppSW, `aniso=8` (`lod_bias=-0.5`), Direct AgX +
    /// `SHADER_F16`, warm emissive-tinted foliage, sunbeams, dust motes, glossy puddles, 1-tap
    /// hardware PCF shadows, and VR-tuned procedural water/sea/tile shaders.
    Quest3Crisp,
    /// Balanced Quest 3 profile: 2× MSAA, graded AgX output, 2-cascade shadows, decals kept,
    /// lean shaders and glossy puddle fallbacks.
    Quest3Balanced,
    /// Closest to the desktop look on Quest 3 while still dropping VR-pathological passes
    /// (planar mirrors/water, screen-copy transmission, parallax, hex-tiling, depth prepass).
    Quest3Fidelity,
}

impl VrPreset {
    /// Every VR preset, fastest first.
    pub const ALL: [Self; 4] = [
        Self::Quest3Performance,
        Self::Quest3Crisp,
        Self::Quest3Balanced,
        Self::Quest3Fidelity,
    ];

    /// Short name used in `debug.slidepark.preset` and logs.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quest3Performance => "performance",
            Self::Quest3Crisp => "crisp",
            Self::Quest3Balanced => "balanced",
            Self::Quest3Fidelity => "fidelity",
        }
    }

    /// Parses a preset name (`performance`, `crisp`, `balanced`, `fidelity`, or `quest3-*` aliases).
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "performance" | "perf" | "quest3-performance" | "quest3_performance" => {
                Some(Self::Quest3Performance)
            }
            "crisp" | "sharp" | "quest3-crisp" | "quest3_crisp" => Some(Self::Quest3Crisp),
            "balanced" | "quest3-balanced" | "quest3_balanced" => Some(Self::Quest3Balanced),
            "fidelity" | "quality" | "quest3-fidelity" | "quest3_fidelity" => {
                Some(Self::Quest3Fidelity)
            }
            _ => None,
        }
    }

    /// The [`VrConfig`] for this preset.
    pub const fn config(self) -> VrConfig {
        match self {
            Self::Quest3Performance => VrConfig {
                render_scale: 0.65,
                msaa_samples: 1,
                depth_prepass: false,
                multiview: true,
                space_warp: true,
                foveation: VrFoveation::Medium,
                drs: true,
                finish: VrFinish::Direct,
                refresh_rate: Some(80.0),
                max_texels: Some(1024 * 1024),
                data_max_texels: Some(MOBILE_TEXELS),
                anisotropy: 8,
                texture_lod_bias: -0.5,
                parallax: false,
                detail_maps: false,
                hex_tiling: false,
                transmission: false,
                translucency: false,
                translucency_emissive_fallback: 0.14,
                clearcoat_wetness: false,
                lightmap_bilinear: true,
                mirrors: MirrorMode::GlossyFallback,
                water: WaterMode::EnvOnly,
                shadows: true,
                shadow_quality: VrShadowQuality::Low,
                shadow_atlas_size: 1024,
                max_csm_cascades: 1,
                cull_specular_only_lamps: true,
                sunbeam_sheets: 1,
                decal_overlays: false,
                dust_motes: 0.0,
                foliage_density: 0.55,
                foliage_shadows: false,
                simplify_micro_props: true,
                simplify_shaders: true,
            },
            Self::Quest3Crisp => VrConfig {
                render_scale: 0.72,
                msaa_samples: 1,
                depth_prepass: false,
                multiview: true,
                space_warp: true,
                foveation: VrFoveation::HighTop,
                drs: false,
                finish: VrFinish::Direct,
                refresh_rate: Some(90.0),
                max_texels: Some(1024 * 1024),
                data_max_texels: Some(MOBILE_TEXELS),
                anisotropy: 8,
                texture_lod_bias: -0.5,
                parallax: false,
                detail_maps: false,
                hex_tiling: false,
                transmission: false,
                translucency: false,
                translucency_emissive_fallback: 0.16,
                clearcoat_wetness: false,
                lightmap_bilinear: true,
                mirrors: MirrorMode::GlossyFallback,
                water: WaterMode::EnvOnly,
                shadows: true,
                shadow_quality: VrShadowQuality::Low,
                shadow_atlas_size: 1024,
                max_csm_cascades: 1,
                cull_specular_only_lamps: true,
                sunbeam_sheets: 2,
                decal_overlays: false,
                dust_motes: 0.65,
                foliage_density: 0.42,
                foliage_shadows: false,
                simplify_micro_props: true,
                simplify_shaders: true,
            },
            Self::Quest3Balanced => VrConfig {
                render_scale: 0.75,
                msaa_samples: 2,
                depth_prepass: false,
                multiview: true,
                space_warp: false,
                foveation: VrFoveation::Low,
                drs: false,
                finish: VrFinish::Graded(QualityPreset::Low),
                refresh_rate: Some(80.0),
                max_texels: Some(MOBILE_TEXELS),
                data_max_texels: Some(MOBILE_TEXELS),
                anisotropy: 4,
                texture_lod_bias: -0.5,
                parallax: false,
                detail_maps: false,
                hex_tiling: false,
                transmission: false,
                translucency: false,
                translucency_emissive_fallback: 0.16,
                clearcoat_wetness: false,
                lightmap_bilinear: true,
                mirrors: MirrorMode::GlossyFallback,
                water: WaterMode::EnvOnly,
                shadows: true,
                shadow_quality: VrShadowQuality::Medium,
                shadow_atlas_size: 2048,
                max_csm_cascades: 2,
                cull_specular_only_lamps: true,
                sunbeam_sheets: 1,
                decal_overlays: true,
                dust_motes: 0.5,
                foliage_density: 0.85,
                foliage_shadows: true,
                simplify_micro_props: false,
                simplify_shaders: true,
            },
            Self::Quest3Fidelity => VrConfig {
                render_scale: 0.85,
                msaa_samples: 4,
                depth_prepass: false,
                multiview: true,
                space_warp: false,
                foveation: VrFoveation::Off,
                drs: false,
                finish: VrFinish::Graded(QualityPreset::Low),
                refresh_rate: Some(72.0),
                max_texels: Some(MOBILE_TEXELS),
                data_max_texels: None,
                anisotropy: 4,
                texture_lod_bias: -0.5,
                parallax: false,
                detail_maps: true,
                hex_tiling: false,
                transmission: false,
                translucency: true,
                translucency_emissive_fallback: 0.0,
                clearcoat_wetness: true,
                lightmap_bilinear: true,
                mirrors: MirrorMode::GlossyFallback,
                water: WaterMode::EnvOnly,
                shadows: true,
                shadow_quality: VrShadowQuality::High,
                shadow_atlas_size: 4096,
                max_csm_cascades: 2,
                cull_specular_only_lamps: false,
                sunbeam_sheets: 2,
                decal_overlays: true,
                dust_motes: 1.0,
                foliage_density: 1.0,
                foliage_shadows: true,
                simplify_micro_props: false,
                simplify_shaders: false,
            },
        }
    }
}

/// How each eye's rendered scene is finished into the headset swapchain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VrFinish {
    /// Straight into the eye target with the renderer's built-in tone curve (lowest bandwidth).
    Direct,
    /// Into an HDR target, then through post-processing masked by this preset (without grain,
    /// vignette, SMAA, or TAA).
    Graded(QualityPreset),
}

impl VrFinish {
    /// Parses `direct`, `low`, `balanced`, or `high`.
    pub fn parse(name: &str) -> Option<Self> {
        let trimmed = name.trim();
        if trimmed.eq_ignore_ascii_case("direct") {
            Some(Self::Direct)
        } else {
            QualityPreset::parse(trimmed).map(Self::Graded)
        }
    }
}

/// How planar floor reflectors (`Reflector` nodes in Observatory and Depot) are handled in VR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MirrorMode {
    /// Keep the full planar reflection pass.
    Full,
    /// Hide the planar reflector and place a dark, low-roughness IBL-reflective puddle plane at
    /// its transform (zero extra scene passes).
    GlossyFallback,
    /// Hide planar reflectors completely.
    Off,
}

impl MirrorMode {
    /// Parses `full`, `glossy` / `fallback`, or `off`.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "full" | "planar" => Some(Self::Full),
            "glossy" | "fallback" | "ibl" => Some(Self::GlossyFallback),
            "off" | "none" => Some(Self::Off),
            _ => None,
        }
    }
}

/// How flooded water (`Water` in Greenhouse) is handled in VR.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterMode {
    /// Keep planar water reflection and shallow-water ripple simulation.
    Planar,
    /// Disable planar water reflection and ripple simulation, falling back to environment-map
    /// reflection and tinted silty water at zero extra scene passes.
    EnvOnly,
}

impl WaterMode {
    /// Parses `planar` / `full` or `env` / `env-only`.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "planar" | "full" => Some(Self::Planar),
            "env" | "env-only" | "env_only" | "off" => Some(Self::EnvOnly),
            _ => None,
        }
    }
}

/// Fixed Foveated Rendering (`XR_FB_foveation` / `VK_EXT_fragment_density_map`) level in VR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VrFoveation {
    /// Disabled (uniform 1:1 fragment density across the entire eye).
    #[default]
    Off,
    /// Subtle peripheral density reduction.
    Low,
    /// Balanced peripheral density reduction.
    Medium,
    /// Strong peripheral reduction with full 1:1 native center sweet spot.
    High,
    /// High peripheral reduction with upward-shifted sweet spot (`+5°`).
    HighTop,
}

impl VrFoveation {
    /// Parses `off`, `low`, `medium`, `high`, or `hightop`.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "off" | "none" | "0" | "false" => Some(Self::Off),
            "low" => Some(Self::Low),
            "medium" | "med" => Some(Self::Medium),
            "high" => Some(Self::High),
            "hightop" | "high_top" | "high-top" | "top" => Some(Self::HighTop),
            _ => None,
        }
    }
}

/// Shadow-map filtering quality in VR (maps to Relic's `ShadowQuality`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VrShadowQuality {
    /// 1-tap hardware bilinear PCF, no PCSS.
    Low,
    /// 4-tap rotated Poisson PCF, no PCSS.
    Medium,
    /// Full 9-tap Poisson PCF + PCSS blocker search.
    High,
}

impl VrShadowQuality {
    /// Parses `low`, `medium` / `med`, or `high`.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "low" | "1tap" => Some(Self::Low),
            "medium" | "med" | "4tap" => Some(Self::Medium),
            "high" | "full" => Some(Self::High),
            _ => None,
        }
    }
}

/// Composable VR headset configuration covering textures, materials, mirrors/water, shadows,
/// lights, transparent overdraw, and stereo render targets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VrConfig {
    /// Fraction of the headset's recommended eye resolution on each axis.
    pub render_scale: f32,
    /// MSAA sample count (`1`, `2`, or `4`).
    pub msaa_samples: u32,
    /// Depth pre-pass before main colour (`false` recommended on mobile TBDR GPUs).
    pub depth_prepass: bool,
    /// Use single-pass `VK_KHR_multiview` stereo when supported and compatible (`true` default).
    pub multiview: bool,
    /// Enable `XR_FB_space_warp` (Application SpaceWarp, 45→90 Hz synthesis).
    pub space_warp: bool,
    /// Hardware Fixed Foveated Rendering level (`VK_EXT_fragment_density_map`).
    pub foveation: VrFoveation,
    /// Enable hysteresis Dynamic Resolution Scaling (`image_rect` sub-viewport).
    pub drs: bool,
    /// Direct swapchain tone curve vs HDR post-processed composite.
    pub finish: VrFinish,
    /// Target headset display refresh rate in Hz (`None` keeps runtime default).
    pub refresh_rate: Option<f32>,
    /// Maximum texels for colour textures (`None` keeps full size).
    pub max_texels: Option<u32>,
    /// Optional tighter texel cap for data maps (`_normal`, `_roughness`, `_ao`, `_height`).
    pub data_max_texels: Option<u32>,
    /// Anisotropic filtering ratio (`1..=16`).
    pub anisotropy: u8,
    /// Mipmap LOD bias applied in VR shaders when `anisotropy >= 4` (`-0.5` sharpens ASTC mips at
    /// zero GPU cost; `0.0` disables).
    pub texture_lod_bias: f32,
    /// Keep parallax occlusion raymarching on stone/brick/setts.
    pub parallax: bool,
    /// Keep procedural fine-grain detail maps.
    pub detail_maps: bool,
    /// Keep 3-tap stochastic hex-tiling on floors and terrain.
    pub hex_tiling: bool,
    /// Keep screen-copy refractive transmission (Observatory slide tube).
    pub transmission: bool,
    /// Keep backlit foliage/fabric translucency (`FullPhysical` shader path).
    pub translucency: bool,
    /// Subtle emissive tint applied to translucent materials when `translucency` is `false` so
    /// backlit foliage stays warm on the lean shader path (`0.0` disables).
    pub translucency_emissive_fallback: f32,
    /// Keep clearcoat, wetness, sheen, glints, iridescence, and anisotropy lobes.
    pub clearcoat_wetness: bool,
    /// Use 1-tap bilinear lightmap filtering instead of 4-tap bicubic.
    pub lightmap_bilinear: bool,
    /// Planar floor mirror handling.
    pub mirrors: MirrorMode,
    /// Greenhouse water reflection handling.
    pub water: WaterMode,
    /// Whether runtime lights cast shadow maps.
    pub shadows: bool,
    /// Shadow-map PCF filtering tier (`Low` = 1-tap, `Medium` = 4-tap, `High` = 9-tap + PCSS).
    pub shadow_quality: VrShadowQuality,
    /// Shadow atlas dimension in texels (`1024`, `2048`, or `4096`).
    pub shadow_atlas_size: u32,
    /// Maximum CSM cascade count (`1..=4`).
    pub max_csm_cascades: u8,
    /// Cull specular-only point lights in Observatory and reduce moving lights in the tram car.
    pub cull_specular_only_lamps: bool,
    /// Number of overlapping additive sunbeam sheets kept in Observatory (`0..=3`).
    pub sunbeam_sheets: u8,
    /// Keep heavy full-room/full-hillside transparent decal overlays (`wall-grime`, `floor-dirt`,
    /// `ground-cover`).
    pub decal_overlays: bool,
    /// Density multiplier for dust motes / additive point clouds (`0.0..=1.0`).
    pub dust_motes: f32,
    /// Density multiplier for instanced cutout foliage (`0.25..=1.0`).
    pub foliage_density: f32,
    /// Whether alpha-cutout instanced foliage casts shadows into the shadow atlas.
    pub foliage_shadows: bool,
    /// Hide tiny high-instance micro-overlays (`seat-dust`, `seat-rips`, `seat-stuffing`).
    pub simplify_micro_props: bool,
    /// Rewrite procedural water/sea/caustic `ShaderMaterial` WGSL for mobile TBDR stereo GPUs.
    pub simplify_shaders: bool,
}

impl Default for VrConfig {
    fn default() -> Self {
        VrPreset::Quest3Balanced.config()
    }
}

impl VrConfig {
    /// Starts from a named [`VrPreset`].
    pub const fn from_preset(preset: VrPreset) -> Self {
        preset.config()
    }

    /// Sets per-axis render scale.
    #[must_use]
    pub const fn with_render_scale(mut self, scale: f32) -> Self {
        self.render_scale = scale;
        self
    }

    /// Sets MSAA sample count (`1`, `2`, or `4`).
    #[must_use]
    pub const fn with_msaa_samples(mut self, samples: u32) -> Self {
        self.msaa_samples = samples;
        self
    }

    /// Sets whether the depth pre-pass runs before colour.
    #[must_use]
    pub const fn with_depth_prepass(mut self, enabled: bool) -> Self {
        self.depth_prepass = enabled;
        self
    }

    /// Sets whether single-pass `VK_KHR_multiview` stereo is used when supported.
    #[must_use]
    pub const fn with_multiview(mut self, enabled: bool) -> Self {
        self.multiview = enabled;
        self
    }

    /// Sets whether `XR_FB_space_warp` (Application SpaceWarp) is enabled.
    #[must_use]
    pub const fn with_space_warp(mut self, enabled: bool) -> Self {
        self.space_warp = enabled;
        self
    }

    /// Sets the Fixed Foveated Rendering level.
    #[must_use]
    pub const fn with_foveation(mut self, foveation: VrFoveation) -> Self {
        self.foveation = foveation;
        self
    }

    /// Sets whether Dynamic Resolution Scaling is enabled.
    #[must_use]
    pub const fn with_drs(mut self, enabled: bool) -> Self {
        self.drs = enabled;
        self
    }

    /// Sets the stereo finish mode (`Direct` or `Graded`).
    #[must_use]
    pub const fn with_finish(mut self, finish: VrFinish) -> Self {
        self.finish = finish;
        self
    }

    /// Sets the requested display refresh rate in Hz.
    #[must_use]
    pub const fn with_refresh_rate(mut self, hz: Option<f32>) -> Self {
        self.refresh_rate = hz;
        self
    }

    /// Sets colour and data texture budgets and anisotropy.
    #[must_use]
    pub const fn with_textures(
        mut self,
        max_texels: Option<u32>,
        data_max_texels: Option<u32>,
        anisotropy: u8,
    ) -> Self {
        self.max_texels = max_texels;
        self.data_max_texels = data_max_texels;
        self.anisotropy = anisotropy;
        self
    }

    /// Sets mipmap LOD bias for VR texture sampling (`-2.0..=2.0`).
    #[must_use]
    pub const fn with_texture_lod_bias(mut self, bias: f32) -> Self {
        self.texture_lod_bias = bias;
        self
    }

    /// Sets planar floor mirror handling.
    #[must_use]
    pub const fn with_mirrors(mut self, mirrors: MirrorMode) -> Self {
        self.mirrors = mirrors;
        self
    }

    /// Sets flooded water reflection handling.
    #[must_use]
    pub const fn with_water(mut self, water: WaterMode) -> Self {
        self.water = water;
        self
    }

    /// Sets shadow casting and maximum CSM cascade count.
    #[must_use]
    pub const fn with_shadows(mut self, shadows: bool, max_csm_cascades: u8) -> Self {
        self.shadows = shadows;
        self.max_csm_cascades = max_csm_cascades;
        self
    }

    /// Sets the shadow-map filtering quality tier.
    #[must_use]
    pub const fn with_shadow_quality(mut self, quality: VrShadowQuality) -> Self {
        self.shadow_quality = quality;
        self
    }

    /// Sets the shadow atlas resolution in texels (`1024`, `2048`, or `4096`).
    #[must_use]
    pub const fn with_shadow_atlas_size(mut self, size: u32) -> Self {
        self.shadow_atlas_size = size;
        self
    }

    /// Sets sunbeam sheet count (`0..=3`), decal overlay toggle, and dust mote multiplier.
    #[must_use]
    pub const fn with_overdraw(
        mut self,
        sunbeam_sheets: u8,
        decal_overlays: bool,
        dust_motes: f32,
    ) -> Self {
        self.sunbeam_sheets = sunbeam_sheets;
        self.decal_overlays = decal_overlays;
        self.dust_motes = dust_motes;
        self
    }

    /// Sets whether procedural water/sea/caustic `ShaderMaterial`s use VR-tuned WGSL loops.
    #[must_use]
    pub const fn with_simplify_shaders(mut self, enabled: bool) -> Self {
        self.simplify_shaders = enabled;
        self
    }

    /// Configures `options` with this preset's texture budgets and anisotropy before loading.
    pub fn apply_to_load_options(&self, options: &mut LoadOptions) {
        options.max_texels = self.max_texels;
        options.data_max_texels = self.data_max_texels;
        options.anisotropy = self.anisotropy.clamp(1, 16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_parse_and_configure_load_options() {
        assert_eq!(
            VrPreset::parse("performance"),
            Some(VrPreset::Quest3Performance)
        );
        assert_eq!(VrPreset::parse("crisp"), Some(VrPreset::Quest3Crisp));
        assert_eq!(
            VrPreset::parse("Quest3-Balanced"),
            Some(VrPreset::Quest3Balanced)
        );
        assert_eq!(VrPreset::parse("fidelity"), Some(VrPreset::Quest3Fidelity));
        assert_eq!(VrPreset::parse("unknown"), None);

        let mut opts = LoadOptions::default();
        assert_eq!(opts.anisotropy, 8);
        assert_eq!(opts.max_texels, None);

        VrPreset::Quest3Performance
            .config()
            .apply_to_load_options(&mut opts);
        assert_eq!(opts.max_texels, Some(1024 * 1024));
        assert_eq!(opts.data_max_texels, Some(MOBILE_TEXELS));
        assert_eq!(opts.anisotropy, 8);
    }
}
