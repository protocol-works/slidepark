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
/// How far one gets to either side of the way to the door while there is no getting nearer to it: from the first on the
/// ground goes along under whoever goes farther out, and at the second all of it does.
const ASIDE: [f32; 2] = [1.2, 3.0];
/// How far from the door one gets once it is really there.
pub(super) const OUT: f32 = 24.0;
/// How much faster the frames come, and all that turns goes round, when it is at its wildest.
const HURRY: f32 = 1.3;
/// Seconds the frames take to open, and to sink to the horizon.
const OPENS: f32 = 3.0;
const SINKS: f32 = 8.0;
/// Seconds the diamond takes to become a star, and the door to open.
pub(super) const RISES: f32 = 8.0;
pub(super) const SWINGS: f32 = 3.4;
/// Seconds after which the door may open, so that the star is there before anybody is through, and that its handle takes
/// at least.
const STANDS: f32 = 6.6;
pub(super) const HANDLE: f32 = 1.3;
/// How much farther the leaf comes when somebody tries it.
const GIVES: f32 = 0.14;
/// The door stands ajar, wider for whoever cannot get there, and in the end wide open, in radians.
const AJAR: f32 = 0.42;
const TEMPTS: f32 = 0.75;
const WIDE: f32 = 2.6;
/// How far from the leaf anybody stays, how far from its hinges whoever it swings towards, and how fast they are moved
/// out of its way, in metres in a second.
const BODY: f32 = 0.34;
const CLEAR: f32 = OPENING.x + BODY + 0.02;
const STEPS_BACK: f32 = 0.7;
const LEAF_COMES: f32 = 1.3;
/// How long before it swings they begin to step back, and how close to it one is on one side of it or the other.
const SOON: f32 = 1.1;
const BESIDE: f32 = 0.1;
/// How far out into the empty sea it gets harder to go on.
const DEEPER: f32 = 18.0;
/// How many frames go by before they go out by themselves, and over how many.
const TIRES: [f32; 2] = [22.0, 6.0];
/// Seconds of looking at them that are enough.
const LOOKS: f32 = 1.6;
/// How soon the light in the doorway goes, from when to when of the way the leaf swings, and from when on one can go
/// through.
const CLEARS: [f32; 2] = [0.10, 0.35];
const FREE: f32 = 0.51;
/// Seconds in which the leaf gives under a hand, and how much of all it gives before it swings.
const HAND: (f32, f32) = (0.4, 0.6);
/// Where it hangs.
pub(super) const HINGE: Vec3 = Vec3::new(DOOR.x - OPENING.x * 0.5 + 0.003, DOOR.y, DOOR.z + 0.06);
/// Where the eye is as good as in the picture.
const SILL: f32 = 0.14;

/// The puzzle's steps.
pub(super) const COME: usize = 0;
pub(super) const LAY: usize = 1;
pub(super) const OPEN: usize = 2;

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
    /// For how many seconds they have been looking at the frames, at however many times, and whether that was enough to see
    /// them: only then is it over when the goggles come off.
    looked: f32,
    seen: bool,
    /// How many frames have gone by, either way, since they last had a rest from them.
    tired: f32,
    /// Where the player was a tick ago, once they have been carried.
    was: Option<Vec3>,
    /// How far from its hinges the opening leaf has moved them.
    clear: f32,
    /// Whether they are on the side of the leaf it swings to.
    before: Option<bool>,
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
            Stage::Opening(t, _) => {
                1.0 - smooth((t / SWINGS - CLEARS[0]) / (CLEARS[1] - CLEARS[0]))
            }
            _ => 1.0,
        }
    }

    /// Seconds from turning the handle to when it swings.
    fn waits(&self) -> f32 {
        match self.stage {
            Stage::Tried(t, laid) => HANDLE.max(STANDS - (laid - t)),
            _ => HANDLE,
        }
    }

    /// How far it has got, from the handle to the swing, `0.0..=1.0`: it never stands still meanwhile.
    pub fn stirs(&self) -> f32 {
        match self.stage {
            Stage::Tried(t, _) => {
                HAND.1 * smooth(t / HAND.0) + (1.0 - HAND.1) * smooth(t / self.waits())
            }
            Stage::Opening(..) => 1.0,
            _ => 0.0,
        }
    }

    /// The light that comes out over the water as it opens, `0.0..=1.0`.
    pub fn flood(&self) -> f32 {
        match self.stage {
            Stage::Opening(t, _) => (PI * (t / (SWINGS * 0.8)).clamp(0.0, 1.0)).sin(),
            _ => 0.0,
        }
    }

    /// Whether one can go through: as soon as there is nothing but the room in the doorway.
    fn is_free(&self) -> bool {
        matches!(self.stage, Stage::Opening(t, _) if t > SWINGS * FREE)
    }

    /// How much of its light there is, `0.0..=1.0`: the other room is only there for who stands before the door. From
    /// behind it is a frame with nothing in it.
    pub fn lights(&self) -> f32 {
        self.was
            .map_or(1.0, |was| smooth((was.z - DOOR.z + 0.7) / 1.1))
    }

    /// Whether there is any of the other room to be seen, now or in a moment.
    pub fn shows(&self) -> bool {
        matches!(self.stage, Stage::Opening(..))
    }

    /// How wild it has become, `0.0..=1.0`: calm at first, and more with every frame that goes by.
    pub fn heat(&self) -> f32 {
        smooth((self.passed.abs() - 0.4) / 6.6)
    }

    /// How far the frames have gone out by themselves: whoever has seen it all sees that there is nothing ahead but the
    /// door.
    pub fn weary(&self) -> f32 {
        smooth((self.tired - TIRES[0]) / TIRES[1])
    }

    /// How far the leaf stands open, in radians.
    pub fn leaf(&self) -> f32 {
        match self.stage {
            Stage::Opening(t, _) => {
                let from = AJAR + GIVES;
                from + (WIDE - from) * smooth(t / SWINGS)
            }
            Stage::Tried(..) => AJAR + GIVES * self.stirs(),
            _ if self.place == Place::Vision => TEMPTS,
            _ => AJAR,
        }
    }

    /// The way towards the door for ever: whoever walks is taken back, and the sand goes by instead, and `frames` if
    /// there are any. Those come the faster the more of them have gone.
    fn endless(&mut self, feet: Vec3, frames: bool) -> Vec3 {
        let gone = FAR - (feet.z - DOOR.z);
        self.walked += gone;
        let from = FAR + BEHIND;
        // As large as everything is by now, from where they started.
        let nearer = (from / (from - gone.clamp(-1.0, 1.0))).ln() / GROWS.ln();
        if frames {
            let nearer = nearer * (1.0 + HURRY * self.heat());
            self.passed += nearer;
            self.tired = (self.tired + nearer.abs()).min(TIRES[0] + TIRES[1]);
        }
        // Nobody is moved who does not move.
        let out = self.was.map_or(0.0, |was| feet.x - was.x);
        let far = smooth((feet.x.abs() - ASIDE[0]) / (ASIDE[1] - ASIDE[0]));
        let back = if out * feet.x > 0.0 { out * far } else { 0.0 };
        Vec3::new(-back, 0.0, gone)
    }

    /// The empty sea: it gets the harder to go on the further one is from the door, as in deeper water.
    fn empty(&self, feet: Vec3) -> Vec3 {
        let off = (feet - DOOR).with_y(0.0);
        let far = off.length();
        let was = (self.was).map_or(far, |was| (was - DOOR).with_y(0.0).length());
        let back = (far - was).max(0.0) * smooth((far - DEEPER) / (OUT - DEEPER));
        off.normalize_or_zero() * ((far - back).min(OUT) - far)
    }

    /// Nobody walks through the leaf, and whoever stands where it swings is moved out of its way, no faster than it
    /// comes.
    fn aside(&mut self, feet: Vec3, dt: f32) -> Vec3 {
        let leaf = self.leaf();
        let along = Vec3::new(leaf.cos(), 0.0, leaf.sin());
        let ahead = Vec3::new(-leaf.sin(), 0.0, leaf.cos());
        let from = (feet - HINGE).with_y(0.0);
        let was = self.was.map(|was| (was - HINGE).with_y(0.0));
        let nearest = |off: Vec3| along * off.dot(along).clamp(0.0, OPENING.x);
        // Which side of it somebody is on is only kept right beside it, where a step must not take them through.
        if self.before.is_none() || from.distance(nearest(from)) > BODY + BESIDE {
            self.before = Some(from.dot(ahead) > 0.0);
        }
        let before = self.before == Some(true);
        let swings = match self.stage {
            Stage::Tried(t, _) => self.waits() - t < SOON,
            Stage::Opening(t, _) => t < SWINGS,
            Stage::Worn | Stage::Laid(_) => false,
        };
        let mut off = from;
        if !swings {
            self.clear = 0.0;
        } else if before && off.z > 0.0 && off.length() < CLEAR {
            self.clear = (self.clear.max(off.length()) + STEPS_BACK * dt).min(CLEAR);
            off = off.normalize_or(Vec3::Z) * self.clear.max(off.length());
        }
        let side = if before { ahead } else { -ahead };
        if (0.0..=OPENING.x).contains(&off.dot(along)) {
            let into = BODY - off.dot(side);
            if into > 0.0 {
                off += side * into;
                // Nor does anybody slide along it to its hinges.
                let slid = was.map_or(0.0, |was| (was - off).dot(along));
                off += along * slid.max(0.0);
            }
        } else {
            let end = nearest(off);
            let gap = off - end;
            if gap.length() < BODY {
                off = end + gap.normalize_or(side) * BODY;
            }
        }
        // Nobody is thrown, wherever they have got to.
        let went = was.map_or(0.0, |was| from.distance(was));
        (off - from).clamp_length_max(went + LEAF_COMES * dt)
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
                _ if self.seen || self.stage != Stage::Worn => Place::Near,
                _ => Place::Plain,
            };
            let sand = self.walked;
            match (was, self.place) {
                // It turns out how far it is when they come off, and nobody sees the step.
                (Place::Vision, Place::Near) => {
                    // On the same line to the door, so that nobody is turned.
                    let off = feet - DOOR;
                    let to = DOOR + Vec3::new(off.x * NEAR / off.z.max(NEAR), FLOOR, NEAR);
                    acts.put = Some(same_view(feet, facts.look, to));
                }
                (Place::Near, Place::Vision) => {
                    let off = feet - DOOR;
                    let aside = (off.x * FAR / off.z.max(0.5)).clamp(-ASIDE[0], ASIDE[0]);
                    let to = DOOR + Vec3::new(aside, FLOOR, FAR);
                    acts.put = Some(same_view(feet, facts.look, to));
                    self.tired = 0.0;
                }
                (_, Place::Near) => {
                    acts.step(COME);
                    acts.carry = self.empty(feet) + self.aside(feet, dt);
                }
                (_, place) => acts.carry = self.endless(feet, place == Place::Vision),
            }
            if was == Place::Nowhere {
                self.open = f32::from(u8::from(beside));
            }
            let near = self.place == Place::Near;
            let slid = self.walked - sand;
            self.wade.step(dt, feet, acts.carry, slid, near);
            // Over the sill from before it, and the eye is as good as in the picture. Whoever comes from behind walks
            // through an empty frame.
            let eye = facts.eye - DOOR;
            let height = facts.eye - feet;
            acts.onward = self.is_free()
                && eye.x.abs() < OPENING.x * 0.5
                && (0.0..SILL).contains(&eye.z)
                && (self.was).is_some_and(|was| (was + height - DOOR).z > eye.z);
            self.was = match acts.put {
                Some((to, ..)) => Some(to),
                None => Some(feet + acts.carry),
            };
        }
        self.turns += dt * (1.0 + HURRY * self.heat());
        let way = if beside { dt / OPENS } else { -dt / SINKS };
        self.open = (self.open + way).clamp(0.0, 1.0);
        if beside && self.open > 0.5 {
            self.looked += dt;
        }
        self.seen |= self.looked > LOOKS;
        if !beside {
            self.tired = (self.tired - 4.0 * dt).max(0.0);
        }
        acts.barrier(0, self.is_free());
        acts.way = Some(self.glare() < 0.5);
        // The table and the door are not there while one is on the way.
        acts.barrier(1, self.place != Place::Near);
        acts.refuses = None;
    }
}
