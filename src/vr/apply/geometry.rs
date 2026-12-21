//! Foliage thinning, wind-sway pruning, and per-zone/link shadow-caster and fog-distance culling
//! for [`super::VrConfig`].

use relic::prelude::*;

use super::VrConfig;

impl VrConfig {
    pub(super) fn apply_foliage_and_props(&self, scene: &mut Scene, scene_name: &str) {
        let density = self.foliage_density.clamp(0.25, 1.0);
        let is_tram = scene_name.contains("tram");
        let is_hill_ride = is_tram || scene_name.contains("slide");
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
                    if name == "mid-wood" && density < 0.999 {
                        thin_instances(inst, 0.45);
                    }
                }
            }
            if is_cutout && let Some(inst) = scene.instanced_mesh_mut(node) {
                if !self.foliage_shadows {
                    inst.cast_shadow = false;
                }
                // Skip A2C coverage overhead and vertex wind sway on distant/background foliage &
                // small floor/meadow tufts.
                if self.simplify_micro_props
                    && matches!(
                        name.as_str(),
                        "bushes-outside" | "tufts" | "flowers" | "meadow"
                    )
                {
                    inst.material.alpha_to_coverage = false;
                    if name == "bushes-outside" || (is_hill_ride && name == "meadow") {
                        inst.material.wind_sway = 0.0;
                    }
                }
                let effective = if density < 0.999
                    && (name == "bushes-outside"
                        || (is_hill_ride
                            && matches!(
                                name.as_str(),
                                "meadow" | "far-trees" | "mid-trees" | "thorn" | "bramble"
                            )))
                {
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
        if self.simplify_micro_props {
            if is_hill_ride {
                let unshadow_hill: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && scene.graph().node(m.node).is_some_and(|n| {
                                matches!(n.name.as_str(), "near-wood" | "greenhouse-frame")
                            })
                    })
                    .map(|m| m.node)
                    .collect();
                for node in unshadow_hill {
                    if let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
            }
            // Disable A2C and vertex wind sway on exterior tree billboards behind greenhouse glass
            // and merged hillside tree leaf batches (`near-boughs`, `near-sprays`), thinning their
            // 4-vertex leaf cards evenly across every tree in the batch.
            let leaf_batches: Vec<(NodeId, f32)> = scene
                .meshes()
                .iter()
                .filter_map(|m| {
                    let keep = match scene.graph().node(m.node)?.name.as_str() {
                        "trees" => 0.50,
                        "near-boughs" => {
                            if is_tram {
                                0.42
                            } else {
                                0.55
                            }
                        }
                        "near-sprays" => {
                            if is_tram {
                                0.30
                            } else {
                                0.40
                            }
                        }
                        _ => return None,
                    };
                    Some((m.node, keep))
                })
                .collect();
            for (node, keep) in leaf_batches {
                if let Some(mat) = scene.material_mut(node) {
                    mat.alpha_to_coverage = false;
                    mat.wind_sway = 0.0;
                }
                if density < 0.999
                    && let Some(entry) = scene.mesh_mut(node)
                    && let Geometry::Custom(mesh) = &mut entry.geometry
                {
                    thin_leaf_quads(std::sync::Arc::make_mut(mesh), keep);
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
                        clear_custom_mesh(scene, node);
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
                                matches!(n.name.as_str(), "roof-beams" | "skylight-curbs")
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
                let loose_boards: Vec<NodeId> = scene
                    .skinned_meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && scene
                                .graph()
                                .node(m.node)
                                .is_some_and(|n| n.name == "loose-board")
                    })
                    .map(|m| m.node)
                    .collect();
                for node in loose_boards {
                    if let Some(skin) = scene.skinned_mesh_mut(node) {
                        skin.cast_shadow = false;
                    }
                }
            }
            // Drop sub-0.75 m detail meshes and merged 1988 small-prop clutter batches from
            // directional CSM shadow rasterization while keeping all architectural shells, roofs,
            // trusses, frames, columns, slides, trams, and furniture shadows.
            "greenhouse" | "depot" | "deep-end" | "hall" => {
                let micro: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && (scene
                                .node_world_aabb(m.node)
                                .is_some_and(|b| b.size().max_element() < 0.75)
                                || scene.graph().node(m.node).is_some_and(|n| {
                                    let name = n.name.as_str();
                                    (scene_name == "deep-end"
                                        && (matches!(
                                            name,
                                            "lane-rope"
                                                | "towel-then"
                                                | "sandals-then"
                                                | "radio"
                                                | "bag"
                                                | "pegs"
                                                | "bill"
                                                | "hat"
                                                | "hat-band"
                                                | "cool"
                                                | "glass"
                                                | "air-bed"
                                                | "inner-tube"
                                                | "lane-float"
                                                | "thrown-in"
                                                | "boat"
                                                | "boat-core"
                                                | "ring-white"
                                                | "ring-colour"
                                                | "swim-ring"
                                                | "beach-ball"
                                                | "kickboard"
                                                | "turtle"
                                        ) || name.contains("bunting")))
                                        || (scene_name == "hall" && name.starts_with("sunday-"))
                                }))
                    })
                    .map(|m| m.node)
                    .collect();
                for node in micro {
                    if let Some(mesh) = scene.mesh_mut(node) {
                        mesh.cast_shadow = false;
                    }
                }
            }
            // Moving hillside rides: drop < 2.0 m detail props, flanges, and straps from per-frame
            // CSM shadow rasterization while keeping slide tubes/towers, buildings, and tram car.
            name if name.contains("tram") || name.contains("slide") => {
                let is_tram = name.contains("tram");
                let micro: Vec<NodeId> = scene
                    .meshes()
                    .iter()
                    .filter(|m| {
                        m.cast_shadow
                            && scene.graph().node(m.node).is_some_and(|n| {
                                let nm = n.name.as_str();
                                (is_tram
                                    && (nm.starts_with("tube-")
                                        || matches!(nm, "tram-iron" | "tram-floor")))
                                    || (!nm.contains("tram")
                                        && !nm.contains("tube")
                                        && scene
                                            .node_world_aabb(m.node)
                                            .is_some_and(|b| b.size().max_element() < 2.0))
                            })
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

/// Clears indices, vertices, and lightmap UVs on a [`Geometry::Custom`] mesh attachment so culled
/// meshes retain zero vertex-buffer memory and skip CPU AABB scans even if toggled visible.
pub(super) fn clear_custom_mesh(scene: &mut Scene, node: NodeId) {
    if let Some(entry) = scene.mesh_mut(node)
        && let Geometry::Custom(mesh) = &mut entry.geometry
    {
        let data = std::sync::Arc::make_mut(mesh);
        data.indices.clear();
        data.vertices.clear();
        data.lightmap_uvs.clear();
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

/// Deterministically keeps `keep_ratio` (`0.0..1.0`) of 4-vertex leaf cards across `mesh` without
/// splitting individual quads (even after Forsyth triangle reordering) so every merged tree in a
/// hillside grove keeps a balanced canopy silhouette.
fn thin_leaf_quads(mesh: &mut MeshData, keep_ratio: f32) {
    let tris = mesh.indices.len() / 3;
    if tris <= 4 {
        return;
    }
    let (tri_chunks, _) = mesh.indices.as_chunks::<3>();
    let four_vert_quads = tri_chunks
        .iter()
        .all(|t| t[0] / 4 == t[1] / 4 && t[1] / 4 == t[2] / 4);
    if four_vert_quads {
        let threshold = (keep_ratio.clamp(0.1, 1.0) * 65_536.0).round() as u32;
        let mut out = Vec::with_capacity(mesh.indices.len());
        for tri in tri_chunks {
            let quad_id = u32::from(tri[0] / 4);
            let h = (quad_id.wrapping_mul(2_654_435_761) >> 16) & 0xffff;
            if h < threshold {
                out.extend_from_slice(tri);
            }
        }
        if !out.is_empty() {
            mesh.indices = out;
        }
    } else {
        let keep_tris = ((tris as f32) * keep_ratio).round().max(1.0) as usize;
        mesh.indices.truncate(keep_tris.min(tris) * 3);
    }
}
