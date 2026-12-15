//! The buildings' surface detail: the materials that should carry a grain or parallax do, and
//! their grains read as neutral data.

use relic::prelude::*;

use super::ZONES;
use crate::assets::detail::{check_detailed, check_relief};
use crate::assets::{Assets, TexKind};
use crate::zone::{BuildCtx, Zone};

/// Builds the zone called `name` (without baking it).
fn build(assets: &mut Assets, name: &'static str) -> Zone {
    let def = ZONES
        .iter()
        .find(|z| z.name == name)
        .unwrap_or_else(|| panic!("no zone {name}"));
    let mut ctx = BuildCtx { assets, dir: name };
    (def.build)(&mut ctx).unwrap_or_else(|e| panic!("zone {name}: {e}"))
}

/// The materials of the meshes in `zone` whose albedo map is the file `rel`.
fn using(assets: &mut Assets, zone: &Zone, rel: &str) -> Vec<StandardMaterial> {
    let albedo = assets
        .texture(rel, TexKind::Color)
        .unwrap_or_else(|e| panic!("{e}"))
        .content_id();
    let materials: Vec<StandardMaterial> = zone
        .scene
        .meshes()
        .iter()
        .filter(|m| {
            m.material
                .albedo_map
                .and_then(|id| zone.scene.texture(id))
                .is_some_and(|t| t.content_id() == albedo)
        })
        .map(|m| m.material)
        .collect();
    assert!(!materials.is_empty(), "nothing in the zone uses {rel}");
    materials
}

/// For every `(albedo file, relief)` in `sets`, the first surface in `zone` that uses it has a
/// neutral grain, and parallax exactly when `relief` is set.
fn check(zone_name: &'static str, sets: &[(&str, bool)]) {
    let mut assets = Assets::new();
    let zone = build(&mut assets, zone_name);
    for (rel, relief) in sets {
        let materials = using(&mut assets, &zone, rel);
        assert!(
            materials.iter().any(|m| m.detail_map.is_some()),
            "{rel} has no grain"
        );
        for material in materials.iter().filter(|m| m.detail_map.is_some()) {
            check_detailed(&zone.scene, material, *relief);
        }
    }
}

#[test]
fn observatory_stone_and_flags_have_grain_and_sunken_joints() {
    check(
        "observatory",
        &[
            ("observatory/ashlar_albedo.jpg", true),
            ("observatory/flags_albedo.jpg", true),
            // The wet patches carry the floor's joints on, so they do not jump at the edge.
            ("observatory/floorwet_albedo.png", true),
            ("observatory/floordrip_albedo.png", true),
        ],
    );
}

#[test]
fn greenhouse_masonry_has_grain() {
    check(
        "greenhouse",
        &[
            ("greenhouse/brick_albedo.jpg", false),
            ("greenhouse/stone_albedo.jpg", false),
        ],
    );
}

#[test]
fn cinema_walls_floor_and_stage_have_grain_and_the_tiles_sunken_grout() {
    check(
        "cinema",
        &[
            ("cinema/plaster_albedo.jpg", false),
            ("cinema/concrete_albedo.jpg", false),
            ("cinema/boards_albedo.jpg", false),
        ],
    );
    let mut assets = Assets::new();
    let zone = build(&mut assets, "cinema");
    for tile in using(&mut assets, &zone, "cinema/tile_albedo.jpg") {
        assert!(tile.detail_map.is_none());
        check_relief(&zone.scene, &tile, true);
    }
}

#[test]
fn depot_brick_floor_and_boards_have_grain_and_the_setts_sunken_joints() {
    check(
        "depot",
        &[
            ("depot/brick_albedo.jpg", true),
            ("depot/brickw_albedo.jpg", true),
            ("depot/floor_albedo.jpg", false),
            ("depot/boards_albedo.jpg", false),
        ],
    );
    let mut assets = Assets::new();
    let zone = build(&mut assets, "depot");
    for setts in using(&mut assets, &zone, "depot/setts_albedo.jpg") {
        check_relief(&zone.scene, &setts, true);
    }
}
