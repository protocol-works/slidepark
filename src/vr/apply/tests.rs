use super::*;
use crate::film::{Film, Filmed};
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
    let tile_node = scene.add(Mesh::new(
        PlaneGeometry::new(1.0, 1.0),
        StandardMaterial::from_hex(0xb9d3d6).with_ior(1.2),
    ));
    let proxy_node = scene.add(
        Mesh::new(
            BoxGeometry::cube(1.0),
            StandardMaterial::from_hex(0x14140f).with_roughness(1.0),
        )
        .with_name("shade-room"),
    );

    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut scene, "hall");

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

    let tile = scene.material_mut(tile_node).expect("tile material");
    assert_eq!(tile.ior, 1.5);

    let proxy = scene.material_mut(proxy_node).expect("proxy material");
    assert_eq!(proxy.emissive, -1.0);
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
    assert_eq!(scene.directional_light.csm_max_distance, 26.0);
    assert_eq!(scene.point_lights()[0].intensity, 0.0);
    assert!(
        !scene
            .graph()
            .node(reflector)
            .expect("reflector")
            .transform
            .visible
    );
    assert!(scene.meshes().iter().any(|m| {
        scene.graph().node(m.node).map(|n| n.name.as_str()) == Some("vr-puddle-fallback")
    }));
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

#[test]
fn cistern_and_depot_decals_and_fog_cull_strip_overlays_without_touching_puddles() {
    let quad = || {
        Geometry::custom(MeshData::new(
            vec![
                Vertex::new([-0.5, 0.0, -0.5], [0.0, 1.0, 0.0], [0.0, 0.0]),
                Vertex::new([0.5, 0.0, -0.5], [0.0, 1.0, 0.0], [1.0, 0.0]),
                Vertex::new([0.5, 0.0, 0.5], [0.0, 1.0, 0.0], [1.0, 1.0]),
                Vertex::new([-0.5, 0.0, 0.5], [0.0, 1.0, 0.0], [0.0, 1.0]),
            ],
            vec![0, 1, 2, 0, 2, 3],
        ))
    };

    let mut cistern = blank_scene(0x000000);
    cistern.fog = Some(Fog::new(0x1b2829, 5.0, 35.0).with_probe_light(true));
    cistern.add_rect_area_light(RectAreaLight::look_at(
        Vec3::Y,
        Vec3::ZERO,
        0xffffff,
        1.0,
        10.0,
        10.0,
    ));
    let near_brick = cistern.add(
        Mesh::new(quad(), StandardMaterial::from_hex(0x884433))
            .with_name("brick")
            .with_position(Vec3::new(0.0, 1.0, -4.0)),
    );
    let ring_brick = cistern.add(
        Mesh::new(quad(), StandardMaterial::from_hex(0x884433))
            .with_name("brick")
            .with_position(Vec3::new(13.5, 1.0, -9.0)),
    );
    let far_brick = cistern.add(
        Mesh::new(quad(), StandardMaterial::from_hex(0x884433))
            .with_name("brick")
            .with_position(Vec3::new(22.0, 1.0, 0.0)),
    );
    let near_dapple = cistern.add(
        Mesh::from_shader(
            quad(),
            ShaderMaterial::from_fragment(
                "@fragment fn fs_main(in: VertOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
            )
            .additive(),
        )
        .with_name("dapple")
        .with_position(Vec3::new(0.0, 1.0, -4.0)),
    );
    let outer_dapple = cistern.add(
        Mesh::from_shader(
            quad(),
            ShaderMaterial::from_fragment(
                "@fragment fn fs_main(in: VertOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
            )
            .additive(),
        )
        .with_name("dapple")
        .with_position(Vec3::new(13.5, 1.0, -9.0)),
    );
    let weed = cistern.add(
        Mesh::new(quad(), StandardMaterial::from_hex(0x336644))
            .with_name("eye-weed")
            .with_position(Vec3::new(0.0, 4.0, -4.5)),
    );
    let age_twin = cistern.add(
        Mesh::new(
            quad(),
            StandardMaterial::from_hex(0x333333)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
        )
        .with_name("brick"),
    );

    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut cistern, "cistern");

    assert!(!cistern.fog.expect("cistern fog").probe_light);
    assert!(cistern.rect_area_lights().is_empty());
    assert!(cistern.graph().world_visible(near_brick));
    assert!(cistern.graph().world_visible(ring_brick));
    assert!(!cistern.graph().world_visible(far_brick));
    if let Geometry::Custom(mesh) = &cistern.mesh_mut(far_brick).expect("far brick").geometry {
        assert!(mesh.indices.is_empty());
        assert!(mesh.vertices.is_empty());
    }
    assert!(cistern.graph().world_visible(near_dapple));
    assert!(!cistern.graph().world_visible(outer_dapple));
    if let Geometry::Custom(mesh) = &cistern
        .mesh_mut(outer_dapple)
        .expect("outer dapple")
        .geometry
    {
        assert!(mesh.indices.is_empty());
        assert!(mesh.vertices.is_empty());
    }
    assert!(!cistern.mesh_mut(weed).expect("eye-weed").cast_shadow);
    if let Geometry::Custom(mesh) = &cistern.mesh_mut(age_twin).expect("age twin").geometry {
        assert!(mesh.indices.is_empty());
    } else {
        panic!("expected custom age twin mesh");
    }

    let mut depot = blank_scene(0x000000);
    let leaves = depot.add(Mesh::new(
        quad(),
        StandardMaterial::from_hex(0x554422)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_roughness(0.8),
    ));
    let depot_norm = depot.add_texture(Texture2D::solid_rgba8([128, 128, 255, 255], false));
    let puddles = depot.add(Mesh::new(
        quad(),
        StandardMaterial::from_hex(0x22282a)
            .with_normal_map(depot_norm)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_roughness(0.72),
    ));

    let depot_tex = depot.add_texture(Texture2D::solid_rgba8([200, 200, 200, 128], true));
    let tram_glass = depot.add(Mesh::new(
        quad(),
        StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(depot_tex)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_double_sided(true)
            .with_roughness(0.22),
    ));

    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut depot, "depot");

    if let Geometry::Custom(mesh) = &depot.mesh_mut(leaves).expect("leaves").geometry {
        assert!(mesh.indices.is_empty());
    }
    let puddles_entry = depot.mesh_mut(puddles).expect("puddles");
    assert!(!puddles_entry.receive_shadow);
    assert!(puddles_entry.material.normal_map.is_none());
    if let Geometry::Custom(mesh) = &puddles_entry.geometry {
        assert_eq!(mesh.indices.len(), 6);
    }
    let glass_entry = depot.mesh_mut(tram_glass).expect("tram glass");
    assert!(!glass_entry.receive_shadow);
    assert!(glass_entry.material.double_sided);
    assert_eq!(glass_entry.material.emissive, -0.95);

    let mut greenhouse = blank_scene(0x000000);
    let gh_glass = greenhouse.add(
        Mesh::new(
            quad(),
            StandardMaterial::from_hex(0xffffff)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_double_sided(true),
        )
        .with_name("glass-clear"),
    );
    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut greenhouse, "greenhouse");
    let gh_entry = greenhouse.mesh_mut(gh_glass).expect("glass-clear");
    assert!(!gh_entry.receive_shadow);
    assert!(gh_entry.material.double_sided);
    assert_eq!(gh_entry.material.emissive, -0.95);

    let mut tram = blank_scene(0x000000);
    tram.directional_light = DirectionalLight::new(Vec3::Y, 5.0)
        .with_cast_shadow(true)
        .with_csm(4, 120.0);
    let depot_glass_ext = tram.add(
        Mesh::new(quad(), StandardMaterial::default())
            .with_shader(
                ShaderMaterial::from_fragment(
                    "@fragment fn fs_main(in: VertOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
                )
                .transparent()
                .with_double_sided(true),
            )
            .with_name("depot-glass"),
    );
    let tram_glass_cab = tram.add(
        Mesh::new(quad(), StandardMaterial::default())
            .with_shader(
                ShaderMaterial::from_fragment(
                    "@fragment fn fs_main(in: VertOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
                )
                .transparent()
                .with_double_sided(true),
            )
            .with_name("tram-glass"),
    );
    let meadow = tram.add_instanced_mesh(
        InstancedMesh::from_matrices(
            quad(),
            StandardMaterial::from_hex(0x668844)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
                .with_wind_sway(0.3),
            vec![Mat4::IDENTITY; 20],
        )
        .with_name("meadow"),
    );
    let near_wood = tram.add(
        Mesh::new(BoxGeometry::cube(4.0), StandardMaterial::from_hex(0x554433))
            .with_name("near-wood"),
    );
    let gh_frame = tram.add(
        Mesh::new(
            BoxGeometry::cube(12.0),
            StandardMaterial::from_hex(0x334433),
        )
        .with_name("greenhouse-frame"),
    );
    let leaf_cards = MeshData::new(
        vec![Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2]); 40],
        (0..10_u16)
            .flat_map(|q| {
                let b = q * 4;
                [b, b + 1, b + 2, b, b + 2, b + 3]
            })
            .collect(),
    );
    let near_sprays = tram.add(
        Mesh::new(
            Geometry::custom(leaf_cards),
            StandardMaterial::from_hex(0x668844)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
                .with_wind_sway(0.2),
        )
        .with_name("near-sprays"),
    );
    let ground_cover = tram.add(
        Mesh::new(
            quad(),
            StandardMaterial::from_hex(0x445533).transparent(1.0),
        )
        .with_name("ground-cover"),
    );
    let mut fog_nodes = Vec::new();
    for _ in 0..6 {
        let bank = ShaderMaterial::from_fragment(
            "@fragment fn fs_main(in: VertOut) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
        )
        .with_uniform(1, [0.5, 0.5, 0.5, 0.1])
        .transparent()
        .with_double_sided(true);
        fog_nodes.push(
            tram.add(
                Mesh::new(quad(), StandardMaterial::default())
                    .with_shader(bank)
                    .with_name("valley-fog"),
            ),
        );
    }
    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut tram, "tram-depot-observatory");
    assert_eq!(tram.directional_light.csm_max_distance, 15.0);
    assert!(
        !tram
            .shader_mut(depot_glass_ext)
            .expect("depot-glass")
            .double_sided
    );
    assert!(
        tram.shader_mut(tram_glass_cab)
            .expect("tram-glass")
            .double_sided
    );
    let meadow_inst = tram.instanced_mesh_mut(meadow).expect("meadow");
    assert!(!meadow_inst.material.alpha_to_coverage);
    assert_eq!(meadow_inst.material.wind_sway, 0.0);
    assert_eq!(meadow_inst.instance_count(), 5);
    assert!(!tram.mesh_mut(near_wood).expect("near-wood").cast_shadow);
    assert!(
        !tram
            .mesh_mut(gh_frame)
            .expect("greenhouse-frame")
            .cast_shadow
    );
    let sprays_entry = tram.mesh_mut(near_sprays).expect("near-sprays");
    assert!(!sprays_entry.material.alpha_to_coverage);
    assert_eq!(sprays_entry.material.wind_sway, 0.0);
    if let Geometry::Custom(mesh) = &sprays_entry.geometry {
        assert!(mesh.indices.len() < 60 && mesh.indices.len() % 6 == 0);
    }
    assert!(!tram.graph().world_visible(ground_cover));
    if let Geometry::Custom(mesh) = &tram.mesh_mut(ground_cover).expect("ground-cover").geometry {
        assert!(mesh.indices.is_empty());
    }
    let visible_fog: Vec<NodeId> = fog_nodes
        .into_iter()
        .filter(|&n| tram.graph().world_visible(n))
        .collect();
    assert_eq!(visible_fog.len(), 2);
    for node in visible_fog {
        let shader = tram.shader_mut(node).expect("fog shader");
        assert!(!shader.double_sided);
        assert!((shader.uniforms[1][3] - 0.21).abs() < 1e-5);
    }

    let mut whale = blank_scene(0x000000);
    whale.add_spot_light(SpotLight::look_at(
        Vec3::Y * 12.0,
        Vec3::ZERO,
        0xffffff,
        8.0,
        80.0,
        0.5,
    ));
    whale.add_spot_light(
        SpotLight::look_at(Vec3::Y * 3.0, Vec3::ZERO, 0xffe2b8, 40.0, 60.0, 0.86)
            .with_cast_shadow(true),
    );
    whale.add_spot_light(
        SpotLight::look_at(Vec3::Y * 5.0, Vec3::ZERO, 0xffb268, 13.0, 9.0, 1.24)
            .with_cast_shadow(true),
    );
    whale.add_spot_light(SpotLight::new(
        Vec3::ZERO,
        Vec3::NEG_Z,
        0xfff1d6,
        0.0,
        22.0,
        0.42,
    ));
    whale.add_point_light(PointLight::new(Vec3::Y * 2.0, 0xffb268, 2.6, 7.0));
    whale.add_point_light(PointLight::new(Vec3::Y * 3.0, 0xffb268, 1.6, 6.5));
    whale.add_point_light(PointLight::new(Vec3::Y * 6.0, 0xeaf4ff, 0.0, 22.0));
    let wear = whale.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(30.0, 24.0)),
            StandardMaterial::from_hex(0xffffff)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
        )
        .with_name("today"),
    );
    let chalk = whale.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(1.2, 0.8)),
            StandardMaterial::from_hex(0xffffff)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
        )
        .with_name("today"),
    );
    let wall = whale.add(
        Mesh::new(BoxGeometry::cube(8.0), StandardMaterial::from_hex(0x888888))
            .with_name("hall-wall"),
    );
    let beams = whale.add(
        Mesh::new(BoxGeometry::cube(8.0), StandardMaterial::from_hex(0x664422))
            .with_name("roof-beams"),
    );
    let roof_boards = whale.add(
        Mesh::new(BoxGeometry::cube(8.0), StandardMaterial::from_hex(0x887766))
            .with_name("roof-boards"),
    );
    let joint = whale.add_group("bone", Transform::IDENTITY);
    let skeleton = Skeleton::new(vec![joint], vec![Mat4::IDENTITY]);
    let skinned_mesh_data = MeshData::new(
        vec![Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2]); 3],
        vec![0, 1, 2],
    );
    let core = whale.add_skinned_mesh(
        SkinnedMesh::new(
            skinned_mesh_data.clone(),
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skeleton.clone(),
            StandardMaterial::from_hex(0x557777).with_clearcoat(0.8, 0.1),
        )
        .with_name("whale-core"),
    );
    let film = whale.add_skinned_mesh(
        SkinnedMesh::new(
            skinned_mesh_data.clone(),
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skeleton.clone(),
            StandardMaterial::from_hex(0xffffff)
                .with_clearcoat(0.9, 0.05)
                .transparent(1.0)
                .with_double_sided(true),
        )
        .with_name("whale-film"),
    );
    let loose_board = whale.add_skinned_mesh(
        SkinnedMesh::new(
            skinned_mesh_data,
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skeleton,
            StandardMaterial::from_hex(0x998866),
        )
        .with_name("loose-board"),
    );
    VrPreset::Quest3Crisp
        .config()
        .apply_to_scene(&mut whale, "whale");
    assert!(!whale.mesh_mut(wall).expect("wall").cast_shadow);
    assert!(whale.mesh_mut(wall).expect("wall").receive_shadow);
    assert!(whale.mesh_mut(beams).expect("beams").cast_shadow);
    assert!(
        !whale
            .mesh_mut(roof_boards)
            .expect("roof-boards")
            .receive_shadow
    );
    assert!(whale.skinned_mesh(core).expect("core").cast_shadow);
    assert!(
        !whale
            .skinned_mesh(loose_board)
            .expect("loose-board")
            .cast_shadow
    );
    assert!(!whale.skinned_mesh(film).expect("film").receive_shadow);
    assert!(!whale.spot_lights()[1].cast_shadow);
    assert_eq!(whale.spot_lights()[1].range, 14.0);
    assert!(!whale.spot_lights()[2].cast_shadow);
    assert_eq!(whale.spot_lights()[2].intensity, 0.0);
    assert_eq!(whale.spot_lights()[3].range, 22.0);
    assert_eq!(whale.point_lights()[0].intensity, 0.0);
    assert_eq!(whale.point_lights()[1].intensity, 1.6);
    assert_eq!(whale.point_lights()[2].range, 11.0);
    if let Geometry::Custom(mesh) = &whale.mesh_mut(wear).expect("wear").geometry {
        assert!(mesh.indices.is_empty());
    }
    if let Geometry::Custom(mesh) = &whale.mesh_mut(chalk).expect("chalk").geometry {
        assert_eq!(mesh.indices.len(), 6);
    }
    let core_mat = whale.material_mut(core).expect("core mat");
    assert_eq!(core_mat.clearcoat, 0.0);
    assert_eq!(core_mat.emissive, -1.0);
    let film_mat = whale.material_mut(film).expect("film mat");
    assert_eq!(film_mat.clearcoat, 0.0);
    assert!(!film_mat.double_sided);
    assert_eq!(film_mat.emissive, -0.75);

    let mut deep_end = blank_scene(0x000000);
    deep_end.directional_light = DirectionalLight::new(Vec3::Y, 3.0);
    deep_end.add_point_light(PointLight::new(Vec3::Y, 0xffa050, 0.8, 5.5));
    deep_end.add_point_light(PointLight::new(Vec3::NEG_Y, 0xffc880, 2.2, 6.0));
    let lane_rope = deep_end.add(
        Mesh::new(BoxGeometry::cube(8.0), StandardMaterial::from_hex(0xcc4433))
            .with_name("lane-rope"),
    );
    let cfg = VrPreset::Quest3Crisp.config();
    assert_eq!(cfg.render_scale, 0.64);
    cfg.apply_to_scene(&mut deep_end, "deep-end");
    assert_eq!(deep_end.point_lights()[0].intensity, 0.0);
    assert_eq!(deep_end.point_lights()[1].intensity, 2.2);
    assert!(!deep_end.mesh_mut(lane_rope).expect("lane-rope").cast_shadow);

    // Simulate per-frame 1988 batten/festoon point lights turning on (> 3 total active lights):
    // `clamp_frame_lights` keeps the top `budget = 3 - 2 = 1` non-shadow point light.
    let mut hall_1988 = blank_scene(0x000000);
    hall_1988.directional_light = DirectionalLight::new(Vec3::Y, 4.0);
    hall_1988.add_spot_light(SpotLight::look_at(
        Vec3::Y * 4.0,
        Vec3::ZERO,
        0xffffff,
        2.0,
        12.0,
        0.6,
    ));
    for intensity in [0.4_f32, 1.5, 0.9, 2.1, 0.6] {
        hall_1988.add_point_light(PointLight::new(Vec3::Y, 0xffeedd, intensity, 6.0));
    }
    let sunday_towels = hall_1988.add(
        Mesh::new(BoxGeometry::cube(8.0), StandardMaterial::from_hex(0xdd8844))
            .with_name("sunday-towels"),
    );
    cfg.apply_to_scene(&mut hall_1988, "hall");
    cfg.clamp_frame_lights(&mut hall_1988);
    assert!(
        !hall_1988
            .mesh_mut(sunday_towels)
            .expect("sunday-towels")
            .cast_shadow
    );
    let intensities: Vec<f32> = hall_1988
        .point_lights()
        .iter()
        .map(|l| l.intensity)
        .collect();
    assert_eq!(intensities, vec![0.0, 0.0, 0.0, 2.1, 0.0]);
}

/// The light of 1936 and the lamps it is made of are never both in the picture.
#[test]
fn baked_lamps_burn_or_are_baked_with_every_preset() {
    use crate::bake::FilmLight;
    use crate::vr::lamps::Dimmer;

    let mut culls_none = VrPreset::Quest3Crisp.config();
    culls_none.cull_specular_only_lamps = false;
    for (config, baked) in [
        (VrPreset::Quest3Crisp.config(), true),
        (VrPreset::Quest3Fidelity.config(), false),
        (culls_none, false),
    ] {
        let mut scene = blank_scene(0);
        scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffffff, 1.5, 3.4));
        let mut light = FilmLight::with_lamps_of(&scene);
        let mut dimmer = Dimmer::default();
        for film in [true, true, false] {
            let with = Some((&mut light, film));
            config.clamp_scene_lights(&mut scene, "hotel", Vec3::ZERO, with, &mut dimmer);
            let burns = scene.point_lights()[0].intensity > 0.0;
            assert_eq!((light.is_shown(), burns), (baked && film, !(baked && film)));
        }
    }
}

/// Another preset is chosen in the menu while a room is there: it has what the game gave it again,
/// and the guests that were gathered still come and go with the year.
#[test]
fn a_room_keeps_nothing_of_the_preset_it_was_built_with() {
    use crate::vr::lamps::Dimmer;

    let crisp = VrPreset::Quest3Crisp.config();
    let fidelity = VrPreset::Quest3Fidelity.config();
    for film in [false, true] {
        let mut scene = blank_scene(0);
        let shape = Geometry::custom(BoxGeometry::cube(1.0).to_mesh_data());
        let guests = [0.0, 3.0].map(|x| {
            let guest = Mesh::new(shape.clone(), StandardMaterial::from_hex(0x808080))
                .with_name("hotel-guest")
                .with_position(Vec3::X * x);
            scene.add(guest)
        });
        for at in 0..24 {
            let place = Vec3::X * (at as f32 * 4.0);
            scene.add_point_light(PointLight::new(place, 0xffffff, 1.5, 3.4));
        }
        crisp.apply_to_scene(&mut scene, "hotel");
        assert_eq!(scene.skinned_meshes().len(), 1);
        let gathered = scene.skinned_meshes()[0].node;
        let mut dimmer = Dimmer::default();
        let mut draw = |scene: &mut Scene, config: &VrConfig, film: bool| {
            scene.set_film(film.then(Film::default));
            for guest in guests {
                scene.set_visible(guest, film);
            }
            config.clamp_scene_lights(scene, "hotel", Vec3::ZERO, None, &mut dimmer);
            assert_eq!(scene.graph().world_visible(gathered), film);
        };
        draw(&mut scene, &crisp, film);
        assert!(scene.fog.is_some() && scene.point_lights()[23].intensity == 0.0);
        for year in [film, !film, film] {
            draw(&mut scene, &fidelity, year);
            assert!(scene.fog.is_none());
            assert!(scene.point_lights().iter().all(|l| l.intensity == 1.5));
        }
        draw(&mut scene, &crisp, film);
        assert!(scene.fog.is_some() && scene.point_lights()[23].intensity == 0.0);
    }
}
