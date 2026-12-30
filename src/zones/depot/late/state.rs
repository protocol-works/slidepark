//! What happens in the depot on the last lap: three guests get back what belongs on a head, the
//! conductor lets everybody in, and a board from the film gives the tram somewhere to go.
//!
//! All of it is pure state that is stepped with the room. The things people hold, and those that
//! play with them, are in [`play`](super::play).

mod call;
mod heads;
pub mod leave;
mod manners;
mod remarks;
mod thrown;
mod words;

use relic::prelude::*;

use super::path::Tear;
use super::play::{Ball, Booth, Music, Strip};
use super::queue::{CAST, CONDUCTOR, FIRST, LIFEGUARD, LISTENER, Queue};
use crate::hud_state::Chapter;
use crate::interact::film::{Acts, Drive, Facts, Machine, Story, Year, go_on};
use crate::interact::spec::Pose3;

#[cfg(test)]
pub use call::on_track;
pub use remarks::called;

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

/// The cradles of the brackets, by [`ENDS`]. Those before them are the hands of the guests: see [`hands_of`].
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
pub const SHELF: Vec3 = Vec3::new(super::lost::TOP.x, 1.2, super::lost::TOP.z);
/// The bracket on the nose of the car that looks into the shed: over the headlamp, and clear of it.
pub const NOSE: Vec3 = Vec3::new(3.2, 1.545, -6.80);
/// That one, and the same on the end that looks out of the gate. The board may hang on either.
pub const ENDS: [Vec3; 2] = [NOSE, Vec3::new(NOSE.x, NOSE.y, 2.0 * super::super::TRAM_Z - NOSE.z)];
/// How high the car comes off the ground, in metres.
pub const LIFT: f32 = 1.10;
/// Seconds it holds on to the rails when it is to rise, and those the rise takes.
const HOLDS: f32 = 1.4;
const RISES: f32 = 6.5;
/// Seconds after which it may leave: not before the shed has become a tunnel, or they would miss it. And how long
/// before that the conductor gets in himself, if the player is in.
pub(super) const SEEN: f32 = super::apart::DONE;
const GETS_IN: f32 = 5.0;
/// Seconds the conductor waits at the most for somebody who is on the way to the door or stands on the step, and how
/// close they are then; and seconds after which he waves in whoever stands there.
const PATIENT: f32 = 8.0;
const WAVES: f32 = 5.0;
const COMES: f32 = 7.0;
/// Seconds from one time he waves to whoever is not in yet to the next: he points to the door in between.
const CALLS: f32 = 6.0;
/// Seconds after which what nobody holds in the shed begins to float.
const FLOATS: f32 = 3.0;
/// Seconds the conductor shows the player in before it goes.
const AFTER_YOU: f32 = 3.4;
/// Seconds after which its step begins to come down.
pub const STEPS: f32 = 9.4;
/// So many seconds before that the conductor goes to stand between its doors, if nobody is in yet.
const WALKS: f32 = 5.0;
/// Seconds until one may get in, if nobody stands under the step.
const READY: f32 = STEPS + super::steps::DOWN;
const _: () = assert!(SEEN > READY);
/// Seconds the gate takes to fold.
const FOLDS: f32 = 2.2;
/// Seconds without any progress until the nearest guest points, and until the conductor shows
/// what to do.
const HELPS: f32 = 35.0;
/// Seconds after which he points by turns to where the board of the film hangs.
const HINTS: f32 = 30.0;
const SHOWS: f32 = 90.0;
/// Seconds somebody has a lost thing in hand in 1988 until those next to them point at whose it is.
const POINTS: f32 = 12.0;
/// Seconds until something that was left where it is no use is back where it came from: in a year
/// that is not on show, and anywhere.
const FORGOTTEN: (f32, f32) = (20.0, 45.0);
/// How near to the queue something lies that somebody there keeps an eye on.
const TENDED: f32 = 2.5;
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
    /// It has been flying to `who`, who catches it, for `t` seconds.
    Flies { who: usize, from: Vec3, t: f32 },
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
    /// The board hangs on the nose, everybody is in, and for so long the conductor has been showing the
    /// player in.
    Invites(f32),
    /// For so long the car has been rising.
    Rises(f32),
    /// Its gate has shut behind the player and everybody else, and it goes: seconds since then, and since it began to
    /// rise. Nothing stops it any more.
    Goes { gone: f32, risen: f32 },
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
    /// Seconds each track has been tearing: it waits for whoever stands on it.
    pub tears: [f32; 2],
    /// Seconds the step has been coming down: it waits for whoever stands under it.
    pub steps: f32,
    /// Where the player's eye is.
    pub eye: Vec3,
    /// What became of what the player had in the hand.
    toss: thrown::Toss,
    /// Whether the board hangs on the car, on which of the [`ENDS`], and for how long it has.
    pub named: bool,
    pub end: usize,
    hung: f32,
    /// Seconds the lifeguard still has his arms up, who has batted something back.
    bats: f32,
    pub ball: Ball,
    pub music: Music,
    pub booth: Booth,
    pub strip: Strip,
    /// Where each of the [`BALLS`] was a tick ago, and seconds until anybody bats one again.
    pub(super) balls_were: [Vec3; 2],
    /// Whether the player had one of them in the hand.
    pub(super) had_ball: bool,
    pub(super) rest: f32,
    /// By [`NEW`] and the ball: seconds it has been of no use where it is.
    left: [f32; 7],
    /// Seconds since anything got any further, for whoever has seen the summer, and since the start.
    pub(super) idle: f32,
    seen: bool,
    /// Seconds a lost thing has been in the player's hand in 1988, and seconds the gate has been open without a board on
    /// the nose or in the hand.
    offers: f32,
    sought: f32,
    /// Seconds the conductor still shakes his hand at a good ticket: it is him that is not complete.
    pub(super) refuses: f32,
    /// Whether the board of the film is held where it is while the player's hands are full.
    kept: bool,
    /// Which of the two lamps wants to be looked at today.
    beckons: Option<usize>,
    /// How close to the door the player has come while they were shown in, and seconds since they last came closer.
    comes: (f32, f32),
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
            tears: [0.0; 2],
            steps: 0.0,
            eye: Vec3::ZERO,
            toss: thrown::Toss::Nothing,
            named: false,
            end: 0,
            hung: 0.0,
            bats: 0.0,
            ball: Ball::default(),
            music: Music::default(),
            booth: Booth::default(),
            strip: Strip::default(),
            balls_were: [Vec3::ZERO; 2],
            had_ball: false,
            rest: 0.0,
            left: [0.0; 7],
            idle: 0.0,
            seen: false,
            offers: 0.0,
            sought: 0.0,
            refuses: 0.0,
            kept: false,
            beckons: None,
            comes: (f32::MAX, 0.0),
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

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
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
            acts.decks = Default::default();
            acts.deck(SHUT_GATE as u32, true);
            acts.deck(STANDS as u32, true);
            acts.barrier(DOORWAY, false);
            for pit in PLANKS {
                acts.barrier(pit, true);
            }
            acts.departs = None;
            acts.refuses = None;
            for ball in BALLS {
                acts.falls.push((ball, None));
            }
            acts.told = None;
            acts.way = None;
            acts.objective = None;
            acts.hints = None;
            acts.together = true;
            acts.absent_toys = u32::MAX;
            acts.early = 1 << HIGH_CHAIR;
            for wall in 0..LEAVES {
                acts.barrier(wall, true);
            }
            for wall in STAIRS..STAIRS + super::steps::ALL as u32 {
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
/// The four leaves of the doors, which are folded away outside in 1988.
pub const LEAVES: u32 = 10;
/// The ground the rails came out of, and the step that comes down from the car.
pub const OPEN_GROUND: [u32; 3] = [14, 15, 16];
pub const STAIRS: u32 = 17;
/// What shuts the doorway of the late tram.
pub const DOORWAY: u32 = STAIRS + super::steps::ALL as u32;
/// The boards over the two pits: so many people about, and nobody is to fall in.
pub const PLANKS: [u32; 2] = [DOORWAY + 1, DOORWAY + 2];
/// The gate at the other end of the late tram.
pub const FAR_GATE: u32 = PLANKS[1] + 1;
const _: () = assert!(FAR_GATE < 32);
/// The floors that move: the car, the step one gets in by, and the gate that shuts behind everybody.
const CAR: [usize; 2] = [0, 1];
pub(super) const SHUT_GATE: usize = 4;
/// The stands of the driver at either end of the car, which nobody walks into: right behind them hangs the lit board.
pub(super) const STANDS: usize = 5;
/// And two that are taken away: the drums, and the benches and crates of 1988.
const AIR: [usize; 2] = [2, 3];

impl Night {
    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        self.eye = facts.eye;
        self.time += dt;
        // Nobody needs help with what they have not seen.
        self.seen |= summer;
        if self.seen {
            self.idle += dt;
        }
        let offers = summer && Self::in_hand(facts).is_some();
        self.offers = if offers { self.offers + dt } else { 0.0 };
        let sought = self.queue.called() && !self.named && !facts.holds(SKY);
        self.sought = if sought { self.sought + dt } else { 0.0 };
        self.refuses = (self.refuses - dt).max(0.0);
        self.toss(dt, facts, acts);
        self.throws_ball(facts, acts);
        if summer {
            self.receive(dt, facts, acts);
            self.play(dt, facts, acts);
            self.manners(facts);
            let lift = self.lift();
            // They see to where one stands in the car, however far that has gone.
            let feet = facts.feet.map(|feet| feet + Vec3::Z * self.gone());
            // The conductor stands before nobody, but whoever has his cap, or gets something back from him, finds him there.
            let held = Self::in_hand(facts);
            let his = held.is_some_and(|index| HEADS[index].1 == CONDUCTOR) || self.tries(CONDUCTOR);
            self.queue.looks = (feet.is_some() && !his).then_some((facts.eye, facts.look, held.is_some()));
            self.queue
                .step(dt, self.music.beat(), feet, lift, self.drives());
            self.advance(dt, facts, acts);
            self.wear(acts);
            self.heard(dt, facts, acts);
        } else {
            self.board_on(dt);
        }
        self.look_at_strip(dt, facts, acts);
        self.bring_back(dt, facts, acts);
        self.keep_board(facts, acts);
        self.beckon(dt, facts, acts);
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
            Call::Rises(t) => LIFT * ease((t - HOLDS) / RISES),
            Call::Goes { .. } => LIFT,
            _ => 0.0,
        }
    }

    /// Seconds since the car set out.
    pub fn drives(&self) -> f32 {
        match self.call {
            Call::Goes { gone, .. } => (gone - leave::STARTS).max(0.0),
            _ => 0.0,
        }
    }

    /// How far it has gone, in metres.
    pub fn gone(&self) -> f32 {
        leave::far(self.drives())
    }

    /// How far the car is from where it stood.
    pub fn moved(&self) -> Vec3 {
        Vec3::new(0.0, self.lift(), -self.gone())
    }

    /// Whether it has left the ground, or is about to.
    fn up(&self) -> bool {
        matches!(self.call, Call::Rises(_) | Call::Goes { .. })
    }

    /// Seconds since the car let go of its rails.
    pub fn risen(&self) -> f32 {
        match self.call {
            Call::Rises(t) | Call::Goes { risen: t, .. } => t,
            _ => 0.0,
        }
    }

    /// How far the gates are folded, `0.0..=1.0`.
    pub fn gate(&self) -> f32 {
        match self.call {
            Call::Waits => 0.0,
            Call::Boards(t) => ease(t / FOLDS),
            Call::Invites(_) | Call::Rises(_) => 1.0,
            Call::Goes { gone, .. } => 1.0 - ease(gone / leave::SHUTS),
        }
    }

    /// How long the step has been on its way down, for whoever draws it: it is drawn up again as the car leaves.
    pub fn steps(&self) -> f32 {
        match self.call {
            Call::Goes { gone, .. } => {
                self.steps.min(super::steps::DOWN) * (1.0 - ease((gone - 0.4) / 2.4))
            }
            _ => self.steps,
        }
    }

    /// Whether the step is down.
    pub fn ready(&self) -> bool {
        self.up() && self.steps > super::steps::DOWN
    }

    /// How far the tear has run along the tracks.
    pub fn tear(&self) -> Tear {
        Tear::after(self.tears, self.risen())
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
    pub(super) fn further(&mut self) {
        self.idle = 0.0;
    }
}

pub(super) fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
