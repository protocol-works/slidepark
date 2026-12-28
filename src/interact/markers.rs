//! The puzzle things of a zone that still wait for the player, for the HUD's labels.

use relic::prelude::*;

use super::Play;
use super::runtime::Place;
use crate::world::World;

/// A puzzle thing the HUD may label in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    /// Where it is, in the zone's coordinates.
    pub at: Vec3,
    /// Its name ("handwheel").
    pub name: &'static str,
    /// What can be done with it ("Pick up", "Turn"), or "Not yet" while its step is blocked.
    pub note: &'static str,
}

impl Play {
    /// Calls `f` with every thing in `zone` still waiting for the player, in authored order:
    /// loose items an open socket takes, then open sockets, then open fixtures. Allocates
    /// nothing.
    pub fn markers(&self, zone: usize, world: &World, mut f: impl FnMut(Marker)) {
        let (Some(loaded), Some(Some(runtime))) = (world.zone(zone), self.zones.get(zone)) else {
            return;
        };
        let gameplay = &loaded.zone.gameplay;
        let puzzle = self.session.puzzle(zone);
        let note = |step: usize, verb: &'static str| {
            if puzzle.blocked(&gameplay.puzzle, step).is_some() {
                "Not yet"
            } else {
                verb
            }
        };
        let wanted = |index: usize| {
            gameplay
                .sockets
                .iter()
                .any(|s| !puzzle.is_done(s.step) && s.accepts.contains(&index))
        };
        for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
            let note = match state.place {
                Place::Loose(_) | Place::Resting { .. } => "Pick up",
                // The same wherever the player stands: whether it lies still for them.
                Place::Riding => runtime
                    .withheld(gameplay, index, Vec3::Y * f32::INFINITY)
                    .map_or("Pick up", |_| "Out of reach"),
                Place::Held
                | Place::Placed { .. }
                | Place::Elsewhen
                | Place::Away
                | Place::Driven => continue,
            };
            if wanted(index) {
                f(Marker {
                    at: state.pose.position,
                    name: item.name,
                    note,
                });
            }
        }
        for socket in gameplay.sockets.iter().filter(|s| !puzzle.is_done(s.step)) {
            f(Marker {
                at: socket.focus,
                name: socket.name,
                note: note(socket.step, socket.verb),
            });
        }
        for fixture in gameplay.fixtures.iter().filter(|x| !puzzle.is_done(x.step)) {
            f(Marker {
                at: fixture.focus,
                name: fixture.name,
                note: note(fixture.step, fixture.verb),
            });
        }
        for mark in &gameplay.marks {
            if let Some(step) = mark.step.filter(|step| !puzzle.is_done(*step)) {
                f(Marker {
                    at: mark.centre,
                    name: mark.name,
                    note: note(step, "Throw something"),
                });
            }
        }
        let waiting = self.signals.waiting();
        if let Some(found) = gameplay.goggles.as_ref().filter(|_| waiting) {
            f(Marker {
                at: found.focus,
                name: "goggles",
                note: "Pick up",
            });
        }
    }
}
