//! How a turn ends and the next one begins: which attempt stays, who comes next, where they open their eyes, and what
//! the clock knows of the time that is to come.

use relic::prelude::*;

use super::{BACK, LASTS, LOOKS, MOST, Time, Yous};
use crate::echo::{Moment, RATE};
use crate::interact::film::Acts;
use crate::zones::yous::bath::Bath;
use crate::zones::yous::plan::{self, PLATES, SILL, Side};
use crate::zones::yous::ride::Lift;

/// How far to the right of the middle of their cabin whoever opens their eyes stands, by its sill, and how high their eyes
/// are.
const EYES: (f32, f32, f32) = (0.7, SILL + 0.08, 1.62);
/// Where whoever they were stands on the wall to the right of that, by the floor of them both: so high up that their
/// collar is before the eyes of the other, and so far before the sill that all of them is to be seen, down to the
/// slippers.
const BEFORE: (f32, f32) = (-6.88, SILL - 1.95);
/// How far to the right whoever opens their eyes looks, in radians: at the belt of the other.
pub(super) const TOWARDS: f32 = 0.52;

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

impl Worth {
    /// Whether they ended on their plate.
    pub fn lit(self) -> bool {
        matches!(self, Self::Lit | Self::All)
    }
}

/// Why an attempt was dropped for the one before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kept {
    /// That one got more done.
    #[default]
    More,
    /// That one ended on the plate, and this one did not.
    Plate,
}

/// What there is to say for the attempt that is under way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Score {
    pub walked: bool,
    pub did: bool,
    pub wound: bool,
    /// Whether somebody else lets the bridge down in any case.
    pub known: bool,
    /// Whether it has moved something that helps another.
    pub worked: bool,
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
        self.ticked = 0;
        self.live.begin(Quat::IDENTITY);
        self.score = Score {
            known: self.arcs[1].contains(&true),
            ..Score::default()
        };
        self.clapped = None;
        (self.deed, self.wound) = (None, 0.0);
        self.time = Time::Waits;
    }

    /// Hangs up what the player has done, if it is worth no less than what there is. Returns why it was
    /// dropped, if there was an earlier one that was better.
    pub(super) fn hang(&mut self) -> Option<Kept> {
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
        if let Some(had) = self.worths[own].filter(|had| *had > worth) {
            let kept = if had.lit() && !worth.lit() {
                Kept::Plate
            } else {
                Kept::More
            };
            return (worth > Worth::Nothing).then_some(kept);
        }
        if worth == Worth::Nothing {
            // Hardly anybody has stepped out. They stand by their plate and look about.
            self.live.begin(Quat::IDENTITY);
            self.live.write(0, idles(self.side));
        }
        std::mem::swap(&mut self.live, &mut self.robes[own]);
        self.worths[own] = Some(worth);
        None
    }

    /// The player is back in their cabin: the attempt is over, and there is another. The lids shut over it, and they
    /// stand where they stand.
    pub(super) fn home(&mut self, acts: &mut Acts) {
        self.begins(self.side, acts);
        self.time = Time::Waits;
        acts.blinks = true;
    }

    /// It is the turn of `side`, whatever has been done in this one: the next one's, or the player's own once more.
    pub(super) fn turn(&mut self, side: Side, acts: &mut Acts) {
        self.begins(side, acts);
        self.lift = Lift::default();
        let (x, z, _) = EYES;
        // Always out of the cabin and level, wherever they looked last, and at who they were if they are there.
        let yaw = match self.time {
            Time::Back { .. } => -TOWARDS,
            _ => 0.0,
        };
        self.feet = side.lies(plan::inside(side) + x, 0.0, z);
        acts.put = Some((side.own(self.feet), yaw, 0.0));
    }

    /// Ends the turn that is under way and sets everything back for one of `side`.
    fn begins(&mut self, side: Side, acts: &mut Acts) {
        let last = self.side;
        // Whoever begins again without having done anything leaves nothing behind.
        let nothing = side == last && self.score.worth() == Worth::Nothing;
        let kept = if nothing { None } else { self.hang() };
        self.dropped = kept.map(|_| last);
        self.kept = kept.unwrap_or_default();
        // How to begin again is told once, to whoever has just lost a turn.
        self.hint = self.dropped.is_some() && !self.told;
        self.told |= self.hint;
        self.since = 0.0;
        self.side = side;
        self.again = self.hangs(side);
        // What is held stays with whoever held it.
        acts.empties = true;
        self.hand = None;
        self.foresee();
        self.rewind();
        if meets_at(side, last).is_some() {
            self.time = Time::Back { last, t: 0.0 };
        }
        acts.cue("yous-begins", side.own(plan::LAMPS[1]), 0.8);
    }

    /// Runs through the time that is to come as it will be if the player does nothing, for the clock.
    fn foresee(&mut self) {
        self.arcs = [[false; LASTS as usize]; 3];
        let mut bath = Bath::default();
        for beat in 0..(LASTS * RATE) as u32 {
            let all = Side::ALL.map(|side| {
                let there = side != self.side && self.hangs(side);
                self.robes[side as usize].stays(beat).filter(|_| there)
            });
            bath.beat(beat, &all, &self.solids);
            let second = (beat / RATE as u32) as usize;
            for (arc, on) in self.arcs.iter_mut().zip(bath.serves()) {
                arc[second] |= on;
            }
        }
    }

    /// Marks on the clock what is so in this beat, and what has just been begun.
    pub(super) fn mark(&mut self, beat: u32) {
        let second = (beat / RATE as u32) as usize;
        let ahead = |seconds: f32| (second + seconds as usize + 1).min(LASTS as usize);
        let [opens, downs, stands] = &mut self.arcs;
        if let Some(open) = self.bath.stays_up()
            && let Some(marks) = opens.get_mut(second..ahead(open))
        {
            marks.fill(true);
        }
        if let Some(wait) = self.bath.comes_down()
            && let Some(marks) = downs.get_mut(ahead(wait) - 1..)
        {
            marks.fill(true);
        }
        if let (true, Some(mark)) = (self.bath.lamps[2], stands.get_mut(second)) {
            *mark = true;
        }
    }
}

/// Where whoever the player was is met by who they are now, if the floor of the one is the wall to the right of the
/// other: in the frame of `last`.
fn meets_at(side: Side, last: Side) -> Option<Vec3> {
    (side != last && side == last.next() && side != Side::Pink)
        .then(|| last.lies(BEFORE.0, 0.0, BEFORE.1))
}

/// Whether whoever is at `z` along the room has gone by the one they were.
pub(super) fn past(z: f32) -> bool {
    z < BEFORE.1
}

/// What `last` does `t` seconds after the player has become `side`: they stand before them with a hand held out, and
/// then they are off to where they begin, which is `start`.
pub(super) fn meets(side: Side, last: Side, t: f32, start: Moment) -> Moment {
    let Some(feet) = meets_at(side, last) else {
        return start;
    };
    let (x, z, high) = EYES;
    let eye = side.lies(plan::inside(side) + x, high, z);
    let faces = |way: Vec3| {
        let own = last.way(way);
        (-own.x).atan2(-own.z)
    };
    if t < LOOKS {
        return Moment {
            feet,
            yaw: faces(eye - feet),
            hand: feet - last.down(),
            ..start
        };
    }
    let k = ((t - LOOKS) / BACK).clamp(0.0, 1.0);
    let k = k * k * (3.0 - 2.0 * k);
    let at = feet.lerp(start.feet, k);
    Moment {
        feet: at,
        yaw: if k < 0.9 {
            faces(start.feet - feet)
        } else {
            start.yaw
        },
        hand: at + (start.hand - start.feet),
        ..start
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
