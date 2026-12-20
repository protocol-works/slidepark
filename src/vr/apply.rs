//! Applies a [`VrConfig`] to a loaded [`World`] or [`Scene`].

mod geometry;

use relic::core::LightmapFilter;
use relic::prelude::*;

use super::{MirrorMode, VrConfig, WaterMode};
use crate::world::World;

impl VrConfig {
    /// Applies this configuration uniformly to every loaded zone and link in `world`.
    pub fn apply_to_world(&self, world: &mut World) {
        for zone in world.zones.iter_mut().flatten() {
            self.apply_to_scene(&mut zone.zone.scene, zone.name);
        }
        for link in world.links.iter_mut().flatten() {
            self.apply_to_scene(&mut link.link.scene, link.name);
        }
    }

    /// Applies this configuration to one `scene` named `scene_name`.
    pub fn apply_to_scene(&self, scene: &mut Scene, scene_name: &str) {
        if let Some(fog) = &mut scene.fog {
            fog.probe_light = false;
        }
        self.apply_materials(scene);
        self.apply_lightmaps(scene);
        self.apply_mirrors(scene);
        self.apply_water(scene);
        self.apply_lights(scene, scene_name);
        self.apply_overdraw(scene, scene_name);
        self.apply_foliage_and_props(scene, scene_name);
        if self.simplify_shaders {
            super::shaders::optimize_scene_shaders(scene);
        }
    }

    /// Clamps directional-light shadow cascades, shadow casting, and water reflection flags on
    /// `scene` before rendering a frame, so per-frame animation hooks that swap
    /// `scene.directional_light` or restore `WaterSurface` presets cannot exceed the VR budget.
    pub fn clamp_frame_lights(&self, scene: &mut Scene) {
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
        if self.water != WaterMode::Planar
            && scene.waters().iter().any(|w| {
                w.surface.planar_reflection || w.surface.ripples_sim || w.surface.caustics > 0.0
            })
        {
            self.apply_water(scene);
        }
    }

    fn apply_materials(&self, scene: &mut Scene) {
        let nodes: Vec<NodeId> = scene
            .meshes()
            .iter()
            .map(|m| m.node)
            .chain(scene.instanced_meshes().iter().map(|m| m.node))
            .chain(scene.skinned_meshes().iter().map(|m| m.node))
            .collect();
        for node in nodes {
            let Some(m) = scene.material_mut(node) else {
                continue;
            };
            if self.msaa_samples <= 1 && m.alpha_to_coverage {
                m.alpha_to_coverage = false;
            }
            if !self.parallax {
                m.parallax = None;
            }
            if !self.detail_maps {
                m.detail_map = None;
            }
            if !self.hex_tiling {
                m.hex_tiling = false;
            }
            if !self.transmission && m.transmission > 0.0 {
                m.transmission = 0.0;
                m.ior = 1.5;
            }
            if !self.translucency && m.translucency > 0.0 {
                m.translucency = 0.0;
                if self.translucency_emissive_fallback > 0.0 && m.emissive == 0.0 {
                    m.emissive = self.translucency_emissive_fallback;
                    if m.emissive_map.is_none() {
                        m.emissive_map = m.albedo_map;
                    }
                }
            }
            if !self.clearcoat_wetness {
                let had_coat = m.clearcoat > 0.0
                    || m.wetness > 0.0
                    || m.sheen > 0.0
                    || m.glint_strength > 0.0
                    || m.anisotropy > 0.0
                    || m.iridescence > 0.0
                    || (m.transmission == 0.0 && (m.ior - 1.5).abs() > 1e-4);
                if had_coat {
                    if m.wetness > 0.0 {
                        m.roughness = (m.roughness * (1.0 - 0.35 * m.wetness)).clamp(0.15, 1.0);
                    }
                    m.clearcoat = 0.0;
                    m.wetness = 0.0;
                    m.sheen = 0.0;
                    m.glint_strength = 0.0;
                    m.anisotropy = 0.0;
                    m.iridescence = 0.0;
                    if m.transmission == 0.0 {
                        m.ior = 1.5;
                    }
                }
            }
        }
        if !self.clearcoat_wetness {
            // Unseen shadow-caster proxy shells (`hall`'s `shade-room`/`shade-tenth` and `whale`'s
            // inner `whale-core`/`then-whale-core`): mark them unlit (`emissive = -1.0`) so any
            // fragments drawn in the main pass skip clustered PBR while casting identical shadows.
            let shadow_proxies: Vec<NodeId> = scene
                .meshes()
                .iter()
                .map(|m| m.node)
                .chain(scene.skinned_meshes().iter().map(|m| m.node))
                .filter(|&node| {
                    scene.graph().node(node).is_some_and(|n| {
                        matches!(
                            n.name.as_str(),
                            "shade-room" | "shade-tenth" | "whale-core" | "then-whale-core"
                        )
                    })
                })
                .collect();
            for node in shadow_proxies {
                if let Some(m) = scene.material_mut(node) {
                    m.emissive = -1.0;
                }
            }
            // `whale-film` is a closed shrink-wrap hull around the opaque whale; single-siding
            // halves transparent skinned fragment shading without changing the silhouette.
            let whale_films: Vec<NodeId> = scene
                .skinned_meshes()
                .iter()
                .map(|m| m.node)
                .chain(scene.meshes().iter().map(|m| m.node))
                .filter(|&node| {
                    scene
                        .graph()
                        .node(node)
                        .is_some_and(|n| n.name == "whale-film")
                })
                .collect();
            for node in whale_films {
                if let Some(m) = scene.material_mut(node) {
                    m.double_sided = false;
                }
            }
        }
    }

    fn apply_lightmaps(&self, scene: &mut Scene) {
        if !self.lightmap_bilinear {
            return;
        }
        let nodes: Vec<NodeId> = scene.meshes().iter().map(|m| m.node).collect();
        for node in nodes {
            if let Some(lightmap) = scene.mesh_mut(node).and_then(|m| m.lightmap.as_mut()) {
                lightmap.filter = LightmapFilter::Texture;
            }
        }
    }

    fn apply_mirrors(&self, scene: &mut Scene) {
        if self.mirrors == MirrorMode::Full {
            return;
        }
        let reflectors: Vec<_> = scene
            .reflectors()
            .iter()
            .map(|r| {
                let transform = scene
                    .graph()
                    .node(r.node)
                    .map_or(Transform::IDENTITY, |n| n.transform);
                (r.node, r.size, r.color, r.roughness, transform)
            })
            .collect();
        for (node, size, color, roughness, transform) in reflectors {
            scene.set_visible(node, false);
            if self.mirrors == MirrorMode::GlossyFallback {
                let dark = color.map(|c| c * 0.28);
                let mat = StandardMaterial::new(dark, 0.35, roughness.clamp(0.05, 0.16));
                scene.add(
                    Mesh::new(PlaneGeometry::new(size[0], size[1]), mat)
                        .with_name("vr-puddle-fallback")
                        .with_transform(transform)
                        .with_cast_shadow(false)
                        .with_receive_shadow(true),
                );
            }
        }
    }

    fn apply_water(&self, scene: &mut Scene) {
        if self.water == WaterMode::Planar {
            return;
        }
        let nodes: Vec<NodeId> = scene.waters().iter().map(|w| w.node).collect();
        for node in nodes {
            if let Some(water) = scene.water_mut(node) {
                water.surface.planar_reflection = false;
                water.surface.ripples_sim = false;
                // Drops Greenhouse water from dual-layer Voronoi caustics shader to the lean shader.
                water.surface.caustics = 0.0;
                water.surface.shoreline_foam = 0.0;
            }
        }
    }

    fn apply_lights(&self, scene: &mut Scene, scene_name: &str) {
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
        if max_cascades == 1 && scene.directional_light.csm_max_distance > 26.0 {
            scene.directional_light.csm_max_distance = 26.0;
        }
        if self.cull_specular_only_lamps {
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
                // flood, and tighten point-light radii to reduce clustered froxel overlap.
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
                // Whale has 3 shadow-casting spot lights (sun caustic gobo, tripod flood, and a
                // swaying 9 m work bulb that invalidates shadow maps every frame). Keep the sun
                // caustic shadow, unshadow the other spots, and clamp the 60 m builders' floods
                // to 18 m so they light their work zones without shading walls 50 m away.
                "whale" => {
                    for lamp in scene.spot_lights_mut().iter_mut().skip(1) {
                        lamp.cast_shadow = false;
                        lamp.range = lamp.range.min(18.0);
                    }
                }
                // Tram link attaches a row of moving point lights along the car ceiling + floor;
                // keep the central warm light and rely on emissive globes for the rest.
                name if name.contains("tram") => {
                    let count = scene.point_lights().len();
                    let keep = count / 2;
                    for (idx, lamp) in scene.point_lights_mut().iter_mut().enumerate() {
                        if idx != keep && !lamp.cast_shadow {
                            lamp.intensity = 0.0;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn apply_overdraw(&self, scene: &mut Scene, scene_name: &str) {
        let mut sunbeams = Vec::new();
        let mut decals = Vec::new();
        let mut water_silt = Vec::new();
        let mut motes = Vec::new();
        let mut refractive_only = Vec::new();
        let mut valley_fog = Vec::new();
        for m in scene.meshes() {
            let Some(name) = scene.graph().node(m.node).map(|n| n.name.as_str()) else {
                continue;
            };
            let is_decal = matches!(
                name,
                "wall-grime" | "floor-dirt" | "ground-cover" | "now-rust" | "weeps" | "stains"
            ) || (scene_name == "cistern"
                && name == "brick"
                && m.shader.is_none()
                && m.material.blend_mode == BlendMode::Alpha
                && !m.material.depth_write)
                || (scene_name == "depot"
                    && matches!(name, "" | "mesh")
                    && m.shader.is_none()
                    && m.material.blend_mode == BlendMode::Alpha
                    && !m.material.depth_write
                    && !m.material.double_sided
                    && m.material.emissive == 0.0
                    && (m.material.roughness - 0.72).abs() > 0.03)
                || (scene_name == "whale"
                    && name == "today"
                    && m.shader.is_none()
                    && m.material.blend_mode == BlendMode::Alpha
                    && !m.material.depth_write
                    && scene.node_world_aabb(m.node).is_some_and(|b| {
                        let s = b.size();
                        s.x > 29.0 && s.z > 23.0 && s.y < 0.02
                    }));
            if name == "sunbeam" {
                sunbeams.push(m.node);
            } else if name == "valley-fog" {
                valley_fog.push(m.node);
            } else if name == "water-silt" {
                water_silt.push(m.node);
            } else if is_decal {
                decals.push(m.node);
            } else if matches!(
                name,
                "sun-motes" | "hall-spray" | "hall-mist" | "hall-breath"
            ) {
                motes.push(m.node);
            } else if matches!(name, "air-ring" | "air-wake") {
                refractive_only.push(m.node);
            }
        }

        if !self.transmission {
            // Landing Hall's `air-ring` and `air-wake` exist solely for screen-copy refractive
            // distortion and are toggled visible per frame by `Air::show`; empty their index lists
            // when screen-copy transmission is disabled.
            for node in refractive_only {
                if let Some(entry) = scene.mesh_mut(node)
                    && let Geometry::Custom(mesh) = &mut entry.geometry
                {
                    std::sync::Arc::make_mut(mesh).indices.clear();
                }
            }
        }

        if self.water == WaterMode::EnvOnly || !self.decal_overlays {
            for node in water_silt {
                scene.set_visible(node, false);
            }
        }

        for node in sunbeams {
            if self.sunbeam_sheets == 0 {
                scene.set_visible(node, false);
            } else if self.sunbeam_sheets < 3
                && let Some(entry) = scene.mesh_mut(node)
                && let Geometry::Custom(mesh) = &mut entry.geometry
            {
                // Observatory builds 3 identical concatenated sheets; keep the centred subset.
                let total = mesh.indices.len();
                let third = (total / 3 / 3) * 3;
                if third > 0 {
                    let sliced = match self.sunbeam_sheets {
                        1 => mesh.indices[third..2 * third].to_vec(),
                        _ => mesh.indices[..2 * third].to_vec(),
                    };
                    std::sync::Arc::make_mut(mesh).indices = sliced;
                }
            }
        }

        if !self.decal_overlays {
            for node in decals {
                // Empty custom mesh index lists as well as hiding the node so runtime `Trigger::Now`
                // (`EffectKind::Show`) cannot resurrect decorative grime/age/stain twins on Frame 0.
                if let Some(entry) = scene.mesh_mut(node)
                    && let Geometry::Custom(mesh) = &mut entry.geometry
                {
                    std::sync::Arc::make_mut(mesh).indices.clear();
                }
                scene.set_visible(node, false);
            }
            // Hillside links spawn 6 stacked `560×125 m` double-sided `valley-fog` sheets; keep 2
            // evenly spaced single-sided layers with `× 1.8` opacity compensation.
            if valley_fog.len() > 2 {
                let total = valley_fog.len();
                for (idx, node) in valley_fog.into_iter().enumerate() {
                    let keep = if total >= 5 {
                        idx == 1 || idx == 4
                    } else {
                        idx == 0 || idx == total - 1
                    };
                    if keep {
                        if let Some(shader) = scene.shader_mut(node) {
                            shader.double_sided = false;
                            shader.uniforms[1][3] *= 1.8;
                        }
                    } else {
                        if let Some(entry) = scene.mesh_mut(node)
                            && let Geometry::Custom(mesh) = &mut entry.geometry
                        {
                            std::sync::Arc::make_mut(mesh).indices.clear();
                        }
                        scene.set_visible(node, false);
                    }
                }
            }
            // Single-side double-sided alpha-blended window glass (Greenhouse `glass-clear` and
            // `washed-panes`, Depot `tram_glass` / `pane_dirty`) to halve transparent overdraw
            // without touching curtains, banners, hollow slide tubes, or 1988 room overlays.
            let alpha_glass: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    m.material.blend_mode == BlendMode::Alpha
                        && !m.material.depth_write
                        && m.material.double_sided
                        && m.material.alpha_cutoff == 0.0
                        && (scene.graph().node(m.node).is_some_and(|n| {
                            let lower = n.name.to_ascii_lowercase();
                            lower.contains("glass") || lower.contains("pane")
                        }) || (scene_name == "depot"
                            && m.material.albedo_map.is_some()
                            && m.material.roughness <= 0.51))
                })
                .map(|m| m.node)
                .collect();
            for node in alpha_glass {
                if let Some(mat) = scene.material_mut(node) {
                    mat.double_sided = false;
                }
            }
            let shader_glass: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    m.shader.as_ref().is_some_and(|s| {
                        s.blend_mode == BlendMode::Alpha && !s.depth_write && s.double_sided
                    }) && scene.graph().node(m.node).is_some_and(|n| {
                        let lower = n.name.to_ascii_lowercase();
                        lower.contains("glass") || lower.contains("pane")
                    })
                })
                .map(|m| m.node)
                .collect();
            for node in shader_glass {
                if let Some(shader) = scene.shader_mut(node) {
                    shader.double_sided = false;
                }
            }
        }

        let dust = self.dust_motes.clamp(0.0, 1.0);
        if dust <= 0.0 {
            for node in motes {
                scene.set_visible(node, false);
            }
            scene.clear_points();
            scene.clear_sprites();
        } else if dust < 1.0 {
            for node in motes {
                if let Some(entry) = scene.mesh_mut(node)
                    && let Geometry::Custom(mesh) = &mut entry.geometry
                {
                    let cards = mesh.indices.len() / 6;
                    let keep_cards = ((cards as f32) * dust).round() as usize;
                    std::sync::Arc::make_mut(mesh)
                        .indices
                        .truncate(keep_cards * 6);
                }
            }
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

#[cfg(test)]
mod tests;
