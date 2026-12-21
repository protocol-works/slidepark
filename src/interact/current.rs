//! Water that runs: a whirl over a drain, and what it does to the loose things in it.

use std::fmt;
use std::sync::Arc;

use relic::physics::RigidBody;
use relic::prelude::*;

use super::float::GRAVITY;

/// How water runs at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    /// Its speed, metres per second.
    pub along: Vec3,
    /// How fast it turns about the vertical, radians per second.
    pub turning: f32,
    /// How far its surface is from the level of the rest.
    pub lift: f32,
    /// How steeply that rises, along x and along z.
    pub slope: Vec2,
}

/// The running of one of a zone's waters.
#[derive(Clone)]
pub struct Current {
    /// Index into [`super::spec::Gameplay::waters`].
    pub water: usize,
    /// How it runs at a place, for a thing of some radius, while the surface is so far from its
    /// authored height.
    pub flow: Arc<dyn Fn(Vec3, f32, f32) -> Flow + Send + Sync>,
}

impl fmt::Debug for Current {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Current")
            .field("water", &self.water)
            .finish_non_exhaustive()
    }
}

/// The flow of water `index` at `at`, for a thing `wide` in radius while the tide is `tide`.
/// Nothing where the water stands.
pub fn at(currents: &[Current], index: usize, at: Vec3, wide: f32, tide: f32) -> Flow {
    (currents.iter().find(|c| c.water == index))
        .map_or_else(Flow::default, |current| (current.flow)(at, wide, tide))
}

impl Flow {
    /// The way up from its surface.
    pub fn normal(&self) -> Vec3 {
        Vec3::new(-self.slope.x, 1.0, -self.slope.y).normalize()
    }

    /// Takes `body` along over `dt` seconds: the water keeps `along` of its speed beside its own,
    /// `turn` of its turning, and it slides down the slope with the share `carried` of its weight.
    pub fn take(&self, body: &mut RigidBody, (along, turn): (f32, f32), carried: f32, dt: f32) {
        let spin = Vec3::Y * self.turning;
        body.linear_velocity = self.along + (body.linear_velocity - self.along) * along;
        body.angular_velocity = spin + (body.angular_velocity - spin) * turn;
        let down = Vec3::new(-self.slope.x, 0.0, -self.slope.y);
        body.linear_velocity += down * (GRAVITY * carried * dt);
    }
}
