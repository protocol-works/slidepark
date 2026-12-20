//! What the hall leaves out of its mirror, to keep the frame cheap.

use relic::prelude::*;

use crate::interact::kit;

/// The basin mirrors the walls, the ceiling, the slides and what hangs; it cannot see what lies on
/// the floor or stands in the far corners, and drawing that again costs as much as the room.
pub(super) fn unmirrored(scene: &mut Scene) {
    const UNSEEN: [&str; 48] = [
        "hall-spill",
        "hall-puddle",
        "hall-caustic",
        "hall-paper",
        "hall-sink",
        "visitor-prints",
        "tally",
        "kickboard",
        "bucket-pail",
        "hall-hanging",
        "hall-drips",
        "hall-spray",
        "hall-mist",
        "hall-breath",
        "hall-glimmer",
        "hall-raw",
        "bore-bend",
        "tap-drain",
        "tap-hole",
        "tap-over",
        "hall-floor",
        "hall-grating",
        "hall-gully",
        "hall-line",
        "hall-coping",
        "hall-bolts",
        "hall-strips",
        "hall-bars",
        "hall-fallen",
        "hall-stream",
        "open-mat",
        "closed-chain",
        "buoy-rope",
        "hall-batten-ends",
        "hall-ghosts",
        "hall-hatch",
        "hall-stains",
        "counter-case",
        "counter-lever",
        "counter-plate",
        "counter-still",
        "counter-wheel",
        "bottle",
        "bottle-label",
        "door-glass",
        "exit-case",
        "tenth-crumbs",
        "tenth-dust",
    ];
    for node in kit::find_all(scene, |name| {
        [
            "junk-", "keep-", "tap-", "switch-", "goggles-", "shoes-", "sunday-",
        ]
        .iter()
        .any(|kind| name.starts_with(kind))
            || UNSEEN.contains(&name)
    }) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.reflect_in_mirrors = false;
        }
    }
}
