//! What goes on at the last door: somebody puts on the goggles, and there is a tunnel; walks through all of it, for the
//! door comes nearer only in the end; lays the goggles down, and it is gone; opens the door; and is where it all began.

use std::f32::consts::PI;

use relic::prelude::*;

use super::wade::Wade;
use super::{BEHIND, DOOR, FAR, OPENING, band};
use crate::interact::film::{Acts, Facts, Machine, Story, Year, go_on};
use crate::player::WALK_SPEED;

/// Each frame is this many times as large as the next one nearer the door.
pub(super) const GROWS: f32 = 1.42;
/// How far one gets to either side of the way through the tunnel, and how far past the door: from the first on the ground
/// goes along under whoever goes farther out, and at the second all of it does.
const ASIDE: [f32; 2] = [1.2, 3.0];
const PAST: [f32; 2] = [0.8, 2.4];
/// Once they are at the door there is room to go round the table, but not into the glass: it runs to its point like the
/// inside of a horn, and one's eyes stay within this share of how far they are from there. They are so high over the
/// middle of it, and it gets harder over so many metres.
const ROOM: f32 = 0.38;
const EYES: f32 = 1.5;
const NARROWS: f32 = 1.2;
/// How far from the door one gets once there is nothing round it any more.
pub(super) const OUT: f32 = 24.0;
/// How much faster the frames come, and how much faster all that turns goes round, when it is at its wildest.
const HURRY: f32 = 1.7;
const WHIRLS: f32 = 1.3;
/// From how many frames on all of it turns faster still, over how many, and how much.
const FEVER: [f32; 3] = [11.0, 4.0, 0.9];
/// From how near the door on all of it comes to rest, over how many metres, and how much is left of its hurry there.
const RESTS: [f32; 3] = [3.3, 9.0, 0.25];
/// From how many frames on it dawns in the diamond's night too, over how many, and how much of the night is left.
const PALES: [f32; 3] = [21.0, 5.0, 0.62];
/// How wild it is at least as far as their pace goes, or nobody would see at first that walking is of use here.
const WARM: f32 = 0.35;
/// How far out from where one gets to it is ordinary ground, once one has been there, and how far anybody can walk back
/// from where the tunnel begins before it stands still for them.
const SLACK: f32 = 8.0;
const BACK: f32 = 5.0;
/// Seconds whoever comes in with the diamond already showing sees the empty sea before the tunnel opens.
const SEES: f32 = 8.5;
/// Seconds the frames take to open.
const OPENS: f32 = 3.0;
/// Seconds after the goggles have been laid down in which the first metal of the frames begins to fade, and that each
/// piece takes for it; the same for their light, which is the last there is to be seen of them; and for the night round them.
const METAL_FADES: [f32; 2] = [0.4, 1.4];
const LIGHT_FADES: [f32; 2] = [0.8, 4.0];
const NIGHT_FADES: [f32; 2] = [1.7, 4.5];
/// From how far away on the leaf swings back a little, and over how many metres.
const CALMS: [f32; 2] = [3.5, 8.0];
/// Seconds the diamond takes to become a star, and the door to open.
pub(super) const RISES: f32 = 7.4;
pub(super) const SWINGS: f32 = 3.4;
/// Seconds after which the door may open, so that the star is there before anybody is through, and that its handle takes
/// at least.
pub(super) const STANDS: f32 = 7.0;
pub(super) const HANDLE: f32 = 1.3;
/// How much farther the leaf comes when somebody tries it.
const GIVES: f32 = 0.35;
/// The door stands ajar, in radians: on the plain sea; for whoever comes to it out of the tunnel, who would see no light
/// past the leaf if it stood any closer; for whoever is still on the way; and in the end wide open.
const AJAR: f32 = 0.42;
const LETS: f32 = 0.66;
const TEMPTS: f32 = 0.78;
pub(super) const WIDE: f32 = 2.6;
/// How far from the leaf anybody stays, how far from its hinges whoever it swings towards, and how fast they are moved
/// out of its way, in metres in a second.
const BODY: f32 = 0.34;
const CLEAR: f32 = OPENING.x + BODY + 0.02;
const STEPS_BACK: f32 = 0.7;
const LEAF_COMES: f32 = 1.3;
/// How long before it swings they begin to step back, and how close to it one is on one side of it or the other.
const SOON: f32 = 1.1;
const BESIDE: f32 = 0.1;
/// From how near on the water stirs round the door and the table too.
const REACH: f32 = 8.0;
/// How far out into the empty sea it gets harder to go on.
const DEEPER: f32 = 18.0;
/// How soon the light in the doorway goes, from when to when of the way the leaf swings: by then that is past whoever
/// waits before it, and one can go through.
const CLEARS: [f32; 2] = [0.10, 0.51];
/// Once it stands open whoever walks at it from in front is led into the middle of the opening, however far beside that
/// they come: the lane they have is so narrow at the posts, and so much wider for every metre before them.
const LANE: [f32; 3] = [0.06, 0.40, 0.8];
/// Between which places in line with the door their way has to lead for that: from the end of the open leaf to where the
/// post on the other side would no longer be in their way.
const MEANT: [f32; 2] = [-1.25, 0.85];
/// Seconds in which the leaf gives under a hand, how much of all it gives before it swings, and how much of the rest comes
/// evenly: what is left comes faster and faster, and the swing goes on from there.
const HAND: (f32, f32, f32) = (0.4, 0.42, 0.4);
const GOES_ON: f32 = 0.4;
/// Where it hangs.
pub(super) const HINGE: Vec3 = Vec3::new(DOOR.x - OPENING.x * 0.5 + 0.003, DOOR.y, DOOR.z + 0.06);
/// Where the eye is as good as in the picture.
const SILL: f32 = 0.14;

/// The puzzle's steps.
pub(super) const LOOK: usize = 0;
pub(super) const COME: usize = 1;
pub(super) const LAY: usize = 2;
pub(super) const OPEN: usize = 3;

/// Three lines for the hint key about one state, the plainest last ([`Acts::hints`]).
type Hints = [&'static str; 3];

/// Without the goggles, on the way, before the door with them on, once they lie there, and once the handle is turned.
const PLAIN: Hints = [
    "It gets no nearer like this.",
    "The goggles show a way to it.",
    "Press V to look through the goggles, then walk towards the door.",
];
const WAY: Hints = [
    "It keeps its distance.",
    "It comes nearer in the end.",
    "Keep walking towards it.",
];
const TABLE: Hints = [
    "Nobody goes through it with those on.",
    "There is a clean patch on the table, as large as a pair of goggles.",
    "Stand at the table beside the door, look at the clean patch, and press E.",
];
const AJAR_NOW: Hints = [
    "Nothing is in our way any more.",
    "The door is ajar.",
    "Look at the door, and press E.",
];
const OPENS_NOW: Hints = [
    "It opens by itself from here.",
    "There is a room behind it.",
    "Wait until it stands open, then walk through.",
];
/// The objective for whoever has switched the goggles before the door and seen that this does not help.
const PATCH: &str = "There is a clean patch on the table.";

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

/// What there is round the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Place {
    /// They are not there yet.
    #[default]
    Nowhere,
    /// They have come in with the diamond already showing, so many seconds ago: it is the empty sea all the same.
    Arrives(f32),
    /// The empty sea, before they have ever looked through the diamond here: the door gets no nearer.
    Plain,
    /// The tunnel, and how many metres they have walked in it towards the door. It is there from the first look on,
    /// whether they still look through the diamond or not.
    Tunnel(f32),
    /// The same once they have got to the door: it is as it was, but begins farther out, so that whoever steps back to
    /// look at the door is not taken away from it.
    Reached(f32),
    /// The empty sea again, once the goggles lie on the table.
    Dawn,
}

/// The last door.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct LastDoor {
    pub stage: Stage,
    place: Place,
    /// For how many seconds somebody has stood here.
    pub here: f32,
    /// How many frames have gone by since the start.
    pub passed: f32,
    /// How far the sand has gone by under the player's feet, in metres.
    pub walked: f32,
    /// And how far sideways.
    pub drifted: f32,
    /// A clock for all that turns, which goes the faster the further they get.
    pub turns: f32,
    /// The rings round their feet.
    pub wade: Wade,
    /// How far the frames have opened: `0.0` is a point on the horizon.
    pub open: f32,
    /// Whether the player looks so straight towards the door that nothing beside them can be seen.
    pub ahead: bool,
    /// Where the player was a tick ago, once they have been carried.
    was: Option<Vec3>,
    /// How far from its hinges the opening leaf has moved them.
    clear: f32,
    /// Whether they are on the side of the leaf it swings to.
    before: Option<bool>,
    /// What the goggles show, and whether they have been switched before the door.
    shows: Option<Year>,
    switched: bool,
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
                let k = (t / self.waits()).clamp(0.0, 1.0);
                HAND.1 * smooth(t / HAND.0) + (1.0 - HAND.1) * k * (HAND.2 + (1.0 - HAND.2) * k)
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

    /// What the hint key says. Nothing here comes by itself.
    fn hints(&self) -> Hints {
        match (self.stage, self.place) {
            (Stage::Laid(_), _) => AJAR_NOW,
            (Stage::Tried(..) | Stage::Opening(..), _) => OPENS_NOW,
            (Stage::Worn, Place::Plain) => PLAIN,
            (Stage::Worn, Place::Reached(_)) => TABLE,
            (Stage::Worn, _) => WAY,
        }
    }

    /// Whether one can go through: as soon as there is nothing but the room in the doorway.
    fn is_free(&self) -> bool {
        matches!(self.stage, Stage::Opening(t, _) if t > SWINGS * CLEARS[1])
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

    /// What is left of something that fades like `over` once the goggles lie on the table, `0.0..=1.0`.
    fn left(&self, over: [f32; 2]) -> f32 {
        self.laid()
            .map_or(1.0, |t| 1.0 - smooth((t - over[0]) / over[1]))
    }

    /// How much there is of the light in the frames, `0.0..=1.0`.
    pub fn there(&self) -> f32 {
        self.left(LIGHT_FADES)
    }

    /// And of something on them without a light of its own that goes `later` than the first, in seconds: against the
    /// morning it would only be grey.
    pub fn metal(&self, later: f32) -> f32 {
        self.left([METAL_FADES[0] + later, METAL_FADES[1]])
    }

    /// How much of the diamond's night there is, `0.0..=1.0`: towards the door it dawns in it.
    pub fn night(&self) -> f32 {
        let pales = smooth((self.passed.abs() - PALES[0]) / PALES[1]);
        self.lamps() * (1.0 - (1.0 - PALES[2]) * pales)
    }

    /// How bright the lamps are that nobody sees, for the door and the table: they do not go out as it dawns.
    pub fn lamps(&self) -> f32 {
        smooth(self.open * 1.4) * self.left(NIGHT_FADES)
    }

    /// How far before the door the player is, in metres.
    pub fn before(&self) -> f32 {
        self.was.map_or(FAR, |was| was.z - DOOR.z)
    }

    /// How far the leaf stands open, in radians.
    pub fn leaf(&self) -> f32 {
        let ajar = AJAR + (LETS - AJAR) * smooth(self.open);
        match self.stage {
            Stage::Opening(t, _) => {
                let from = ajar + GIVES;
                let k = (t / SWINGS).clamp(0.0, 1.0);
                from + (WIDE - from) * (smooth(k) + GOES_ON * k * (1.0 - k) * (1.0 - k))
            }
            Stage::Tried(..) => ajar + GIVES * self.stirs(),
            _ => {
                let far = smooth((self.before() - CALMS[0]) / CALMS[1]);
                ajar + (TEMPTS - LETS) * smooth(self.open) * far
            }
        }
    }

    /// Takes back whoever goes farther to the side than `aside`: the sand goes by under them.
    fn beside(&mut self, feet: Vec3, aside: [f32; 2]) -> f32 {
        let was = self.was.map_or(feet.x, |was| was.x);
        // Nobody is moved who does not move.
        let out = feet.x - was;
        let far = smooth((feet.x.abs() - aside[0]) / (aside[1] - aside[0]));
        let back = if out * feet.x > 0.0 { -out * far } else { 0.0 };
        self.drifted += back;
        back
    }

    /// How far to the side whoever is at `feet` gets once they are at the door, before they would be in the glass.
    fn within(&mut self, feet: Vec3) -> f32 {
        let most = ROOM * (feet.z - DOOR.z + BEHIND);
        let most = (most * most - EYES * EYES).max(1.0).sqrt();
        let back = self.beside(feet, [most - NARROWS, most]);
        // It is narrower farther on, and whoever goes there goes along it.
        let went = (self.was).map_or(0.0, |was| (feet - was).with_y(0.0).length());
        let x = feet.x + back;
        let over = (x.abs() - most).clamp(0.0, went * 2.0);
        back - over * x.signum()
    }

    /// The empty sea before the first look: whoever walks is taken back, and the sand goes by instead.
    fn endless(&mut self, feet: Vec3) -> Vec3 {
        let gone = FAR - (feet.z - DOOR.z);
        self.walked += gone;
        Vec3::new(self.beside(feet, ASIDE), 0.0, gone)
    }

    /// The tunnel after `walked` metres: whoever walks is taken to where the door is as near as it is by then, and the
    /// frames and the sand go by for the rest. All of it begins `slack` farther out. Returns how far they have walked
    /// now and how far they are taken.
    fn tunnel(&mut self, feet: Vec3, walked: f32, slack: f32, dt: f32) -> (f32, Vec3) {
        let there = band::distance(band::LONG) + slack;
        let (was, now) = (self.before(), feet.z - DOOR.z);
        // Nobody gets through it any faster by running.
        let most = WALK_SPEED * dt * 1.02;
        let along = (was - now).clamp(-most, most);
        let mut carry = Vec3::X
            * if walked >= band::LONG {
                self.within(feet)
            } else {
                self.beside(feet, ASIDE)
            };
        // Once there one goes where one likes, but not off behind the door.
        let next = if walked >= band::LONG {
            band::LONG + (there - now).clamp(-most, 0.0)
        } else {
            (walked + along).max(walked.min(-BACK))
        };
        if next >= band::LONG {
            if walked < band::LONG {
                carry.z = there - (next - band::LONG) - now;
            } else if along > 0.0 {
                carry.z = (was - now) * smooth((-now - PAST[0]) / (PAST[1] - PAST[0]));
            }
            return (band::LONG, carry);
        }
        carry.z = band::distance(next) + slack - now;
        // What one has walked and not come nearer by has gone by under one's feet.
        let came = was - (now + carry.z);
        let past = along - came;
        self.walked += if past * along > 0.0 { past } else { 0.0 };
        // The frames come on top of that, or nobody would feel how fast it is when the door comes at last. As large as
        // the frame is that one is just going through. They come the faster the more of them have gone.
        let large = was - slack + BEHIND;
        let pace = (1.0 + HURRY * self.heat().max(WARM)) * band::flows(next);
        self.passed += (next - walked) * pace / (large * GROWS.ln());
        (next, carry)
    }

    /// The empty sea: it gets the harder to go on the further one is from the door, as in deeper water.
    fn empty(&self, feet: Vec3) -> Vec3 {
        let off = (feet - DOOR).with_y(0.0);
        let far = off.length();
        let was = (self.was).map_or(far, |was| (was - DOOR).with_y(0.0).length());
        let back = (far - was).max(0.0) * smooth((far - DEEPER) / (OUT - DEEPER));
        off.normalize_or_zero() * ((far - back).min(OUT) - far)
    }

    /// Leads whoever walks at the open door into the middle of it, no faster than they walk: otherwise the edge of the
    /// leaf or a post stops them dead, and it looks as if one could not go through.
    fn leads(&self, feet: Vec3) -> Vec3 {
        let Some(was) = self.was else {
            return Vec3::ZERO;
        };
        let (from, went) = (was - DOOR, (feet - was).with_y(0.0));
        if !self.is_free() || from.z <= 0.0 || went.z > -1e-5 {
            return Vec3::ZERO;
        }
        // Where they would get to in line with the door.
        let to = from.x - went.x * from.z / went.z;
        let lane = |z: f32| LANE[0] + LANE[2] * (z - LANE[1]).max(0.0);
        let now = feet - DOOR;
        if !(MEANT[0]..MEANT[1]).contains(&to) || now.x.abs() <= lane(now.z) {
            return Vec3::ZERO;
        }
        let way = Vec3::new(-from.x, 0.0, (LANE[1] - from.z).min(0.0));
        way.normalize_or_zero() * went.length() - went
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
            // Nobody is held back from a room they can see into.
            Stage::Opening(..) => !self.is_free(),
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

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
    }

    fn goggles(&mut self, year: Year) {
        let changed = self.shows.replace(year).is_some_and(|was| was != year);
        self.switched |= changed && matches!(self.place, Place::Reached(_));
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let was = self.stage;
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
        self.ahead = facts.feet.is_some() && facts.look.z < -0.85;
        if let Some(feet) = facts.feet {
            self.here += dt;
            self.place = match self.place {
                _ if self.stage != Stage::Worn => Place::Dawn,
                Place::Tunnel(walked) => Place::Tunnel(walked),
                Place::Reached(walked) => Place::Reached(walked),
                _ if facts.year != Year::Beside => Place::Plain,
                Place::Nowhere => Place::Arrives(0.0),
                Place::Arrives(t) if t < SEES => Place::Arrives(t + dt),
                Place::Arrives(_) | Place::Plain | Place::Dawn => Place::Tunnel(0.0),
            };
            let sand = Vec2::new(self.drifted, self.walked);
            acts.carry = match self.place {
                Place::Nowhere | Place::Arrives(_) | Place::Plain => self.endless(feet),
                Place::Tunnel(walked) => {
                    acts.step(LOOK);
                    let (walked, carry) = self.tunnel(feet, walked, 0.0, dt);
                    self.place = if walked >= band::LONG {
                        Place::Reached(walked)
                    } else {
                        Place::Tunnel(walked)
                    };
                    carry
                }
                Place::Reached(walked) => {
                    acts.step(COME);
                    let (walked, carry) = self.tunnel(feet, walked, SLACK, dt);
                    self.place = Place::Reached(walked);
                    carry + self.aside(feet + carry, dt)
                }
                Place::Dawn => {
                    acts.step(LOOK);
                    acts.step(COME);
                    // As long as there is anything of the tunnel to be seen nobody walks into it.
                    let inside = if self.there() > 0.05 {
                        Vec3::X * self.within(feet)
                    } else {
                        Vec3::ZERO
                    };
                    let led = self.leads(feet);
                    inside + self.empty(feet) + led + self.aside(feet + led, dt)
                }
            };
            let near = feet.z - DOOR.z < REACH;
            let slid = Vec2::new(self.drifted, self.walked) - sand;
            self.wade.step(dt, feet, acts.carry, slid, near);
            // Over the sill from before it, and the eye is as good as in the picture. Whoever comes from behind walks
            // through an empty frame.
            let eye = facts.eye - DOOR;
            let height = facts.eye - feet;
            acts.onward = self.is_free()
                && eye.x.abs() < OPENING.x * 0.5
                && (0.0..SILL).contains(&eye.z)
                && (self.was).is_some_and(|was| (was + height - DOOR).z > eye.z);
            self.was = Some(feet + acts.carry);
        }
        let fever = FEVER[2] * smooth((self.passed.abs() - FEVER[0]) / FEVER[1]);
        // It comes to rest with whoever has got there.
        let far = if self.stage == Stage::Worn {
            smooth((self.before() - RESTS[0]) / RESTS[1])
        } else {
            0.0
        };
        let hurry = (WHIRLS * self.heat() + fever) * (RESTS[2] + (1.0 - RESTS[2]) * far);
        self.turns += dt * (1.0 + hurry);
        let tunnel = matches!(self.place, Place::Tunnel(_) | Place::Reached(_));
        if tunnel {
            self.open = (self.open + dt / OPENS).min(1.0);
        }
        // From the first look on there is no other room here to switch to.
        acts.together = tunnel || self.place == Place::Dawn;
        acts.barrier(0, self.is_free());
        acts.way = Some(self.glare() < 0.5);
        acts.refuses = None;
        acts.hints = Some(self.hints());
        acts.unoffered = true;
        acts.objective = (self.switched && self.stage == Stage::Worn).then_some(PATCH);
        super::heard::heard(self, was, dt, acts);
    }
}
