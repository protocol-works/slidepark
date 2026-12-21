//! Transparent overdraw for [`super::VrConfig`]: sunbeams, decals, silt, dust motes, refraction-only
//! sheets and valley fog.

use relic::prelude::*;

use super::geometry;
use super::{VrConfig, WaterMode};

impl VrConfig {
    pub(super) fn apply_overdraw(&self, scene: &mut Scene, scene_name: &str) {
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
