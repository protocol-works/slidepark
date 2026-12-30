//! Puts right what a ride leaves in the rooms at its ends when it is unloaded.

use crate::links::LINKS;
use crate::links::seam::End;
use crate::world::{LoadedLink, LoadedZone};

/// Restores the resting `Walk` visibility/position of any tube screens, bend water, or tram door
/// leaf in resident endpoint zones before `old` is evicted.
pub(super) fn reset_evicted_link_seams(
    index: usize,
    old: &LoadedLink,
    zones: &mut [Option<LoadedZone>],
) {
    let reset_end = |end: &End, zone_idx: usize, zones: &mut [Option<LoadedZone>]| {
        let Some(loaded) = zones.get_mut(zone_idx).and_then(Option::as_mut) else {
            return;
        };
        let scene = &mut loaded.zone.scene;
        match end {
            End::Tube(tube) => {
                for mouth in &tube.mouths {
                    for &(node, _) in &mouth.screens {
                        if !loaded.zone.gameplay.shows(node) && !scene.graph().world_visible(node) {
                            scene.set_visible(node, true);
                        }
                    }
                    for &node in &mouth.water {
                        if scene.graph().world_visible(node) {
                            scene.set_visible(node, false);
                        }
                    }
                }
            }
            End::Door(door) => {
                door.zone_leaf.set(scene, 0.0);
            }
            // An opening is the zone's own, and the ride's scene is back from it (`Game::recall`).
            End::Open | End::Gap(_) => {}
        }
    };
    reset_end(&old.ends.out, LINKS[index].from, zones);
    reset_end(&old.ends.into, LINKS[index].to, zones);
}
