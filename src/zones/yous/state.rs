//! Who has a turn, whose time it is, and what the bathhouse does with the player.
//!
//! Everybody has the same three quarters of a minute. It begins when the player steps out of their cabin,
//! and with it all that the others did begins again. Switching the goggles is the next one's turn: the
//! attempt is hung up as a robe if anything was done in it, everything runs back to where it was, and the
//! player steps out as somebody else. When all three stand on their plates at once, time stops mattering.
//! What the game is told of all this every tick is in `tell.rs`.

use relic::prelude::*;

use super::bath::{BALLS, Bath, TOGETHER, WOUND};
use super::plan::{self, Block, HALF, INSIDE, SILL, Side, in_cabin, on_plate};
use super::ride::{self, Lift};
use crate::echo::{Beats, Deed, Faint, Moment, RATE, Track};
use crate::interact::film::{Acts, Facts, Machine, Story, Year};
use tell::sound;

mod tell;

/// Seconds an attempt lasts.
pub const LASTS: f32 = 45.0;
/// Most attempts that are remembered for the end.
pub const MOST: usize = 24;
/// Every so many beats it is written down how everything stands, to run back through.
const KEPT: u32 = 3;
/// How long the player sees what they did last from where they are now, and how long everything takes to
/// run back after that. Of three ways to begin a turn (everything stands still, the last seconds go round and
/// round, this) it is the only one that shows both who that is and that it all begins again.
pub const LOOKS: f32 = 1.5;
pub const BACK: f32 = 1.7;
/// How many times as fast time goes while the tap runs.
const HURRY: f32 = 4.0;
/// How near somebody has to come to oneself to clap hands.
const CLAP: f32 = 1.15;
/// Seconds a wave takes, and the ring of light of two hands.
pub const WAVES: f32 = 1.8;
pub const RINGS: f32 = 1.2;

/// Toys: the wheel, and the tap by the cabin of each of the three.
pub const WHEEL: usize = 0;
pub const TAPS: usize = 1;
/// Barriers: the shutter, the bridge, and the iris in each copy.
pub const SHUTTER: u32 = 0;
pub const BRIDGE: u32 = 1;
pub const IRISES: u32 = 2;

/// Whose time it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Time {
    /// Everybody does the last of what they did before the goggles were switched at beat `from`, for `t`
    /// seconds so far, and looks at the player. Then it runs back.
    Back { from: u32, t: f32, quick: bool },
    /// Everything is as it was at the beginning and waits for the player to step out.
    Waits,
    /// It runs. With the tap one can let it do so without having `left` the cabin.
    Runs { left: bool },
    /// It is over, and everything stands still.
    Up,
    /// All three lamps have burnt together: the iris is open for good, for `t` seconds.
    Open { t: f32 },
    /// Through the iris, on the way out.
    Out,
}

/// How much an attempt is worth: one that did less never takes the place of one that did more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Worth {
    /// Nobody stepped out.
    #[default]
    Nothing,
    /// Somebody walked about.
    Walked,
    /// Somebody did something.
    Did,
}

/// The tap by the cabin of whoever the player is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tap {
    /// Nobody touches it.
    #[default]
    Shut,
    /// It is held open, and everybody's time hurries.
    Pours,
    /// Something new has happened, so it has shut by itself, whether or not there is still a hand on it.
    Spent,
}

/// Something that two hands did, and how long ago.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clap {
    pub at: Vec3,
    pub t: f32,
}

/// The state of the room.
#[derive(Debug)]
pub struct Yous {
    /// Who the player is.
    pub side: Side,
    pub time: Time,
    beats: Beats,
    /// What the player does now.
    live: Track,
    worth: Worth,
    /// What each of the three did when it was last worth anything.
    pub robes: [Track; 3],
    worths: [Worth; 3],
    pub bath: Bath,
    /// How everything stood, every so many beats.
    past: Vec<Bath>,
    /// All the attempts there were.
    pub faint: Vec<Faint>,
    pub attempts: usize,
    /// The year the goggles showed last.
    year: Option<Year>,
    /// Which ball the player has, where it was last held, and what was done with it that no beat has
    /// seen yet. So with the wheel.
    hand: Option<usize>,
    grip: Vec3,
    deed: Option<Deed>,
    wound: f32,
    /// Where the player's own hand is, and their eyes and look, in the room.
    pub eye: Vec3,
    pub look: Vec3,
    pub feet: Vec3,
    pub palm: Vec3,
    /// How far the wheel and the taps have been turned.
    turned: [f32; 4],
    pub tap: Tap,
    /// Seconds since the player waved, and which of the others they clapped hands with last.
    pub waved: f32,
    pub clap: Option<Clap>,
    clapped: Option<Side>,
    lift: Lift,
    /// What balls bounce off.
    solids: Vec<Block>,
    /// Most lamps that burnt at once.
    lit: usize,
}

impl Default for Yous {
    fn default() -> Self {
        let mut yous = Self {
            side: Side::Pink,
            time: Time::Waits,
            beats: Beats::default(),
            live: Track::lasting(LASTS),
            worth: Worth::Nothing,
            robes: std::array::from_fn(|_| Track::lasting(LASTS)),
            worths: [Worth::Nothing; 3],
            bath: Bath::default(),
            past: Vec::with_capacity((LASTS * RATE) as usize / KEPT as usize + 2),
            faint: (0..MOST).map(|_| Faint::lasting(LASTS)).collect(),
            attempts: 0,
            year: None,
            hand: None,
            grip: Vec3::ZERO,
            deed: None,
            wound: 0.0,
            eye: Vec3::ZERO,
            look: Vec3::NEG_Z,
            feet: Vec3::ZERO,
            palm: Vec3::ZERO,
            turned: [0.0; 4],
            tap: Tap::Shut,
            waved: 99.0,
            clap: None,
            clapped: None,
            lift: Lift::default(),
            solids: (plan::solids().into_iter())
                .map(|(block, _)| block)
                .collect(),
            lit: 0,
        };
        yous.rewind();
        yous
    }
}

impl Yous {
    /// The beat it is, and how far off the next one is.
    pub fn now(&self) -> (u32, f32) {
        match self.time {
            Time::Back { from, t, quick } => {
                if t < LOOKS && !quick {
                    // What they did last, once more.
                    let left = ((LOOKS - t) * RATE).min(from as f32);
                    return (from - left as u32, 0.0);
                }
                let k = if quick {
                    1.0
                } else {
                    ((t - LOOKS) / BACK).clamp(0.0, 1.0)
                };
                let left = from as f32 * (1.0 - k * k * (3.0 - 2.0 * k));
                (left as u32, left.fract())
            }
            _ => self.beats.now(),
        }
    }

    /// Seconds of the attempt that have gone by.
    pub fn seconds(&self) -> f32 {
        let (beat, part) = self.now();
        (beat as f32 + part) / RATE
    }

    /// How everything stands, to be drawn.
    pub fn shown(&self) -> &Bath {
        match self.time {
            Time::Back { .. } => {
                let index = (self.now().0 / KEPT) as usize;
                self.past.get(index).unwrap_or(&self.bath)
            }
            _ => &self.bath,
        }
    }

    /// What `side` is doing, if they are in the room and not the player.
    pub fn robe(&self, side: Side) -> Option<Moment> {
        if side == self.side || self.worths[side as usize] == Worth::Nothing {
            return None;
        }
        let (beat, part) = self.now();
        self.robes[side as usize].between(beat, part)
    }

    /// Whether `side` has done all they did.
    pub fn done(&self, side: Side) -> bool {
        self.now().0 >= self.robes[side as usize].len()
            || matches!(self.time, Time::Back { quick: false, t, .. } if t < LOOKS)
    }

    /// Whether a robe hangs in the cabin of `side`.
    pub fn hangs(&self, side: Side) -> bool {
        self.worths[side as usize] > Worth::Nothing
    }

    /// How much what `side` has done is worth.
    #[cfg(test)]
    pub fn has_done(&self, side: Side) -> Worth {
        self.worths[side as usize]
    }

    /// Whether water runs from the tap.
    pub fn pours(&self) -> bool {
        self.tap == Tap::Pours
    }

    /// Where the player's own hand is, with what is in it.
    pub fn hand_at(&self) -> Vec3 {
        if self.hand.is_some() { self.grip } else { self.palm }
    }

    /// Whether the room is open for good.
    pub fn open(&self) -> bool {
        matches!(self.time, Time::Open { .. } | Time::Out)
    }

    /// Back to the first beat, with the player's attempt empty.
    fn rewind(&mut self) {
        self.beats.rewind();
        self.bath = Bath::default();
        self.past.clear();
        self.past.push(self.bath);
        self.live.begin(Quat::IDENTITY);
        self.worth = Worth::Nothing;
        self.clapped = None;
        (self.deed, self.wound) = (None, 0.0);
        self.time = Time::Waits;
    }

    /// Hangs up what the player has done, if it is worth it.
    fn hang(&mut self) {
        let own = self.side as usize;
        if self.worth == Worth::Nothing {
            return;
        }
        let slot = self.attempts.min(MOST - 1);
        if self.attempts >= MOST {
            // The oldest is forgotten.
            self.faint.rotate_left(1);
        }
        self.faint[slot].recall(own as u8, &self.live);
        self.attempts += 1;
        if self.worth >= self.worths[own] {
            std::mem::swap(&mut self.live, &mut self.robes[own]);
            self.worths[own] = self.worth;
        }
    }

    /// Who comes after the player: the next with a robe, or the first without one. Until something has
    /// been done there is nobody else.
    fn after(&self) -> Side {
        let mut next = self.side;
        for _ in 0..3 {
            next = next.next();
            let before = Side::ALL.iter().take_while(|s| **s != next);
            if self.hangs(next) || before.clone().all(|side| self.hangs(*side)) {
                return next;
            }
        }
        self.side
    }

    /// The player is back in their cabin: the attempt is over, and there may be another.
    fn home(&mut self, acts: &mut Acts) {
        let from = self.beats.now().0;
        self.hang();
        acts.empties = true;
        self.hand = None;
        self.live.begin(Quat::IDENTITY);
        let quick = std::mem::take(&mut self.worth) == Worth::Nothing;
        self.time = Time::Back {
            from,
            t: LOOKS,
            quick,
        };
    }

    /// The goggles were switched: the next one's turn.
    fn turn(&mut self, acts: &mut Acts) {
        let from = self.beats.now().0;
        let last = self.side;
        self.hang();
        self.side = self.after();
        // What is held stays with whoever held it.
        acts.empties = true;
        self.hand = None;
        self.live.begin(Quat::IDENTITY);
        self.worth = Worth::Nothing;
        self.time = Time::Back {
            from,
            t: 0.0,
            quick: from == 0,
        };
        self.lift = Lift::default();
        // The first thing to be seen is who one was a moment ago.
        let feet = self.side.lies(INSIDE, 0.0, SILL + 0.2);
        let eye = feet - self.side.down() * 1.62;
        let at = if last != self.side && self.hangs(last) {
            (self.robes[last as usize].between(from, 0.0))
                .map_or(Vec3::ZERO, |moment| moment.feet - last.down() * 1.2)
        } else {
            self.side.lies(INSIDE, 1.5, 0.0)
        };
        let way = self.side.way(at - eye);
        let yaw = (-way.x).atan2(-way.z);
        let pitch = way.y.atan2(way.x.hypot(way.z)).clamp(-1.2, 1.0);
        acts.put = Some((self.side.own(feet), yaw, pitch));
        self.feet = feet;
    }

    /// What the player's hands did since the last tick.
    fn hands(&mut self, facts: &Facts<'_>) {
        let now = (0..BALLS).find(|index| facts.holds(*index));
        let was = std::mem::replace(&mut self.hand, now);
        // Let go of in this tick, it is where it was let go.
        if let Some(item) = now.or(was).and_then(|index| facts.items.get(index)) {
            self.grip = self.side.room(item.pose.position);
            match (was, now) {
                (Some(_), None) => self.deed = Some(Deed::Let(self.side.back(item.went))),
                (None, Some(index)) => self.deed = Some(Deed::Took(index as u8)),
                _ => {}
            }
        }
    }

    /// How far toy `index` was turned since the last tick, in its own states.
    fn turns(&mut self, facts: &Facts<'_>, index: usize) -> f32 {
        let now = facts.toys.get(index).map_or(0.0, |toy| toy.turns());
        let was = std::mem::replace(&mut self.turned[index], now);
        (now - was).max(0.0)
    }

    /// One tick of an attempt.
    fn run(&mut self, dt: f32, acts: &mut Acts) {
        let speed = if self.tap == Tap::Pours { HURRY } else { 1.0 };
        for beat in self.beats.step(dt * speed) {
            let moment = self.moment();
            if !self.live.write(beat, moment) {
                self.time = Time::Up;
                return;
            }
            let all = Side::ALL.map(|side| {
                if side == self.side {
                    Some(moment)
                } else {
                    let there = self.worths[side as usize] > Worth::Nothing;
                    (self.robes[side as usize].stays(beat)).filter(|_| there)
                }
            });
            let (up, down) = (self.bath.up, self.bath.down);
            self.bath.beat(beat, &all, &self.solids);
            if beat % KEPT == 0 && self.past.len() < self.past.capacity() {
                self.past.push(self.bath);
            }
            if let Some((what, at)) = self.bath.heard {
                let (name, gain) = sound(what);
                acts.cue(name, self.side.own(at), gain);
            }
            // The tap runs until what one waits for has come.
            let lamps = self.bath.lamps;
            let new = match self.side {
                Side::Pink => false,
                Side::Green => up < 0.8 && self.bath.up >= 0.8,
                Side::Blue => down < 1.0 && self.bath.down >= 1.0,
            };
            if new && self.tap == Tap::Pours {
                self.tap = Tap::Spent;
            }
            self.lit = self.lit.max(lamps.iter().filter(|on| **on).count());
            if self.bath.together >= TOGETHER {
                self.hang();
                self.time = Time::Open { t: 0.0 };
                return;
            }
        }
    }

    /// What the player does in this beat. What is done is done once.
    fn moment(&mut self) -> Moment {
        let deed = self.deed.take();
        let has = self.hand.is_some() || deed.is_some();
        let ahead = self.side.way(self.look);
        Moment {
            feet: self.feet,
            yaw: (-ahead.x).atan2(-ahead.z),
            pitch: ahead.y.clamp(-1.0, 1.0).asin(),
            hand: if has { self.grip } else { self.palm },
            turns: std::mem::take(&mut self.wound),
            deed,
        }
    }

    /// How much what the player does is worth so far.
    fn weigh(&mut self) {
        let did = self.deed.is_some() || self.wound > 0.0 || on_plate(self.side, self.feet);
        let out = self.side.lies(INSIDE, 0.0, SILL);
        if did {
            self.worth = Worth::Did;
        } else if self.feet.distance(out) > 1.5 {
            self.worth = self.worth.max(Worth::Walked);
        }
    }

    /// Two of the same person who pass each other clap hands.
    fn meet(&mut self, dt: f32, acts: &mut Acts) {
        self.waved += dt;
        if let Some(clap) = &mut self.clap {
            clap.t += dt;
            if clap.t > RINGS {
                self.clap = None;
            }
        }
        let mut near = None;
        for side in Side::ALL {
            let Some(robe) = self.robe(side) else {
                continue;
            };
            // Each has their own way up: what counts is whether the chests come close.
            let (mine, theirs) = (
                self.feet - self.side.down() * 1.2,
                robe.feet - side.down() * 1.2,
            );
            let off = theirs - mine;
            if off.length() < CLAP && off.normalize_or_zero().dot(self.look) > 0.2 {
                near = Some((side, (mine + theirs) * 0.5));
            }
        }
        match near {
            Some((side, at)) if self.clapped != Some(side) => {
                self.clapped = Some(side);
                self.clap = Some(Clap { at, t: 0.0 });
                acts.cue("terminus-clap", self.side.own(at), 1.0);
            }
            None => self.clapped = None,
            _ => {}
        }
    }
}

impl Machine for Yous {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _story: Story) {
        *self = Self::default();
        if done == 0b111 {
            self.time = Time::Open { t: 60.0 };
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        // Both pictures the goggles have here are the same room.
        acts.follows = u32::MAX;
        let changed = self.year.replace(facts.year).is_some_and(|y| y != facts.year);
        self.wound += self.turns(facts, WHEEL) * super::WHEEL_STATE;
        let tap = TAPS + self.side as usize;
        let mut opens = 0.0;
        for index in TAPS..TAPS + 3 {
            let turned = self.turns(facts, index);
            if index == tap {
                opens = turned;
            }
        }
        if let Some(feet) = facts.feet {
            if self.time != Time::Out {
                (self.feet, self.eye) = (self.side.room(feet), self.side.room(facts.eye));
                self.look = self.side.back(facts.look);
                self.palm = palm(self.side, self.eye, self.look);
            }
            if changed && !self.open() {
                self.turn(acts);
                self.offer(acts);
                self.tell(acts);
                acts.footing = crate::player::Footing::default();
                return;
            }
        }
        self.hands(facts);
        if facts.waves {
            self.waved = 0.0;
        }
        self.tap = match self.tap {
            _ if opens <= 0.0 => Tap::Shut,
            Tap::Shut if matches!(self.time, Time::Waits | Time::Runs { .. }) => Tap::Pours,
            tap => tap,
        };
        let inside = in_cabin(self.side, self.feet);
        match &mut self.time {
            Time::Back { from, t, quick } => {
                *t += dt * if inside { 1.0 } else { 3.0 };
                if *quick || *t >= LOOKS + BACK || *from == 0 {
                    self.rewind();
                }
            }
            Time::Waits => {
                // As long as there is only one of them they may look about: their time begins with the
                // first thing they do. After that it begins on the threshold, for all.
                let alone = self.worths == [Worth::Nothing; 3];
                let does = self.deed.is_some() || self.wound > 0.0 || on_plate(self.side, self.feet);
                let begins = !inside && (does || !alone);
                if facts.feet.is_some() && (begins || self.tap == Tap::Pours) {
                    self.time = Time::Runs { left: !inside };
                }
            }
            Time::Runs { left: true } | Time::Up if inside => self.home(acts),
            Time::Runs { left } => {
                *left |= !inside;
                self.weigh();
                self.run(dt, acts);
            }
            Time::Up => {}
            Time::Open { t } => {
                *t += dt;
                self.loosen(dt);
            }
            Time::Out => {}
        }
        self.meet(dt, acts);
        if self.time == Time::Out {
            acts.footing = crate::player::Footing::default();
        } else {
            let open = self.open();
            let rides = self.lift.step(dt, self.side, open, facts);
            acts.footing = rides.footing;
            acts.speed = rides.speed;
            if rides.through {
                self.time = Time::Out;
                acts.blinks = true;
                acts.empties = true;
                acts.put = Some((ride::LANDS, 0.0, 0.0));
                acts.footing = crate::player::Footing::default();
            }
        }
        self.offer(acts);
        self.tell(acts);
    }
}

impl Yous {
    /// The room goes on when nothing counts any more: whoever plays about finds that it still works.
    fn loosen(&mut self, dt: f32) {
        for beat in self.beats.step(dt) {
            let mut all = [None; 3];
            all[self.side as usize] = Some(self.moment());
            self.bath.beat(beat, &all, &self.solids);
            (self.bath.up, self.bath.sunk, self.bath.down) = (1.0, 1.0, 1.0);
            self.bath.wound = self.bath.wound.max(WOUND * 0.5);
        }
    }
}

/// Where the player's own hand is when there is nothing in it.
fn palm(side: Side, eye: Vec3, look: Vec3) -> Vec3 {
    let up = -side.down();
    let right = look.cross(up).normalize_or(Vec3::Z);
    eye + look * 0.72 + right * 0.4 - up * 0.4
}

/// How high somebody's feet are over their own floor.
pub fn height(side: Side, feet: Vec3) -> f32 {
    side.way(feet).y + HALF.y
}
