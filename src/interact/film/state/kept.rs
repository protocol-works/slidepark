//! Going on with the two years of a room that was unloaded and is back.

use std::any::Any;

use super::{FilmState, Story};
use crate::interact::film::Machine;

impl FilmState {
    /// Goes on from where `was` had come to: the same room, before it was unloaded. A machine that
    /// cannot do that comes to where a player who has done `done` would find it, as far as `story` is.
    pub fn resume(&mut self, was: Self, done: u8, story: Story) {
        if let (Some(machine), Some(before)) = (&self.machine, &was.machine) {
            let mut machine = machine.borrow_mut();
            if !machine.resume(&*before.borrow()) {
                machine.restore(done, story);
            }
        }
        self.year = was.year;
        self.tints = was.tints;
        self.given = was.given;
        self.own = was.own;
        self.warmth = was.warmth;
        self.swapped = was.swapped;
        self.cradled = was.cradled;
        self.traces = was.traces;
        self.acts = was.acts;
        self.stuck = was.stuck;
        self.struck = was.struck;
        self.used = was.used;
    }
}

/// Makes `now` what `was` is, if it is of the same kind: a [`Machine::resume`] for one whose state
/// is all its own. Returns whether it is.
pub fn go_on<M: Machine + Clone>(now: &mut M, was: &dyn Machine) -> bool {
    let was: &dyn Any = was;
    let was = was.downcast_ref::<M>();
    if let Some(was) = was {
        now.clone_from(was);
    }
    was.is_some()
}
