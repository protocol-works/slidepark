//! How a turn ends and the next one begins: which attempt stays, who comes next, where they open their eyes, and what
//! the clock knows of the time that is to come.

use relic::prelude::*;

use super::{LASTS, LOOKS, MOST, Time, Yous};
use crate::echo::{Moment, RATE};
use crate::interact::film::Acts;
use crate::zones::yous::bath::Bath;
use crate::zones::yous::plan::{self, PLATES, SILL, Side};
use crate::zones::yous::ride::Lift;

/// How high whoever opens their eyes looks, in radians, and how low: level, along their new floor. Only if whoever they
/// were stands higher than that do they look up a little further, and see them at the upper edge.
const LEVEL: (f32, f32) = (-0.10, 0.20);
const EDGE: f32 = 0.44;
const MOST_UP: f32 = 0.38;
/// From here up whoever one was is too high to be seen by somebody who looks level.
const HIGH: f32 = 0.86;

/// How much an attempt is worth: one that did less never takes the place of one that did more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Worth {
    /// Nobody stepped out, or not for long.
    #[default]
    Nothing,
    /// Somebody walked about.
    Walked,
    /// Somebody had something in their hands.
    Did,
    /// They ended on their plate.
    Lit,
    /// They have moved something that helps another: the shutter, or the bridge.
    Worked,
    /// Both of it.
    All,
}

/// What there is to say for the attempt that is under way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Score {
    pub walked: bool,
    pub did: bool,
    pub wound: bool,
    /// Whether somebody else lets the bridge down in any case.
    pub known: bool,
    worked: bool,
    pub lit: bool,
}

impl Score {
    /// What has come of it in the bath by now.
    pub fn sees(&mut self, bath: &Bath) {
        self.worked |= (self.wound && bath.up >= 0.8) || (!self.known && bath.sunk > 0.0);
    }

    pub fn worth(self) -> Worth {
        match self {
            Self {
                worked: true,
                lit: true,
                ..
            } => Worth::All,
            Self { worked: true, .. } => Worth::Worked,
            Self { lit: true, .. } => Worth::Lit,
            Self { did: true, .. } => Worth::Did,
            Self { walked: true, .. } => Worth::Walked,
            _ => Worth::Nothing,
        }
    }
}

impl Yous {
    /// Back to the first beat, with the player's attempt empty.
    pub(super) fn rewind(&mut self) {
        self.beats.rewind();
        self.bath = Bath::default();
        self.past.clear();
        self.past.push(self.bath);
        self.live.begin(Quat::IDENTITY);
        self.score = Score {
            known: self.downs.contains(&true),
            ..Score::default()
        };
        self.clapped = None;
        (self.deed, self.wound) = (None, 0.0);
        self.time = Time::Waits;
    }

    /// Hangs up what the player has done, if it is worth no less than what there is. Returns whether an attempt was
    /// dropped for an earlier one that was better.
    pub(super) fn hang(&mut self) -> bool {
        let own = self.side as usize;
        let worth = self.score.worth();
        if worth > Worth::Nothing {
            let slot = self.attempts.min(MOST - 1);
            if self.attempts >= MOST {
                // The oldest is forgotten.
                self.faint.rotate_left(1);
            }
            self.faint[slot].recall(own as u8, &self.live);
            self.attempts += 1;
        }
        if self.worths[own].is_some_and(|had| had > worth) {
            return worth > Worth::Nothing;
        }
        if worth == Worth::Nothing {
            // Hardly anybody has stepped out. They stand by their plate and look about.
            self.live.begin(Quat::IDENTITY);
            self.live.write(0, idles(self.side));
        }
        std::mem::swap(&mut self.live, &mut self.robes[own]);
        self.worths[own] = Some(worth);
        false
    }

    /// The player is back in their cabin: the attempt is over, and there may be another.
    pub(super) fn home(&mut self, acts: &mut Acts) {
        let from = self.beats.now().0;
        let quick = self.score.worth() == Worth::Nothing;
        if !quick {
            self.hang();
        }
        acts.empties = true;
        self.hand = None;
        self.live.begin(Quat::IDENTITY);
        self.score = Score::default();
        self.time = Time::Back {
            from,
            t: LOOKS,
            quick,
        };
        self.foresee();
    }

    /// The next one's turn, whatever has been done in this one.
    pub(super) fn turn(&mut self, acts: &mut Acts) {
        let from = self.beats.now().0;
        let last = self.side;
        self.dropped = self.hang().then_some(last);
        self.since = 0.0;
        self.side = last.next();
        // What is held stays with whoever held it.
        acts.empties = true;
        self.hand = None;
        self.live.begin(Quat::IDENTITY);
        self.score = Score::default();
        self.time = Time::Back {
            from,
            t: 0.0,
            quick: false,
        };
        self.lift = Lift::default();
        let (feet, yaw, pitch) = self.opens_eyes(last, from);
        acts.put = Some((self.side.own(feet), yaw, pitch));
        self.feet = feet;
        self.foresee();
    }

    /// Where whoever is next opens their eyes, and which way: along their own floor, at who they were a moment ago.
    fn opens_eyes(&self, last: Side, from: u32) -> (Vec3, f32, f32) {
        let feet = self.side.lies(plan::inside(self.side), 0.0, SILL + 0.08);
        let eye = feet - self.side.down() * 1.62;
        // They do the last of it once more before everything runs back.
        let from = from.saturating_sub((LOOKS * RATE * 0.5) as u32);
        let then = (self.robes[last as usize].between(from, 0.0)).unwrap_or_else(|| idles(last));
        let way = self.side.way(then.feet - last.down() * 1.1 - eye);
        let pitch = way.y.atan2(way.x.hypot(way.z));
        // Somebody on the ceiling, or high up on a wall, is nobody to look at: then it is the room.
        let yaw = if pitch < HIGH {
            (-way.x).atan2(-way.z)
        } else {
            0.0
        };
        let level = pitch.clamp(LEVEL.0, LEVEL.1);
        let level = if pitch < HIGH {
            level.max((pitch - EDGE).min(MOST_UP))
        } else {
            0.0
        };
        (feet, yaw, level)
    }

    /// Runs through the time that is to come as it will be if the player does nothing, for the clock.
    fn foresee(&mut self) {
        (self.opens, self.downs) = ([false; LASTS as usize], [false; LASTS as usize]);
        let mut bath = Bath::default();
        for beat in 0..(LASTS * RATE) as u32 {
            let all = Side::ALL.map(|side| {
                let there = side != self.side && self.hangs(side);
                self.robes[side as usize].stays(beat).filter(|_| there)
            });
            bath.beat(beat, &all, &self.solids);
            let second = (beat / RATE as u32) as usize;
            self.opens[second] |= bath.up >= 0.8;
            self.downs[second] |= bath.down >= 1.0;
        }
    }

    /// Marks on the clock what is so in this beat, and what has just been begun.
    pub(super) fn mark(&mut self, beat: u32) {
        let second = (beat / RATE as u32) as usize;
        let ahead = |seconds: f32| (second + seconds as usize + 1).min(LASTS as usize);
        if let Some(open) = self.bath.stays_up()
            && let Some(marks) = self.opens.get_mut(second..ahead(open))
        {
            marks.fill(true);
        }
        if let Some(wait) = self.bath.comes_down()
            && let Some(marks) = self.downs.get_mut(ahead(wait) - 1..)
        {
            marks.fill(true);
        }
    }
}

/// Somebody of `side` who has done nothing at all: they stand by their plate, near where the next one comes from.
fn idles(side: Side) -> Moment {
    let feet = match side {
        Side::Blue => side.lies(2.0, 0.0, 8.4),
        _ => {
            let [x, y, z] = PLATES[side as usize];
            side.lies(x, y, z - 1.7)
        }
    };
    Moment {
        feet,
        yaw: std::f32::consts::FRAC_PI_2,
        hand: feet - side.down() * 0.8,
        ..Moment::default()
    }
}
