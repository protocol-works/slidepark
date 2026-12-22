//! How a loose thing falls: which way and how heavily. A room of the last lap changes that while it
//! is played, thing by thing ([`super::film::Acts::falls`]).

use relic::physics::RigidBody;
use relic::prelude::*;

use super::float::GRAVITY;
use super::spec::Item;

/// Which way a thing falls, and how hard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// One of the six ways along the room's axes, a unit vector: the way down for this thing.
    pub way: Vec3,
    /// In multiples of its usual weight: `0.0` hangs in the air and drifts, less than that falls the
    /// other way.
    pub weight: f32,
}

impl Fall {
    /// Along the room's axis nearest to `way`, `weight` times as heavily as usual.
    pub fn new(way: Vec3, weight: f32) -> Self {
        let size = way.abs();
        let axis = if size.y >= size.x && size.y >= size.z {
            Vec3::new(0.0, way.y, 0.0)
        } else if size.x >= size.z {
            Vec3::new(way.x, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 0.0, way.z)
        };
        Self {
            way: axis.normalize_or(Vec3::NEG_Y),
            weight,
        }
    }

    /// Down to the floor.
    pub fn down(weight: f32) -> Self {
        Self::new(Vec3::NEG_Y, weight)
    }

    /// Up to the ceiling, `weight` times as heavily as it would to the floor.
    pub fn up(weight: f32) -> Self {
        Self::down(-weight)
    }

    /// Nowhere.
    pub fn nowhere() -> Self {
        Self::down(0.0)
    }

    /// The pull on it, in multiples of the usual one.
    pub fn pull(self) -> Vec3 {
        self.way * self.weight
    }

    /// How much of it is down to the floor.
    pub(super) fn upright(self) -> f32 {
        -self.pull().y
    }

    /// Lets `body` feel the part of it that is not along the room's own up and down, which the
    /// engine knows nothing of. A thing asleep on a wall sleeps on.
    pub(super) fn draw(self, body: &mut RigidBody) {
        let pull = self.pull();
        body.force_accum = Vec3::new(pull.x, 0.0, pull.z) * (GRAVITY * body.mass());
    }
}

/// How `item` falls where nobody has said otherwise.
pub fn of(item: &Item) -> Fall {
    Fall::down(item.nature.gravity)
}
