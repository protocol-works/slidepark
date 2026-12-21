//! Unit tests for [`super::VrPreset`] and [`super::VrConfig`].

use relic::core::Vertex;
use relic::prelude::*;

use super::*;
use crate::zone::blank_scene;

#[test]
fn presets_parse_and_configure_load_options() {
    assert_eq!(
        VrPreset::parse("performance"),
        Some(VrPreset::Quest3Performance)
    );
    assert_eq!(VrPreset::parse("crisp"), Some(VrPreset::Quest3Crisp));
    assert_eq!(
        VrPreset::parse("Quest3-Balanced"),
        Some(VrPreset::Quest3Balanced)
    );
    assert_eq!(VrPreset::parse("fidelity"), Some(VrPreset::Quest3Fidelity));
    assert_eq!(VrPreset::parse("unknown"), None);

    let mut opts = LoadOptions::default();
    assert_eq!(opts.anisotropy, 8);
    assert_eq!(opts.max_texels, None);

    VrPreset::Quest3Performance
        .config()
        .apply_to_load_options(&mut opts);
    assert_eq!(opts.max_texels, Some(1024 * 1024));
    assert_eq!(opts.data_max_texels, Some(MOBILE_TEXELS));
    assert_eq!(opts.anisotropy, 8);

    let crisp = VrPreset::Quest3Crisp.config();
    assert_eq!(crisp.render_scale, 0.64);
    assert_eq!(crisp.msaa_samples, 2);
    assert_eq!(crisp.refresh_rate, Some(80.0));
    assert_eq!(crisp.texture_lod_bias, -0.20);
    assert_eq!(crisp.shadow_atlas_size, 1024);

    let mut scene = blank_scene(0x000000);
    let grate = scene.add(
        Mesh::new(
            PlaneGeometry::new(1.0, 1.0),
            StandardMaterial::from_hex(0x444444).with_alpha_cutoff(0.5),
        )
        .with_name("iron-grate"),
    );
    let leaf = scene.add(
        Mesh::new(
            PlaneGeometry::new(1.0, 1.0),
            StandardMaterial::from_hex(0x448833)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
                .with_translucency(0.35, 0x88cc44),
        )
        .with_name("palm-leaf"),
    );
    let ferns = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            PlaneGeometry::new(1.0, 1.0),
            StandardMaterial::from_hex(0x337722)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true),
            vec![Mat4::IDENTITY; 4],
        )
        .with_name("ferns"),
    );
    crisp.apply_to_scene(&mut scene, "greenhouse");
    assert!(
        scene.material_mut(grate).expect("grate").alpha_to_coverage,
        "non-foliage architectural cutout enables A2C under 2x MSAA"
    );
    assert!(
        !scene.material_mut(leaf).expect("leaf").alpha_to_coverage,
        "translucent foliage disables A2C on Quest3Crisp to preserve Adreno LRZ"
    );
    assert!(
        !scene.material_mut(ferns).expect("ferns").alpha_to_coverage,
        "instanced foliage disables A2C on Quest3Crisp"
    );

    VrPreset::Quest3Performance
        .config()
        .apply_to_scene(&mut scene, "greenhouse");
    assert!(
        !scene.material_mut(grate).expect("grate").alpha_to_coverage,
        "1x MSAA disables A2C on all cutouts"
    );
}

#[test]
fn iteration_10_shadow_cache_whale_lights_and_hillside_trims_apply_cleanly() {
    let cfg = VrPreset::Quest3Crisp.config();

    // 1. Deep End bobbing floaters (`>= 0.75 m`) drop `cast_shadow` so stationary frames hit
    // `ShadowAtlasCache`, while architectural pillars/towers keep casting CSM shadows.
    let mut deep_end = blank_scene(0x000000);
    let mut floaters = Vec::new();
    for name in [
        "air-bed",
        "inner-tube",
        "boat",
        "boat-core",
        "thrown-in",
        "ring-white",
        "ring-colour",
        "swim-ring",
        "beach-ball",
    ] {
        floaters.push(deep_end.add(
            Mesh::new(BoxGeometry::cube(2.0), StandardMaterial::from_hex(0xddaa55)).with_name(name),
        ));
    }
    let diving_tower = deep_end.add(
        Mesh::new(BoxGeometry::cube(4.0), StandardMaterial::from_hex(0xcccccc))
            .with_name("diving-tower"),
    );
    let plant_shade = deep_end.add(
        Mesh::new(BoxGeometry::cube(2.0), StandardMaterial::from_hex(0x111111))
            .with_name("plant-shade"),
    );
    deep_end.directional_light = DirectionalLight::new(Vec3::Y, 4.7).with_cast_shadow(true);
    deep_end.add_spot_light(
        SpotLight::look_at(Vec3::Y * 3.0, Vec3::ZERO, 0xffd090, 6.0, 5.5, 0.9)
            .with_cast_shadow(true),
    );
    cfg.apply_to_scene(&mut deep_end, "deep-end");
    for node in floaters {
        assert!(!deep_end.mesh_mut(node).expect("floater").cast_shadow);
    }
    assert!(deep_end.mesh_mut(diving_tower).expect("tower").cast_shadow);
    assert_eq!(
        deep_end
            .material_mut(plant_shade)
            .expect("plant-shade")
            .emissive,
        -1.0
    );
    assert!(!deep_end.spot_lights()[0].cast_shadow);
    // Simulate `keeper.rs` re-enabling `Lamp::Door` shadow in 1988: `clamp_frame_lights` keeps
    // directional CSM as sole owner of the `1024²` shadow atlas.
    deep_end.spot_lights_mut()[0].cast_shadow = true;
    cfg.clamp_frame_lights(&mut deep_end);
    assert!(!deep_end.spot_lights()[0].cast_shadow);

    // 2. Whale Hall: `BY_THE_RUN` (`34.0` non-shadow SpotLight) is zeroed on load and re-clamped
    // every frame; `skylight-bars` are unshadowed while `roof-beams` & `skylight-curbs` cast
    // shadows; `whale-foam` & `whale-card` drop normal maps while `whale` keeps its gelcoat normal.
    let mut whale = blank_scene(0x000000);
    whale.add_spot_light(
        SpotLight::look_at(Vec3::Y * 12.0, Vec3::ZERO, 0xffffff, 8.0, 80.0, 0.5)
            .with_cast_shadow(true),
    );
    whale.add_spot_light(
        SpotLight::look_at(Vec3::Y * 3.0, Vec3::ZERO, 0xffe2b8, 300.0, 60.0, 0.86)
            .with_cast_shadow(true),
    );
    whale.add_spot_light(SpotLight::look_at(
        Vec3::Y * 2.18,
        Vec3::NEG_Z * 6.9,
        0xffe2b8,
        34.0,
        60.0,
        1.15,
    ));
    whale.add_point_light(PointLight::new(Vec3::Y * 3.0, 0xffb268, 1.6, 6.5));
    let normal_tex = whale.add_texture(Texture2D::solid_rgba8([128, 128, 255, 255], false));
    let curbs = whale.add(
        Mesh::new(BoxGeometry::cube(3.0), StandardMaterial::from_hex(0x777777))
            .with_name("skylight-curbs"),
    );
    let bars = whale.add(
        Mesh::new(BoxGeometry::cube(3.0), StandardMaterial::from_hex(0x555555))
            .with_name("skylight-bars"),
    );
    let joint = whale.add_group("bone", Transform::IDENTITY);
    let skel = Skeleton::new(vec![joint], vec![Mat4::IDENTITY]);
    let tri = MeshData::new(
        vec![Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2]); 3],
        vec![0, 1, 2],
    );
    let body = whale.add_skinned_mesh(
        SkinnedMesh::new(
            tri.clone(),
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skel.clone(),
            StandardMaterial::from_hex(0x446677).with_normal_map(normal_tex),
        )
        .with_name("whale"),
    );
    let foam = whale.add_skinned_mesh(
        SkinnedMesh::new(
            tri.clone(),
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skel.clone(),
            StandardMaterial::from_hex(0xdddddd).with_normal_map(normal_tex),
        )
        .with_name("whale-foam"),
    );
    let card = whale.add_skinned_mesh(
        SkinnedMesh::new(
            tri.clone(),
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skel.clone(),
            StandardMaterial::from_hex(0x997755).with_normal_map(normal_tex),
        )
        .with_name("whale-card"),
    );
    let baleen = whale.add_skinned_mesh(
        SkinnedMesh::new(
            tri,
            vec![[0; 4]; 3],
            vec![[1.0, 0.0, 0.0, 0.0]; 3],
            skel,
            StandardMaterial::from_hex(0x332211).with_normal_map(normal_tex),
        )
        .with_name("whale-baleen"),
    );
    cfg.apply_to_scene(&mut whale, "whale");
    assert!(whale.mesh_mut(curbs).expect("curbs").cast_shadow);
    assert!(!whale.mesh_mut(bars).expect("bars").cast_shadow);
    assert!(whale.material_mut(body).expect("body").normal_map.is_some());
    assert!(whale.material_mut(foam).expect("foam").normal_map.is_none());
    assert!(whale.material_mut(card).expect("card").normal_map.is_none());
    assert!(
        whale
            .material_mut(baleen)
            .expect("baleen")
            .normal_map
            .is_none()
    );
    assert!(whale.spot_lights()[0].cast_shadow);
    assert_eq!(whale.spot_lights()[1].intensity, 300.0);
    assert_eq!(whale.spot_lights()[2].intensity, 0.0);
    assert_eq!(whale.point_lights()[0].intensity, 1.6);
    // Simulate `whale/lamps.rs` per-frame flood animator resetting `spot_lights[2].intensity = 34.0`:
    whale.spot_lights_mut()[2].intensity = 34.0;
    cfg.clamp_frame_lights(&mut whale);
    assert_eq!(whale.spot_lights()[2].intensity, 0.0);
    assert_eq!(whale.point_lights()[0].intensity, 1.6);

    // 3. Hillside open flume & tram CSM trims: `tube-wear` culled while `tube-rim-litter` stays;
    // `tube-section`, `tram-iron`, and `tram-floor` drop shadows on `tram-*` rides while saloon
    // `tram-varnish` casts shadows.
    let mut tram = blank_scene(0x000000);
    tram.add_point_light(PointLight::new(Vec3::Y * 2.0, 0xffe0a0, 0.5, 3.2));
    tram.add_point_light(PointLight::new(Vec3::Y * 2.0, 0xffe0a0, 0.5, 3.2));
    let mid_wood = tram.add_instanced_mesh(
        InstancedMesh::from_matrices(
            BoxGeometry::cube(1.0),
            StandardMaterial::from_hex(0x554433).with_wind_sway(0.3),
            vec![Mat4::IDENTITY; 20],
        )
        .with_name("mid-wood"),
    );
    let tube_wear = tram.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(2.0, 2.0)),
            StandardMaterial::from_hex(0xffffff).with_alpha_cutoff(0.5),
        )
        .with_name("tube-wear"),
    );
    let tube_rim = tram.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(2.0, 2.0)),
            StandardMaterial::from_hex(0xffffff).with_alpha_cutoff(0.5),
        )
        .with_name("tube-rim-litter"),
    );
    let far_slide = tram.add(
        Mesh::new(BoxGeometry::cube(6.0), StandardMaterial::from_hex(0xdd6633))
            .with_name("tube-section"),
    );
    let tram_iron = tram.add(
        Mesh::new(BoxGeometry::cube(4.0), StandardMaterial::from_hex(0x444444))
            .with_name("tram-iron"),
    );
    let tram_floor = tram.add(
        Mesh::new(BoxGeometry::cube(4.0), StandardMaterial::from_hex(0x665544))
            .with_name("tram-floor"),
    );
    let tram_varnish = tram.add(
        Mesh::new(BoxGeometry::cube(4.0), StandardMaterial::from_hex(0x885522))
            .with_name("tram-varnish"),
    );
    cfg.apply_to_scene(&mut tram, "tram-depot-observatory");
    assert!(tram.point_lights().iter().all(|l| l.intensity == 0.0));
    assert_eq!(
        tram.instanced_mesh_mut(mid_wood)
            .expect("mid-wood")
            .instance_count(),
        8
    );
    assert!(!tram.graph().world_visible(tube_wear));
    if let Geometry::Custom(mesh) = &tram.mesh_mut(tube_wear).expect("tube-wear").geometry {
        assert!(mesh.indices.is_empty());
    }
    assert!(tram.graph().world_visible(tube_rim));
    assert!(!tram.mesh_mut(far_slide).expect("tube-section").cast_shadow);
    assert!(!tram.mesh_mut(tram_iron).expect("tram-iron").cast_shadow);
    assert!(!tram.mesh_mut(tram_floor).expect("tram-floor").cast_shadow);
    assert!(
        tram.mesh_mut(tram_varnish)
            .expect("tram-varnish")
            .cast_shadow
    );
}
