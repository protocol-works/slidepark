//! What the live light promises: the sun keeps to the hall, and it is nobody's hint.

use super::*;

/// The shadows of the sun are drawn into one box round everything that throws one: a thing put
/// away under the floor would pull it off the hall, and everything would be lit.
#[test]
fn nothing_outside_the_hall_throws_a_shadow() {
    let mut stage = Stage::new();
    for pick in 0..4 {
        for then in [false, true] {
            stage.look(clue(pick, 3), then);
            let scene = &stage.zone.scene;
            for mesh in scene.meshes() {
                if !mesh.cast_shadow || !scene.graph().world_visible(mesh.node) {
                    continue;
                }
                let at = scene.world_matrix(mesh.node).w_axis.truncate();
                let name = scene.graph().node(mesh.node).map(|n| n.name.clone());
                assert!(
                    at.y > -2.0 && at.y < SLAB + 2.0,
                    "{name:?} casts from {at} at choice {pick}"
                );
            }
        }
    }
}

#[test]
fn the_sun_and_the_windows_say_nothing_about_the_mouth() {
    let mut stage = Stage::new();
    for pick in 0..4 {
        let mut suns = Vec::new();
        for mouth in 0..MOUTHS {
            stage.look(clue(pick, mouth), false);
            let scene = &stage.zone.scene;
            let sun = &scene.directional_light;
            suns.push((sun.direction, sun.intensity));
        }
        assert!(suns.iter().all(|sun| *sun == suns[0]), "choice {pick}");
        assert!(suns[0].1 > 0.0, "choice {pick} has no sun");
    }
}

/// One real mirror at a time: the basin's, the flood on the floor or the one under the ceiling.
#[test]
fn the_full_hall_has_one_surface_and_the_others_none() {
    let mut stage = Stage::new();
    for pick in 0..4 {
        stage.look(clue(pick, 5), false);
        let full = pick == level::FULL;
        assert_eq!(stage.shows("hall-brim"), full, "choice {pick}");
        assert_eq!(stage.shows("hall-brim-edge"), full, "choice {pick}");
        assert_eq!(stage.shows("hall-water"), !full, "choice {pick}");
        // Only the one overhead looks down on the floor.
        let scene = &mut stage.zone.scene;
        let mut floors = crate::interact::kit::find(scene, "hall-floor");
        floors.retain(|node| scene.graph().world_visible(*node));
        assert_eq!(floors.len(), 1, "today's, and not that of 1988");
        for node in floors {
            let floor = scene.mesh_mut(node).expect("a floor");
            assert_eq!(floor.reflect_in_mirrors, full, "choice {pick}");
        }
    }
    stage.look(clue(level::FULL, 5), true);
    assert!(!stage.shows("hall-brim"), "it was dry in 1988");
}
