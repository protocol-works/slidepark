//! Joining the slides to the buildings leaves each building whole outside its tubes.

use std::collections::HashSet;

use super::crossing::extent;
use super::{CAP_SIZE, End};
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
        let resting: HashSet<_> = park
            .linings
            .iter()
            .filter(|l| l.zone == index)
            .flat_map(|l| l.walls.iter().chain(&l.water).copied())
            .collect();
        let lost: Vec<String> = scene
            .meshes()
            .iter()
            .filter(|m| !scene.graph().world_visible(m.node))
            // Of the linings that take turns behind one opening, one is shown.
            .filter(|m| !resting.contains(&m.node))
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

/// What a room's game moves about is still there once the rides are joined to it: the two halves
/// of a grating that part when the puzzle is solved stand inside the tube until then.
#[test]
fn joining_the_slides_leaves_what_the_game_moves() {
    let park = load(None);
    let mut lost = Vec::new();
    for (index, loaded) in park.zones.iter().enumerate() {
        let Some(loaded) = loaded else { continue };
        let graph = loaded.zone.scene.graph();
        let moving = loaded.zone.gameplay.moving();
        // The rooms of the last lap are bare for now.
        let bare = index > crate::zones::MINIATURE;
        assert!(
            bare || !moving.is_empty(),
            "{} has nothing that moves",
            loaded.name
        );
        let gone = moving.iter().filter(|node| graph.node(**node).is_none());
        lost.extend(gone.map(|node| format!("{}: {node:?}", loaded.name)));
    }
    assert!(lost.is_empty(), "taken out: {lost:?}");
}

/// Rides that look the same at an opening use one lining there, however many they are: the
/// hall has nine mouths that five rides can be taken from, and four rides that arrive.
#[test]
fn the_rides_under_the_hill_share_the_linings_of_the_rooms() {
    use crate::zones::{CISTERN, DEEP_END, GREENHOUSE, HALL, OBSERVATORY, WHALE};
    let park = load(None);
    for room in [HALL, WHALE, CISTERN, DEEP_END] {
        let twice: Vec<_> = park
            .linings
            .iter()
            .filter(|l| l.zone == room)
            .map(|l| (l.opening, l.links.clone()))
            .collect();
        assert!(twice.is_empty(), "zone {room} is lined twice: {twice:?}");
    }
    // The two doors between the park and the rest of it each have two rides that look different.
    for room in [OBSERVATORY, GREENHOUSE] {
        let count = park.linings.iter().filter(|l| l.zone == room).count();
        assert_eq!(count, 2, "zone {room}");
    }
}

/// A ride's own copy of the lining of a room has no outside. From the windows of a ride it would
/// hang in the view as a length of cut-open tube, so under the hill it is there only for as long as
/// it can be seen down the tube.
#[test]
fn the_copied_linings_are_shown_only_where_they_can_be_seen_from_inside() {
    let park = load(None);
    let mut ends = 0;
    for loaded in park.links.iter().flatten() {
        let under = loaded.link.bore.is_some_and(|bore| bore.style.lamps)
            && !crate::links::join::has_outside(&loaded.link.scene);
        let length = loaded.link.rail.length();
        for end in [&loaded.ends.out, &loaded.ends.into] {
            let End::Tube(end) = end else { continue };
            let (lining, (from, to)) = &end.link_lining;
            assert!(!lining.is_empty(), "{} has no lining", loaded.name);
            // Whoever is in it, or about to be, must see it.
            assert!(
                *from < end.span.0 - 2.0 && *to > end.span.1 + 2.0,
                "{}: seen from {from} to {to} around {:?}",
                loaded.name,
                end.span
            );
            let always = *from < 0.0 && *to > length;
            assert_eq!(always, !under, "{}: {from} to {to}", loaded.name);
            // The street under the sea is all windows, and bends away at both its ends.
            let middle = length * 0.5;
            if loaded.name == "slide-hall-greenhouse" {
                assert!(!(*from..*to).contains(&middle), "{from} to {to}");
            }
            ends += 1;
        }
    }
    assert!(ends >= 24, "only {ends} ends");
}
