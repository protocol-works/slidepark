//! What happens in the depot on the last lap: three guests get back what belongs on a head, the
//! conductor lets everybody in, and a board from the film gives the tram somewhere to go.
//!
//! All of it is pure state that is stepped with the room. The things people hold, and those that
//! play with them, are in [`play`](super::play).

mod manners;

use std::f32::consts::PI;

use relic::prelude::*;

use super::play::{Ball, Booth, Music, Strip};
use super::queue::{CAST, CONDUCTOR, DOOR_Z, LIFEGUARD, LISTENER, Queue};
use crate::hud_state::Chapter;
use crate::interact::film::{Acts, Drive, Facts, Machine, Story, Year};
use crate::interact::spec::Pose3;

/// The room's items that only the last lap knows, after those of the first ([`OLD`] of them).
pub const OLD: usize = 12;
/// The ball that has always lain there.
pub const OLD_BALL: usize = 8;
pub const PHONES: usize = OLD;
pub const SHADES: usize = OLD + 1;
pub const CAP: usize = OLD + 2;
pub const SKY: usize = OLD + 3;
pub const STRIP: usize = OLD + 4;
/// The ball of 1988.
pub const BALL: usize = OLD + 5;
/// All of them.
pub const NEW: [usize; 6] = [PHONES, SHADES, CAP, SKY, STRIP, BALL];
/// What the queue bats about.
pub const BALLS: [usize; 2] = [BALL, OLD_BALL];

/// The cradle of the bracket. Those before it are the hands of the guests: see [`hands_of`].
pub const BRACKET: usize = HANDS;
/// How many of them have hands in reach.
pub const HANDS: usize = CAST - 1;
/// The mark on the lifeguard, after the bell.
pub const HIGH_CHAIR: usize = 1;
/// The things to press: the boombox, and the photo booth.
pub const BOOMBOX: usize = 0;
pub const BOOTH: usize = 1;

/// What the machine holds up for the scene to show.
pub mod flags {
    /// It is the last lap.
    pub const LATE: u32 = 0;
    /// It is, and 1988 is on show.
    pub const SUMMER: u32 = 1;
    /// It is, and today is.
    pub const TODAY: u32 = 2;
    /// It is, and the film set of 1936 is.
    pub const SET: u32 = 3;
    /// The rails have left the ground, in 1988.
    pub const RISEN: u32 = 4;
    /// The boombox plays.
    pub const PLAYS: u32 = 5;
    /// It is the last lap and not the film: what stands in the shed itself.
    pub const SHED: u32 = 6;
    /// The board still hangs on its string.
    pub const HANGS: u32 = 7;
}

/// Where the shelf stands, which is what everybody points to.
pub const SHELF: Vec3 = Vec3::new(6.1, 1.2, 13.05);
/// The bracket on the nose of the car, and how the board hangs in it.
pub const NOSE: Vec3 = Vec3::new(3.2, 1.50, -6.80);
/// How high the car comes off the ground, in metres, and seconds that takes.
pub const LIFT: f32 = 1.10;
const RISES: f32 = 6.5;
/// Seconds after which its step begins to come down.
pub const STEPS: f32 = 9.4;
/// Seconds until one may get in.
const READY: f32 = STEPS + super::steps::DOWN;
/// Seconds the gate takes to fold.
const FOLDS: f32 = 2.2;
/// Seconds without any progress until the nearest guest points, and until the conductor shows
/// what to do.
const HELPS: f32 = 50.0;
const SHOWS: f32 = 120.0;
/// Seconds until something that was left where it is no use is back where it came from: in a year
/// that is not on show, and anywhere.
const FORGOTTEN: (f32, f32) = (7.0, 45.0);
/// Seconds until the things of the evening are laid out.
const OPENS: f32 = 0.1;
/// Seconds somebody has the wrong thing on, and thinks about it.
const TRIES: f32 = 3.2;

/// One of the three things that belong on a head.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Head {
    /// Nobody has it.
    #[default]
    Missing,
    /// `who` has tried it on for `t` seconds, and it is not theirs.
    Tried { who: usize, t: f32 },
    /// That one holds it out to whose it is, until somebody takes it.
    Offered { who: usize },
    /// It is where it belongs, for so many seconds.
    Worn(f32),
}

/// How far the late tram has got.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Call {
    /// Somebody is not complete yet, and the gate is shut.
    #[default]
    Waits,
    /// The gate has been opening for so long, and they get in.
    Boards(f32),
    /// The board hangs on the nose, everybody is in, and for so long the car has been rising.
    Rises(f32),
}

/// The three things and whose they are.
pub const HEADS: [(usize, usize); 3] = [(PHONES, LISTENER), (SHADES, LIFEGUARD), (CAP, CONDUCTOR)];

/// The guest whose hands cradle `index` is: everybody but the lifeguard, who sits too high.
pub const fn hands_of(index: usize) -> usize {
    if index < LIFEGUARD { index } else { index + 1 }
}

/// One evening in the depot.
#[derive(Clone, Copy, Debug)]
pub struct Night {
    pub heads: [Head; 3],
    pub call: Call,
    pub queue: Queue,
    /// Whether the board hangs on the nose.
    pub named: bool,
    pub ball: Ball,
    pub music: Music,
    pub booth: Booth,
    pub strip: Strip,
    /// Where each of the [`BALLS`] was a tick ago, and seconds until anybody bats one again.
    pub(super) balls_were: [Vec3; 2],
    pub(super) rest: f32,
    /// By [`NEW`] and the ball: seconds it has been of no use where it is.
    left: [f32; 7],
    /// Seconds since anything got any further, and since the start.
    idle: f32,
    pub time: f32,
    /// Where the board is on its string, until somebody takes it down.
    pub strung: Option<Vec3>,
}

impl Default for Night {
    fn default() -> Self {
        Self {
            heads: [Head::Missing; 3],
            call: Call::Waits,
            queue: Queue::default(),
            named: false,
            ball: Ball::default(),
            music: Music::default(),
            booth: Booth::default(),
            strip: Strip::default(),
            balls_were: [Vec3::ZERO; 2],
            rest: 0.0,
            left: [0.0; 7],
            idle: 0.0,
            time: 0.0,
            strung: None,
        }
    }
}

/// The depot, before the last lap and on it.
#[derive(Clone, Debug, Default)]
pub enum Late {
    /// Nothing of all this is there.
    #[default]
    Before,
    /// It is the last evening. Its things are laid out in `opens` seconds, if they are not yet: a wall
    /// does not come back where something lies, and the shelf has to be there first.
    Tonight {
        night: Box<Night>,
        year: Year,
        opens: Option<f32>,
    },
}

impl Late {
    /// The evening, and the year on show, if there is one.
    pub fn night(&self) -> Option<(&Night, Year)> {
        match self {
            Self::Before => None,
            Self::Tonight { night, year, .. } => Some((night, *year)),
        }
    }
}

impl Machine for Late {
    fn reset(&mut self) {
        *self = Self::Before;
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        // Whoever comes back to a room that was unloaded finds it as somebody new does.
        *self = Self::Before;
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let late = facts.chapter == Chapter::Late;
        if !late {
            if matches!(self, Self::Tonight { .. }) {
                for item in NEW {
                    acts.drives.push((item, Drive::Away));
                }
            }
            *self = Self::Before;
            acts.flags = 0;
            acts.way = None;
            acts.objective = None;
            acts.together = true;
            acts.absent_toys = u32::MAX;
            acts.early = 1 << HIGH_CHAIR;
            for wall in 0..LEAVES {
                acts.barrier(wall, true);
            }
            for wall in STAIRS..STAIRS + super::steps::TREADS as u32 + 2 {
                acts.barrier(wall, true);
            }
            for wall in OPEN_GROUND {
                acts.barrier(wall, true);
            }
            return;
        }
        if matches!(self, Self::Before) {
            *self = Self::Tonight {
                night: Box::default(),
                year: facts.year,
                opens: Some(OPENS),
            };
        }
        let Self::Tonight { night, year, opens } = self else {
            return;
        };
        // The room runs on while somebody is still on the way to it, but its walls wait for them.
        if let Some(left) = opens.as_mut().filter(|_| facts.feet.is_some()) {
            *left -= dt;
            if *left <= 0.0 {
                *opens = None;
                for item in NEW.into_iter().filter(|item| *item != STRIP) {
                    acts.drives.push((item, Drive::Home));
                }
            }
        }
        *year = facts.year;
        night.step(dt, facts, acts);
    }
}

/// The room's walls that come and go: the gate of the late tram, and what only stands there in
/// 1988: the high chair and the photo booth.
pub const GATE: u32 = 0;
pub const SUMMER_WALLS: [u32; 3] = [1, 2, 3];
/// The shelf, which is there in every year.
pub const SHELF_WALL: u32 = 4;
/// What stands there for the film.
pub const FILM_WALLS: [u32; 5] = [5, 6, 7, 8, 9];
/// The four leaves of the doors, which are folded away outside in 1988, and the roof of the car, which is
/// not where it was when it hangs in the air.
pub const LEAVES: u32 = 10;
pub const ROOF: u32 = 14;
/// The ground the rails came out of, and the step of the car with what it leads to.
pub const OPEN_GROUND: [u32; 2] = [15, 16];
pub const STAIRS: u32 = 17;

impl Night {
    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        self.time += dt;
        self.idle += dt;
        if summer {
            self.receive(dt, facts, acts);
            self.play(dt, facts, acts);
            self.manners(facts);
            let lift = self.lift();
            self.queue.step(dt, self.music.beat(), facts.feet, lift);
            self.advance(dt, facts, acts);
            self.wear(acts);
        }
        self.look_at_strip(dt, facts, acts);
        self.bring_back(dt, facts, acts);
        self.tell(facts, acts);
    }

    /// Which of the [`HEADS`] is missing first: the conductor's last of all.
    pub fn missing(&self) -> Option<usize> {
        (self.heads.iter()).position(|head| !matches!(head, Head::Worn(_)))
    }

    /// Whether the conductor has the cap on.
    fn capped(&self) -> bool {
        matches!(self.heads[2], Head::Worn(_))
    }

    /// How far off the ground the car is, in metres.
    pub fn lift(&self) -> f32 {
        match self.call {
            // It lets go of the rails late, and does not stop with a jolt.
            Call::Rises(t) => LIFT * ease((t - 1.4) / RISES),
            _ => 0.0,
        }
    }

    /// Seconds since the car let go of its rails.
    pub fn risen(&self) -> f32 {
        match self.call {
            Call::Rises(t) => t,
            _ => 0.0,
        }
    }

    /// How far the gate is folded, `0.0..=1.0`.
    pub fn gate(&self) -> f32 {
        match self.call {
            Call::Waits => 0.0,
            Call::Boards(t) => ease(t / FOLDS),
            Call::Rises(_) => 1.0,
        }
    }

    /// Whether one may get in.
    pub fn ready(&self) -> bool {
        matches!(self.call, Call::Rises(t) if t > READY)
    }

    /// Everybody is in, and it goes: for pictures of it.
    #[cfg(test)]
    pub fn go_now(&mut self) {
        self.heads = [Head::Worn(9.0); 3];
        self.queue.seat_all();
        self.named = true;
        self.call = Call::Rises(0.0);
    }

    /// Something got further.
    fn further(&mut self) {
        self.idle = 0.0;
    }

    /// Takes what is handed over, thrown up or hung on the nose.
    fn receive(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (cradle, held) in facts.cradled.iter().enumerate() {
            let Some(item) = *held else { continue };
            if cradle == BRACKET {
                if !self.named {
                    self.named = true;
                    self.further();
                    acts.cue("depot-hangs", NOSE, 0.8);
                }
                continue;
            }
            let who = hands_of(cradle);
            let Some(index) = HEADS.iter().position(|(thing, _)| *thing == item) else {
                continue;
            };
            self.heads[index] = if HEADS[index].1 == who {
                self.further();
                acts.cue("depot-takes", self.queue.all[who].head(), 0.8);
                Head::Worn(0.0)
            } else {
                Head::Tried { who, t: 0.0 }
            };
        }
        // As long as the car stands on its rails the board can be taken off again.
        if self.named && matches!(self.call, Call::Waits | Call::Boards(_)) {
            self.named = facts.cradled.get(BRACKET).copied().flatten().is_some();
        }
        // What flies past close enough to the high chair is caught.
        let seat = self.queue.all[LIFEGUARD].head();
        let flies = (facts.items.get(SHADES))
            .is_some_and(|state| state.lies() && state.pose.position.distance(seat) < 0.75);
        let here = (facts.tints.get(SHADES)).is_some_and(|tint| tint.year == Year::Then);
        let hit = facts.struck == Some(HIGH_CHAIR);
        if self.heads[1] == Head::Missing && here && (flies || (hit && near(facts, SHADES, seat))) {
            self.heads[1] = Head::Worn(0.0);
            self.further();
            acts.cue("depot-takes", seat, 0.8);
        }
        for (index, head) in self.heads.iter_mut().enumerate() {
            match head {
                Head::Missing => {}
                Head::Offered { who } => {
                    let palm = self.queue.all[*who].palm();
                    let there = (facts.items.get(HEADS[index].0)).is_some_and(|state| {
                        state.lies() && state.pose.position.distance(palm) < 0.6
                    });
                    if !there {
                        *head = Head::Missing;
                    }
                }
                Head::Worn(t) => *t += dt,
                Head::Tried { who, t } => {
                    *t += dt;
                    if *t >= TRIES {
                        // It hangs over the hand that holds it out, for whoever knows better.
                        let item = HEADS[index].0;
                        let palm = self.queue.all[*who].palm() + Vec3::Y * 0.10;
                        acts.drives
                            .push((item, Drive::To(Pose3::new(palm, Quat::IDENTITY))));
                        acts.fall(item, super::HANGS);
                        acts.drives.push((item, Drive::Free(Vec3::ZERO)));
                        *head = Head::Offered { who: *who };
                    }
                }
            }
        }
    }

    /// Opens the gate when nobody misses anything, and lets the car rise when all of it is done.
    fn advance(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        // A moment for the last of them to be seen with it on.
        let worn = |head: &Head| matches!(head, Head::Worn(t) if *t > 1.4);
        match &mut self.call {
            Call::Waits => {
                if self.heads.iter().all(worn) {
                    self.call = Call::Boards(0.0);
                    self.queue.board();
                    self.ball = Ball::default();
                    self.further();
                    acts.cue("depot-gate", Vec3::new(2.1, 1.3, DOOR_Z), 0.9);
                    acts.cue("depot-bell", NOSE, 0.7);
                }
            }
            Call::Boards(t) => {
                *t += dt;
                if *t > 1.5 {
                    self.queue.walk_to_the_nose();
                }
                if self.named && self.queue.aboard() {
                    self.call = Call::Rises(0.0);
                    self.further();
                    acts.cue("depot-lifts", NOSE, 0.8);
                }
            }
            Call::Rises(t) => {
                let was = *t;
                *t += dt;
                if was < 1.2 && *t >= 1.2 {
                    acts.cue("depot-rails", Vec3::new(-3.2, 0.4, -12.0), 0.8);
                }
                if was < READY && *t >= READY {
                    acts.cue("depot-bell", NOSE, 0.9);
                }
            }
        }
        if matches!(self.call, Call::Rises(_)) {
            // Now it stays where it is.
            let at = super::board::hung(self.lift());
            if facts.items.get(SKY).is_some_and(|state| !state.is_held()) {
                acts.drives.push((SKY, Drive::To(at)));
            }
        }
    }

    /// What belongs on a head stays over a collar.
    fn wear(&self, acts: &mut Acts) {
        for ((item, owner), head) in HEADS.into_iter().zip(self.heads) {
            let (who, t) = match head {
                Head::Missing | Head::Offered { .. } => continue,
                Head::Worn(t) => (owner, t),
                Head::Tried { who, t } => (who, t),
            };
            let guest = &self.queue.all[who];
            let turn = Quat::from_rotation_y(guest.facing() + PI * 2.0 * guest.toppled());
            let on = guest.head() + turn * super::lost::sits(item) * guest.manner.size();
            // It comes to rest there, and never quite does.
            let sinks = 0.10 * (1.0 - ease(t / 0.9));
            let bobs = 0.008 * (self.time * 1.7 + who as f32).sin();
            let mut pose = Pose3::new(on + Vec3::Y * (sinks + bobs), turn);
            if matches!(head, Head::Tried { .. }) && t > TRIES * 0.55 {
                let k = ease((t / TRIES - 0.55) / 0.3);
                pose.position = pose.position.lerp(guest.palm() + Vec3::Y * 0.10, k);
            }
            acts.drives.push((item, Drive::To(pose)));
        }
    }

    /// Whatever was thrown away or left in the wrong year comes back.
    fn bring_back(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (slot, item) in NEW.into_iter().chain([OLD_BALL]).enumerate() {
            let (Some(state), Some(tint)) = (facts.items.get(item), facts.tints.get(item)) else {
                continue;
            };
            let worn = HEADS.iter().zip(self.heads);
            let used = worn.into_iter().any(|((thing, _), head)| {
                *thing == item && matches!(head, Head::Worn(_) | Head::Tried { .. })
            });
            let hung = item == SKY && self.named;
            let home = super::home_year(item);
            // A picture may be kept wherever one likes: the booth takes more.
            let kept = item == STRIP;
            let ball = BALLS.contains(&item);
            if state.is_held() && !ball {
                // In a hand it has its weight again, for whoever throws it.
                acts.falls.push((item, None));
            }
            if state.is_held() || used || hung || kept || self.ball.flies() == Some(item) {
                self.left[slot] = 0.0;
                continue;
            }
            let astray = tint.year != home;
            let hidden = tint.year != facts.year;
            let from = facts.feet.unwrap_or(facts.eye);
            let far = state.pose.position.distance(from) > 4.0;
            let place = super::home(item).distance(state.pose.position) > 0.9;
            // What lies about in its own year is only of no use where nobody would find it.
            // A ball may lie anywhere but in one of the pits, where no arm is long enough.
            let sunk = ball && state.pose.position.y < -0.4;
            let lost = astray || sunk || (place && !ball && (far || state.pose.position.y > 2.6));
            self.left[slot] = if lost { self.left[slot] + dt } else { 0.0 };
            let most = if (hidden && astray) || sunk {
                FORGOTTEN.0
            } else {
                FORGOTTEN.1
            };
            if self.left[slot] > most && (hidden || far || sunk) {
                self.left[slot] = 0.0;
                acts.drives.push((item, Drive::Home));
            }
        }
    }

    /// What the rest of the game is told.
    fn tell(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        acts.together = false;
        acts.flag(flags::LATE, true);
        acts.flag(flags::SUMMER, summer);
        acts.flag(flags::TODAY, facts.year == Year::Today);
        acts.flag(flags::SET, facts.year == Year::Film);
        acts.flag(flags::RISEN, summer && matches!(self.call, Call::Rises(_)));
        acts.flag(flags::PLAYS, summer && self.music.plays());
        let open = summer && self.gate() > 0.9;
        acts.barrier(GATE, open);
        for wall in SUMMER_WALLS {
            acts.barrier(wall, !summer);
        }
        let film = facts.year == Year::Film;
        acts.barrier(SHELF_WALL, false);
        for wall in FILM_WALLS {
            acts.barrier(wall, !film);
        }
        acts.flag(flags::SHED, !film);
        for leaf in LEAVES..ROOF {
            acts.barrier(leaf, summer);
        }
        let risen = summer && matches!(self.call, Call::Rises(_));
        acts.barrier(ROOF, risen);
        for ground in OPEN_GROUND {
            acts.barrier(ground, !risen);
        }
        for tread in STAIRS..STAIRS + super::steps::TREADS as u32 + 2 {
            acts.barrier(tread, !(risen && self.ready()));
        }
        // It weighs nothing, and settles a little below where it was hung.
        let near = |at: &Vec3| {
            let off = *at - super::home(SKY);
            off.with_y(0.0).length() < 0.15 && off.y.abs() < 0.7
        };
        let board = facts.items.get(SKY).filter(|state| state.lies());
        self.strung = board.map(|state| state.pose.position).filter(near);
        acts.flag(flags::HANGS, film && self.strung.is_some());
        let waits = matches!(self.heads[1], Head::Missing);
        acts.early = u32::from(!summer || !waits) << HIGH_CHAIR;
        acts.absent_toys = if summer { 0 } else { u32::MAX };
        acts.way = Some(summer && self.ready());
        acts.shut = Some(match self.call {
            _ if !summer => "The late tram ran in August 1988",
            Call::Waits => "Somebody is not complete yet",
            Call::Boards(_) => "It does not know where to go",
            Call::Rises(_) => "It is leaving the ground",
        });
        acts.objective = Some(if self.ready() {
            "The late tram is ready. Get in."
        } else {
            "Catch the late tram."
        });
    }
}

/// Whether item `item` is somewhere about `at`.
fn near(facts: &Facts<'_>, item: usize, at: Vec3) -> bool {
    (facts.items.get(item))
        .is_some_and(|state| state.lies() && state.pose.position.distance(at) < 1.8)
}

pub(super) fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
