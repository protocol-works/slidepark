//! The narrator: an inner voice that says little and knows less than it lets on.
//!
//! What it can say is a table, one file per lap in `narrator/`. A [`Line`] has a place, something
//! that has to have happened there, and is said once in a game at most. [`Narrator::step`] is told
//! a [`Moment`] every tick and moves one [`State`] on: it is silent, or it is saying a line. It
//! reads no clock and nothing random, so the same run says the same lines, and it says them whether
//! or not anybody has switched them off: that is up to whoever shows and plays them.
//!
//! The game hands the line out as [`crate::hud_state::HudState::subtitle`]. The HUD writes it, and
//! the sound plays the recording of that name if there is one ([`crate::audio`]).

mod lap_four;
mod lap_one;
mod lap_three;
mod lap_two;
#[cfg(test)]
mod tests;

use crate::goggles::Viewer;
use crate::hud_state::Chapter;
use crate::zones::ZONES;

/// The least seconds between the end of a line and the start of the next.
pub const GAP: f32 = 20.0;
/// Seconds after something has happened before anything is said about it: its own sound comes first.
const AFTER: f32 = 2.5;
/// And for how many seconds after that there is still a point in it.
const FRESH: f32 = 14.0;
/// For how many seconds a line about coming in may still be said.
const ARRIVING: f32 = 22.0;
/// For how many seconds nothing is said once a new chapter has begun where the player is: that is when
/// its card is up, and the last card of the second lap.
const CARD: f32 = 7.5;
/// How much of a ride a line about it may be late by.
const PASSING: f32 = 0.2;
/// Most steps of one puzzle.
const STEPS: usize = crate::puzzle::MAX_STEPS;

/// Where a line belongs. Places go by the names of the zone registry, so a line for a place that
/// is not built yet is only waiting for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// A room, whenever the player is there on this lap.
    Room(&'static str),
    /// A room on one visit only, counted from `1`: by [`Moment::depth`], the right mouths of the
    /// hall, the reels brought back or the constellations lit.
    Visit(&'static str, u8),
    /// The ride from one place to another.
    Ride(&'static str, &'static str),
}

/// What has to have happened there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    /// The player has been here for so many seconds, and has got nothing done yet.
    Arrived(f32),
    /// This step of the puzzle (from `0`) is the next, and has been for so many seconds.
    Stuck(u8, f32),
    /// The same, while the goggles show this: it is about something that is only to be seen there.
    StuckAt(u8, f32, Viewer),
    /// This step of the puzzle (from `0`) is still to be done though others are, in whatever order, and
    /// nothing has got done for so many seconds.
    Missing(u8, f32),
    /// Nothing has got done here for so many seconds, whatever it is that has to be.
    Idle(f32),
    /// This step of the puzzle has just been done.
    Did(u8),
    /// The way out has just opened.
    Opened,
    /// The way out has been open for so many seconds.
    Lingers(f32),
    /// The goggles have just begun to show this.
    Shows(Viewer),
    /// The player has just picked up the thing the HUD calls this.
    Holds(&'static str),
    /// The story has come to this chapter here, so many seconds ago.
    Since(Chapter, f32),
    /// This much of the ride is behind the player.
    Rode(f32),
}

/// Something the narrator can say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    /// Its name, and that of its recording: `assets/voice/<id>.ogg`.
    pub id: &'static str,
    /// Where it belongs.
    pub at: At,
    /// And what has to have happened.
    pub when: When,
    /// What is said.
    pub text: &'static str,
}

impl Line {
    /// How long it stays up, in seconds: long enough to be read without hurry.
    pub fn seconds(&self) -> f32 {
        (1.8 + 0.07 * self.text.len() as f32).max(3.2)
    }
}

/// Shorthand for the tables.
const fn line(id: &'static str, at: At, when: When, text: &'static str) -> Line {
    Line { id, at, when, text }
}

/// Everything there is to say, by lap. Of several lines that fit, the first in the table is said.
pub const LAPS: [&[Line]; 4] = [
    lap_one::LINES,
    lap_two::LINES,
    lap_three::LINES,
    lap_four::LINES,
];

/// How many lines there are.
pub const COUNT: usize = LAPS[0].len() + LAPS[1].len() + LAPS[2].len() + LAPS[3].len();

/// All lines in the order of [`LAPS`].
pub fn lines() -> impl Iterator<Item = &'static Line> {
    LAPS.iter().flat_map(|lap| lap.iter())
}

/// Where the player is, by name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// On foot in a room.
    Room(&'static str),
    /// Under way.
    Ride {
        /// The room behind.
        from: &'static str,
        /// The room ahead.
        to: &'static str,
        /// How much of it is done, `0.0..=1.0`.
        along: f32,
    },
}

impl Place {
    /// A zone of the registry.
    pub fn room(zone: usize) -> Self {
        Self::Room(ZONES.get(zone).map_or("", |zone| zone.name))
    }

    /// Whether this is the same room or ride, however far along.
    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Room(a), Self::Room(b)) => a == b,
            (
                Self::Ride { from, to, .. },
                Self::Ride {
                    from: from_too,
                    to: to_too,
                    ..
                },
            ) => from == from_too && to == to_too,
            _ => false,
        }
    }
}

/// Whether now is a time to talk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hush {
    /// It is.
    #[default]
    Free,
    /// There is something else to read or to look at just now: nothing new is said.
    Wait,
    /// The picture is not to be talked over. What is being said breaks off.
    Silent,
}

/// What the narrator is told every tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Where the player is, or `None` on the way in or out of a slide.
    pub place: Option<Place>,
    /// How far the story has come.
    pub chapter: Chapter,
    /// Right mouths, reels or constellations found: [`crate::hud_state::HudState::depth`].
    pub depth: u8,
    /// Bit mask of the steps done of the puzzle here.
    pub steps: u8,
    /// Whether the way out is open.
    pub open: bool,
    /// The goggles.
    pub viewer: Viewer,
    /// What the player is carrying, as the HUD calls it.
    pub carrying: Option<&'static str>,
    /// Whether they have tried the same thing in vain a few times.
    pub puzzled: bool,
    /// Whether now is a time to talk.
    pub hush: Hush,
}

/// The rooms that the third lap does not lead to: whoever is in one of them after it, or on the way
/// there, is on the fourth, whatever the story calls its chapter.
const LATE: [&str; 6] = [
    "depot",
    lap_four::TERMINUS,
    lap_four::DEEP_SKY,
    lap_four::CUTTING,
    lap_four::YOUS,
    lap_four::LAST_DOOR,
];

impl Moment {
    /// Which lap this is, an index into [`LAPS`].
    fn lap(&self, place: Place) -> usize {
        let late = match place {
            Place::Room(name) => LATE.contains(&name),
            Place::Ride { from, to, .. } => LATE.contains(&from) || LATE.contains(&to),
        };
        match self.chapter {
            Chapter::Park => 0,
            Chapter::Astray | Chapter::Home | Chapter::Farewell => 1,
            Chapter::Summer if !late => 2,
            _ => 3,
        }
    }
}

/// What the narrator is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Nothing, and for so many seconds yet it will not.
    Silent { left: f32 },
    /// Saying a line, for `t` seconds.
    Speaking { line: &'static Line, t: f32 },
}

/// How long ago what happened: seconds, or infinity for what has not.
#[derive(Clone, Copy, Debug)]
struct Watch {
    place: Option<Place>,
    depth: u8,
    /// In this place.
    here: f32,
    /// Without getting anything done.
    idle: f32,
    /// The steps done, and since when.
    steps: u8,
    did: [f32; STEPS],
    /// The way out, and since when it is open. It is no news in a room that never shut it.
    open: bool,
    opened: f32,
    /// What the goggles show, and since when.
    viewer: Viewer,
    shows: f32,
    /// How far the story has come, and for how long it has been there, if it got there here.
    chapter: Chapter,
    told: f32,
    /// What is carried, and since when.
    carrying: Option<&'static str>,
    holds: f32,
    puzzled: bool,
}

/// As good as so many seconds without getting anything done: having tried the same thing in vain.
const PUZZLED: f32 = 110.0;

/// Something that has not happened.
const NEVER: f32 = f32::INFINITY;

impl Watch {
    /// Somebody has just come in. What is so already is no news.
    fn new(now: &Moment) -> Self {
        Self {
            place: now.place,
            depth: now.depth,
            here: 0.0,
            idle: 0.0,
            steps: now.steps,
            did: [NEVER; STEPS],
            open: now.open,
            opened: NEVER,
            viewer: now.viewer,
            shows: NEVER,
            chapter: now.chapter,
            told: NEVER,
            carrying: now.carrying,
            holds: NEVER,
            puzzled: now.puzzled,
        }
    }

    /// `dt` seconds later.
    fn step(&mut self, dt: f32, now: &Moment) {
        let Some(place) = now.place else {
            return;
        };
        let same = self.place.is_some_and(|was| was.same(place));
        if !same || (now.depth != self.depth && matches!(place, Place::Room(_))) {
            *self = Self::new(now);
            return;
        }
        self.place = Some(place);
        for age in [
            &mut self.here,
            &mut self.idle,
            &mut self.opened,
            &mut self.shows,
            &mut self.told,
            &mut self.holds,
        ] {
            *age += dt;
        }
        for (step, age) in self.did.iter_mut().enumerate() {
            *age += dt;
            if (now.steps & !self.steps) >> step & 1 != 0 {
                *age = 0.0;
                self.idle = 0.0;
            }
        }
        self.steps = now.steps;
        if now.open != self.open {
            self.open = now.open;
            self.opened = if now.open { 0.0 } else { NEVER };
        }
        if now.viewer != self.viewer {
            (self.viewer, self.shows) = (now.viewer, 0.0);
        }
        if now.chapter != self.chapter {
            (self.chapter, self.told) = (now.chapter, 0.0);
        }
        if now.carrying != self.carrying {
            (self.carrying, self.holds) = (now.carrying, 0.0);
        }
        if now.puzzled && !self.puzzled {
            self.idle = self.idle.max(PUZZLED);
        }
        self.puzzled = now.puzzled;
    }

    /// Whether `line` can be said now.
    fn fits(&self, line: &Line) -> bool {
        let here = match (line.at, self.place) {
            (At::Room(name), Some(Place::Room(room))) => name == room,
            (At::Visit(name, visit), Some(Place::Room(room))) => {
                name == room && visit == self.depth.saturating_add(1)
            }
            (At::Ride(from, to), Some(Place::Ride { from: f, to: t, .. })) => (from, to) == (f, t),
            _ => false,
        };
        let fresh = |age: f32| (AFTER..AFTER + FRESH).contains(&age);
        here && match line.when {
            When::Arrived(after) => {
                (after..after + ARRIVING).contains(&self.here) && self.idle == self.here
            }
            When::Stuck(step, after) => {
                self.steps.trailing_ones() == u32::from(step) && self.idle >= after
            }
            When::StuckAt(step, after, viewer) => {
                self.viewer == viewer && self.steps.trailing_ones() == u32::from(step) && self.idle >= after
            }
            When::Missing(step, after) => {
                self.steps != 0 && self.steps & (1 << step) == 0 && self.idle >= after
            }
            When::Idle(after) => self.idle >= after,
            When::Did(step) => self.did.get(usize::from(step)).is_some_and(|t| fresh(*t)),
            When::Opened => fresh(self.opened),
            When::Lingers(after) => self.opened.is_finite() && self.opened >= after,
            When::Shows(viewer) => self.viewer == viewer && fresh(self.shows),
            When::Holds(thing) => self.carrying == Some(thing) && fresh(self.holds),
            When::Since(chapter, after) => {
                self.chapter == chapter && (after..after + ARRIVING).contains(&self.told)
            }
            When::Rode(far) => match self.place {
                Some(Place::Ride { along, .. }) => (far..far + PASSING).contains(&along),
                _ => false,
            },
        }
    }
}

/// The narrator of one game.
#[derive(Clone, Debug)]
pub struct Narrator {
    state: State,
    watch: Option<Watch>,
    said: [bool; COUNT],
}

impl Default for Narrator {
    /// One that has said nothing yet.
    fn default() -> Self {
        Self {
            state: State::Silent { left: 0.0 },
            watch: None,
            said: [false; COUNT],
        }
    }
}

impl Narrator {
    /// The same one when the game begins again: everything is news to it, but it finishes its sentence, and says nothing
    /// for a while.
    pub fn anew(&self) -> Self {
        Self {
            state: match self.state {
                State::Silent { .. } => State::Silent { left: GAP },
                speaking => speaking,
            },
            ..Self::default()
        }
    }

    /// The line that is being said.
    pub fn saying(&self) -> Option<&'static Line> {
        match self.state {
            State::Silent { .. } => None,
            State::Speaking { line, .. } => Some(line),
        }
    }

    /// `dt` seconds later, with things as they are `now`.
    pub fn step(&mut self, dt: f32, now: &Moment) {
        match &mut self.watch {
            Some(watch) => watch.step(dt, now),
            None => self.watch = now.place.map(|_| Watch::new(now)),
        }
        self.state = match self.state {
            State::Speaking { line, t } => {
                let t = t + dt;
                if now.hush == Hush::Silent || t >= line.seconds() {
                    State::Silent { left: GAP }
                } else {
                    State::Speaking { line, t }
                }
            }
            State::Silent { left } if left > dt => State::Silent { left: left - dt },
            State::Silent { .. } => match self.next(now) {
                Some((index, line)) => {
                    self.said[index] = true;
                    State::Speaking { line, t: 0.0 }
                }
                None => State::Silent { left: 0.0 },
            },
        };
    }

    /// What there is to say now, if anything.
    fn next(&self, now: &Moment) -> Option<(usize, &'static Line)> {
        let (watch, place) = (self.watch.as_ref()?, now.place?);
        if now.hush != Hush::Free || watch.told < CARD {
            return None;
        }
        let lap = now.lap(place);
        let first: usize = LAPS[..lap].iter().map(|lines| lines.len()).sum();
        (first..)
            .zip(LAPS[lap])
            .find(|(index, line)| !self.said[*index] && watch.fits(line))
    }
}
