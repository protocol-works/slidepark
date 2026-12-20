//! Foliage thinning, wind-sway pruning, and per-zone/link shadow-caster and fog-distance culling
//! for [`super::VrConfig`].

use relic::prelude::*;

use super::VrConfig;

impl VrConfig {
    pub(super) fn apply_foliage_and_props(&self, scene: &mut Scene, scene_name: &str) {
        let density = self.foliage_density.clamp(0.25, 1.0);
        let is_hill_ride = scene_name.contains("tram") || scene_name.contains("slide");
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
                // On moving hillside rides, keep near trees casting shadows and unshadow/still
                // mid-distance trunks and crowns.
                if is_hill_ride
                    && matches!(name.as_str(), "mid-wood" | "mid-trees")
                    && let Some(inst) = scene.instanced_mesh_mut(node)
                {
                    inst.cast_shadow = false;
                    inst.material.wind_sway = 0.0;
                }
            }
            if is_cutout && let Some(inst) = scene.instanced_mesh_mut(node) {
                if !self.foliage_shadows {
                    inst.cast_shadow = false;
                }
                // Skip A2C coverage overhead and vertex wind sway on distant/background foliage &
                // small floor tufts.
                if self.simplify_micro_props
                    && matches!(name.as_str(), "bushes-outside" | "tufts" | "flowers")
                {
                    inst.material.alpha_to_coverage = false;
                    if name == "bushes-outside" {
                        inst.material.wind_sway = 0.0;
                    }
                }
                let effective = if name == "bushes-outside" && density < 0.999 {
                    0.25
                } else if is_hill_ride
                    && density < 0.999
                    && matches!(
                        name.as_str(),
                        "far-trees" | "mid-trees" | "thorn" | "bramble"
                    )
                {
                    0.35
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
        if self.simplify_micro_props {
            // Disable A2C and vertex wind sway on exterior tree billboards behind greenhouse glass.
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
                    mat.wind_sway = 0.0;
                }
                if density < 0.999
                    && let Some(entry) = scene.mesh_mut(node)
                    && let Geometry::Custom(mesh) = &mut entry.geometry
                {
                    let quads = mesh.indices.len() / 6;
                    if quads > 2 {
                        std::sync::Arc::make_mut(mesh)
                            .indices
                            .truncate((quads / 2) * 6);
                    }
                }
            }
            self.prune_distant_and_micro_shadows(scene, scene_name);
        }
    }

    fn prune_distant_and_micro_shadows(&self, scene: &mut Scene, scene_name: &str) {
        match scene_name {
            // Cistern repeats 143 vaulted bays 37 m beyond the walkable platform into solid fog
            // (`FOG = 5..35 m`) and lights shadows solely from its central oculus spotlight.
            // Keep the walkable platform plus the full first surrounding 3-bay chunk ring (`cx=1`
            // and `cz=1`), cull fog-buried `cx >= 2` / `cz >= 2` masonry chunks and outer `dapple`
            // caustic skins (clearing indices so `kit::swap` `EffectKind::Show` cannot resurrect
            // them on Frame 0), and unshadow bobbing props so the spotlight shadow cache settles.
            "cistern" => {
                let candidates: Vec<(NodeId, bool, bool)> = scene
                    .meshes()
                    .iter()
                    .filter_map(|m| {
                        let name = scene.graph().node(m.node)?.name.as_str();
                        let b = scene.node_world_aabb(m.node)?;
                        let c = b.center();
                        let hide_beyond_fog = (m.material.blend_mode == BlendMode::Opaque
                            && matches!(name, "brick" | "stone" | "pit-floor")
                            && (c.x > 16.0 || c.z < -18.0))
                            || (name == "dapple" && (c.x > 8.0 || c.z < -13.0));
                        let dynamic_or_micro = matches!(
                            name,
                            "eye-weed" | "now-pail" | "then-pail" | "gate"
                        ) || name.contains("boat")
                            || name.contains("hull")
                            || name.contains("oar")
                            || name.contains("lantern")
                            || b.size().max_element() < 0.75;
                        let unshadow = m.cast_shadow
                            && (dynamic_or_micro
                                || b.max.x < -4.8
                                || b.min.x > 4.8
                                || b.max.z < -9.2
                                || b.min.z > 0.2);
                        (hide_beyond_fog || unshadow).then_some((m.node, hide_beyond_fog, unshadow))
                    })
                    .collect();
                for (node, hide, unshadow) in candidates {
                    if hide {
                        if let Some(entry) = scene.mesh_mut(node)
                            && let Geometry::Custom(mesh) = &mut entry.geometry
                        {
                            std::sync::Arc::make_mut(mesh).indices.clear();
                        }
                        scene.set_visible(node, false);
                    }
                    if unshadow && let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
            }
            // In Whale Hall, the swimming whale invalidates the 80 m sun spotlight shadow tile
            // every frame. Static hall bounce is already baked into lightmaps; keep live shadow
            // casting on all `SkinnedMesh`es (`whale-core`, `whale-pallet`, `then-whale-core`,
            // `then-gondola`) plus overhead `roof-beams`, `skylight-curbs`, and `skylight-bars`,
            // and disable `receive_shadow` on roof/outer meshes above/outside the sun cone.
            "whale" => {
                let roof_non_receivers: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.receive_shadow
                            && scene.graph().node(m.node).is_some_and(|n| {
                                matches!(
                                    n.name.as_str(),
                                    "roof-boards"
                                        | "roof-purlins"
                                        | "roof-outer"
                                        | "roof-shoes"
                                        | "skylight-curbs"
                                        | "skylight-bars"
                                        | "wall-outer"
                                )
                            })
                    })
                    .map(|m| m.node)
                    .collect();
                for node in roof_non_receivers {
                    if let Some(mesh) = scene.mesh_mut(node) {
                        mesh.receive_shadow = false;
                    }
                }
                let unshadow_meshes: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && !scene.graph().node(m.node).is_some_and(|n| {
                                matches!(
                                    n.name.as_str(),
                                    "roof-beams" | "skylight-curbs" | "skylight-bars"
                                )
                            })
                    })
                    .map(|m| m.node)
                    .collect();
                for node in unshadow_meshes {
                    if let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
                let unshadow_inst: Vec<NodeId> = scene
                    .instanced_meshes()
                    .iter()
                    .filter(|m| m.mesh.cast_shadow)
                    .map(|m| m.node)
                    .collect();
                for node in unshadow_inst {
                    if let Some(inst) = scene.instanced_mesh_mut(node) {
                        inst.cast_shadow = false;
                    }
                }
            }
            // Drop sub-0.75 m detail meshes from directional CSM shadow rasterization while keeping
            // all architectural shells, roofs, trusses, frames, trams, and furniture shadows.
            "greenhouse" | "depot" | "deep-end" => {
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
            // Moving hillside rides: drop < 1.5 m micro-props, flanges, and straps from per-frame
            // CSM shadow rasterization while keeping slide tubes/towers, buildings, and tram car.
            name if name.contains("tram") || name.contains("slide") => {
                let micro: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && scene
                                .node_world_aabb(m.node)
                                .is_some_and(|b| b.size().max_element() < 1.5)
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
