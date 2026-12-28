//! The summer of 1936: a second year in the same room, which is a grey film set.
//!
//! A room of the third lap describes what is special about it as data ([`FilmSet`]) and brings a
//! [`Machine`], a small state machine of its own for what no other room has: a tide that follows
//! the moon, a piano that falls from room to room. The shared rules live in [`state`]:
//!
//! - Every thing is in one year ([`Year`]), of which most rooms have two. What is held while the goggles are switched
//!   comes along; what is not stays where it is, in its own year.
//! - Today's things are in colour, and their colour leaks: whatever is near it is real for as long
//!   as it stays. Grey things weigh nothing.
//! - Colour can be passed on, to another thing or to a [`Spot`] of the set, and the giver turns
//!   grey. Today gives everything its colour back.
//! - A grey thing changes places with what looks like it from here ([`Swap`]).
//!
//! The mouse and the hands in VR do the same things through the same functions.

use std::any::Any;
use std::fmt;
use std::sync::{Arc, RwLock};

use relic::prelude::*;

use super::fall::Fall;
use super::float::MOST_WATERS;
use super::runtime::{ItemState, ToyState};
use super::spec::Pose3;
use crate::hud_state::Chapter;
use crate::shared::Shared;
use crate::zone::Collider;
pub use state::Story;

pub mod state;
pub mod trace;

#[cfg(test)]
mod tests;

pub use state::{FilmState, Tint, go_on};

/// Most floors in one room that move with somebody on them.
pub const MOST_DECKS: usize = 16;
/// Most patches of colour drawn at once, as many as the engine takes.
pub const MOST_LEAKS: usize = 8;

/// Which year a thing is in. A room has today and the film set, and if it says so
/// ([`FilmSet::apart`]) the other two as well.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Year {
    /// The room as it is.
    #[default]
    Today,
    /// The film set of 1936, the only one that is grey.
    Film,
    /// August 1988.
    Then,
    /// The world next door, through the diamond.
    Beside,
}

impl Year {
    /// Why something of this year is no use while `now` is on show.
    const fn elsewhen(self, now: Self) -> &'static str {
        match (self, now) {
            (Self::Film, _) => "Only in 1936",
            (Self::Then, _) => "Only in 1988",
            (Self::Beside, _) => "Only next door",
            (Self::Today, Self::Then) => "Not in 1988",
            (Self::Today, Self::Beside) => "Not next door",
            (Self::Today, _) => "Not in 1936",
        }
    }
}

/// What the third lap has to know of one of the room's items, by the same index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    /// The year it lies in at the start.
    pub year: Year,
    /// How far its colour reaches, in metres.
    pub glow: f32,
    /// It is not there until the room or a [`Swap`] brings it.
    pub waits: bool,
    /// Its place shows in 1936 while it lies in today: see [`trace`].
    pub traces: bool,
    /// It is black and white by itself: out of the film nothing has to keep it grey.
    pub plain: bool,
}

impl Thing {
    /// A thing of today, whose colour reaches `glow` metres.
    pub const fn today(glow: f32) -> Self {
        Self {
            year: Year::Today,
            glow,
            waits: false,
            traces: true,
            plain: false,
        }
    }

    /// A prop of the film.
    pub const fn prop(glow: f32) -> Self {
        Self {
            year: Year::Film,
            glow,
            waits: false,
            traces: true,
            plain: false,
        }
    }

    /// A thing that is only there in `year` until somebody carries it over.
    pub const fn of(year: Year) -> Self {
        Self {
            year,
            glow: GLOW,
            waits: false,
            traces: true,
            plain: false,
        }
    }

    /// Not there until it is brought.
    pub const fn waiting(mut self) -> Self {
        self.waits = true;
        self
    }

    /// Of no use in 1936: nothing there shows where it lies.
    pub const fn unmarked(mut self) -> Self {
        self.traces = false;
        self
    }

    /// Black and white by itself, so that nothing round it is grey with it out of the film.
    pub const fn black_and_white(mut self) -> Self {
        self.plain = true;
        self
    }
}

/// A soft-edged patch of colour in the grey picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leak {
    /// Its middle.
    pub at: Vec3,
    /// How far it reaches.
    pub radius: f32,
    /// How strong it is, `0.0..=1.0`. One that is negative takes colour away.
    pub strength: f32,
}

impl Leak {
    /// A full patch.
    pub const fn new(at: Vec3, radius: f32) -> Self {
        Self {
            at,
            radius,
            strength: 1.0,
        }
    }

    /// Sets how strong it is.
    pub const fn with_strength(mut self, strength: f32) -> Self {
        self.strength = strength;
        self
    }

    /// How much colour it brings to `point`.
    pub fn colour_at(&self, point: Vec3) -> f32 {
        if self.radius <= 0.0 {
            return 0.0;
        }
        let k = 1.0 - ((point.distance(self.at) / self.radius - SHARP) / (1.0 - SHARP));
        let k = k.clamp(0.0, 1.0);
        self.strength * k * k * (3.0 - 2.0 * k)
    }
}

/// The part of a patch that is in full colour; it fades from there to its edge.
pub const SHARP: f32 = 0.55;

/// A part of the film set that can be given colour, for good or until it is taken back.
#[derive(Clone, Debug)]
pub struct Spot {
    /// Lower-case name for prompts ("sandbag").
    pub name: &'static str,
    /// Centre of the sphere the reticle must be on, and what decides whether it is near colour.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// How far its colour reaches once it has some.
    pub glow: f32,
    /// The puzzle step that giving it colour completes. Colour that did something stays.
    pub step: Option<usize>,
    /// Meshes outlined while the reticle is on it.
    pub parts: Vec<NodeId>,
}

/// A place that holds whatever is put in it until it is taken out again: a dish, a hook.
#[derive(Clone, Debug)]
pub struct Cradle {
    /// Lower-case name for prompts ("dish").
    pub name: &'static str,
    /// What putting something there is called ("Put in").
    pub verb: &'static str,
    /// The year it is there in.
    pub year: Year,
    /// The items it takes, by index; none means any.
    pub accepts: Vec<usize>,
    /// What is said to whoever comes with anything else or with nothing, in either year; it takes no
    /// notice of them if it is `""`.
    pub wrong: &'static str,
    /// Where a thing lies in it.
    pub rest: Pose3,
    /// Centre of the sphere the reticle must be on.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
}

impl Cradle {
    /// Whether it holds item `item`.
    pub fn takes(&self, item: usize) -> bool {
        self.accepts.is_empty() || self.accepts.contains(&item)
    }

    /// Why nothing goes there now: `right` says whether one has something for it in hand, and
    /// `now` which year is on show.
    pub fn refusal(&self, right: bool, now: Year) -> Option<&'static str> {
        match (right, now == self.year) {
            (true, true) => None,
            (true, false) => Some(self.year.elsewhen(now)),
            (false, _) => Some(self.wrong).filter(|why| !why.is_empty()),
        }
    }
}

/// Something in the picture that a grey thing of the same shape can change places with.
#[derive(Clone, Debug)]
pub struct Swap {
    /// Lower-case name for prompts ("moon").
    pub name: &'static str,
    /// What is said to whoever looks at it with anything else or with nothing in hand, or `""`.
    pub wants: &'static str,
    /// The items that look like it.
    pub alike: Vec<usize>,
    /// The item one holds afterwards: a [`Thing`] that waits.
    pub gives: usize,
    /// Where it is to be seen.
    pub centre: Vec3,
    /// How near to that one has to look.
    pub radius: f32,
    /// Half its longest side: what is held up to it is held so that it hides that much.
    pub size: f32,
    /// From how far away it can be done.
    pub reach: f32,
    /// The puzzle step it completes.
    pub step: Option<usize>,
}

/// A floor that moves with whoever stands on it, never turning: a boat, a hoist.
#[derive(Clone, Debug)]
pub struct Deck {
    /// Its solid parts where it is at the start. The first is the one to stand on.
    pub solids: Vec<Collider>,
}

/// What a room of the third lap adds to its [`super::Gameplay`].
#[derive(Clone, Default)]
pub struct FilmSet {
    /// By item. Items past the end are things of today whose colour reaches [`GLOW`].
    pub things: Vec<Thing>,
    /// What can be given colour.
    pub spots: Vec<Spot>,
    /// What holds things.
    pub cradles: Vec<Cradle>,
    /// What changes places.
    pub swaps: Vec<Swap>,
    /// Walls that come and go: solid until the machine opens them ([`Acts::open`]).
    pub barriers: Vec<Collider>,
    /// Floors that move.
    pub decks: Vec<Deck>,
    /// How many of these, from the first, are of water: they bear feet, and what is in the hand goes
    /// through them.
    pub wet: usize,
    /// Which of the room's waters are painted on the set: only where there is colour are they wet.
    pub painted: Vec<usize>,
    /// Whether the room itself lays down what is let go of without its colour, so that nothing need be
    /// said about how little that weighs.
    pub settles: bool,
    /// Whether every wheel here is turned with one hand, while the other keeps what it has. Elsewhere only
    /// those are that run freely, and any other goes on by one state.
    pub one_handed: bool,
    /// Whether 1988 and the world next door are years of their own here, with things of their own.
    /// Everywhere else the goggles show today's things in them.
    pub apart: bool,
    /// Whether what has given its colour away stays grey, and without weight, where there is colour.
    /// Everywhere else today gives it back.
    pub stays_grey: bool,
    /// The item the lens for the goggles comes in, if it is found here. The goggles take the lens, and
    /// the item stays in the hand.
    pub lens: Option<usize>,
    /// How far from the eye things can be taken here, in metres, if not as far as everywhere else.
    pub reach: Option<f32>,
    /// How much farther beside them than elsewhere one may look and still take them, in metres.
    pub grasp: f32,
    /// How much larger than it is a ball is held to be here, in metres: farther out and lower, out of the way of
    /// what one looks at.
    pub bulky: f32,
    /// What is special about the room.
    pub machine: Option<Shared<dyn Machine + Send + Sync>>,
}

/// How far the colour of a thing reaches if nothing else is said.
pub const GLOW: f32 = 1.5;

impl FilmSet {
    /// The year the things of this room are in while the goggles show `year`; `together` is
    /// [`Acts::together`].
    pub fn year(&self, year: Year, together: bool) -> Year {
        match year {
            Year::Then | Year::Beside if !self.apart || together => Year::Today,
            year => year,
        }
    }

    /// What is known of item `index`.
    pub fn thing(&self, index: usize) -> Thing {
        self.things
            .get(index)
            .copied()
            .unwrap_or(Thing::today(GLOW))
    }
}

impl fmt::Debug for FilmSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilmSet")
            .field("things", &self.things)
            .field("spots", &self.spots)
            .field("swaps", &self.swaps)
            .finish_non_exhaustive()
    }
}

/// The [`FilmSet::machine`] of a room that also animates its scene by `by`.
pub fn run_by<M: Machine + Send + Sync + 'static>(
    by: &Shared<M>,
) -> Shared<dyn Machine + Send + Sync> {
    let lock: Arc<RwLock<dyn Machine + Send + Sync>> = by.arc();
    Shared::from_arc(lock)
}

/// What a [`Machine`] is told once per tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts<'a> {
    /// The year on show.
    pub year: Year,
    /// The player's feet and eyes and the way they look, while they are on foot in the room.
    pub feet: Option<Vec3>,
    /// See [`Self::feet`].
    pub eye: Vec3,
    /// See [`Self::feet`].
    pub look: Vec3,
    /// How fast they move.
    pub velocity: Vec3,
    /// Every item: where it is and what holds it.
    pub items: &'a [ItemState],
    /// Every item: its year and whether it has its colour.
    pub tints: &'a [Tint],
    /// By spot: how much colour there is, its own or leaked, `0.0..=1.0`.
    pub warmth: &'a [f32],
    /// By spot: whether it was given colour of its own.
    pub given: &'a [bool],
    /// By swap: whether the two have changed places.
    pub swapped: &'a [bool],
    /// By cradle: the item in it.
    pub cradled: &'a [Option<usize>],
    /// Every toy.
    pub toys: &'a [ToyState],
    /// Bit mask of the puzzle steps done.
    pub done: u8,
    /// How far the story has come.
    pub chapter: Chapter,
    /// Reels brought back so far.
    pub reels: u8,
    /// Constellations lit so far, on the last lap.
    pub lit: u8,
    /// The mark that was hit since the last tick.
    pub struck: Option<usize>,
    /// The toy that was used since the last tick.
    pub used: Option<usize>,
    /// The fixture the player has a hand on in this tick, for something that gives at the first touch.
    pub working: Option<usize>,
    /// Whether the player reached out with an empty hand and there was nothing there to take: a wave.
    pub waves: bool,
    /// Whether the switch of the goggles has now been held down for a second ([`Acts::holds`]).
    pub held: bool,
    /// Seconds since the player last got any further.
    pub stuck: f32,
}

impl Facts<'_> {
    /// Whether puzzle step `step` is done.
    pub fn is_done(&self, step: usize) -> bool {
        step < 8 && self.done & (1 << step) != 0
    }

    /// Whether spot `index` is in colour now.
    pub fn warm(&self, index: usize) -> bool {
        self.warmth.get(index).is_some_and(|w| *w > 0.5)
    }

    /// Whether item `index` is there to be seen and has its own colour.
    pub fn coloured(&self, index: usize) -> bool {
        self.tints
            .get(index)
            .is_some_and(|t| t.colour && t.year == self.year)
    }

    /// Whether the player holds item `index`.
    pub fn holds(&self, index: usize) -> bool {
        self.items.get(index).is_some_and(ItemState::is_held)
    }
}

/// What a machine does with an item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drive {
    /// Moves it: nobody can take it, and nothing pushes it.
    To(Pose3),
    /// Moves it, whichever year is on show, and a hand can take it all the same.
    Offer(Pose3),
    /// Lets it go at that speed.
    Free(Vec3),
    /// Puts it back where it starts.
    Home,
    /// Takes it away until it is brought again.
    Away,
}

/// Something to be heard, by a name the sound knows, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// The name of the sound.
    pub name: &'static str,
    /// Where it comes from.
    pub at: Vec3,
    /// How loud, `1.0` as recorded.
    pub gain: f32,
    /// How fast it is played, if it is a note: then exactly so. Anything else is as it is, give or take a little.
    pub rate: Option<f32>,
}

impl Cue {
    /// `name` from `at`, `gain` loud, as it is.
    pub fn new(name: &'static str, at: Vec3, gain: f32) -> Self {
        Self {
            name,
            at,
            gain,
            rate: None,
        }
    }
}

/// A tone that seems to rise for ever: how many octaves it has climbed, and how loud it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Climb {
    /// Octaves climbed since it began. It sinks as far as this goes back.
    pub octaves: f32,
    /// How loud, `0.0` for not at all.
    pub gain: f32,
}

/// What there is to be said about something that looks as if it had a part to play and has none, or
/// not now: whoever looks at it from close by gets an answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Remark {
    /// Lower-case name for the prompt ("sandbags").
    pub of: &'static str,
    /// The answer.
    pub says: &'static str,
    /// Centre of the sphere the reticle must be on. Said at a [`Spot`]'s focus, it takes the place of
    /// what whoever has empty hands is told there.
    pub at: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// From how far away it is said.
    pub reach: f32,
}

/// Where a [`Cradle`] is now that does not stay in its place: the hands of somebody who steps aside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// Which of [`FilmSet::cradles`].
    pub cradle: usize,
    /// Where it is, instead of [`Cradle::focus`].
    pub at: Vec3,
    /// What there is to be said about whose it is, below the prompt.
    pub says: &'static str,
}

/// A car on its way out of a room, with the player in it: they stay where they stand in it and go on looking where they
/// look, while the ride takes over from the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Departs {
    /// Where the car of the ride would be in the room now: the middle of it on its rails. It heads along `-Z`.
    pub car: Vec3,
    /// How far the picture has gone over from the look of the room to that of the change, `0.0..=1.0`.
    pub over: f32,
    /// How many seconds of the ride have gone by when it takes over.
    pub ride: f32,
    /// Whether it does now.
    pub gone: bool,
}

/// What a [`Machine`] does in a tick. What is a state ([`Self::flags`], [`Self::open`],
/// [`Self::way`], [`Self::decks`], [`Self::gone`], [`Self::tides`], [`Self::drained`], [`Self::absent`],
/// [`Self::early`], [`Self::absent_toys`], [`Self::absent_fixtures`], [`Self::follows`], [`Self::together`], [`Self::kept`],
/// [`Self::refuses`], [`Self::holds`]) stays as it was left; the rest is emptied
/// before every tick.
#[derive(Clone, Debug, Default)]
pub struct Acts {
    /// Bit mask of the puzzle steps that are done now.
    pub steps: u8,
    /// Bit mask of the states that [`super::spec::Trigger::Flag`] asks for.
    pub flags: u32,
    /// Bit mask of the [`FilmSet::barriers`] that are out of the way.
    pub open: u32,
    /// Whether the way out is open, where that is not simply the puzzle being solved.
    pub way: Option<bool>,
    /// The car the player is in leaves the room for the ride of the first way out.
    pub departs: Option<Departs>,
    /// How far each [`FilmSet::decks`] is from where it started.
    pub decks: [Vec3; MOST_DECKS],
    /// Bit mask of the [`FilmSet::decks`] that are not there now: they bear nobody and are in nobody's
    /// way. One that comes back waits until nobody is where it will be, and takes nobody along.
    pub gone: u32,
    /// How far each water is above its authored height.
    pub tides: [f32; MOST_WATERS],
    /// Bit mask of the [`FilmSet::spots`] that have lost the colour they were given, for as long
    /// as that is so.
    pub drained: u32,
    /// Bit mask of the [`FilmSet::spots`] that there is no reason to give colour to now: nobody is
    /// asked to.
    pub absent: u32,
    /// Bit mask of the marks ([`super::spec::Gameplay::marks`]) there is no sense in throwing at yet.
    pub early: u32,
    /// Bit mask of the toys ([`super::spec::Gameplay::toys`]) that are not there now.
    pub absent_toys: u32,
    /// Bit mask of the fixtures ([`super::spec::Gameplay::fixtures`]) that are not there now.
    pub absent_fixtures: u32,
    /// Bit mask of the items that are there in whatever year is on show, as if they were held.
    pub follows: u32,
    /// Whether 1988 and the world next door show today's things for now, though the room keeps them
    /// apart ([`FilmSet::apart`]): it does so only on a later lap.
    pub together: bool,
    /// Bit mask of the [`FilmSet::swaps`] that stay as they are once the two have changed places.
    pub kept: u32,
    /// Why the goggles cannot be switched now, if they cannot.
    pub refuses: Option<&'static str>,
    /// The objective, where the puzzle's own does not do.
    pub objective: Option<&'static str>,
    /// What the hint key says about the state the room is in now, plainer from one press to the next: a
    /// nudge, the thing it is about, and exactly what to do. Where there is none, the key shows the labels.
    pub hints: Option<[&'static str; 3]>,
    /// Whether nobody is told here, in this tick, that there is such a key: in a room in which nothing comes by
    /// itself. It answers whoever asks.
    pub unoffered: bool,
    /// Whether it means something here to hold the switch of the goggles down for a second
    /// ([`Facts::held`]). They are switched only when it is let go before that.
    pub holds: bool,
    /// From how far away things can be taken now, and how far beside them one may look, in metres, where that is not
    /// [`FilmSet::reach`] and [`FilmSet::grasp`].
    pub reach: Option<(f32, f32)>,
    /// What letting go of the thing in hand does now, if that is worth a prompt ("Set"): the key that uses
    /// things does it then as well.
    pub sets: Option<&'static str>,
    /// What the switch of the goggles leads to here, where the usual words do not do.
    pub leads_to: Option<&'static str>,
    /// Why the way out is shut, where the puzzle's own words do not do.
    pub shut: Option<&'static str>,
    /// Why nothing that still has its colour changes places here, where the usual words do not do.
    pub bright: Option<&'static str>,
    /// Answers for whoever looks at things that play no part now.
    pub remarks: Vec<Remark>,
    /// The cradles that have moved.
    pub hands: Vec<Hand>,
    /// Patches of colour besides those of things and spots.
    pub leaks: Vec<Leak>,
    /// What happens to items.
    pub drives: Vec<(usize, Drive)>,
    /// How items fall from now on, by index, with [`None`] for as they did at the start. It is kept
    /// until the thing is lost and back where it starts, when [`ItemState::fall`] is `None` again. A grey
    /// thing whose fall is said has that weight and no other.
    pub falls: Vec<(usize, Option<Fall>)>,
    /// What there is to hear.
    pub cues: Vec<Cue>,
    /// What goes on being heard for as long as it is said in every tick, and how loud that is now
    /// ([`Self::keep`]).
    pub keeps: Vec<Cue>,
    /// The tone that rises for ever, in this tick.
    pub climb: Climb,
    /// How far the lights have gone down on the whole game, `0.0..=1.0`. When they are out, it is
    /// over.
    pub curtain: f32,
    /// How many things have been put right here so far, one after the other, for the narrator to count, where the
    /// puzzle's own steps do not do.
    pub told: Option<u8>,
    /// Something to say.
    pub toast: Option<&'static str>,
    /// Something that was said and is not so any more: it goes at once.
    pub unsays: Option<&'static str>,
    /// Whether the player has the diamond of the last lap now. It counts once, where they do not have it
    /// yet: the goggles come on with it.
    pub diamond: bool,
    /// How the room holds the player: which wall is the floor, how much they weigh, whether they swim.
    /// Which way is up changes only in the tick the goggles are switched or [`Self::blinks`], while nothing is
    /// seen.
    pub footing: crate::player::Footing,
    /// Where the player is put, for this tick only and with the same reserve: feet, heading and pitch,
    /// the latter two in the frame [`Self::footing`] gives them.
    pub put: Option<(Vec3, f32, f32)>,
    /// How fast the player moves from here on, whatever they did before, for this tick only: a cloud
    /// that throws them, a current that has them.
    pub speed: Option<Vec3>,
    /// How high something holds the player's feet that moves and has no solid of its own, for this tick
    /// only and after [`Self::carry`]: they stand there as on any floor.
    pub stands: Option<f32>,
    /// Whether whatever the player holds is taken out of their hands, in this tick only. It is the
    /// machine's from there on.
    pub empties: bool,
    /// Whether the diamond's lids shut and open once more on the same picture: whatever is done to the player
    /// in that tick happens behind them, as when the goggles are switched.
    pub blinks: bool,
    /// How far the player is carried in this tick, as by a floor that moves.
    pub carry: Vec3,
    /// Whether the player has tried the same thing in vain so often that the narrator should say what
    /// they say to whoever is stuck.
    pub puzzled: bool,
    /// Whether the player has laid the goggles down for good.
    pub lays_goggles: bool,
    /// Whether the player has gone through the room's first doorway into another
    /// ([`crate::zone::Zone::portals`]), where the game begins again.
    pub onward: bool,
}

impl Acts {
    /// Cradle `index`, if it is one that has moved.
    pub fn hand(&self, index: usize) -> Option<&Hand> {
        self.hands.iter().find(|hand| hand.cradle == index)
    }

    /// Empties what lasts only a tick.
    fn turn_over(&mut self) {
        self.steps = 0;
        self.departs = None;
        self.toast = None;
        self.unsays = None;
        self.sets = None;
        self.diamond = false;
        self.put = None;
        self.speed = None;
        self.stands = None;
        self.blinks = false;
        self.empties = false;
        self.carry = Vec3::ZERO;
        self.onward = false;
        self.shut = None;
        self.leads_to = None;
        self.unoffered = false;
        self.bright = None;
        self.remarks.clear();
        self.hands.clear();
        self.leaks.clear();
        self.drives.clear();
        self.falls.clear();
        self.cues.clear();
        self.keeps.clear();
        self.climb = Climb::default();
    }

    /// Sets or clears flag `index`.
    pub fn flag(&mut self, index: u32, on: bool) {
        set_bit(&mut self.flags, index, on);
    }

    /// Opens or shuts barrier `index`.
    pub fn barrier(&mut self, index: u32, open: bool) {
        set_bit(&mut self.open, index, open);
    }

    /// Takes deck `index` away or brings it back.
    pub fn deck(&mut self, index: u32, gone: bool) {
        set_bit(&mut self.gone, index, gone);
    }

    /// Completes puzzle step `index`.
    pub fn step(&mut self, index: usize) {
        if index < 8 {
            self.steps |= 1 << index;
        }
    }

    /// Lets item `index` fall like that from now on, wherever it is.
    pub fn fall(&mut self, index: usize, fall: Fall) {
        self.falls.push((index, Some(fall)));
    }

    /// Lets a sound be heard.
    pub fn cue(&mut self, name: &'static str, at: Vec3, gain: f32) {
        self.cues.push(Cue::new(name, at, gain));
    }

    /// Lets a note be heard: a sound played `rate` times as fast as it is recorded, and so much higher.
    pub fn note(&mut self, name: &'static str, at: Vec3, gain: f32, rate: f32) {
        let rate = Some(rate);
        self.cues.push(Cue {
            rate,
            ..Cue::new(name, at, gain)
        });
    }

    /// Lets something go on being heard that has to be said in every tick, with its level and its rate now. It
    /// is over soon after it is not said any more.
    pub fn keep(&mut self, name: &'static str, at: Vec3, gain: f32, rate: f32) {
        let rate = Some(rate);
        self.keeps.push(Cue {
            rate,
            ..Cue::new(name, at, gain)
        });
    }
}

fn set_bit(mask: &mut u32, index: u32, on: bool) {
    let bit = 1_u32.checked_shl(index).unwrap_or(0);
    if on {
        *mask |= bit;
    } else {
        *mask &= !bit;
    }
}

/// What is special about one room: pure state, stepped by the game, read by the room's own
/// animation. Everything it does to the shared rules goes through [`Acts`].
pub trait Machine: Any {
    /// Back to the start of a new game.
    fn reset(&mut self);
    /// The room was unloaded and is back: to where a player who has done `done` would find it, and has
    /// come as far as `story` says: its reels, and the constellations that are lit.
    fn restore(&mut self, done: u8, story: Story);
    /// The room was unloaded and is back, and `was` is its machine from before: goes on from there
    /// (see [`go_on`]). Returns whether it does; if not, it is [`Self::restore`]d.
    fn resume(&mut self, _was: &dyn Machine) -> bool {
        false
    }
    /// The goggles show `year`, whether or not that is one with things of its own here
    /// ([`FilmSet::apart`]), as [`Facts::year`] has to be. Told before every [`Self::step`].
    fn goggles(&mut self, _year: Year) {}
    /// Moves on by `dt` seconds.
    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts);
}
