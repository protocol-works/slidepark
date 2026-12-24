//! Per-scene and per-frame light, shadow-cascade, and active-light-budget clamping for
//! [`super::VrConfig`].

use relic::prelude::*;

use super::super::lamps::{self, Dimmer};
use super::{VrConfig, WaterMode};
use crate::bake::FilmLight;
use crate::game::{Game, Stage};
use crate::interact::film::Year;

/// Maximum simultaneous active runtime lights in VR (`3 < MIN_CLUSTERED_LIGHTS = 5`), keeping
/// lit meshes on direct ALU shading without excess unculled per-pixel point lights.
const MAX_DIRECT_ACTIVE_LIGHTS: usize = 3;

impl VrConfig {
    /// Clamps directional-light shadow cascades, shadow casting, water reflection flags, and the
    /// active runtime light count (`<= 3` total active lights and zeroing Whale's secondary static
    /// wall flood reset) before rendering.
    pub fn clamp_frame_lights(&self, scene: &mut Scene) {
        self.clamp_frame(scene, self.cull_specular_only_lamps);
    }

    /// [`Self::clamp_scene_lights`] for what `game` has on screen. Returns its scene.
    pub fn clamp_stage_lights<'a>(
        &self,
        game: &'a mut Game,
        eye: Vec3,
        dimmer: &mut Dimmer,
    ) -> Option<&'a mut Scene> {
        match game.stage() {
            Stage::Zone(zone) => {
                let film = (game.play().film(zone)).is_some_and(|film| film.year() == Year::Film);
                let loaded = game.world.zones.get_mut(zone)?.as_mut()?;
                let baked = loaded.film_light.as_mut().map(|light| (light, film));
                let scene = &mut loaded.zone.scene;
                self.clamp_scene_lights(scene, loaded.name, eye, baked, dimmer);
                Some(scene)
            }
            Stage::Link(link) => {
                let loaded = game.world.links.get_mut(link)?.as_mut()?;
                let scene = &mut loaded.link.scene;
                self.clamp_scene_lights(scene, loaded.name, eye, None, dimmer);
                Some(scene)
            }
        }
    }

    /// Like [`Self::clamp_frame_lights`] for the zone or link called `name` and a player with the
    /// eyes at `eye`: in the scenes of the third lap `dimmer` chooses the lamps. `baked` is the light
    /// of 1936 if there is one, and whether it is that year. It is shown only if its lamps are taken
    /// out of the scene, that is, if lamps are chosen at all.
    pub fn clamp_scene_lights(
        &self,
        scene: &mut Scene,
        name: &'static str,
        eye: Vec3,
        baked: Option<(&mut FilmLight, bool)>,
        dimmer: &mut Dimmer,
    ) {
        let chosen = self.cull_specular_only_lamps && lamps::are_chosen(name);
        self.clamp_frame(scene, self.cull_specular_only_lamps && !chosen);
        if chosen {
            dimmer.choose(scene, name, eye, baked);
        } else {
            // The preset may have changed since the room was built.
            dimmer.release(scene, name);
            if let Some((light, _)) = baked {
                light.show(scene, false, (eye, dimmer.dt));
            }
        }
        super::gather::follow(scene);
    }

    fn clamp_frame(&self, scene: &mut Scene, cull: bool) {
        if let Some(fog) = &mut scene.fog {
            fog.probe_light = false;
        }
        if !self.shadows {
            scene.directional_light.cast_shadow = false;
        }
        let max_cascades = self.max_csm_cascades.clamp(1, 4);
        if scene.directional_light.csm_cascades > max_cascades {
            scene.directional_light.csm_cascades = max_cascades;
        }
        if max_cascades == 1 && scene.directional_light.csm_max_distance > 26.0 {
            scene.directional_light.csm_max_distance = 26.0;
        }
        let sun_shadows_only = max_cascades == 1
            && scene.directional_light.cast_shadow
            && scene.directional_light.intensity > 0.0;
        if self.water != WaterMode::Planar
            && scene.waters().iter().any(|w| {
                w.surface.planar_reflection || w.surface.ripples_sim || w.surface.caustics > 0.0
            })
        {
            self.apply_water(scene);
        }
        // One pass over the spot lights, writing only what changes: this runs every frame.
        if sun_shadows_only || cull {
            for lamp in scene.spot_lights_mut() {
                if sun_shadows_only && lamp.cast_shadow {
                    lamp.cast_shadow = false;
                }
                if cull && !lamp.cast_shadow && (lamp.intensity - 34.0).abs() < 0.1 {
                    lamp.intensity = 0.0;
                }
            }
        }
        if cull {
            cap_active_point_lights(scene, MAX_DIRECT_ACTIVE_LIGHTS);
        }
    }

    pub(super) fn apply_lights(&self, scene: &mut Scene, scene_name: &str) {
        if !self.shadows {
            scene.directional_light.cast_shadow = false;
            for lamp in scene.point_lights_mut() {
                lamp.cast_shadow = false;
            }
            for lamp in scene.spot_lights_mut() {
                lamp.cast_shadow = false;
            }
        }
        let max_cascades = self.max_csm_cascades.clamp(1, 4);
        if scene.directional_light.csm_cascades > max_cascades {
            scene.directional_light.csm_cascades = max_cascades;
        }
        let is_hill_ride = scene_name.contains("tram") || scene_name.contains("slide");
        let max_csm_dist = if is_hill_ride { 15.0 } else { 26.0 };
        if max_cascades == 1 && scene.directional_light.csm_max_distance > max_csm_dist {
            scene.directional_light.csm_max_distance = max_csm_dist;
        }
        if max_cascades == 1
            && scene.directional_light.cast_shadow
            && scene.directional_light.intensity > 0.0
        {
            for lamp in scene.spot_lights_mut() {
                lamp.cast_shadow = false;
            }
        }
        if self.cull_specular_only_lamps && !lamps::are_chosen(scene_name) {
            match scene_name {
                // Observatory's 2 point lights exist only for specular highlights; their diffuse
                // bounce is already baked into the lightmap.
                "observatory" => {
                    for lamp in scene.point_lights_mut() {
                        if !lamp.cast_shadow {
                            lamp.intensity = 0.0;
                        }
                    }
                }
                // Landing Hall's sun already casts crisp window-bar shadows and `patches` carry
                // sunlit bounce; drop the redundant LTC `RectAreaLight`, unshadow the 24 m work
                // flood, and tighten point-light radii to reduce overlap.
                "hall" => {
                    strip_rect_area_lights(scene);
                    for lamp in scene.spot_lights_mut() {
                        lamp.cast_shadow = false;
                        lamp.range = lamp.range.min(15.0);
                    }
                    for lamp in scene.point_lights_mut() {
                        lamp.range = (lamp.range * 0.48).max(2.6);
                    }
                }
                // Cistern's `dapples` shaders already render animated water bounce onto the piers;
                // drop the full-hall LTC `RectAreaLight`.
                "cistern" => {
                    strip_rect_area_lights(scene);
                }
                // Deep End bakes `lamps::burn` (`2.4, 9.0`) into the lightmap/probes and adds 3
                // specular-only `BURNING` live point lights (`0.8, 5.5`) that push the scene over
                // `MIN_CLUSTERED_LIGHTS (5)`. Zero those specular-only lights while keeping
                // downstairs plant-room lamps and spotlights intact.
                "deep-end" => {
                    for lamp in scene.point_lights_mut() {
                        if !lamp.cast_shadow
                            && (lamp.intensity - 0.8).abs() < 1e-3
                            && (lamp.range - 5.5).abs() < 1e-3
                        {
                            lamp.intensity = 0.0;
                            lamp.range = 0.05;
                        }
                    }
                }
                // Whale has 3 shadow-casting spot lights (sun caustic gobo, tripod flood, and a
                // swaying 9 m work bulb that invalidates shadow maps every frame). Keep the sun
                // caustic shadow (index 0) and the player's torch (`intensity == 0.0`, `range ==
                // 22 m`), zero the swaying 9 m work bulb and tiny `hand_lamp` point light (keeping
                // their emissive bulbs glowing), clamp the 60 m builders' floods to 14 m, and
                // tighten 1988 wide point lights to 11 m.
                "whale" => {
                    for lamp in scene.spot_lights_mut().iter_mut().skip(1) {
                        let is_player_torch =
                            lamp.intensity == 0.0 && (lamp.range - 22.0).abs() < 1e-3;
                        if is_player_torch {
                            continue;
                        }
                        lamp.cast_shadow = false;
                        if (lamp.range - 9.0).abs() < 0.2 || (lamp.intensity - 34.0).abs() < 0.1 {
                            lamp.intensity = 0.0;
                            lamp.range = 0.05;
                        } else {
                            lamp.range = lamp.range.min(14.0);
                        }
                    }
                    for lamp in scene.point_lights_mut() {
                        if (lamp.intensity - 2.6).abs() < 1e-3 {
                            lamp.intensity = 0.0;
                            lamp.range = 0.05;
                        } else if lamp.range >= 14.0 {
                            lamp.range = 11.0;
                        }
                    }
                }
                // Tram link attaches a row of moving point lights along the car ceiling + floor
                // that force unculled direct `PointLight` shading across 100% of the 640 m valley;
                // zero them so `num_point_lights == 0` (matching `link_slide_og`) while keeping
                // the car's 3 emissive globes, filaments, sun, hemisphere, and environment light.
                name if name.contains("tram") => {
                    for lamp in scene.point_lights_mut() {
                        if !lamp.cast_shadow {
                            lamp.intensity = 0.0;
                            lamp.range = 0.05;
                        }
                    }
                }
                _ => {}
            }
            cap_active_point_lights(scene, MAX_DIRECT_ACTIVE_LIGHTS);
        }
    }
}

/// Zeroes the faintest excess non-shadow-casting [`PointLight`]s in `scene` without allocating so
/// total active lights never exceed `max_total` (`4 < MIN_CLUSTERED_LIGHTS`).
fn cap_active_point_lights(scene: &mut Scene, max_total: usize) {
    let mut fixed_active = usize::from(scene.directional_light.intensity > 0.0);
    fixed_active += scene
        .extra_directional_lights()
        .iter()
        .filter(|l| l.intensity > 0.0)
        .count();
    fixed_active += scene
        .spot_lights()
        .iter()
        .filter(|l| l.intensity > 0.0)
        .count();
    fixed_active += scene
        .rect_area_lights()
        .iter()
        .filter(|l| l.intensity > 0.0)
        .count();
    fixed_active += scene
        .point_lights()
        .iter()
        .filter(|l| l.cast_shadow && l.intensity > 0.0)
        .count();

    let budget = max_total
        .min(MAX_DIRECT_ACTIVE_LIGHTS)
        .saturating_sub(fixed_active);
    let active_points = scene
        .point_lights()
        .iter()
        .filter(|l| !l.cast_shadow && l.intensity > 0.0)
        .count();
    if active_points <= budget {
        return;
    }

    let mut keep = [usize::MAX; MAX_DIRECT_ACTIVE_LIGHTS];
    let mut keep_val = [f32::NEG_INFINITY; MAX_DIRECT_ACTIVE_LIGHTS];
    if budget > 0 {
        for (idx, lamp) in scene.point_lights().iter().enumerate() {
            if lamp.cast_shadow || lamp.intensity <= 0.0 {
                continue;
            }
            for slot in 0..budget {
                if lamp.intensity > keep_val[slot] {
                    for shift in ((slot + 1)..budget).rev() {
                        keep[shift] = keep[shift - 1];
                        keep_val[shift] = keep_val[shift - 1];
                    }
                    keep[slot] = idx;
                    keep_val[slot] = lamp.intensity;
                    break;
                }
            }
        }
    }
    let kept = &keep[..budget];
    for (idx, lamp) in scene.point_lights_mut().iter_mut().enumerate() {
        if !lamp.cast_shadow && lamp.intensity > 0.0 && !kept.contains(&idx) {
            lamp.intensity = 0.0;
        }
    }
}

/// Removes all [`RectAreaLight`]s from `scene` while preserving exact slice indices for extra
/// directional, point, and spot lights referenced by gameplay effects and zone animators.
fn strip_rect_area_lights(scene: &mut Scene) {
    if scene.rect_area_lights().is_empty() {
        return;
    }
    let dirs = scene.extra_directional_lights().to_vec();
    let points = scene.point_lights().to_vec();
    let spots = scene.spot_lights().to_vec();
    scene.clear_extra_lights();
    for light in dirs {
        scene.add_directional_light(light);
    }
    for light in points {
        scene.add_point_light(light);
    }
    for light in spots {
        scene.add_spot_light(light);
    }
}
