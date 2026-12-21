//! Applies a [`VrConfig`] to a loaded [`World`] or [`Scene`].

mod geometry;
mod lights;

use relic::core::LightmapFilter;
use relic::prelude::*;

use super::bake::VrBakedTextures;
use super::{MirrorMode, VrConfig, WaterMode};
use crate::files::Files;
use crate::world::World;

impl VrConfig {
    /// Raises the texture decode ceiling to `2048²` color / `1024²` data maps when resident-window
    /// zone streaming is active (`3–4` scenes resident instead of `21`).
    #[must_use]
    pub const fn with_streaming_texture_budget(mut self) -> Self {
        if let Some(c) = self.max_texels
            && c < 2048 * 2048
        {
            self.max_texels = Some(2048 * 2048);
        }
        if let Some(d) = self.data_max_texels
            && d < 1024 * 1024
        {
            self.data_max_texels = Some(1024 * 1024);
        }
        self
    }
    /// Applies this configuration uniformly to every loaded zone and link in `world`.
    pub fn apply_to_world(&self, world: &mut World) {
        self.apply_to_world_with_bakes(world, &VrBakedTextures::default());
    }

    /// Applies this configuration uniformly to every loaded zone and link in `world`, binding any
    /// pre-baked VR lookup textures (`vr/caustic_lut`, `vr/deep_end_grime`) present in `files`.
    pub fn apply_to_world_with_files(&self, world: &mut World, files: &Files) {
        let bakes = VrBakedTextures::load_optional(files);
        self.apply_to_world_with_bakes(world, &bakes);
    }

    /// Applies this configuration uniformly to `world` using pre-loaded [`VrBakedTextures`].
    pub fn apply_to_world_with_bakes(&self, world: &mut World, bakes: &VrBakedTextures) {
        for zone in world.zones.iter_mut().flatten() {
            self.apply_to_scene_with_bakes(&mut zone.zone.scene, zone.name, bakes);
        }
        for link in world.links.iter_mut().flatten() {
            self.apply_to_scene_with_bakes(&mut link.link.scene, link.name, bakes);
        }
    }

    /// Applies this configuration to one `scene` named `scene_name`.
    pub fn apply_to_scene(&self, scene: &mut Scene, scene_name: &str) {
        self.apply_to_scene_with_bakes(scene, scene_name, &VrBakedTextures::default());
    }

    /// Applies this configuration to one `scene` named `scene_name`, upgrading shaders with any
    /// available [`VrBakedTextures`].
    pub fn apply_to_scene_with_bakes(
        &self,
        scene: &mut Scene,
        scene_name: &str,
        bakes: &VrBakedTextures,
    ) {
        if let Some(fog) = &mut scene.fog {
            fog.probe_light = false;
        }
        self.apply_materials(scene, scene_name);
        self.apply_lightmaps(scene);
        self.apply_mirrors(scene);
        self.apply_water(scene);
        self.apply_lights(scene, scene_name);
        self.apply_overdraw(scene, scene_name);
        self.apply_foliage_and_props(scene, scene_name);
        if self.simplify_shaders {
            super::shaders::optimize_scene_shaders(scene);
            super::shaders::apply_baked_luts_to_scene(scene, bakes);
        }
    }

    fn apply_materials(&self, scene: &mut Scene, scene_name: &str) {
        let nodes: Vec<(NodeId, bool, bool)> = scene
            .meshes()
            .iter()
            .map(|m| (m.node, false))
            .chain(scene.instanced_meshes().iter().map(|m| (m.node, true)))
            .chain(scene.skinned_meshes().iter().map(|m| (m.node, false)))
            .map(|(node, is_instanced)| {
                let is_foliage_name = scene.graph().node(node).is_some_and(|n| {
                    let s = n.name.as_str();
                    matches!(
                        s,
                        "leaves"
                            | "foliage"
                            | "ivy"
                            | "fern"
                            | "moss"
                            | "vine"
                            | "fronds"
                            | "canopy"
                            | "bushes-outside"
                            | "tufts"
                            | "flowers"
                            | "meadow"
                    )
                });
                (node, is_instanced, is_foliage_name)
            })
            .collect();
        for (node, is_instanced, is_foliage_name) in nodes {
            let Some(m) = scene.material_mut(node) else {
                continue;
            };
            // Under 2x/4x MSAA, smooth non-foliage architectural alpha-cutouts (grates, railings,
            // signs, ironwork, lattice) via Ben Golus `fwidth` alpha-to-coverage while keeping A2C
            // off on dense foliage leaf cards so Adreno LRZ / Early-Z stays active.
            if self.msaa_samples <= 1 {
                m.alpha_to_coverage = false;
            } else {
                let is_foliage =
                    is_instanced || is_foliage_name || m.wind_sway > 0.0 || m.translucency > 0.0;
                if is_foliage {
                    if !self.foliage_shadows {
                        m.alpha_to_coverage = false;
                    }
                } else if m.alpha_cutoff > 0.0 && m.blend_mode == BlendMode::Opaque {
                    m.alpha_to_coverage = true;
                }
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
                if !m.depth_write && m.blend_mode == BlendMode::Alpha {
                    m.normal_map = None;
                }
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
            // Non-depth-writing alpha overlays (grime, damp, chalk, glass, polythene film) lie
            // over already-shadowed opaque surfaces; skip shadow-atlas PCF on them.
            let transparent_meshes: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    m.receive_shadow
                        && m.shader.is_none()
                        && !m.material.depth_write
                        && m.material.blend_mode == BlendMode::Alpha
                })
                .map(|m| m.node)
                .collect();
            for node in transparent_meshes {
                if let Some(entry) = scene.mesh_mut(node) {
                    entry.receive_shadow = false;
                }
            }
            let transparent_skinned: Vec<NodeId> = scene
                .skinned_meshes()
                .iter()
                .filter(|m| {
                    m.receive_shadow
                        && !m.material.depth_write
                        && m.material.blend_mode == BlendMode::Alpha
                })
                .map(|m| m.node)
                .collect();
            for node in transparent_skinned {
                if let Some(entry) = scene.skinned_mesh_mut(node) {
                    entry.receive_shadow = false;
                }
            }

            // Route transparent window-glass overlays (Greenhouse `glass-clear` / `fallen-glass`
            // and Depot `pane_dirty` / `tram_glass` / `tram_glass_dead`) to `Unlit` (`1` texture
            // fetch instead of full multi-light PBR + IBL + probe fetches).
            let unlit_glass: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    m.shader.is_none()
                        && m.material.blend_mode == BlendMode::Alpha
                        && !m.material.depth_write
                        && m.material.alpha_cutoff == 0.0
                        && (scene.graph().node(m.node).is_some_and(|n| {
                            matches!(
                                n.name.as_str(),
                                "glass-clear" | "fallen-glass" | "glass" | "roof-glass"
                            )
                        }) || (scene_name == "depot"
                            && m.material.double_sided
                            && m.material.albedo_map.is_some()
                            && m.material.roughness <= 0.51))
                })
                .map(|m| m.node)
                .collect();
            for node in unlit_glass {
                if let Some(m) = scene.material_mut(node) {
                    if m.emissive >= 0.0 {
                        m.color = m.color.map(|c| c * 0.95);
                    }
                    m.emissive = -0.95;
                }
            }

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
                            "shade-room"
                                | "shade-tenth"
                                | "whale-core"
                                | "then-whale-core"
                                | "plant-shade"
                                | "plant-earth"
                        )
                    })
                })
                .collect();
            for node in shadow_proxies {
                if let Some(m) = scene.material_mut(node) {
                    m.emissive = -1.0;
                }
            }
            // Route `whale-film` and `whale-streamers` clear polythene wrap to `Unlit` (`1` texture
            // fetch instead of skinned multi-light PBR), and single-side the closed `whale-film`
            // hull around the opaque whale.
            let whale_wraps: Vec<(NodeId, bool)> = scene
                .skinned_meshes()
                .iter()
                .map(|m| m.node)
                .chain(scene.meshes().iter().map(|m| m.node))
                .filter_map(|node| {
                    let name = scene.graph().node(node)?.name.as_str();
                    matches!(name, "whale-film" | "whale-streamers")
                        .then_some((node, name == "whale-film"))
                })
                .collect();
            for (node, is_closed_film) in whale_wraps {
                if let Some(m) = scene.material_mut(node) {
                    if is_closed_film {
                        m.double_sided = false;
                    }
                    if m.emissive >= 0.0 {
                        m.color = m.color.map(|c| c * 0.75);
                    }
                    m.emissive = -0.75;
                }
            }
            if scene_name == "whale" {
                let whale_padding: Vec<NodeId> = scene
                    .skinned_meshes()
                    .iter()
                    .filter(|m| {
                        scene.graph().node(m.node).is_some_and(|n| {
                            matches!(
                                n.name.as_str(),
                                "whale-foam" | "whale-card" | "whale-pallet" | "whale-baleen"
                            )
                        })
                    })
                    .map(|m| m.node)
                    .collect();
                for node in whale_padding {
                    if let Some(m) = scene.material_mut(node) {
                        m.normal_map = None;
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

    pub(super) fn apply_water(&self, scene: &mut Scene) {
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
                "wall-grime"
                    | "floor-dirt"
                    | "ground-cover"
                    | "now-rust"
                    | "weeps"
                    | "stains"
                    | "tube-wear"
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
            // distortion and are toggled visible per frame by `Air::show`; empty their geometry
            // when screen-copy transmission is disabled.
            for node in refractive_only {
                geometry::clear_custom_mesh(scene, node);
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
                // Empty custom mesh buffers as well as hiding the node so runtime `Trigger::Now`
                // (`EffectKind::Show`) cannot resurrect decorative grime/age/stain twins on Frame 0.
                geometry::clear_custom_mesh(scene, node);
                scene.set_visible(node, false);
            }
            // Hillside links spawn 6 stacked `560×125 m` double-sided `valley-fog` sheets; keep 2
            // single-sided mist banks (`idx % 3 == 0`: `y = 6.2 m` and `16.5 m`) so golden valley
            // mist depth is preserved while cutting stacked alpha overdraw outside the Depot.
            if valley_fog.len() > 1 {
                for (idx, node) in valley_fog.into_iter().enumerate() {
                    if idx % 3 == 0 {
                        if let Some(shader) = scene.shader_mut(node) {
                            shader.double_sided = false;
                            shader.uniforms[1][3] = (shader.uniforms[1][3] * 2.1).min(0.65);
                        }
                    } else {
                        geometry::clear_custom_mesh(scene, node);
                        scene.set_visible(node, false);
                    }
                }
            }
            // Single-side exterior-only hillside glass and wall-stain shaders (`depot-glass`,
            // `greenhouse-glass`, `weather`), keeping cabin `tram-glass` and indoor `glass-clear`
            // double-sided so interior windows stay visible.
            let exterior_hill_glass: Vec<NodeId> = scene
                .meshes()
                .iter()
                .filter(|m| {
                    m.shader.as_ref().is_some_and(|s| s.double_sided)
                        && scene.graph().node(m.node).is_some_and(|n| {
                            matches!(
                                n.name.as_str(),
                                "depot-glass" | "greenhouse-glass" | "weather"
                            )
                        })
                })
                .map(|m| m.node)
                .collect();
            for node in exterior_hill_glass {
                if let Some(shader) = scene.shader_mut(node) {
                    shader.double_sided = false;
                }
            }
        } else if self.simplify_shaders && valley_fog.len() > 1 {
            for (idx, node) in valley_fog.into_iter().enumerate() {
                if idx % 2 == 0 {
                    if let Some(shader) = scene.shader_mut(node) {
                        shader.double_sided = false;
                        shader.uniforms[1][3] = (shader.uniforms[1][3] * 1.65).min(0.65);
                    }
                } else {
                    geometry::clear_custom_mesh(scene, node);
                    scene.set_visible(node, false);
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

#[cfg(test)]
mod tests;
