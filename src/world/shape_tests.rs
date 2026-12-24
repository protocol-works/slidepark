//! Every corner of every shape in the park is a real place: a corner that is not a number takes
//! the triangles around it out of the picture without a word.

use std::collections::BTreeSet;
use std::ops::Range;

use relic::prelude::*;

use super::{LoadOptions, World};
use crate::bake::BakeQuality;
use crate::links::LINKS;
use crate::zones::ZONES;

/// The names of the shapes in `scene` that have such a corner.
fn broken(scene: &Scene) -> BTreeSet<String> {
    let sound = |geometry: &Geometry| match geometry {
        Geometry::Custom(mesh) => (mesh.vertices.iter())
            .all(|v| (v.pos.iter().chain(&v.normal).chain(&v.uv)).all(|value| value.is_finite())),
        _ => true,
    };
    let single = (scene.meshes().iter()).map(|m| (m.node, sound(&m.geometry)));
    let many = (scene.instanced_meshes().iter()).map(|m| (m.node, sound(m.mesh.geometry())));
    (single.chain(many))
        .filter(|(_, sound)| !sound)
        .map(|(node, _)| {
            let node = scene.graph().node(node);
            node.map_or_else(|| "?".to_owned(), |n| n.name.to_string())
        })
        .collect()
}

/// Loads only the room or the ride that `options` names, without its light.
fn load(options: LoadOptions) -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-shape-test-cache"),
        ..options
    })
    .expect("the scene builds")
}

/// Fails with the broken shapes of the rooms `zones` and the rides `links`.
fn check(zones: Range<usize>, links: Range<usize>) {
    let wanted = zones.len() + links.len();
    let mut found = Vec::new();
    for zone in zones {
        let only_zone = Some(zone);
        let world = load(LoadOptions {
            only_zone,
            ..LoadOptions::default()
        });
        // A room that looks into another one brings that one along: only the wanted one counts here.
        for loaded in world.zones[zone].iter() {
            found.push((ZONES[zone].name, broken(&loaded.zone.scene)));
        }
    }
    for link in links {
        let only_link = Some(link);
        let world = load(LoadOptions {
            only_link,
            ..LoadOptions::default()
        });
        for loaded in world.links.iter().flatten() {
            found.push((LINKS[link].name, broken(&loaded.link.scene)));
        }
    }
    assert_eq!(found.len(), wanted, "every one of them was looked at");
    found.retain(|(_, names)| !names.is_empty());
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn no_corner_is_nowhere_in_the_first_rooms() {
    check(0..ZONES.len() / 2, 0..0);
}

#[test]
fn no_corner_is_nowhere_in_the_other_rooms() {
    check(ZONES.len() / 2..ZONES.len(), 0..0);
}

#[test]
fn no_corner_is_nowhere_on_the_first_rides() {
    check(0..0, 0..LINKS.len() / 2);
}

#[test]
fn no_corner_is_nowhere_on_the_other_rides() {
    check(0..0, LINKS.len() / 2..LINKS.len());
}
