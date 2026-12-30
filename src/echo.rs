//! What the player did before, done again: the earlier attempts of The Other Yous, and whoever else
//! is met who turns out to be oneself.
//!
//! A [`Track`] is written while the player acts and read while they do something else. Both go by a
//! clock of whole beats ([`Beats`]), sixty a second whatever the game ticks at, and everything that
//! counts is worked out once a beat. An attempt so has the same outcome every time it is played,
//! on a screen that ticks 120 times a second as in a headset that ticks 72 times.
//!
//! What is recorded is what was done, not which keys were pressed: a door that stands elsewhere by
//! now cannot make an earlier attempt go astray. It walks where it walked.

use relic::prelude::*;

/// Beats a second.
pub const RATE: f32 = 60.0;

/// Turns the game's ticks into whole beats.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Beats {
    /// Beats so far.
    at: u32,
    /// The part of the next that has gone by.
    over: f32,
}

impl Beats {
    /// Moves on by `dt` seconds and returns the beats that fall into them.
    pub fn step(&mut self, dt: f32) -> std::ops::Range<u32> {
        // A game that stood still for a moment does not make up for it all at once.
        self.over += (dt * RATE).clamp(0.0, 15.0);
        let from = self.at;
        // Sixty times a sixtieth of a second is one second, whatever rounding makes of it.
        let whole = (self.over + 1e-3).floor();
        self.over -= whole;
        self.at += whole as u32;
        from..self.at
    }

    /// The beat that comes next, and how far it is off as a part of one.
    pub fn now(&self) -> (u32, f32) {
        (self.at, self.over.clamp(0.0, 1.0))
    }

    /// Back to the start.
    pub fn rewind(&mut self) {
        *self = Self::default();
    }
}

/// What somebody does with a thing in one beat. Where that leads to is worked out again each time, so that
/// what one leaves lying about another can pick up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    /// Takes the thing of that number, or whatever is in its place by now.
    Took(u8),
    /// Lets go of what they have, at this speed.
    Let(Vec3),
}

/// Where somebody is and what they are at, in one beat.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moment {
    /// Their feet, in the room.
    pub feet: Vec3,
    /// Heading and pitch, in the frame of their own floor.
    pub yaw: f32,
    pub pitch: f32,
    /// Where their hand is, in the room.
    pub hand: Vec3,
    /// How far they turn what their hands are on, in this beat.
    pub turns: f32,
    /// What they do with a thing.
    pub deed: Option<Deed>,
}

/// One attempt, from its first beat to its last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    /// The player's frame in it: which wall was the floor.
    pub stance: Quat,
    moments: Vec<Moment>,
    /// Most beats it takes.
    most: usize,
}

impl Track {
    /// An empty one that takes `seconds`, without asking for memory again.
    pub fn lasting(seconds: f32) -> Self {
        let most = (seconds * RATE).ceil().max(1.0) as usize;
        Self {
            stance: Quat::IDENTITY,
            moments: Vec::with_capacity(most),
            most,
        }
    }

    /// Forgets everything, for a new attempt on a floor turned by `stance`.
    pub fn begin(&mut self, stance: Quat) {
        self.stance = stance;
        self.moments.clear();
    }

    /// Writes beat `at`. What came before it and was left out stays as it was last. Returns `false` when it is full.
    pub fn write(&mut self, at: u32, moment: Moment) -> bool {
        let at = at as usize;
        if at >= self.most {
            return false;
        }
        let last = Moment {
            turns: 0.0,
            deed: None,
            ..self.moments.last().copied().unwrap_or(moment)
        };
        while self.moments.len() < at {
            self.moments.push(last);
        }
        if at < self.moments.len() {
            self.moments[at] = moment;
        } else {
            self.moments.push(moment);
        }
        true
    }

    /// Beats in it.
    pub fn len(&self) -> u32 {
        self.moments.len() as u32
    }

    /// Whether there is nothing in it.
    pub fn is_empty(&self) -> bool {
        self.moments.is_empty()
    }

    /// Beat `at`, and once it is over the last one with idle hands: whoever is done stays where they are.
    pub fn stays(&self, at: u32) -> Option<Moment> {
        self.moment(at).copied().or_else(|| {
            self.moments.last().map(|last| Moment {
                turns: 0.0,
                deed: None,
                ..*last
            })
        })
    }

    /// Beat `at`, or `None` before it began or once it is over.
    pub fn moment(&self, at: u32) -> Option<&Moment> {
        self.moments.get(at as usize)
    }

    /// How things stand between beat `at` and the next, `part` of the way, for drawing. After the last
    /// beat it is that.
    pub fn between(&self, at: u32, part: f32) -> Option<Moment> {
        let last = self.moments.len().checked_sub(1)?;
        let a = self.moments[(at as usize).min(last)];
        let b = self.moments[(at as usize + 1).min(last)];
        // Nobody glides through the room who was put somewhere else.
        if a.feet.distance_squared(b.feet) > 0.25 {
            return Some(a);
        }
        let turn = crate::script::wrap_angle(b.yaw - a.yaw);
        Some(Moment {
            feet: a.feet.lerp(b.feet, part),
            yaw: a.yaw + turn * part,
            pitch: a.pitch + (b.pitch - a.pitch) * part,
            hand: a.hand.lerp(b.hand, part),
            ..a
        })
    }
}

/// Samples a second of a [`Faint`].
pub const FAINT_RATE: u32 = 4;
/// Beats between two of them.
const APART: u32 = RATE as u32 / FAINT_RATE;

/// What is left of an attempt when it no longer counts: where it went, four times a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faint {
    /// Whose floor it was, by a number the room gives it.
    pub of: u8,
    feet: Vec<Vec3>,
}

impl Faint {
    /// One with room for `seconds`, without asking for memory again.
    pub fn lasting(seconds: f32) -> Self {
        Self {
            of: 0,
            feet: Vec::with_capacity((seconds * FAINT_RATE as f32).ceil() as usize + 1),
        }
    }

    /// Becomes what is left of `track`.
    pub fn recall(&mut self, of: u8, track: &Track) {
        self.of = of;
        self.feet.clear();
        let samples = (0..track.len()).step_by(APART as usize);
        for moment in samples.filter_map(|at| track.moment(at)) {
            if self.feet.len() < self.feet.capacity() {
                self.feet.push(moment.feet);
            }
        }
    }

    /// Seconds it took.
    pub fn seconds(&self) -> f32 {
        self.feet.len().saturating_sub(1) as f32 / FAINT_RATE as f32
    }

    /// Where they were after `seconds`; before the first and after the last they stand still.
    pub fn at(&self, seconds: f32) -> Option<Vec3> {
        let last = self.feet.len().checked_sub(1)?;
        let along = (seconds * FAINT_RATE as f32).clamp(0.0, last as f32);
        let from = along as usize;
        let (a, b) = (self.feet[from], self.feet[(from + 1).min(last)]);
        Some(a.lerp(b, along - from as f32))
    }
}

#[cfg(test)]
mod tests;
