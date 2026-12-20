//! Applies a [`VrConfig`] to a loaded [`World`] or [`Scene`].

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
            // Landing Hall's `shade-room` and `shade-tenth` are unseen shadow-caster proxy shells
            // inset 4 cm inside the real troughs/columns; mark them unlit so any fragments drawn
            // before outer shells skip clustered PBR while casting identical shadows.
            let shadow_proxies: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    scene
                        .graph()
                        .node(m.node)
                        .is_some_and(|n| matches!(n.name.as_str(), "shade-room" | "shade-tenth"))
                })
                .map(|m| m.node)
                .collect();
            for node in shadow_proxies {
                if let Some(m) = scene.material_mut(node) {
                    m.emissive = -1.0;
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
                        lamp.range = (lamp.range * 0.65).max(3.2);
                    }
                }
                // Cistern's `dapples` shaders already render animated water bounce onto the piers;
                // drop the full-hall LTC `RectAreaLight`.
                "cistern" => {
                    strip_rect_area_lights(scene);
                }
                // Whale has 3 shadow-casting spot lights (sun caustic gobo, tripod flood, and a
                // swaying 9 m work bulb that invalidates shadow maps every frame). Keep the sun
                // caustic shadow and keep the other two warm lamps unshadowed.
                "whale" => {
                    for lamp in scene.spot_lights_mut().iter_mut().skip(1) {
                        lamp.cast_shadow = false;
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
                    && (m.material.roughness - 0.72).abs() > 0.03);
            if name == "sunbeam" {
                sunbeams.push(m.node);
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

    fn apply_foliage_and_props(&self, scene: &mut Scene, scene_name: &str) {
        let density = self.foliage_density.clamp(0.25, 1.0);
        let instanced_nodes: Vec<(NodeId, String, bool)> = scene
            .instanced_meshes()
            .iter()
            .map(|entry| {
                let name = scene
                    .graph()
                    .node(entry.node)
                    .map(|n| n.name.clone())
                    .unwrap_or_default();
                let is_cutout = entry.mesh.material.alpha_cutoff > 0.0;
                (entry.node, name, is_cutout)
            })
            .collect();

        for (node, name, is_cutout) in instanced_nodes {
            if self.simplify_micro_props {
                if matches!(
                    name.as_str(),
                    "seat-dust" | "seat-rips" | "seat-stuffing" | "debris"
                ) {
                    scene.set_visible(node, false);
                    continue;
                }
                // Cinema `seat-backs` + `seat-occluders` already cast the row shadows; skip
                // shadow-map passes for the curved sub-parts of 150+ seats.
                if matches!(
                    name.as_str(),
                    "seat-standards" | "seat-armrests" | "seat-shells" | "seat-cushions"
                ) && let Some(inst) = scene.instanced_mesh_mut(node)
                {
                    inst.cast_shadow = false;
                }
            }
            if is_cutout && let Some(inst) = scene.instanced_mesh_mut(node) {
                if !self.foliage_shadows {
                    inst.cast_shadow = false;
                }
                // Skip A2C coverage overhead on distant/background foliage & small floor tufts.
                if self.simplify_micro_props
                    && matches!(name.as_str(), "bushes-outside" | "tufts" | "flowers")
                {
                    inst.material.alpha_to_coverage = false;
                }
                let effective = if name == "bushes-outside" && density < 0.999 {
                    0.25
                } else {
                    density
                };
                if effective < 0.999 {
                    thin_instances(inst, effective);
                }
            }
        }
        if !self.foliage_shadows {
            let cutout_meshes: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| m.cast_shadow && m.material.alpha_cutoff > 0.0)
                .map(|m| m.node)
                .collect();
            for node in cutout_meshes {
                if let Some(mesh) = scene.mesh_mut(node) {
                    mesh.cast_shadow = false;
                }
            }
        }
        // Also disable A2C on distant outside tree billboards behind the greenhouse glass.
        if self.simplify_micro_props {
            let bg_trees: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    scene
                        .graph()
                        .node(m.node)
                        .is_some_and(|n| n.name == "trees")
                })
                .map(|m| m.node)
                .collect();
            for node in bg_trees {
                if let Some(mat) = scene.material_mut(node) {
                    mat.alpha_to_coverage = false;
                }
            }
            self.prune_distant_and_micro_shadows(scene, scene_name);
        }
    }

    fn prune_distant_and_micro_shadows(&self, scene: &mut Scene, scene_name: &str) {
        match scene_name {
            // Cistern repeats 143 vaulted bays 37 m beyond the walkable platform into solid fog
            // (`FOG = 5..35 m`) and lights shadows solely from its central oculus spotlight.
            "cistern" => {
                let candidates: Vec<(NodeId, bool, bool)> = scene
                    .meshes()
                    .iter()
                    .filter_map(|m| {
                        let name = scene.graph().node(m.node)?.name.as_str();
                        let b = scene.node_world_aabb(m.node)?;
                        let dx = (-6.85 - b.max.x).max(b.min.x - 6.85).max(0.0);
                        let dz = (-11.35 - b.max.z).max(b.min.z - 11.35).max(0.0);
                        let hide_beyond_fog = m.material.blend_mode == BlendMode::Opaque
                            && matches!(name, "brick" | "stone" | "pit-floor")
                            && dx.hypot(dz) > 24.0;
                        let outside_oculus = m.cast_shadow
                            && (b.max.x < -4.8
                                || b.min.x > 4.8
                                || b.max.z < -9.2
                                || b.min.z > 0.2);
                        (hide_beyond_fog || outside_oculus)
                            .then_some((m.node, hide_beyond_fog, outside_oculus))
                    })
                    .collect();
                for (node, hide, unshadow) in candidates {
                    if hide {
                        scene.set_visible(node, false);
                    }
                    if unshadow && let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
            }
            // Drop sub-0.75 m detail meshes from directional CSM shadow rasterization while keeping
            // all architectural shells, roofs, trusses, frames, trams, and furniture shadows.
            "depot" | "deep-end" | "whale" => {
                let micro: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && scene
                                .node_world_aabb(m.node)
                                .is_some_and(|b| b.size().max_element() < 0.75)
                    })
                    .map(|m| m.node)
                    .collect();
                for node in micro {
                    if let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
            }
            _ => {}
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

/// Deterministically keeps an evenly strided `density` fraction (`0.25..1.0`) of `inst`'s
/// instances while preserving spatial distribution and per-instance tints.
fn thin_instances(inst: &mut InstancedMesh, density: f32) {
    let count = inst.instance_count();
    if count <= 4 {
        return;
    }
    let matrices: Vec<Mat4> = inst.matrices().to_vec();
    let colors: Option<Vec<[f32; 3]>> = inst.colors().map(<[[f32; 3]]>::to_vec);
    let mut kept = 0_usize;
    let mut accum = 0.0_f32;
    for (i, &mat) in matrices.iter().enumerate() {
        accum += density;
        if accum >= 1.0 {
            accum -= 1.0;
            inst.set_matrix_at(kept, mat);
            if let Some(cols) = &colors
                && let Some(&c) = cols.get(i)
            {
                inst.set_color_at(kept, c);
            }
            kept += 1;
        }
    }
    inst.set_instance_count(kept.max(1));
}

#[cfg(test)]
mod tests;
