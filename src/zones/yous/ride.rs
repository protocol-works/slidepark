//! What holds the player: the jets that lift them to the ball of water, the ball itself, the moat, and in
//! the end the stream that takes everybody through the iris.

use relic::prelude::*;

use super::plan::{BALL, GUTTER, HALF, IRIS, ISLAND, JET, MOAT, SURFACE, Side};
use crate::interact::film::Facts;
use crate::player::Footing;

/// How fast a jet lifts, and the stream to the iris runs.
const LIFTS: f32 = 4.6;
const STREAM: f32 = 4.4;
/// How much of their weight whoever leaves the ball of water has on the way down: the robe fills with air.
const FALLS: f32 = 0.24;
/// How far over the feet it counts whether somebody is in the water.
const CHEST: f32 = 1.2;
/// How far beyond the iris nothing of the room is to be seen any more.
const THROUGH: f32 = 1.2;
/// Where one stands after the iris.
pub const LANDS: Vec3 = Vec3::new(GUTTER.x, 0.0, 1.6);

/// What the player is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lift {
    /// On a floor, or jumping.
    #[default]
    Stands,
    /// In a jet, on the way up.
    Rises,
    /// In water: the ball or the moat.
    Swims,
    /// In the stream to the iris.
    Streams,
    /// On the way down from the ball of water.
    Sinks,
}

/// What comes of it for this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rides {
    pub footing: Footing,
    pub speed: Option<Vec3>,
    /// Whether they are through the iris.
    pub through: bool,
}

/// The way of the stream, in the room.
const TO_IRIS: Vec3 = Vec3::Y;

impl Lift {
    /// Where somebody of `side` is with their feet at `feet` in the room, coming from `self`.
    pub fn next(self, side: Side, open: bool, feet: Vec3, rests: bool) -> Self {
        let up = -side.down();
        let chest = feet + up * CHEST;
        let deep = chest.length() < if self == Self::Swims { BALL + 0.15 } else { BALL };
        let beside = chest.with_y(0.0).length();
        if open && beside < IRIS && chest.y > 0.0 && side != Side::Blue && (deep || chest.y > BALL - 0.6)
        {
            return Self::Streams;
        }
        if deep {
            return if open && side != Side::Blue { Self::Streams } else { Self::Swims };
        }
        let own = side.way(feet) + Vec3::Y * HALF.y;
        let from = Vec2::new(own.x, own.z);
        if side != Side::Blue && from.length() < JET && own.y < HALF.y {
            return Self::Rises;
        }
        if side == Side::Blue {
            let ring = from.x.abs().max(from.y.abs());
            let under = -SURFACE - CHEST + if self == Self::Swims { 0.08 } else { 0.0 };
            if (ISLAND..MOAT).contains(&ring) && own.y < under {
                return Self::Swims;
            }
        }
        match self {
            Self::Rises | Self::Streams | Self::Sinks if !rests => Self::Sinks,
            Self::Swims if !rests && side != Side::Blue => Self::Sinks,
            _ => Self::Stands,
        }
    }

    /// One tick for somebody of `side`.
    pub fn step(&mut self, dt: f32, side: Side, open: bool, facts: &Facts<'_>) -> Rides {
        let Some(at) = facts.feet else {
            return Rides {
                footing: Footing::default(),
                speed: None,
                through: false,
            };
        };
        let feet = side.room(at);
        *self = self.next(side, open, feet, facts.velocity.y.abs() < 0.02);
        let up = -side.down();
        let speed = side.back(facts.velocity);
        let towards = |way: Vec3, fast: f32| {
            let chest = feet + up * CHEST;
            let off = chest - way * chest.dot(way);
            let wish = way * fast - off * 1.6;
            speed + (wish - speed) * (4.0 * dt).min(1.0)
        };
        let (footing, speed) = match *self {
            Self::Stands => (Footing::default(), None),
            Self::Swims => (Footing::water(), None),
            Self::Sinks => (Footing::air(FALLS), None),
            Self::Rises => (Footing::water(), Some(towards(up, LIFTS))),
            Self::Streams => (Footing::water(), Some(towards(TO_IRIS, STREAM))),
        };
        let chest = feet + up * CHEST;
        let through =
            open && chest.y > HALF.y + THROUGH && chest.with_y(0.0).length() < IRIS + 0.6;
        Rides {
            footing,
            speed: speed.map(|speed| side.way(speed)),
            through,
        }
    }
}
