//! Things that move about by themselves with one of the loose things on them, and that come when
//! they are called: the room owns how they move, the runtime what lies on them.

use std::fmt;
use std::sync::{Arc, RwLock};

use relic::prelude::*;

use super::spec::{Gameplay, Pose3, Trigger};
use crate::shared::Shared;

/// What a [`Bearer`] is about, for who listens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bearing {
    /// Going its own way.
    #[default]
    Away,
    /// It was called and is on its way.
    Coming,
    /// Still, and what lies on it can be taken.
    Here,
    /// Off again.
    Leaving,
}

/// Something that moves by itself with an item on it.
pub trait Bearer {
    /// Back to where it was at the start.
    fn reset(&mut self);
    /// Moves it on by `dt`. `called` says that it was called since the last step, and `laden`
    /// whether the item lies on it.
    fn step(&mut self, dt: f32, called: bool, laden: bool);
    /// Where the item lies on it now.
    fn seat(&self) -> Pose3;
    /// What it is about.
    fn bearing(&self) -> Bearing;
}

/// An item that starts on something that moves. It can be taken while that is
/// [`Bearing::Here`], from above; let go anywhere else it is a loose thing like any other, and
/// once lost it is back on what carried it.
#[derive(Clone)]
pub struct Carrier {
    /// Index into [`Gameplay::items`].
    pub item: usize,
    /// What calls it: moments, or a [`Trigger::Toy`] that comes into the state named.
    pub calls: Vec<Trigger>,
    /// Why the item cannot be taken as it goes by.
    pub passing: &'static str,
    /// What carries it.
    pub by: Shared<dyn Bearer + Send + Sync>,
}

impl fmt::Debug for Carrier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Carrier")
            .field("item", &self.item)
            .field("calls", &self.calls)
            .finish_non_exhaustive()
    }
}

/// The [`Carrier::by`] of a bearer that its zone also moves through `by`.
pub fn carried_by<B: Bearer + Send + Sync + 'static>(
    by: &Shared<B>,
) -> Shared<dyn Bearer + Send + Sync> {
    let lock: Arc<RwLock<dyn Bearer + Send + Sync>> = by.arc();
    Shared::from_arc(lock)
}

impl Gameplay {
    /// What carries item `index` at the start, if anything does.
    pub fn carrier(&self, index: usize) -> Option<&Carrier> {
        self.bearers.iter().find(|carrier| carrier.item == index)
    }
}

/// Why something that lies on `carrier` cannot be taken by somebody whose eyes are at `eye`.
pub(super) fn withheld(carrier: &Carrier, eye: Vec3) -> Option<&'static str> {
    let by = carrier.by.borrow();
    if eye.y < by.seat().position.y {
        Some("Out of reach")
    } else if by.bearing() != Bearing::Here {
        Some(carrier.passing)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "bearer_tests.rs"]
mod tests;
