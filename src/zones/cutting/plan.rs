//! Where everything is: the drum of the reel, the gate that its film runs through, and the three parts
//! of the picture behind it, each with a time of its own.

use relic::prelude::*;

use super::{gust, take, tower};

/// The middle of the drum on its floor, its radius, and how high it is.
pub const MIDDLE: Vec3 = Vec3::new(1.0, 0.0, 13.3);
pub const WIDE: f32 = 15.0;
pub const HIGH: f32 = 40.0;
/// The gate, a gap in the wall of the drum: from where to where along X, and how high.
pub const GATE: (f32, f32, f32) = (-6.0, 8.0, 7.4);
/// How deep the picture is: where its hedge stands.
pub const DEEP: f32 = -8.6;
/// Where one part of the picture ends and the next begins.
pub const SEAMS: [f32; 2] = [-0.5, 3.9];

/// The middle of each wheel.
pub const HUBS: [Vec3; 3] = [
    // Beside what the diver makes of the water, and not before it.
    Vec3::new(-1.7, 0.76, 0.40),
    Vec3::new(1.7, 0.76, 3.3),
    Vec3::new(5.0, 0.76, 2.2),
];
/// How far behind a wheel one stands to turn it.
pub const BEHIND: f32 = 0.95;
/// Radius of the rim of a wheel.
pub const RIM: f32 = 0.42;

/// How high the sun deck is, and from corner to corner over the ground.
pub const LEDGE: f32 = 2.2;
pub const LEDGE_AT: (Vec2, Vec2) = (Vec2::new(-0.5, -8.2), Vec2::new(3.8, -0.5));
/// The same of the platform of the slide.
pub const TOP: f32 = 4.4;
pub const TOP_AT: (Vec2, Vec2) = (Vec2::new(4.2, -8.2), Vec2::new(7.9, -4.6));
/// Where one leaves by, up there.
pub const WAY_OUT: Vec3 = Vec3::new(6.0, TOP, -8.2);

/// Where one comes in.
pub const ARRIVAL: Vec3 = Vec3::new(0.2, 0.0, 24.6);
/// The table in the middle of the drum.
pub const TABLE: Vec3 = Vec3::new(1.0, 0.0, 13.3);

/// A part of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bay {
    /// The pool, and who dives into it.
    Pool,
    /// The sun deck, and the gust that goes over it.
    Deck,
    /// The slide, its water and its chain.
    Tower,
}

impl Bay {
    /// All of them from left to right; each is the number of its wheel.
    pub const ALL: [Self; 3] = [Self::Pool, Self::Deck, Self::Tower];

    /// Its moments worth stopping at.
    pub const fn moments(self) -> &'static [f32] {
        match self {
            Self::Pool => &take::MOMENTS,
            Self::Deck => &gust::MOMENTS,
            Self::Tower => &tower::MOMENTS,
        }
    }

    /// How near to each of them a wheel settles there by itself: where something bears somebody then, and
    /// nowhere else but, a little, where the key can be had. What flies in the gust leans too much a
    /// moment off to bear anybody.
    pub const fn pulls(self) -> &'static [f32] {
        match self {
            Self::Pool => &[0.0, 0.6, 0.6],
            Self::Deck => &[0.0, 1.0, 0.5],
            Self::Tower => &[0.0, 0.35, 0.35, 0.35],
        }
    }

    /// Where its take stands when somebody comes in.
    pub const fn start(self) -> f32 {
        self.moments()[0]
    }

    /// Which of them `at` is in, if it is in the picture at all.
    pub fn at(at: Vec3) -> Option<Self> {
        if at.z > 0.0 || at.z < DEEP - 2.0 {
            return None;
        }
        Some(if at.x < SEAMS[0] {
            Self::Pool
        } else if at.x < SEAMS[1] {
            Self::Deck
        } else {
            Self::Tower
        })
    }
}

/// Where one stands to turn the wheel of `bay`.
pub fn stand(bay: Bay) -> Vec3 {
    (HUBS[bay as usize] + Vec3::Z * BEHIND).with_y(0.0)
}

/// How far `t` has got from `from` to `to`, softly at both ends.
pub fn ease(t: f32, from: f32, to: f32) -> f32 {
    let k = ((t - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
