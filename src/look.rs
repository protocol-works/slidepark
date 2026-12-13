//! The shared post-processing look. Every zone and link starts from [`base`] and adjusts it,
//! so the whole route reads as one film.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

use relic::prelude::*;

/// The shared grade: AgX tone mapping, restrained bloom, SSAO, SMAA, fine grain and a soft
/// vignette. Exposure is `1.0`; set it per zone so mid-greys land mid-grey.
pub fn base() -> PostProcessConfig {
    PostProcessConfig::new()
        .with_tone_mapping(ToneMapping::AgX)
        .with_exposure(1.0)
        .with_bloom(
            BloomConfig::default()
                .with_threshold(1.0)
                .with_knee(0.5)
                .with_intensity(0.16),
        )
        .with_ssao(SsaoConfig::default().with_radius(0.5).with_intensity(1.0))
        .with_fxaa(false)
        .with_smaa(SmaaConfig::new())
        .with_film_grain(
            FilmGrainConfig::new()
                .with_intensity(0.008)
                .with_size_px(1.0),
        )
        .with_vignette(
            VignetteConfig::new()
                .with_intensity(0.3)
                .with_radius(0.5)
                .with_softness(0.6),
        )
}

/// Adds volumetric light shafts. They need a runtime light that casts a shadow: the scene's
/// directional light or a shadow-casting spot light. Baked-only lights form no shafts.
///
/// `density` is the haze per metre (`0.01` is clear air, `0.06` is dusty) and `intensity` the
/// brightness of the beams.
pub fn with_shafts(post: PostProcessConfig, intensity: f32, density: f32) -> PostProcessConfig {
    post.with_light_shafts(
        LightShaftConfig::new()
            .with_intensity(intensity)
            .with_density(density)
            .with_max_distance(30.0)
            .with_steps(40)
            .with_anisotropy(0.45),
    )
}

/// Adds screen-space reflections for wet floors and still water. Receivers ignore roughness and
/// normal maps (an engine limit), so keep it for surfaces that are smooth all over.
pub fn with_wet_reflections(post: PostProcessConfig, intensity: f32) -> PostProcessConfig {
    post.with_ssr(
        SsrConfig::new()
            .with_intensity(intensity)
            .with_max_distance(12.0)
            .with_max_roughness(0.45),
    )
}

/// Adds contact shadows towards the scene's key light, for small props that the shadow map is
/// too coarse to ground.
pub fn with_contact_shadows(post: PostProcessConfig) -> PostProcessConfig {
    post.with_contact_shadows(
        ContactShadowConfig::new()
            .with_max_distance(0.3)
            .with_intensity(0.6),
    )
}

/// The config actually sent to the renderer: `post` with its exposure scaled by the transition
/// `fade` (`1.0` is fully visible) and the grain re-seeded each frame.
pub fn for_frame(mut post: PostProcessConfig, fade: f32, frame: u32) -> PostProcessConfig {
    post.exposure *= fade.clamp(0.0, 1.0);
    post.film_grain.seed = frame;
    post
}
