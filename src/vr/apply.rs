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
        self.apply_foliage_and_props(scene);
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
                    || m.iridescence > 0.0;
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
            if name == "sunbeam" {
                sunbeams.push(m.node);
            } else if name == "water-silt" {
                water_silt.push(m.node);
            } else if matches!(name, "wall-grime" | "floor-dirt" | "ground-cover") {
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

    fn apply_foliage_and_props(&self, scene: &mut Scene) {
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
        }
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
mod tests {
    use super::*;
    use crate::vr::VrPreset;
    use crate::zone::blank_scene;

    #[test]
    fn material_simplification_strips_heavy_features_and_keeps_leaf_warmth() {
        let mut scene = blank_scene(0x000000);
        let tex = scene.add_texture(Texture2D::solid_rgba8([120, 180, 90, 255], true));
        let leaf_node = scene.add(Mesh::new(
            PlaneGeometry::new(1.0, 1.0),
            StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.8)
                .with_albedo_map(tex)
                .with_translucency(0.4, 0xc4dc6a)
                .with_clearcoat(0.5, 0.2)
                .with_wetness(0.5)
                .with_hex_tiling(true),
        ));
        let tube_node = scene.add(Mesh::new(
            BoxGeometry::cube(1.0),
            StandardMaterial::from_hex(0x4fb7a8).with_transmission(0.3, 1.45),
        ));

        VrPreset::Quest3Performance
            .config()
            .apply_to_scene(&mut scene, "observatory");

        let leaf = scene.material_mut(leaf_node).expect("leaf material");
        assert_eq!(leaf.translucency, 0.0);
        assert!(leaf.emissive > 0.0);
        assert_eq!(leaf.emissive_map, Some(tex));
        assert_eq!(leaf.clearcoat, 0.0);
        assert_eq!(leaf.wetness, 0.0);
        assert!(!leaf.hex_tiling);
        assert_eq!(leaf.ior, 1.5);
        assert!(leaf.roughness < 0.8);

        let tube = scene.material_mut(tube_node).expect("tube material");
        assert_eq!(tube.transmission, 0.0);
        assert_eq!(tube.ior, 1.5);
    }

    #[test]
    fn mirror_fallback_water_env_only_lights_and_overdraw_apply_cleanly() {
        let mut scene = blank_scene(0x000000);
        scene.directional_light = DirectionalLight::new(Vec3::Y, 5.0)
            .with_cast_shadow(true)
            .with_csm(4, 120.0);
        scene.add_point_light(PointLight::new(Vec3::Y, 0xffffff, 2.0, 8.0));
        let reflector = scene.add_reflector(
            Reflector::new(4.0, 3.0)
                .with_position(Vec3::new(1.0, 0.0, -1.0))
                .with_color_hex(0x68747e)
                .with_roughness(0.11),
        );
        let water = scene.add_water(
            Water::new(10.0, 10.0).with_surface(
                WaterSurface::lake()
                    .with_planar_reflection(true)
                    .with_ripples_sim(true),
            ),
        );
        // 3 sheets × 6 indices = 18 indices.
        let sunbeam = scene.add(
            Mesh::new(
                Geometry::custom(MeshData::new(
                    vec![Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2]); 12],
                    (0..18).collect(),
                )),
                StandardMaterial::from_hex(0xffcc88).additive(),
            )
            .with_name("sunbeam"),
        );
        let grime = scene.add(
            Mesh::new(
                PlaneGeometry::new(4.0, 4.0),
                StandardMaterial::from_hex(0xffffff).transparent(0.999),
            )
            .with_name("wall-grime"),
        );

        VrPreset::Quest3Performance
            .config()
            .apply_to_scene(&mut scene, "observatory");

        assert_eq!(scene.directional_light.csm_cascades, 1);
        assert_eq!(scene.point_lights()[0].intensity, 0.0);
        assert!(!scene.graph().node(reflector).expect("reflector").transform.visible);
        assert!(
            scene
                .meshes()
                .iter()
                .any(|m| scene.graph().node(m.node).map(|n| n.name.as_str())
                    == Some("vr-puddle-fallback"))
        );
        let water_entry = scene.water_mut(water).expect("water");
        assert!(!water_entry.surface.planar_reflection);
        assert!(!water_entry.surface.ripples_sim);
        assert!(!scene.graph().node(grime).expect("grime").transform.visible);
        if let Geometry::Custom(mesh) = &scene.mesh_mut(sunbeam).expect("sunbeam").geometry {
            assert_eq!(mesh.indices, vec![6, 7, 8, 9, 10, 11]);
        } else {
            panic!("expected custom sunbeam mesh");
        }
    }
}
