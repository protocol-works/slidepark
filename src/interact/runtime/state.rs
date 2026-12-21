//! What is known of each thing from one step to the next.

use relic::physics::{PhysicsWorld, RigidBodyId};
use relic::prelude::*;

use crate::interact::bodies::loose_body;
use crate::interact::float;
use crate::interact::spec::{Item, Pose3};

/// The player as loose things feel them: what they are pushed by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    /// Position of the feet.
    pub feet: Vec3,
    /// Velocity.
    pub velocity: Vec3,
}

/// What the loose things did in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Happened {
    /// The mark that was hit.
    pub struck: Option<usize>,
    /// The water something fell into.
    pub splash: Option<usize>,
}

/// The state of one [`super::spec::Toy`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToyState {
    /// Its state.
    pub state: u8,
    /// How far it has been turned, in states: it goes on round and never back.
    pub(super) turns: f32,
    /// Where its dial is on the way there.
    pub(super) shown: f32,
}

impl ToyState {
    /// Continuous turns accumulated by a rotary wheel or dial, in state units.
    pub const fn turns(&self) -> f32 {
        self.turns
    }

    /// Smoothed visual dial position currently rendered in the scene.
    pub const fn shown(&self) -> f32 {
        self.shown
    }
}

/// Where an item is.
#[derive(Clone, Copy, Debug)]
pub enum Place {
    /// Lying about as a rigid body.
    Loose(RigidBodyId),
    /// On something that moves about by itself.
    Riding,
    /// In the player's hands.
    Held,
    /// Fitted in a socket, sliding in from `from` for the first moments.
    Placed {
        /// Index of the socket.
        socket: usize,
        /// Where it was let go.
        from: Pose3,
        /// Seconds since then.
        t: f32,
    },
}

/// One item's state.
#[derive(Clone, Copy, Debug)]
pub struct ItemState {
    /// Where it is drawn.
    pub pose: Pose3,
    /// What holds it there.
    pub place: Place,
    /// Seconds it has been left alone, for the slow bob of what floats.
    pub(super) still: f32,
    /// The water it is in.
    pub(super) water: Option<usize>,
}

impl ItemState {
    /// `item` where it starts: asleep in `props`, or on what carries it.
    pub(super) fn at_home(item: &Item, carried: bool, props: &mut PhysicsWorld) -> Self {
        let place = if carried {
            Place::Riding
        } else {
            let mut body = loose_body(item, item.home);
            body.sleeping = true;
            Place::Loose(props.add_body(body))
        };
        Self {
            pose: item.home,
            place,
            still: float::SETTLED,
            water: None,
        }
    }

    /// Back where `item` started, if it is loose.
    pub(super) fn go_home(&mut self, item: &Item, carried: bool, props: &mut PhysicsWorld) {
        let Place::Loose(id) = self.place else {
            return;
        };
        props.remove_body(id);
        *self = Self::at_home(item, carried, props);
    }
}
