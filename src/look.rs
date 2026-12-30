//! The shared post-processing look. Every zone and link starts from [`base`] and adjusts it,
//! so the whole route reads as one film.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

use relic::prelude::*;

use crate::goggles::{Goggles, View};

/// The contrast of the film of 1936 where a room does not ask for another.
pub const FILM_CONTRAST: f32 = 1.35;

/// The same on a ride, where light and dark go by so fast that harder ones would flicker.
pub const RIDE_CONTRAST: f32 = 1.05;

/// The shared grade: AgX tone mapping, restrained bloom, SSAO, subtle contact shadows, SMAA,
/// fine grain and a soft vignette. Exposure is `1.0`; set it per zone so mid-greys land mid-grey.
pub fn base() -> PostProcessConfig {
    PostProcessConfig::new()
        .with_hdr_compact(true)
        .with_tone_mapping(ToneMapping::AgX)
        .with_exposure(1.0)
        .with_bloom(
            BloomConfig::default()
                .with_threshold(1.0)
                .with_knee(0.5)
                .with_intensity(0.16),
        )
        .with_lens_flare(
            LensFlareConfig::new()
                .with_intensity(0.055)
                .with_threshold(2.6)
                .with_ghost_count(3)
                .with_chromatic_distortion(0.35)
                .with_anamorphic_stretch(0.45),
        )
        .with_ssao(
            SsaoConfig::default()
                .with_radius(0.5)
                .with_intensity(1.0)
                .with_half_res(true)
                .with_temporal(true)
                .with_vbgi(true)
                .with_gi_intensity(0.65),
        )
        .with_contact_shadows(
            ContactShadowConfig::new()
                .with_max_distance(0.28)
                .with_intensity(0.45),
        )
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
            .with_steps(24)
            .with_temporal(true)
            .with_anisotropy(0.45),
    )
}

/// Adds roughness- and normal-map-aware stochastic temporal screen-space reflections for wet
/// floors, puddles and damp masonry.
pub fn with_wet_reflections(post: PostProcessConfig, intensity: f32) -> PostProcessConfig {
    post.with_ssr(
        SsrConfig::new()
            .with_intensity(intensity)
            .with_max_distance(12.0)
            .with_max_roughness(0.38)
            .with_temporal(true),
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

/// The share of the way to either side of the exchange on which no effect of a scene's own is
/// left: more than the fastest ride covers in a frame.
const EXCHANGE: f32 = 0.2;

/// The look part of the way from a zone's to a link's, for the stretch in which one scene is
/// exchanged for the other: `k` is `0.0` in the zone, `1.0` on the ride and `0.5` at the
/// moment of the exchange.
///
/// Exposure, bloom, grain and vignette move steadily from one to the other, like an eye
/// adapting. What depends on a scene's own lights (shafts, flares, reflections, contact
/// shadows), on the pictures before this one (ambient occlusion and its bounce) and on the lens
/// (blur) fades out before the exchange and the other scene's fades in after it, so that at the
/// exchange both scenes are drawn alike.
pub fn between(zone: &PostProcessConfig, link: &PostProcessConfig, k: f32) -> PostProcessConfig {
    let k = k.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    // The side the picture is on, and how much of its own effects is left.
    let side = if k < 0.5 { zone } else { link };
    // The exchange falls on a frame, not on the middle to the millimetre.
    let own = (((2.0 * k - 1.0).abs() - EXCHANGE) / (1.0 - EXCHANGE)).max(0.0);
    let mut post = *side;
    post.exposure = mix(zone.exposure, link.exposure);

    // An effect that is off counts as the other side's at no strength.
    let level = |on: bool, value: f32| if on { value } else { 0.0 };
    let bloom = |c: &BloomConfig| {
        if c.enabled {
            *c
        } else {
            *other_bloom(zone, link, c)
        }
    };
    let (zb, lb) = (bloom(&zone.bloom), bloom(&link.bloom));
    post.bloom.enabled = zone.bloom.enabled || link.bloom.enabled;
    post.bloom.threshold = mix(zb.threshold, lb.threshold);
    post.bloom.knee = mix(zb.knee, lb.knee);
    post.bloom.radius = mix(zb.radius, lb.radius);
    post.bloom.intensity = mix(
        level(zone.bloom.enabled, zone.bloom.intensity),
        level(link.bloom.enabled, link.bloom.intensity),
    );

    let ssao = |c: &SsaoConfig, d: &SsaoConfig| if c.enabled { *c } else { *d };
    let (za, la) = (ssao(&zone.ssao, &link.ssao), ssao(&link.ssao, &zone.ssao));
    post.ssao.enabled = zone.ssao.enabled || link.ssao.enabled;
    post.ssao.radius = mix(za.radius, la.radius);
    post.ssao.bias = mix(za.bias, la.bias);
    post.ssao.intensity = mix(
        level(zone.ssao.enabled, zone.ssao.intensity),
        level(link.ssao.enabled, link.ssao.intensity),
    );
    // It gathers over several frames: a scene that has just come in has none of it yet, so
    // neither may have any at the exchange.
    post.ssao.intensity *= own;
    post.ssao.gi_intensity *= own;

    let (zv, lv) = (&zone.vignette, &link.vignette);
    post.vignette.enabled = zv.enabled || lv.enabled;
    post.vignette.intensity = mix(
        level(zv.enabled, zv.intensity),
        level(lv.enabled, lv.intensity),
    );
    if zv.enabled && lv.enabled {
        post.vignette.radius = mix(zv.radius, lv.radius);
        post.vignette.softness = mix(zv.softness, lv.softness);
    } else if zv.enabled || lv.enabled {
        let on = if zv.enabled { zv } else { lv };
        post.vignette.radius = on.radius;
        post.vignette.softness = on.softness;
    }

    let (zg, lg) = (&zone.film_grain, &link.film_grain);
    post.film_grain.enabled = zg.enabled || lg.enabled;
    post.film_grain.intensity = mix(
        level(zg.enabled, zg.intensity),
        level(lg.enabled, lg.intensity),
    );
    post.film_grain.size_px = if zg.enabled { zg.size_px } else { lg.size_px };

    post.light_shafts.intensity *= own;
    post.lens_flare.intensity *= own;
    post.ssr.intensity *= own;
    post.contact_shadows.intensity *= own;
    post.bokeh.max_blur *= own;
    post
}

/// What of `seen`, a look through the goggles, is left when `k` of it is and the rest is the naked eye's, `plain`.
pub fn fading(seen: &PostProcessConfig, plain: &PostProcessConfig, k: f32) -> PostProcessConfig {
    let mix = |a: f32, b: f32| a + (b - a) * k.clamp(0.0, 1.0);
    let mut post = *seen;
    post.exposure = mix(plain.exposure, seen.exposure);
    post.cinematic.chromatic_aberration *= k;
    post.cinematic.scanline_intensity *= k;
    post.cinematic.phosphor_grid *= k;
    post.cinematic.crt_curvature *= k;
    post.bloom.intensity = mix(plain.bloom.intensity, seen.bloom.intensity);
    post.film_grain.intensity = mix(plain.film_grain.intensity, seen.film_grain.intensity);
    post.vignette.intensity = mix(plain.vignette.intensity, seen.vignette.intensity);
    post.vignette.radius = mix(plain.vignette.radius, seen.vignette.radius);
    post.vignette.softness = mix(plain.vignette.softness, seen.vignette.softness);
    post
}

/// The bloom settings to borrow for a side whose bloom is off.
fn other_bloom<'a>(
    zone: &'a PostProcessConfig,
    link: &'a PostProcessConfig,
    off: &'a BloomConfig,
) -> &'a BloomConfig {
    if zone.bloom.enabled {
        &zone.bloom
    } else if link.bloom.enabled {
        &link.bloom
    } else {
        off
    }
}

/// The config actually sent to the renderer: `post` with its exposure scaled by the opening
/// `fade` from black (`1.0` is fully visible) and the grain re-seeded each frame.
pub fn for_frame(mut post: PostProcessConfig, fade: f32, frame: u32) -> PostProcessConfig {
    post.exposure *= fade.clamp(0.0, 1.0);
    post.film_grain.seed = frame;
    post
}

/// Post-processing configurations covering every stage Slidepark can activate (SSAO/VBGI,
/// stochastic temporal SSR, temporal light shafts, contact shadows, bloom, TAA, SMAA, FXAA,
/// and AgX composite), used for upfront shader pipeline pre-warming.
pub fn warm_post_configs() -> [PostProcessConfig; 3] {
    let taa_all = with_wet_reflections(with_shafts(base(), 0.25, 0.02), 0.35)
        .with_fxaa(false)
        .with_smaa(SmaaConfig::new().with_enabled(false))
        .with_taa(TaaConfig::new().with_upscaling(true));
    let aa_non_taa = base().with_fxaa(true).with_smaa(SmaaConfig::new());
    // The goggles' tube is a pass of its own.
    let tube = Goggles::settled(View::Then).picture(taa_all, 0.0, 1.0);
    [taa_all, aa_non_taa, tube]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_look_between_two_scenes_starts_at_one_and_ends_at_the_other() {
        let zone = with_contact_shadows(with_shafts(base().with_exposure(1.5), 0.8, 0.05));
        let mut link = with_wet_reflections(base().with_exposure(0.9), 0.5);
        link.ssao.enabled = false;
        assert_eq!(between(&zone, &link, 0.0), zone);
        let end = between(&zone, &link, 1.0);
        assert_eq!(end.exposure, link.exposure);
        assert_eq!(end.ssao.intensity, 0.0);
        assert_eq!(end.ssr, link.ssr);
        // At the exchange nothing that depends on a scene's own lights is left, from either
        // side, and the rest is half way; nor is there on the frames around it.
        let (before, after) = (between(&zone, &link, 0.41), between(&zone, &link, 0.59));
        for near in [before, after] {
            assert_eq!(near.ssao.gi_intensity, 0.0);
            assert_eq!(near.contact_shadows.intensity, 0.0);
        }
        let (before, after) = (between(&zone, &link, 0.4999), between(&zone, &link, 0.5));
        for mid in [before, after] {
            assert!(mid.light_shafts.intensity < 1e-3 && mid.lens_flare.intensity < 1e-3);
            assert!(mid.ssao.intensity < 1e-3 && mid.ssao.gi_intensity < 1e-3);
            assert!(mid.ssr.intensity < 1e-3 && mid.contact_shadows.intensity < 1e-3);
            assert!((mid.exposure - 1.2).abs() < 1e-3);
        }
    }
}
