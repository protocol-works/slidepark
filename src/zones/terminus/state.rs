//! What goes on at Terminus, visit by visit. Everything that comes along with a visit is one enum, and
//! what a thing does is worked out from it, so that the pictures only have to read it.
//!
//! A thing falls the way things fall on whichever side of the diamond one is, in a hand or out of it: what hangs in
//! dry air pulls upwards as soon as the goggles are switched, and hangs again when they are switched back.

use relic::prelude::*;

use super::ball::Afloat;
use super::double::Hangs;
use super::jelly::JELLIES;
use super::lent::{Lies, Slab};
use super::plan::{self, STEPS};
use super::rope::Tug;
use super::show;
use super::stair::{self, Stair};
use super::stills::Scoop;
use super::thirds::Thirds;
use crate::interact::film::{Acts, Drive, Facts, Machine, Story, Year};
use crate::interact::spec::Pose3;
use crate::player::Footing;

/// The loose things, by index.
pub const RING: usize = 0;
pub const SLABS: [usize; 2] = [1, 2];
pub const POT: usize = 3;
pub const BALL: usize = 4;
pub const THINGS: usize = 5;
/// Which steps of the stair the two loose slabs are.
pub const LENT: [usize; 2] = [3, 4];

/// The steps of the puzzle.
pub const ROPE: usize = 0;
pub const LIFTED: usize = 1;
pub const MENDED: usize = 2;
pub const OPENED: usize = 3;
pub const RUNG: usize = 4;
/// No part of the way, only a kindness: the hand of the one in pink.
pub const CLAPPED: usize = 5;
/// The same hand once more on the last visit: one of the three things the clock goes by.
pub const SHOOK: usize = 6;

/// What holds things: the hook on the chain, and the holder on the wall of the tower.
pub const HOOK: usize = 0;
pub const HOLDER: usize = 1;

/// The hands somebody holds up, by fixture, and the visit each is there on.
pub const HANDS: [(u32, u8); 2] = [(1, 2), (2, 3)];

/// The rope of the pole, by fixture.
pub const PULL: usize = 0;

/// What can be used: the cord of the bell comes first, then the rope of the pole at two places, which only rings it on the
/// last visit, and last the flap board.
const ROPES: u32 = 0b110;
const FLAP_BOARD: usize = 3;

/// What can be hit: the flap board, in three parts from one end to the other.
pub const FLAPS: std::ops::Range<usize> = 0..3;

/// Seconds since something that has not happened, and the most that are counted since a hand was clapped.
const NEVER: f32 = 999.0;
const AGO: f32 = 60.0;

/// Walls that come and go.
pub const BASKET: u32 = 0;
pub const LID: u32 = 1;
pub const SIDES: u32 = 2;
pub const IRIS: u32 = 5;
pub const DAIS: u32 = 6;
pub const DAIS_PARTS: u32 = 7;
pub const TOWER: u32 = DAIS + DAIS_PARTS;
pub const TOWER_PARTS: u32 = 9;
pub const STAIR: u32 = TOWER + TOWER_PARTS;
/// What the line of the ring keeps it under while it wants to go up.
pub const LINE: u32 = STAIR + STEPS as u32;

/// The floor that moves which is none: what keeps everybody off the lid of the second mouth. It is one of those
/// because there is no wall left to be had ([`LINE`] is the last there can be).
pub const SHUTS: usize = 8;

/// The trolley pole and what it has caught.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pole {
    /// It points at the sky, and something glints up there.
    #[default]
    Up,
    /// The rope was pulled: it has been coming down for so many seconds.
    Falls(f32),
    /// What it caught comes to whoever looks at it, and has done so for so many seconds.
    Gives(f32),
    /// It has nothing any more.
    Bare,
}

/// Something that opens once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Leaf {
    #[default]
    Shut,
    /// For so many seconds.
    Opens(f32),
    Open,
}

impl Leaf {
    /// How far it is open after opening for `seconds`, eased.
    pub fn open(self, seconds: f32) -> f32 {
        match self {
            Self::Shut => 0.0,
            Self::Opens(t) => ease(t / seconds),
            Self::Open => 1.0,
        }
    }

    /// Whether it is not shut any more.
    pub fn is_open(self) -> bool {
        self != Self::Shut
    }

    /// Moves on. Returns whether it has just come to rest.
    pub fn step(&mut self, dt: f32, seconds: f32) -> bool {
        let Self::Opens(t) = self else {
            return false;
        };
        *t += dt;
        let there = *t >= seconds;
        if there {
            *self = Self::Open;
        }
        there
    }
}

/// Seconds the pole takes to come down and hang still, the diamond to reach the goggles, the basket to
/// lift, and the hatch to open.
pub const FALLS: f32 = 2.4;
pub const GIVES: f32 = 0.9;
pub const LIFTS: f32 = 3.9;
pub const SWINGS: f32 = 1.4;
/// How heavy one is while time stands still, and how fast one sinks in the sea who does nothing.
const THICK: f32 = 1.7;
const SINKS: f32 = 0.32;

/// Terminus.
#[derive(Clone, Debug)]
pub struct Terminus {
    /// Constellations lit: which visit it is.
    pub lit: u8,
    pub time: f32,
    /// Seconds since this visit began.
    pub here: f32,
    /// The world next door is on show.
    pub beside: bool,
    /// Seconds since the goggles were last switched.
    pub since: f32,
    pub eye: Vec3,
    pub feet: Option<Vec3>,
    pub pole: Pole,
    /// How the rope gives to whoever pulls at it.
    pub tug: Tug,
    pub basket: Leaf,
    /// Seconds since somebody came near each of the jellyfish.
    pub touched: [f32; JELLIES],
    /// Where the ring tugs at its line, while nobody has taken it off its post and it is in the water.
    pub buoy: Option<Vec3>,
    /// Where the ring is while somebody has it in their hands on the first visit.
    pub carried: Option<Vec3>,
    /// The basket was lifted by the ball, and not by the ring.
    pub by_ball: bool,
    /// Somebody has felt the ring pull upwards.
    pub pulled: bool,
    pub afloat: Afloat,
    /// Seconds somebody has been off the setts in the sea, or none once they were told how to get down.
    pub aloft: Option<f32>,
    /// Somebody has seen from close by what is over the first slide.
    pub saw: bool,
    pub stair: Stair,
    /// The two steps that are lent to somebody.
    pub slabs: [Slab; 2],
    pub(super) lies: [Lies; 2],
    /// The gap that would take the one in somebody's hands now.
    pub gap: Option<usize>,
    /// What was said once: that somewhere is not a gap, that nothing stays in one while time goes on, and what the
    /// goggles do on this visit.
    pub(super) told: [bool; 3],
    /// Whether the stair has been whole before somebody's eyes, and how often it was missed.
    pub leapt: bool,
    /// Seconds somebody has seen it whole for, this time, and whether they have stopped it in its moment before.
    pub(super) watched: f32,
    pub stood: bool,
    pub misses: u8,
    /// The stair can be walked up from one end to the other, or was.
    pub mended: bool,
    /// Seconds since the player clapped the hand of the one who was here before them, at most [`AGO`], or [`NEVER`].
    pub clapped: f32,
    /// The wall of the tower is the floor.
    pub wall: bool,
    pub hatch: Leaf,
    /// Seconds somebody has pushed against its foot.
    pub pushed: f32,
    /// Seconds the pot has pulled at a lid that somebody stands on.
    pub strains: f32,
    /// The plant is where it always was, on the lid.
    pub potted: bool,
    /// Whether the tower, the clock and the mended stair are there, and nobody was in their way.
    pub stands: [bool; 3],
    /// What the great clock has heard.
    pub clock: Thirds,
    /// Seconds since the lid of the slide one comes by was let go.
    pub capped: Option<f32>,
    /// Seconds since the bell was last rung.
    pub bell: f32,
    /// Seconds since something was thrown at the flap board.
    pub struck: f32,
    /// Whether the step under the feet of the one on the bench is still there.
    pub stool: bool,
    /// Where the ball is.
    pub ball: Option<Vec3>,
    /// What becomes of somebody's ice cream.
    pub scoop: Scoop,
    pub(super) held: [bool; THINGS],
    /// Whether anybody has had each of them on this visit.
    pub(super) touched_once: [bool; THINGS],
    /// Where each of them was a tick ago.
    pub(super) last: [Vec3; THINGS],
    /// Nothing has been done about this visit yet.
    pub(super) fresh: bool,
}

impl Default for Terminus {
    fn default() -> Self {
        Self {
            lit: 0,
            time: 0.0,
            here: 0.0,
            beside: false,
            since: 99.0,
            eye: Vec3::ZERO,
            feet: None,
            pole: Pole::Up,
            tug: Tug::default(),
            basket: Leaf::Shut,
            touched: [99.0; JELLIES],
            buoy: None,
            carried: None,
            by_ball: false,
            pulled: false,
            afloat: Afloat::default(),
            aloft: Some(0.0),
            saw: false,
            stair: Stair::Lies,
            slabs: [Slab::Loose; 2],
            lies: Lies::at_home(),
            gap: None,
            told: [false; 3],
            leapt: false,
            watched: 0.0,
            stood: false,
            misses: 0,
            mended: false,
            clapped: NEVER,
            wall: false,
            hatch: Leaf::Shut,
            pushed: 0.0,
            strains: 0.0,
            potted: true,
            stands: [false; 3],
            clock: Thirds::default(),
            // Nobody has come by slide yet.
            capped: Some(60.0),
            bell: 99.0,
            struck: 99.0,
            stool: true,
            ball: None,
            scoop: Scoop::Sits,
            held: [false; THINGS],
            touched_once: [false; THINGS],
            last: [Vec3::ZERO; THINGS],
            fresh: true,
        }
    }
}

/// From standing to standing.
pub fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

impl Terminus {
    /// The place as somebody finds it who has been here `lit` times.
    fn visit(&mut self, lit: u8) {
        *self = Self {
            lit,
            time: self.time,
            beside: self.beside,
            feet: self.feet,
            eye: self.eye,
            held: self.held,
            ..Self::default()
        };
        if lit > 0 {
            // Somebody has let the basket down again, and opened the lid of the slide one comes by.
            self.pole = Pole::Bare;
            self.capped = None;
        }
        self.stair = match lit {
            0 => Stair::Lies,
            1 => Stair::Leaps(0.0, true),
            _ => Stair::Mended,
        };
        if lit > 2 {
            self.hatch = Leaf::Open;
        }
    }

    /// Where step `k` of the stair is now, if it is there at all.
    pub fn piece(&self, k: usize) -> Option<Pose3> {
        let gap = LENT.iter().position(|lent| *lent == k);
        let lacks = gap.is_some_and(|gap| !self.slabs.contains(&Slab::Set(gap)));
        (!lacks || self.stair == Stair::Mended).then(|| self.leans().step_at(k, self.time))
    }

    /// The stair as it is to be seen: stopped too early or too late its steps strain towards their places,
    /// and settle back.
    pub fn leans(&self) -> Stair {
        if self.stopped() {
            self.stair.strains(self.since, self.window())
        } else {
            self.stair
        }
    }

    /// How the lamps of the film run up with the stair, if they do ([`Stair::runs`]).
    pub fn runs(&self) -> Option<(f32, f32)> {
        let still = self.stopped() && self.missed().is_none();
        (self.lit == 1)
            .then(|| {
                if still {
                    Some((1.0, 1.0))
                } else {
                    self.stair.runs()
                }
            })
            .flatten()
    }

    /// Seconds before and after its moment in which the stair still comes to rest: whoever has missed it
    /// twice gets more of them.
    pub fn window(&self) -> f32 {
        stair::NEAR[usize::from(self.misses > 1)]
    }

    /// Whether the stair was stopped too early to be whole, or too late, if either.
    pub fn missed(&self) -> Option<bool> {
        self.stair.missed(self.window())
    }

    /// Whether time stands still.
    pub fn stopped(&self) -> bool {
        self.lit == 1 && self.beside
    }

    /// Whether it is the first night again: the last visit with the diamond on.
    pub fn alone(&self) -> bool {
        self.lit > 2 && self.beside
    }

    /// The place as it is to be seen, which is that of the first night when it is the first night again.
    pub fn seen(&self) -> Self {
        if !self.alone() {
            return self.clone();
        }
        Self {
            time: self.time,
            here: 99.0,
            since: self.since,
            eye: self.eye,
            feet: self.feet,
            pole: Pole::Bare,
            bell: self.bell,
            struck: self.struck,
            ..Self::default()
        }
    }

    /// Whether somebody has item `index` in their hands.
    pub fn holds(&self, index: usize) -> bool {
        self.held.get(index).copied().unwrap_or(false)
    }

    /// Whether anybody has had item `index` on this visit.
    pub fn taken(&self, index: usize) -> bool {
        self.touched_once.get(index).copied().unwrap_or(false)
    }

    /// Whether this is the first moment of the visit.
    pub fn arrives(&self, dt: f32) -> bool {
        self.here <= dt * 1.5
    }
}

/// A breath of wind.
pub fn sway(time: f32) -> Vec3 {
    Vec3::new((time * 0.71).sin(), 0.0, (time * 0.53 + 1.0).sin())
}

impl Machine for Terminus {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, story: Story) {
        self.visit(story.lit);
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let struck = facts.struck.is_some_and(|mark| FLAPS.contains(&mark))
            || facts.used == Some(FLAP_BOARD);
        if struck {
            self.struck = 0.0;
            acts.cue("terminus-flaps", super::shelter::BOARD, 0.9);
        }
        if facts.lit != self.lit {
            self.visit(facts.lit);
        }
        let was = super::heard::Was::from(&*self);
        let beside = facts.year == Year::Beside;
        self.since = if beside == self.beside {
            self.since + dt
        } else {
            0.0
        };
        self.beside = beside;
        if self.lit == 1 && beside && self.here == 0.0 {
            // Whoever comes with the diamond on finds all of it there already.
            self.here = 30.0;
        }
        if !self.stopped() {
            // Whatever moves here goes by one of these. Only the diamond itself has a time of its own.
            for clock in [
                &mut self.time,
                &mut self.here,
                &mut self.bell,
                &mut self.struck,
                &mut self.clapped,
            ] {
                *clock += dt;
            }
            if self.clapped < NEVER {
                // However long ago it is, it was not never.
                self.clapped = self.clapped.min(AGO);
            }
        }
        self.eye = facts.eye;
        self.ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        self.feet = facts.feet;
        let alone = self.alone();
        self.saw |= self.lit == 0
            && self.feet.is_some()
            && (self.eye.y > 4.0 || self.eye.distance(plan::hinge() - Vec3::Y) < 4.0);
        self.mended |= self.lit == 1 && facts.is_done(MENDED);
        // Whoever has got as far as a mouth gets in. The clock alone does not shut by being out of reach.
        acts.way = Some(!alone && (self.lit < 3 || self.clock.done()));
        // The lid of the second mouth is on it, or gone on its own night.
        acts.decks[SHUTS] = super::shut::aside(self.lit);
        // Of the last night there is nothing to be used on the first, and each hand is held up on its own night
        // only. What is done stays done from one visit to the next, so none of them may be done before that.
        let absent = if alone { u32::MAX } else { 0 };
        let hands = (HANDS.into_iter())
            .filter(|(_, night)| *night != self.lit)
            .fold(0, |mask, (hand, _)| mask | 1 << hand);
        let ropes = if self.lit < 3 { ROPES } else { 0 };
        (acts.early, acts.absent_toys, acts.absent_fixtures) =
            (absent, absent | ropes, absent | hands);
        acts.footing = match (self.lit, self.beside, self.wall) {
            (0, true, _) => Footing::water().sinking(SINKS),
            // Air that stands still is thick: nobody jumps over the gap a missing step leaves.
            (1, true, _) => Footing::air(THICK),
            (2, true, true) => Footing::air(1.0).on(Vec3::NEG_Z),
            _ => Footing::default(),
        };
        for step in [ROPE, LIFTED, MENDED, OPENED]
            .into_iter()
            .take(match self.lit {
                0 => 0,
                1 => 2,
                2 => 3,
                _ => 4,
            })
        {
            acts.step(step);
        }
        let comes = show::up(usize::from(self.lit).min(3)) - show::RISES;
        if self.lit > 0 && (comes..comes + dt).contains(&self.here) {
            let at = [plan::MIDDLE, plan::TOWER, plan::CLOCK][usize::from(self.lit).min(3) - 1];
            acts.cue("terminus-comes-up", at, 0.9);
        }
        // Row by row the lamps of the hall come on.
        if let Some(row) = super::vault::opens(self.lit, self.here, dt) {
            let at = plan::MIDDLE + Vec3::Y * super::vault::row_height(row);
            let tick = [
                "terminus-row-0",
                "terminus-row-1",
                "terminus-row-2",
                "terminus-row-3",
                "terminus-row-4",
                "terminus-row-5",
                "terminus-row-6",
                "terminus-row-7",
            ][row % 8];
            acts.cue(tick, at, 0.7);
        }
        if self.lit > 2 {
            // Nobody holds up that hand any more.
            acts.step(CLAPPED);
        }
        self.hands(facts, acts);
        if self.lit != 2 && facts.items.get(POT).is_some_and(|pot| !pot.gone()) {
            acts.drives.push((POT, Drive::Away));
        }
        match self.lit {
            0 => self.first(dt, facts, acts),
            1 => {
                self.second(dt, facts, acts);
                self.airs(dt, acts);
            }
            2 => {
                if facts.is_done(CLAPPED) && self.clapped >= NEVER {
                    self.clapped = 0.0;
                    acts.cue("terminus-clap", super::people::PALMS[0], 1.0);
                }
                self.third(dt, facts, acts);
                self.buoy_leans(dt, acts);
                if self.hatch == Leaf::Open {
                    acts.step(OPENED);
                }
            }
            _ => {
                self.offers(dt, facts, acts);
                if !alone {
                    let rung = facts.used.is_some_and(|toy| toy != FLAP_BOARD);
                    self.last(dt, facts, [rung, struck], acts);
                }
                if self.clock.done() {
                    acts.step(RUNG);
                }
            }
        }
        let rung = facts.used.is_some_and(|toy| toy != FLAP_BOARD);
        if rung {
            self.bell = 0.0;
            acts.cue("terminus-bell", plan::CORD, 0.9);
            let over = Hangs::on(self.lit, self.here).over(plan::CORD);
            acts.cue("terminus-answer", over, 0.8);
        }
        let pieces = if alone { Stair::Lies } else { self.leans() };
        stair::floors(pieces, self.stopped(), facts.feet, self.time, acts);
        for index in SLABS {
            // Once the stair is mended for good nothing of it lies about.
            if self.stair == Stair::Mended && facts.items.get(index).is_some_and(|i| !i.gone()) {
                acts.drives.push((index, Drive::Away));
            }
        }
        acts.barrier(BASKET, self.basket == Leaf::Open);
        // They are in nobody's way before they are there, nor round somebody who stands where they come up.
        for (n, lit, foot, half) in [
            (0, 2, plan::TOWER + Vec3::Z * 2.0, Vec3::new(2.9, 0.0, 2.7)),
            (1, 3, plan::CLOCK + Vec3::Z * 1.2, Vec3::new(3.6, 0.0, 2.6)),
            (2, 1, plan::stair(4).0, Vec3::new(3.2, 0.0, 1.5)),
        ] {
            let up = !alone
                && (self.lit > lit || self.lit == lit && self.here > show::up(usize::from(lit)));
            let off = facts
                .feet
                .map_or(Vec3::splat(99.0), |feet| (feet - foot).abs());
            self.stands[n] = up && (self.stands[n] || off.x > half.x || off.z > half.z);
        }
        let [tower, clock, stair] = self.stands;
        acts.barrier(LID, !tower || self.hatch != Leaf::Shut);
        for k in 0..3 {
            acts.barrier(SIDES + k, !self.wall);
        }
        acts.barrier(IRIS, !clock || self.clock.done());
        for k in 0..DAIS_PARTS {
            acts.barrier(DAIS + k, !clock);
        }
        for k in 0..TOWER_PARTS {
            acts.barrier(TOWER + k, !tower);
        }
        for k in 0..STEPS {
            // The landing under the arch has always been there.
            let there = stair && self.stair == Stair::Mended || k + 1 == STEPS;
            acts.barrier(STAIR + k as u32, !there);
        }
        super::heard::heard(self, was, dt, acts);
        self.tells(acts);
        self.answers(acts);
        self.fresh = false;
    }
}
