//! What happens once and goes through a few states: the pole that comes down, and whatever opens.

use super::ease;

/// The trolley pole and what it has caught.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pole {
    /// It points at the sky, and something glints up there.
    #[default]
    Up,
    /// The rope was pulled: it has been coming down for so many seconds.
    Falls(f32),
    /// What it caught comes to whoever looks at it, and has done so for so many seconds.
    Gives(f32),
    /// It has nothing any more.
    Bare,
}

/// Something that opens once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Leaf {
    #[default]
    Shut,
    /// For so many seconds.
    Opens(f32),
    Open,
}

impl Leaf {
    /// How far it is open after opening for `seconds`, eased.
    pub fn open(self, seconds: f32) -> f32 {
        match self {
            Self::Shut => 0.0,
            Self::Opens(t) => ease(t / seconds),
            Self::Open => 1.0,
        }
    }

    /// Whether it is not shut any more.
    pub fn is_open(self) -> bool {
        self != Self::Shut
    }

    /// Moves on. Returns whether it has just come to rest.
    pub fn step(&mut self, dt: f32, seconds: f32) -> bool {
        let Self::Opens(t) = self else {
            return false;
        };
        *t += dt;
        let there = *t >= seconds;
        if there {
            *self = Self::Open;
        }
        there
    }
}
