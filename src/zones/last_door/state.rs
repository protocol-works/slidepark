//! What goes on at the last door: somebody walks towards it for ever, until they take the goggles off;
//! lays them down; opens it; and is where it all began.

use std::f32::consts::PI;

use relic::prelude::*;

use super::wade::Wade;
use super::{BEHIND, DOOR, FAR, FLOOR, NEAR, OPENING};
use crate::interact::film::{Acts, Facts, Machine, Story, Year};
use crate::zone::yaw_towards;

/// Each frame is this many times as large as the next one nearer the door.
pub(super) const GROWS: f32 = 1.42;
/// How far one gets to either side of the way to the door before one is led back, while there is no getting
/// nearer to it; and how fast that is, as a share of what is beyond it in a second.
const ASIDE: f32 = 2.0;
const LED: f32 = 2.1;
/// How far from the door one gets once it is really there.
pub(super) const OUT: f32 = 24.0;
/// How much faster the frames come, and all that turns goes round, when it is at its wildest.
const HURRY: f32 = 1.3;
/// Seconds the frames take to open, and to sink to the horizon.
const OPENS: f32 = 3.0;
const SINKS: f32 = 8.0;
/// Seconds the diamond takes to become a star, and the door to open.
pub(super) const RISES: f32 = 8.0;
pub(super) const SWINGS: f32 = 3.2;
/// Seconds after which the star is high enough for the door to open, and that its handle takes at least.
const STANDS: f32 = 6.0;
pub(super) const HANDLE: f32 = 1.3;
/// How much farther the leaf comes when somebody tries it.
const GIVES: f32 = 0.14;
/// The door stands ajar, wider for whoever cannot get there, and in the end wide open, in radians.
const AJAR: f32 = 0.42;
const TEMPTS: f32 = 1.2;
const WIDE: f32 = 1.92;
/// How far from the frame one has to stand for the door to pass.
const CLEAR: f32 = 1.2;

/// The puzzle's steps.
pub(super) const LAY: usize = 0;
pub(super) const OPEN: usize = 1;

/// How far it has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Stage {
    /// The player still has the goggles.
    #[default]
    Worn,
    /// They lie on the table, for so many seconds now.
    Laid(f32),
    /// Somebody has turned the handle so many seconds ago, and they have lain there for so many. It waits for the
    /// star.
    Tried(f32, f32),
    /// The door has been opening for so many seconds, and they have lain there for so many.
    Opening(f32, f32),
}

/// Which sea the player stands in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Place {
    /// None yet.
    #[default]
    Nowhere,
    /// The empty one, before they have ever looked through the diamond here: the door gets no nearer, and nothing says
    /// why.
    Plain,
    /// The one of the diamond.
    Vision,
    /// The true one, where the door is six steps away.
    Near,
}

/// The last door.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct LastDoor {
    pub stage: Stage,
    place: Place,
    /// How many frames have gone by since the start.
    pub passed: f32,
    /// How far the sand has gone by under the player's feet, in metres.
    pub walked: f32,
    /// A clock for all that turns, which goes the faster the further they get.
    pub turns: f32,
    /// The rings round their feet.
    pub wade: Wade,
    /// How far the frames have opened: `0.0` is a point on the horizon.
    pub open: f32,
    /// Whether the player looks so straight towards the door that nothing beside them can be seen.
    pub ahead: bool,
}

impl LastDoor {
    /// Seconds since the goggles were laid down.
    pub fn laid(&self) -> Option<f32> {
        match self.stage {
            Stage::Worn => None,
            Stage::Laid(t) | Stage::Tried(_, t) | Stage::Opening(_, t) => Some(t),
        }
    }

    /// How bright the light in the doorway is, `0.0..=1.0`: one sees nothing but light until it opens.
    pub fn glare(&self) -> f32 {
        match self.stage {
            Stage::Opening(t, _) => 1.0 - smooth((t / SWINGS - 0.15) / 0.85),
            _ => 1.0,
        }
    }

    /// How wild it has become, `0.0..=1.0`: calm at first, and more with every frame that goes by.
    pub fn heat(&self) -> f32 {
        smooth((self.passed.abs() - 0.4) / 6.6)
    }

    /// How far the frames have gone out by themselves: whoever has seen it all sees that there is nothing ahead but the
    /// door.
    pub fn weary(&self) -> f32 {
        smooth((self.passed.abs() - 11.0) / 4.0)
    }

    /// How far the leaf stands open, in radians.
    pub fn leaf(&self) -> f32 {
        match self.stage {
            Stage::Opening(t, _) => {
                let from = AJAR + GIVES;
                from + (WIDE - from) * smooth(t / SWINGS)
            }
            Stage::Tried(t, _) => AJAR + GIVES * smooth(t / HANDLE),
            _ if self.place == Place::Vision => TEMPTS,
            _ => AJAR,
        }
    }

    /// The way towards the door for ever: whoever walks is taken back, and the sand goes by instead, and `frames` if
    /// there are any. Those come the faster the more of them have gone.
    fn endless(&mut self, feet: Vec3, dt: f32, frames: bool) -> Vec3 {
        let gone = FAR - (feet.z - DOOR.z);
        self.walked += gone;
        let from = FAR + BEHIND;
        // As large as everything is by now, from where they started.
        let nearer = (from / (from - gone.clamp(-1.0, 1.0))).ln() / GROWS.ln();
        if frames {
            self.passed += nearer * (1.0 + HURRY * self.heat());
        }
        Vec3::new(
            (feet.x.clamp(-ASIDE, ASIDE) - feet.x) * (LED * dt).min(1.0),
            0.0,
            gone,
        )
    }

    /// The empty sea: nobody gets any further from the door than so far.
    fn empty(feet: Vec3) -> Vec3 {
        let off = (feet - DOOR).with_y(0.0);
        off.clamp_length_max(OUT) - off
    }

    /// Out of the way of the leaf.
    fn aside(&self, feet: Vec3, dt: f32) -> Vec3 {
        let off = feet - DOOR;
        let swings = matches!(self.stage, Stage::Opening(t, _) if t < SWINGS);
        if swings && (0.0..CLEAR).contains(&off.z) && off.x.abs() < 1.3 {
            Vec3::Z * (CLEAR - off.z).min(dt * 0.9)
        } else {
            Vec3::ZERO
        }
    }
}

/// From where `from` and looking along `look` to the same view of the door from `to`: feet, heading and
/// pitch.
fn same_view(from: Vec3, look: Vec3, to: Vec3) -> (Vec3, f32, f32) {
    let yaw = |way: Vec3| yaw_towards(Vec3::ZERO, way.with_y(0.0));
    let off = yaw(look) - yaw(DOOR - from);
    let off = (off + PI).rem_euclid(2.0 * PI) - PI;
    (to, yaw(DOOR - to) + off, look.y.clamp(-1.0, 1.0).asin())
}

/// From nothing to all, gently at both ends.
pub(super) fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Machine for LastDoor {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        *self = Self::default();
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.stage = match self.stage {
            Stage::Worn if facts.is_done(LAY) => Stage::Laid(0.0),
            Stage::Worn => Stage::Worn,
            Stage::Laid(t) if facts.is_done(OPEN) => Stage::Tried(0.0, t),
            Stage::Laid(t) => Stage::Laid(t + dt),
            Stage::Tried(t, laid) if t > HANDLE && laid > STANDS => Stage::Opening(0.0, laid),
            Stage::Tried(t, laid) => Stage::Tried(t + dt, laid + dt),
            Stage::Opening(t, laid) => Stage::Opening(t + dt, laid + dt),
        };
        acts.lays_goggles = self.stage != Stage::Worn;
        let beside = facts.year == Year::Beside && self.stage == Stage::Worn;
        self.ahead = facts.feet.is_some() && facts.look.z < -0.85;
        if let Some(feet) = facts.feet {
            let was = self.place;
            self.place = match was {
                _ if beside => Place::Vision,
                Place::Nowhere | Place::Plain if self.stage == Stage::Worn => Place::Plain,
                _ => Place::Near,
            };
            let sand = self.walked;
            match (was, self.place) {
                // It turns out how far it is when they come off, and nobody sees the step.
                (Place::Vision, Place::Near) => {
                    let to = DOOR + Vec3::new(0.42, FLOOR, NEAR);
                    acts.put = Some(same_view(feet, facts.look, to));
                }
                (Place::Near, Place::Vision) => {
                    let to = DOOR + Vec3::new(0.0, FLOOR, FAR);
                    acts.put = Some(same_view(feet, facts.look, to));
                }
                (_, Place::Near) => acts.carry = Self::empty(feet) + self.aside(feet, dt),
                (_, place) => acts.carry = self.endless(feet, dt, place == Place::Vision),
            }
            if was == Place::Nowhere {
                self.open = f32::from(u8::from(beside));
            }
            let near = self.place == Place::Near;
            let slid = self.walked - sand;
            self.wade.step(dt, feet, acts.carry, slid, near);
        }
        self.turns += dt * (1.0 + HURRY * self.heat());
        let way = if beside { dt / OPENS } else { -dt / SINKS };
        self.open = (self.open + way).clamp(0.0, 1.0);
        let wide = matches!(self.stage, Stage::Opening(t, _) if t > SWINGS * 0.6);
        acts.barrier(0, wide);
        // The table and the door are not there while one is on the way.
        acts.barrier(1, self.place != Place::Near);
        // Over the sill, and the eye is as good as in the picture.
        acts.onward = facts.feet.is_some_and(|_| {
            let off = facts.eye - DOOR;
            wide && off.z < 0.14 && off.z > -0.6 && off.x.abs() < OPENING.x * 0.5
        });
        acts.refuses = None;
    }
}
