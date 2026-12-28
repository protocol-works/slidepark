//! Who has a turn, whose time it is, and what the bathhouse does with the player.
//!
//! Everybody has the same three quarters of a minute. It begins when the player steps out of their cabin,
//! and with it all that the others did begins again. Switching the goggles is the next one's turn, and so is the
//! end of that time: the attempt stays in the room as a robe, everything runs back to where it was, and the
//! player steps out as somebody else. When all three stand on their plates at once, time stops mattering.
//! How a turn ends and the next begins is in `turns.rs`, what the game is told every tick in `tell.rs`.

use relic::prelude::*;

use super::bath::{BALLS, Bath, Heard, TOGETHER, WOUND};
use super::plan::{self, Block, HALF, Side, in_cabin, on_plate};
use super::ride::{self, Lift};
use crate::echo::{Beats, Deed, Faint, Moment, RATE, Track};
use crate::interact::film::{Acts, Facts, Machine, Story, Year, go_on};

mod heard;
mod meet;
mod tell;
mod turns;
mod words;

use turns::{Kept, Score};
pub use turns::Worth;

/// Seconds an attempt lasts.
pub const LASTS: f32 = 45.0;
/// Most attempts that are remembered for the end.
pub const MOST: usize = 24;
/// How long whoever the player was a moment ago stands before them at arm's length, with a hand held out, and how long
/// it takes them to get back to where they began. Nothing else is left of the turn that is over: from the first
/// picture on the room is as it was at the beginning.
pub const LOOKS: f32 = 1.9;
pub const BACK: f32 = 1.1;
/// Seconds after the end of one's time until the lids shut by themselves.
pub const LINGERS: f32 = 2.8;
/// Seconds somebody has to be back in their cabin before their turn begins again: nobody means to who only steps back.
const TURNS_BACK: f32 = 0.4;
/// So many seconds before that end it begins to tick.
const TICKS: u32 = 5;
/// How many times as fast time goes while the tap runs.
const HURRY: f32 = 4.0;
/// More of a wheel's states than any hand turns in one tick.
const FASTEST: f32 = 2.0;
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
    /// Everything is as it was at the beginning, but for `last`, who the player was until `t` seconds ago: they are to
    /// be met at arm's length before they go back too.
    Back { last: Side, t: f32 },
    /// Everything is as it was at the beginning and waits for the player to step out.
    Waits,
    /// It runs. With the tap one can let it do so without having `left` the cabin.
    Runs { left: bool },
    /// It is over and everything stands still, for `t` seconds so far. Then it is the next one's turn.
    Up { t: f32 },
    /// All three lamps have burnt together: the iris is open for good, for `t` seconds.
    Open { t: f32 },
    /// Through the iris, on the way out.
    Out,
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
#[derive(Clone, Debug)]
pub struct Yous {
    /// Who the player is.
    pub side: Side,
    pub time: Time,
    beats: Beats,
    /// What the player does now.
    live: Track,
    score: Score,
    /// The best that each of the three has done so far, if they have had a turn, and how much it is worth.
    pub robes: [Track; 3],
    worths: [Option<Worth>; 3],
    /// Whose last attempt was worth less than the one before it, which stays, and seconds since the last turn began.
    pub dropped: Option<Side>,
    /// And why that one stays.
    kept: Kept,
    /// Whether whoever the player is had a turn before this one.
    again: bool,
    /// Whether it is said now how one begins again, and whether it has been.
    hint: bool,
    told: bool,
    pub since: f32,
    /// Seconds the player has stood before something that was open and is shut again.
    barred: f32,
    /// Seconds the player has been in their cabin.
    indoors: f32,
    /// In which seconds the shutter is up, the bridge is down and the blue one on their plate, as far as one can know:
    /// what the clock shows, in the colours of whoever sees to it.
    pub arcs: [[bool; LASTS as usize]; 3],
    pub bath: Bath,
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
    /// The last second that ticked.
    ticked: u32,
}

impl Default for Yous {
    fn default() -> Self {
        let mut yous = Self {
            side: Side::Pink,
            time: Time::Waits,
            beats: Beats::default(),
            live: Track::lasting(LASTS),
            score: Score::default(),
            robes: std::array::from_fn(|_| Track::lasting(LASTS)),
            worths: [None; 3],
            dropped: None,
            kept: Kept::default(),
            again: false,
            hint: false,
            told: false,
            since: 99.0,
            barred: 0.0,
            indoors: 0.0,
            arcs: [[false; LASTS as usize]; 3],
            bath: Bath::default(),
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
            ticked: 0,
        };
        yous.rewind();
        yous
    }
}

impl Yous {
    /// The beat it is, and how far off the next one is.
    pub fn now(&self) -> (u32, f32) {
        self.beats.now()
    }

    /// Seconds of the attempt that have gone by.
    pub fn seconds(&self) -> f32 {
        let (beat, part) = self.now();
        (beat as f32 + part) / RATE
    }

    /// What `side` is doing, if they are in the room and not the player.
    pub fn robe(&self, side: Side) -> Option<Moment> {
        if side == self.side || !self.hangs(side) {
            return None;
        }
        let (beat, part) = self.now();
        let own = self.robes[side as usize].between(beat, part)?;
        match self.time {
            Time::Back { last, t } if last == side => Some(turns::meets(self.side, last, t, own)),
            _ => Some(own),
        }
    }

    /// Whether `side` has done all they did, or stands before the player to be looked at.
    pub fn done(&self, side: Side) -> bool {
        self.now().0 >= self.robes[side as usize].len()
            || matches!(self.time, Time::Back { last, t } if last == side && t < LOOKS)
    }

    /// Whether `side` has had a turn, of which something is left.
    pub fn hangs(&self, side: Side) -> bool {
        self.worths[side as usize].is_some()
    }

    /// Whose lamps burn.
    pub fn lamps(&self) -> [bool; 3] {
        self.bath.lamps.map(|on| on || self.open())
    }

    /// How much what `side` has done is worth.
    #[cfg(test)]
    pub fn has_done(&self, side: Side) -> Option<Worth> {
        self.worths[side as usize]
    }

    /// Whether water runs from the tap.
    pub fn pours(&self) -> bool {
        self.tap == Tap::Pours
    }

    /// Where the player's own hand is, with what is in it.
    pub fn hand_at(&self) -> Vec3 {
        if self.hand.is_some() {
            self.grip
        } else {
            self.palm
        }
    }

    /// Whether the room is open for good.
    pub fn open(&self) -> bool {
        matches!(self.time, Time::Open { .. } | Time::Out)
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
        // Whichever way round: a hand that turns it the other way winds it as well.
        let by = (now - was).abs();
        // A room that was made anew counts from nothing again: no hand turns that far in a tick.
        if by < FASTEST { by } else { 0.0 }
    }

    /// One tick of an attempt.
    fn run(&mut self, dt: f32, acts: &mut Acts) {
        let speed = if self.pours() { HURRY } else { 1.0 };
        for beat in self.beats.step(dt * speed) {
            let moment = self.moment();
            if !self.live.write(beat, moment) {
                self.time = Time::Up { t: 0.0 };
                return;
            }
            let all = Side::ALL.map(|side| {
                if side == self.side {
                    Some(moment)
                } else {
                    (self.robes[side as usize].stays(beat)).filter(|_| self.hangs(side))
                }
            });
            let (up, down) = (self.bath.up, self.bath.down);
            self.bath.beat(beat, &all, &self.solids);
            if let Some((what, at)) = self.bath.heard {
                let name = match what {
                    Heard::Splash => "yous-splash",
                    Heard::Bounce => "yous-bounce",
                    Heard::Clank => "yous-bowl",
                    Heard::Landed => "yous-bridge",
                    Heard::Lamp(Side::Pink) => "yous-lamp-pink",
                    Heard::Lamp(Side::Green) => "yous-lamp-green",
                    Heard::Lamp(Side::Blue) => "yous-lamp-blue",
                };
                acts.cue(name, self.side.own(at), 1.0);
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
            self.mark(beat);
            self.score.sees(&self.bath);
            // The weight at the cage sinks past its marks, and is heard to do so.
            if self.bath.ticks(beat).is_some() {
                acts.cue("yous-weight", self.side.own(plan::gauge(0.5)), 0.5);
            }
            let left = (LASTS * RATE) as u32 - beat;
            if left.is_multiple_of(RATE as u32) && left / RATE as u32 <= TICKS {
                // Lower and lower, and nothing at the very end: nobody is hurried.
                let left = left / RATE as u32;
                if left > 1 {
                    let rate = 0.85 + 0.3 * left as f32 / TICKS as f32;
                    acts.note("yous-tick", self.side.own(plan::LAMPS[1]), 1.0, rate);
                }
            }
            if self.bath.together >= TOGETHER {
                self.hang();
                self.time = Time::Open { t: 0.0 };
                return;
            }
        }
    }

    /// What there is to hear of the tap and of the clock while it hurries.
    fn sounds(&mut self, acts: &mut Acts) {
        if self.tap == Tap::Pours {
            let [x, y, z] = plan::tap(self.side);
            acts.keep(
                "yous-pours",
                self.side.own(self.side.lies(x, y, z)),
                0.9,
                1.0,
            );
        }
        let second = self.now().0 / RATE as u32;
        if std::mem::replace(&mut self.ticked, second) != second && self.pours() {
            acts.cue("yous-tick", self.side.own(plan::LAMPS[1]), 0.7);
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
        self.score.did |= self.deed.is_some() || self.wound > 0.0;
        self.score.wound |= self.wound > 0.0;
        self.score.lit = on_plate(self.side, self.feet);
        let out = self.side.lies(plan::inside(self.side), 0.0, plan::SILL);
        self.score.walked |= self.feet.distance(out) > 2.4;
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

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        // Both pictures the goggles have here are the same room.
        acts.follows = u32::MAX;
        let changed = self
            .year
            .replace(facts.year)
            .is_some_and(|y| y != facts.year);
        self.wound += self.turns(facts, WHEEL) * super::WHEEL_STATE;
        let own_tap = TAPS + self.side as usize;
        let mut opens = 0.0;
        for index in TAPS..TAPS + 3 {
            let turned = self.turns(facts, index);
            if index == own_tap {
                opens = turned;
            }
        }
        acts.holds = !self.open();
        if let Some(feet) = facts.feet {
            if self.time != Time::Out {
                (self.feet, self.eye) = (self.side.room(feet), self.side.room(facts.eye));
                self.look = self.side.back(facts.look);
                self.palm = palm(self.side, self.eye, self.look);
            }
            let over = matches!(self.time, Time::Up { t } if t > LINGERS);
            if (changed || over || facts.held) && !self.open() {
                let next = if changed || over {
                    self.side.next()
                } else {
                    self.side
                };
                self.turn(next, acts);
                // Nobody has switched anything: the lids shut by themselves.
                acts.blinks = !changed;
                self.offer(acts);
                self.tell(acts);
                acts.footing = crate::player::Footing::default();
                return;
            }
        }
        self.since += dt;
        let was = heard::Was::from(&*self);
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
        self.indoors = if inside { self.indoors + dt } else { 0.0 };
        match &mut self.time {
            Time::Back { last, t } => {
                // Whoever has gone past them, or has taken their hand, is not kept waiting.
                let met = turns::past(self.side.way(self.feet).z) || self.clapped == Some(*last);
                *t += dt * if met { 3.0 } else { 1.0 };
                if *t >= LOOKS + BACK {
                    self.time = Time::Waits;
                }
            }
            Time::Waits => {
                if facts.feet.is_some() && (!inside || self.tap == Tap::Pours) {
                    self.time = Time::Runs { left: !inside };
                }
            }
            Time::Runs { left: true } if self.indoors >= TURNS_BACK => self.home(acts),
            Time::Runs { left } => {
                *left |= !inside;
                self.weigh();
                self.run(dt, acts);
            }
            Time::Up { t } => *t += dt,
            Time::Open { t } => {
                *t += dt;
                self.loosen(dt);
            }
            Time::Out => {}
        }
        self.sounds(acts);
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
        self.barred = if self.is_over() { self.barred + dt } else { 0.0 };
        self.heard(was, acts);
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
