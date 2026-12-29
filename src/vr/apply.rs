//! Applies a [`VrConfig`] to a loaded [`World`] or [`Scene`].

mod gather;
mod geometry;
mod grain;
mod levels;
mod lights;
mod overdraw;
mod shapes;
mod summer;

use relic::core::LightmapFilter;
use relic::prelude::*;

use super::bake::VrBakedTextures;
use super::{MirrorMode, VrConfig, WaterMode};
use crate::files::Files;
use crate::links::Link;
use crate::world::{SceneMark, World};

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
            self.apply_to_link(&mut link.link, link.name, bakes);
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
        self.apply_materials(scene, scene_name, SceneMark::default());
        self.apply_lightmaps(scene);
        self.apply_mirrors(scene);
        self.apply_water(scene);
        if self.water != WaterMode::Planar {
            scene.set_caustics(None);
        }
        self.apply_lights(scene, scene_name);
        self.apply_overdraw(scene, scene_name);
        self.apply_foliage_and_props(scene, scene_name);
        if self.simplify_micro_props {
            summer::prune(scene, scene_name);
            summer::paint(scene, scene_name);
            if self.thin {
                shapes::thin_room(scene, scene_name);
            }
            gather::gather(scene, scene_name);
        }
        if self.simplify_shaders {
            super::shaders::optimize_scene_shaders(scene);
            super::shaders::apply_baked_luts_to_scene(scene, bakes);
        }
    }

    /// Applies the per-material part of this configuration (coatings, detail, parallax, glass,
    /// shaders) to what was added to `scene` after `from` was taken: the tube a link joins into
    /// a zone that was adapted already. The whole-scene passes (mirrors, sunbeams, dust, lights)
    /// are left alone, so adapting a scene twice cannot thin it twice.
    pub fn apply_to_new_meshes(&self, scene: &mut Scene, scene_name: &str, from: SceneMark) {
        self.apply_materials(scene, scene_name, from);
        if self.simplify_shaders {
            super::shaders::optimize_mesh_shaders(scene, from.meshes);
        }
    }

    /// Applies this configuration to the ride called `name`, and to its scene everything that
    /// [`Self::apply_to_scene_with_bakes`] does.
    pub fn apply_to_link(&self, link: &mut Link, name: &str, bakes: &VrBakedTextures) {
        self.apply_to_scene_with_bakes(&mut link.scene, name, bakes);
        if self.thin {
            shapes::thin_ride(&mut link.scene, name, &link.rail);
        }
    }

    fn apply_materials(&self, scene: &mut Scene, scene_name: &str, from: SceneMark) {
        // Skinned meshes are only ever adapted with the whole scene.
        let skinned_from = if from == SceneMark::default() {
            0
        } else {
            usize::MAX
        };
        let nodes: Vec<(NodeId, bool, bool, bool)> = scene
            .meshes()
            .get(from.meshes..)
            .unwrap_or_default()
            .iter()
            .map(|m| (m.node, false))
            .chain(
                scene
                    .instanced_meshes()
                    .get(from.instanced..)
                    .unwrap_or_default()
                    .iter()
                    .map(|m| (m.node, true)),
            )
            .chain(
                scene
                    .skinned_meshes()
                    .get(skinned_from..)
                    .unwrap_or_default()
                    .iter()
                    .map(|m| (m.node, false)),
            )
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
                // The boards of the trolley lie before the rider on every slide of the third lap.
                let is_close =
                    (scene.graph().node(node)).is_some_and(|n| n.name == "trolley-boards");
                (node, is_instanced, is_foliage_name, is_close)
            })
            .collect();
        let is_summer = super::lamps::are_chosen(scene_name);
        let mut pictures = grain::Pictures::new();
        for (node, is_instanced, is_foliage_name, is_close) in nodes {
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
            // In the third lap some timber has no other picture than that of its grain.
            let is_all_there_is = is_summer && m.albedo_map.is_none();
            let grain_only = is_all_there_is && m.detail_map.is_some();
            if !self.detail_maps && !is_close && !is_all_there_is {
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
            if grain_only && !self.detail_maps && from == SceneMark::default() {
                grain::as_a_picture(scene, node, &mut pictures);
            }
        }
        if !self.clearcoat_wetness {
            // Non-depth-writing alpha overlays (grime, damp, chalk, glass, polythene film) lie
            // over already-shadowed opaque surfaces; skip shadow-atlas PCF on them.
            let transparent_meshes: Vec<NodeId> = scene
                .meshes()
                .get(from.meshes..)
                .unwrap_or_default()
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
                .get(skinned_from..)
                .unwrap_or_default()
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
                .get(from.meshes..)
                .unwrap_or_default()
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
                .get(from.meshes..)
                .unwrap_or_default()
                .iter()
                .map(|m| m.node)
                .chain(
                    scene
                        .skinned_meshes()
                        .get(skinned_from..)
                        .unwrap_or_default()
                        .iter()
                        .map(|m| m.node),
                )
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
                .get(skinned_from..)
                .unwrap_or_default()
                .iter()
                .map(|m| m.node)
                .chain(
                    scene
                        .meshes()
                        .get(from.meshes..)
                        .unwrap_or_default()
                        .iter()
                        .map(|m| m.node),
                )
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
                    .get(skinned_from..)
                    .unwrap_or_default()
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
}

#[cfg(test)]
mod tests;
