//! Joining the slides to the buildings leaves each building whole outside its tubes.

use std::collections::HashSet;

use super::{CAP_SIZE, extent};
use crate::bake::BakeQuality;
use crate::world::{LoadOptions, World};

fn load(only_zone: Option<usize>) -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone,
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the park builds")
}

/// The names of `scene`'s meshes that are hidden.
fn hidden(scene: &relic::prelude::Scene) -> HashSet<String> {
    scene
        .meshes()
        .iter()
        .filter(|m| !scene.graph().world_visible(m.node))
        .filter_map(|m| scene.graph().node(m.node).map(|n| n.name.clone()))
        .collect()
}

/// A building's outer skin, ceiling or walls must not vanish because a slide passes through
/// them: they cast the sun's shadow into the room, and without them sunlight pours through
/// the wall. Only small end caps may be removed for good; larger parts that cross a tube
/// are hidden only while the rider is inside it, so at rest they are shown.
#[test]
fn joining_the_slides_hides_no_large_part_of_a_building() {
    let park = load(None);
    for (index, loaded) in park.zones.iter().enumerate() {
        let Some(loaded) = loaded else { continue };
        let alone = load(Some(index));
        let before = alone
            .zones
            .iter()
            .flatten()
            .find(|z| z.name == loaded.name)
            .map(|z| hidden(&z.zone.scene))
            .expect("the zone loads alone");
        let scene = &loaded.zone.scene;
        let lost: Vec<String> = scene
            .meshes()
            .iter()
            .filter(|m| !scene.graph().world_visible(m.node))
            .filter(|m| extent(scene, m.node).unwrap_or(0.0) >= CAP_SIZE)
            .filter_map(|m| scene.graph().node(m.node).map(|n| n.name.clone()))
            .filter(|name| !before.contains(name))
            .collect();
        assert!(
            lost.is_empty(),
            "{}: joining the slides left {lost:?} hidden",
            loaded.name
        );
    }
}
