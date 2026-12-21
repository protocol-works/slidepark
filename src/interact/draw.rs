//! Writes what the play has come to into the scenes.

use relic::prelude::*;

use super::Play;
use super::aim::Target;
use crate::world::World;

impl Play {
    /// Writes the items, the effects and the highlight of `zone` into its scene. Call once
    /// per drawn frame, after the zone's own animation hook. Nothing shows a node that is
    /// `hidden`: one that stands in the tube the rider is in.
    pub fn write(
        &self,
        zone: usize,
        world: &mut World,
        highlight: bool,
        hidden: impl Fn(NodeId) -> bool,
    ) {
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get(zone),
        ) else {
            return;
        };
        let zone_ref = &mut loaded.zone;
        let gameplay = &zone_ref.gameplay;
        let scene = &mut zone_ref.scene;
        let puzzle = self.session.puzzle(zone);
        runtime.write(scene, gameplay, |step| puzzle.is_done(step), hidden);
        self.write_vr_preview(scene, gameplay);
        let parts: &[NodeId] = if self.vr_mode {
            if highlight { &self.vr_highlights } else { &[] }
        } else {
            match self.target {
                Target::Item(i) if highlight => gameplay.items.get(i).map_or(&[], |i| &i.parts),
                Target::Fixture(f) if highlight => {
                    gameplay.fixtures.get(f).map_or(&[], |f| &f.parts)
                }
                Target::Toy(t) if highlight => gameplay.toys.get(t).map_or(&[], |t| &t.parts),
                Target::Spot(s) if highlight => {
                    let spot = gameplay.film.as_ref().and_then(|set| set.spots.get(s));
                    spot.map_or(&[], |s| &s.parts)
                }
                Target::Mark(m) if highlight => gameplay.marks.get(m).map_or(&[], |m| &m.parts),
                Target::Goggles if highlight => gameplay.goggles.as_ref().map_or(&[], |g| &g.parts),
                _ => &[],
            }
        };
        let waiting = self.signals.waiting();
        for part in gameplay.goggles.iter().flat_map(|found| &found.parts) {
            if scene.graph().world_visible(*part) != waiting {
                scene.set_visible(*part, waiting);
            }
        }
        scene.set_outlined_nodes(parts.iter().copied());
    }
}
