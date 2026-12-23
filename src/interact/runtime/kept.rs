//! What stays of a room while it is unloaded.
//!
//! A headset has no room for the whole park: a room out of sight is thrown away and built again.
//! What the player did in one of the film's rooms goes further than its puzzle: where they left the
//! ball, what has colour, how high the palm is. So the state itself is put aside, and the new room
//! goes on from it as if it had never been away.

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::{ItemState, Place, ZoneRuntime};
use crate::interact::film::state::Story;
use crate::interact::spec::Gameplay;

/// The state of a room that is not there.
pub struct Kept {
    was: ZoneRuntime,
    /// By item: whether it lay still.
    asleep: Vec<bool>,
}

impl ZoneRuntime {
    /// Puts the state aside, if the room is one whose state its puzzle does not tell. What carries
    /// things about has a life of its own and starts again with its room.
    pub fn keep(mut self) -> Option<Kept> {
        if self.film.is_none() || !self.called.is_empty() {
            return None;
        }
        let asleep = (self.items.iter())
            .map(|state| match state.place {
                Place::Loose(id) => self.props.body(id).is_none_or(|body| body.sleeping),
                _ => true,
            })
            .collect();
        self.props = PhysicsWorld::default();
        Some(Kept { was: self, asleep })
    }

    /// Goes on from where `kept` was. This is the same room, built again, its gate and its sockets
    /// as the puzzle has them, of which `done` is the mask.
    pub fn resume(
        &mut self,
        gameplay: &Gameplay,
        kept: Kept,
        walkers: &mut PhysicsWorld,
        (done, story): (u8, Story),
    ) {
        let Kept { was, asleep } = kept;
        let props = &mut self.props;
        for (((now, was), item), asleep) in (self.items.iter_mut())
            .zip(&was.items)
            .zip(&gameplay.items)
            .zip(asleep)
        {
            now.take_away(props);
            *now = ItemState { ..*was };
            // Nothing is taken along out of a room.
            if matches!(was.place, Place::Loose(_) | Place::Held) {
                now.put_down(item, props);
                (now.still, now.water) = (was.still, was.water);
                if let Place::Loose(id) = now.place
                    && let Some(body) = props.body_mut(id)
                {
                    body.sleeping = asleep;
                }
            }
        }
        self.clocks = was.clocks;
        self.phases = was.phases;
        self.tides = was.tides;
        self.toys = was.toys;
        self.worked = was.worked;
        self.marks = was.marks;
        self.time = was.time;
        self.heard = was.heard;
        if let (Some(film), Some(was)) = (&mut self.film, was.film) {
            film.resume(was, done, story.reels);
        }
        // Walls and floors are where the room's machine had them, before anybody stands there.
        self.carry_walker(gameplay, walkers, Vec3::splat(1e6));
    }
}
