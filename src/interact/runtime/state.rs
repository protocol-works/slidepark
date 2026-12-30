//! What is known of each thing from one step to the next.

use relic::physics::{PhysicsWorld, RigidBodyId};
use relic::prelude::*;

use crate::interact::bodies::loose_body;
use crate::interact::fall::Fall;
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
    /// How fast a wheel that runs freely was when it was let go, in states per second, and for how
    /// many more seconds it runs on.
    pub(super) runs_on: (f32, f32),
}

impl ToyState {
    /// One that has been turned that far, for the tests of a room's machine.
    #[cfg(test)]
    pub fn turned(turns: f32) -> Self {
        Self {
            turns,
            ..Self::default()
        }
    }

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
    /// In the other year, where it lies as it was left.
    Elsewhen,
    /// Nowhere, until it is brought.
    Away,
    /// Moved by the room's machine.
    Driven,
    /// In a cradle, from which it can be taken again; sliding in from `from` for the first moments.
    Resting {
        /// Where it was let go.
        from: Pose3,
        /// Seconds since then.
        t: f32,
    },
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
    /// Where it is, and where it is drawn unless a hand has it.
    pub pose: Pose3,
    /// Where it is drawn while a hand has it, and how large ([`crate::interact::carry::Grip::seen`]).
    pub shown: Option<(Vec3, f32)>,
    /// What holds it there.
    pub place: Place,
    /// How fast it was when the player last let go of it.
    pub went: Vec3,
    /// Seconds it has been left alone, for the slow bob of what floats.
    pub(super) still: f32,
    /// The water it is in.
    pub(super) water: Option<usize>,
    /// How it falls, if its room has said so ([`crate::interact::film::Acts::falls`]) since it was last
    /// put back where it starts. Otherwise it goes by its nature, and in 1936 by its colour.
    pub fall: Option<Fall>,
    /// Whether it is a tracked hand in VR that holds it when it is held: such a hand hangs down
    /// when nothing is wanted of it.
    pub tracked: bool,
}

impl ItemState {
    /// Whether the player has it in a hand.
    pub const fn is_held(&self) -> bool {
        matches!(self.place, Place::Held)
    }

    /// Whether a hand could take it.
    pub const fn lies(&self) -> bool {
        matches!(
            self.place,
            Place::Loose(_) | Place::Riding | Place::Resting { .. }
        )
    }

    /// Whether there is nothing of it to be seen.
    pub const fn gone(&self) -> bool {
        matches!(self.place, Place::Elsewhen | Place::Away)
    }

    /// Takes it out of the world.
    pub fn take_away(&mut self, props: &mut PhysicsWorld) {
        if let Place::Loose(id) = self.place {
            props.remove_body(id);
        }
        self.place = Place::Away;
    }

    /// Makes it a loose thing where it is.
    pub fn put_down(&mut self, item: &Item, props: &mut PhysicsWorld) {
        self.still = 0.0;
        self.water = None;
        self.place = Place::Loose(props.add_body(loose_body(item, self.fall, self.pose)));
    }

    /// `item` where it starts: asleep in `props`, or on what carries it.
    pub(super) fn at_home(item: &Item, carried: bool, props: &mut PhysicsWorld) -> Self {
        let place = if carried {
            Place::Riding
        } else {
            let mut body = loose_body(item, None, item.home);
            body.sleeping = true;
            Place::Loose(props.add_body(body))
        };
        Self {
            pose: item.home,
            shown: None,
            place,
            went: Vec3::ZERO,
            still: float::SETTLED,
            water: None,
            fall: None,
            tracked: false,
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
