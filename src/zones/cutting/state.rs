//! What the hands on the three wheels do to the three takes, and what the takes do to whoever climbs
//! about in them: time that stands still bears them, and lets them down gently when it goes on.

mod loans;
mod reel;
mod ride;
mod sounds;
mod way;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{Bay, HUBS, LEDGE, ease};
use super::take::{self, CLOTS, RIM, WIDE};
use super::{gust, tower};
use crate::interact::film::{Acts, Facts, Machine, Story, Year};
use crate::interact::runtime::ToyState;
use crate::player::Footing;
use crate::zones::guests::Manner;
use loans::{Loan, Loans};
pub use reel::Reel;
#[cfg(test)]
pub use reel::moment;
pub use reel::wound_to;

/// The items: the key of the chain, and a beach ball.
pub const KEY: usize = 0;
pub const TOY: usize = 1;
/// The barriers: the surface of the water, and the chain across the way out.
pub const SURFACE: u32 = 0;
pub const CHAIN: u32 = 1;
/// What bears somebody, among the decks: the lumps of water, the ball, and what the gust took along.
pub const BALL: usize = CLOTS;
pub const FLYERS: usize = CLOTS + 1;
pub const PERCHES: usize = FLYERS + gust::FLYERS;

/// Seconds of the take for a whole turn of a wheel.
pub const ROUND: f32 = 4.0;
/// The same for the valve up by the slide, which is a second handle on the third take.
const TWIST: f32 = 2.4;
pub const VALVE: usize = 3;
/// Seconds of a take that go by in one with the diamond on, backwards.
const DIAMOND: f32 = 0.8;
/// How much somebody weighs who was let down, against how much they weigh otherwise.
const FLOATS: f32 = 0.14;
/// How far what bears somebody gives under a foot, and how fast.
const GIVES: f32 = 0.045;
/// What hangs in the wind gives less, so that the next one is still a step.
const GIVES_IN_WIND: f32 = 0.02;
const SOFT: f32 = 13.0;
/// How fast what somebody has only looked at runs on again, in seconds of the take per second, and how
/// near to where it stood that is over.
const RUNS_ON: f32 = 9.0;
const THERE: f32 = 0.003;
/// Whoever is in the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    /// They stand, walk and jump as anywhere.
    #[default]
    Firm,
    /// Time went on under them, and they sink as what bore them does; how low they were last, and for
    /// how many seconds they have not got any lower.
    LetDown(f32, f32),
    /// They walk on the water while time runs back in it, and it goes on bearing them.
    Treads,
    /// The airbed that came down on the pool flies back up with them.
    Flies,
    /// The water un-falls with them on this lump of it, which lifts them.
    Rides(usize),
}

/// Something with somebody on it, or not.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spring {
    /// How far it has given, and how fast it does.
    low: f32,
    speed: f32,
    /// Whether somebody stands on it.
    laden: bool,
}

/// Whoever cuts the film, at the first wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Editor {
    /// Goes to and fro over the dive, looking for the place to cut; for how many seconds now.
    Looks(f32),
    /// Has left the wheel to the player, so many seconds ago.
    Leaves(f32),
}

/// What somebody knows of the splash as a way up.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Climb {
    /// They have not set foot on it, though it has stood there for so many seconds.
    Unseen(f32),
    /// They have, so many seconds ago, and are not up on the ledge.
    Tries(f32),
    /// They have been up.
    Done,
}

impl Default for Climb {
    fn default() -> Self {
        Self::Unseen(0.0)
    }
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct Cutting {
    /// The time of each part of the picture.
    reels: [Reel; 3],
    hold: Hold,
    springs: [Spring; PERCHES],
    /// Where somebody last landed on something, and how long ago.
    rung: (Vec3, f32),
    /// The feet of whoever is in the room.
    feet: Option<Vec3>,
    editor: Editor,
    /// How they stand there.
    cutter: Manner,
    /// Which of the wheels have been turned.
    used: [bool; 3],
    /// How far the room has woken up.
    awake: f32,
    /// How far the film on the walls has run, in seconds of the takes.
    run: f32,
    loans: Loans,
    /// Whether the chain was opened with the key.
    unlocked: bool,
    /// How far it has come down for that.
    dropped: f32,
    /// Seconds since the afternoon has let go of all it had, which it does then.
    lets_go: f32,
    /// How much of the past stands in the air, how far it has opened like a fan, and how far round
    /// that has turned.
    past: f32,
    fan: f32,
    spin: f32,
    /// What whoever is here has made of the splash.
    climb: Climb,
    /// How far the valve has been turned, when last seen.
    valve: Option<f32>,
    /// Whether the goggles let time run back now.
    beside: bool,
    /// Where the takes stood when somebody put these on who was not in the picture: from there one only
    /// looks, and what has run back meanwhile runs on again when they come off.
    looked: Option<[f32; 3]>,
    /// For how long somebody has stood on the airbed that came down, and how much of the way it took
    /// shows.
    waits: f32,
    trail: f32,
}

impl Default for Cutting {
    fn default() -> Self {
        Self {
            reels: Bay::ALL.map(|bay| Reel::at(bay.start())),
            hold: Hold::Firm,
            springs: [Spring::default(); PERCHES],
            rung: (Vec3::ZERO, f32::INFINITY),
            feet: None,
            editor: Editor::Looks(0.0),
            cutter: super::cast::cutter(),
            used: [false; 3],
            awake: 0.0,
            run: 0.0,
            loans: Loans::default(),
            unlocked: false,
            dropped: 0.0,
            lets_go: 0.0,
            past: 0.0,
            fan: 0.0,
            spin: 0.0,
            climb: Climb::default(),
            valve: None,
            beside: false,
            looked: None,
            waits: 0.0,
            trail: 0.0,
        }
    }
}

/// The part of the picture that thing `index` of those that bear somebody is in.
pub const fn bay_of(index: usize) -> Bay {
    if index < FLYERS { Bay::Pool } else { Bay::Deck }
}

/// Where thing `index` of those that bear somebody has its upper side at `t`, and how far that
/// reaches, if anybody can stand on it then.
pub fn perch(index: usize, t: f32) -> Option<(Vec3, f32)> {
    if index >= FLYERS {
        let own = index - FLYERS;
        let wide = if own == gust::PARASOL {
            gust::SHADE
        } else {
            0.45
        };
        return (gust::leans(own, t) < 0.2).then(|| (gust::flyer(own, t).position, wide));
    }
    if index == BALL {
        let top = take::ball(t).position + Vec3::Y * take::BALL;
        return Some((top, 0.30));
    }
    let wide = if index < RIM { WIDE.0 } else { WIDE.1 };
    take::clot(index, t)
        .filter(|at| at.y > 0.08)
        .map(|at| (at, wide))
}

impl Cutting {
    /// The moment on show in `bay`.
    pub fn t(&self, bay: Bay) -> f32 {
        self.reels[bay as usize].t(bay.moments())
    }

    /// How far round the wheel of `bay` is, clockwise, in radians.
    pub fn wheel(&self, bay: Bay) -> f32 {
        self.reels[bay as usize].turned() / ROUND * TAU
    }

    /// Whether time stands still in `bay`.
    pub fn stands(&self, bay: Bay) -> bool {
        self.reels[bay as usize].stands()
    }

    /// How far thing `index` has given.
    pub fn low(&self, index: usize) -> f32 {
        self.springs.get(index).map_or(0.0, |spring| spring.low)
    }

    /// Whoever cuts the film.
    pub fn cutter(&self) -> &Manner {
        &self.cutter
    }

    /// How far the room has woken up, `0.0..=1.0`.
    pub fn awake(&self) -> f32 {
        self.awake
    }

    /// How much of what has been stands in the air: none, or all there is, or something between.
    pub fn past(&self) -> f32 {
        self.past
    }

    /// How far that has opened like a fan, and how far round it has turned since.
    pub fn fan(&self) -> f32 {
        ease(self.fan, 0.0, 1.0)
    }

    /// How far to the side of `at` whoever is here has their eyes.
    pub fn apart(&self, at: Vec3) -> f32 {
        self.feet
            .map_or(f32::INFINITY, |feet| (feet - at).with_y(0.0).length())
    }

    /// See [`Self::fan`].
    pub fn spin(&self) -> f32 {
        self.spin
    }

    /// Up to when the third take has given the key away, if it has.
    pub fn took(&self) -> f32 {
        if self.unlocked || self.loans.key.is_kept() {
            take::LONG
        } else {
            0.0
        }
    }

    /// Seconds since the afternoon has let go of what it had.
    pub fn let_go(&self) -> f32 {
        self.lets_go
    }

    /// How far the film on the walls has run, in seconds of the takes.
    pub fn run(&self) -> f32 {
        self.run
    }

    /// How far the chain across the way out has come down.
    pub fn chain(&self) -> f32 {
        tower::chain(self.t(Bay::Tower)).max(self.dropped)
    }

    /// Where a drop is drawn that is at `at`: it makes room for whoever walks through it, and
    /// trembles when they land near by.
    pub fn nudged(&self, at: Vec3) -> Vec3 {
        let mut to = at;
        if let Some(feet) = self.feet {
            const CLEAR: f32 = 0.40;
            const FAR: f32 = 0.85;
            let off = (at - feet).with_y(0.0);
            let (apart, high) = (off.length(), at.y - feet.y);
            if apart < FAR && (-0.05..2.1).contains(&high) {
                let ends = ((2.1 - high) * 3.0).clamp(0.0, 1.0);
                let out = CLEAR + (FAR - CLEAR) * apart / FAR - apart;
                to += off.normalize_or(Vec3::X) * out * ends;
            }
        }
        let (from, since) = self.rung;
        if since < 1.6 {
            let off = at - from;
            let apart = off.length();
            // It runs outwards through them.
            let own = since - apart * 0.12;
            if own > 0.0 {
                let swing = 0.035 * (-3.2 * own).exp() * (-apart * 0.9).exp();
                to += off.normalize_or(Vec3::Y) * (swing * (own * 34.0).sin());
            }
        }
        to
    }

    /// How near whoever is in the room is to `at`, from their feet to their eyes.
    pub fn near(&self, at: Vec3) -> f32 {
        const EYE: f32 = 1.62;
        self.feet.map_or(f32::INFINITY, |feet| {
            let high = (at.y - feet.y).clamp(0.0, EYE);
            at.distance(feet + Vec3::Y * high)
        })
    }

    /// How a lump quivers since somebody landed on it, for the looks of it only.
    pub fn quiver(&self, at: Vec3) -> f32 {
        let (from, since) = self.rung;
        if since > 2.0 || from.distance(at) > 0.6 {
            return 0.0;
        }
        (-3.0 * since).exp() * (since * 21.0).cos()
    }

    /// Moves the time of all three on. Returns how fast each went.
    fn turn(&mut self, dt: f32, facts: &Facts<'_>) -> [f32; 3] {
        let beside = self.beside;
        let mut hands = [0.0; 3];
        for (index, hand) in hands.iter_mut().enumerate() {
            let turns = facts.toys.get(index).map_or(0.0, ToyState::turns);
            *hand = self.reels[index].moved(turns) * ROUND;
            if hand.abs() > 1e-5 {
                self.used[index] = true;
            }
        }
        let turns = facts.toys.get(VALVE).map_or(0.0, ToyState::turns);
        let twist = self.valve.replace(turns).map_or(0.0, |was| turns - was);
        if twist.abs() > 1e-5 {
            hands[Bay::Tower as usize] += twist * TWIST;
            self.used[Bay::Tower as usize] = true;
        }
        // Whoever cuts the film goes to and fro until somebody comes.
        self.editor = match self.editor {
            Editor::Looks(since) => {
                let near = facts
                    .feet
                    .is_some_and(|feet| feet.distance(HUBS[0].with_y(0.0)) < 3.5);
                if near || self.used[0] || beside {
                    Editor::Leaves(0.0)
                } else {
                    let sway = |s: f32| 0.85 * (s * 0.9).sin() * (s * 0.4).min(1.0);
                    hands[0] += sway(since + dt) - sway(since);
                    Editor::Looks(since + dt)
                }
            }
            Editor::Leaves(since) => {
                // They leave it where they found it.
                if since < 2.0 && !self.used[0] {
                    let off = Bay::Pool.start() - self.reels[0].turned();
                    hands[0] += off * (1.0 - (-6.0 * dt).exp());
                }
                Editor::Leaves(since + dt)
            }
        };
        let back = self.looks(dt, hands);
        std::array::from_fn(|index| {
            let bay = Bay::ALL[index];
            let own = if beside {
                self.unwinds(bay, dt)
            } else {
                back[index]
            };
            self.reels[index].step(dt, hands[index], own, bay)
        })
    }

    /// Whoever looks back from outside of the picture only looks. Returns how far each take runs on for that
    /// now, where the hands on the wheels have gone by `hands`.
    fn looks(&mut self, dt: f32, hands: [f32; 3]) -> [f32; 3] {
        let outside = self.feet.is_some_and(|feet| Bay::at(feet).is_none());
        let stood = self.reels.map(|reel| reel.turned());
        if self.beside {
            if outside && self.looked.is_none() {
                self.looked = Some(stood);
            } else if !outside {
                // Now they are in it, and it is for good.
                self.looked = None;
            }
            return [0.0; 3];
        }
        let Some(mut to) = self.looked else {
            return [0.0; 3];
        };
        let mut on = [0.0; 3];
        for index in 0..to.len() {
            // A hand on the wheel knows better.
            if hands[index].abs() > 1e-5 {
                to[index] = stood[index] + hands[index];
            }
            let left = to[index] - stood[index];
            if left.abs() > THERE {
                let most = RUNS_ON * dt;
                on[index] = (left * (1.0 - (-6.0 * dt).exp())).clamp(-most, most);
            }
        }
        let there = (0..to.len()).all(|k| (to[k] - stood[k]).abs() <= THERE);
        self.looked = (!there).then_some(to);
        on
    }

    /// What somebody at `feet` stands on of all that hangs there.
    fn stood_on(&self, feet: Vec3) -> Option<usize> {
        let over = |index: usize| {
            let (top, wide) = self.bears(index)?;
            let apart = (feet - top).with_y(0.0).length();
            let high = (feet.y - (top.y - self.low(index))).abs();
            (apart < wide + 0.26 && high < 0.07).then_some((index, apart))
        };
        (0..PERCHES)
            .filter_map(over)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Lets what bears somebody give under them, and ring when they land on it.
    fn give(&mut self, dt: f32, acts: &mut Acts) {
        self.rung.1 += dt;
        let on = self.feet.and_then(|feet| self.stood_on(feet));
        for index in 0..PERCHES {
            let laden = on == Some(index);
            if laden && !self.springs[index].laden {
                let t = self.t(bay_of(index));
                let at = perch(index, t).map_or(Vec3::ZERO, |(top, _)| top);
                self.rung = (at, 0.0);
                // Higher from one to the next.
                let note = match index {
                    0 | FLYERS => "cutting-note-1",
                    1 | 5 | 9 => "cutting-note-2",
                    2 | 6 | 10 | 11 => "cutting-note-3",
                    3 | BALL | 12 => "cutting-note-4",
                    _ => "cutting-note-5",
                };
                acts.cue(note, at, 0.9);
            }
            let spring = &mut self.springs[index];
            spring.laden = laden;
            // It gives without swinging back, so that nobody is shaken.
            let gives = if index < FLYERS { GIVES } else { GIVES_IN_WIND };
            let to = if laden { gives } else { 0.0 };
            let pull = SOFT * SOFT * (to - spring.low) - 2.0 * SOFT * spring.speed;
            spring.speed += pull * dt;
            spring.low += spring.speed * dt;
        }
    }
}

impl Machine for Cutting {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        *self = Self::default();
    }

    fn goggles(&mut self, year: Year) {
        self.beside = year == Year::Beside;
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.feet = facts.feet;
        let there = facts.feet.is_some();
        let stood = Bay::ALL.map(|bay| self.stands(bay));
        let was = Bay::ALL.map(|bay| self.t(bay));
        let speeds = self.turn(dt, facts);
        self.run += speeds.iter().sum::<f32>() * dt;
        for (index, bay) in Bay::ALL.into_iter().enumerate() {
            // What one hears of a wheel: a click at every moment that is worth it.
            if self.reels[index].passes(bay.moments()) && there {
                acts.cue("cutting-moment", HUBS[index], 0.8);
            }
            if self.stands(bay) && !stood[index] && there {
                acts.cue("cutting-stands", HUBS[index] - Vec3::Z * 3.0, 0.6);
            }
        }
        if there {
            sounds::hear(self, was, speeds, dt, acts);
        }
        // The room wakes up with every wheel, and altogether only once the way out is open.
        let up = self.feet.is_some_and(|feet| feet.y > LEDGE - 0.1);
        let used = self.used.iter().filter(|used| **used).count() as f32;
        let wants = match (self.unlocked, up) {
            (true, _) => 1.0,
            (false, true) => 0.8,
            _ => used * 0.26,
        };
        let wants = wants.max(self.awake);
        self.awake += (wants - self.awake).clamp(0.0, 0.22 * dt);

        // What has been stays where it was: a little of it after each of the wheels. And when all three
        // stand still it opens, and turns.
        self.past += (used / 3.0 - self.past).clamp(0.0, 0.30 * dt);
        let all = self.used == [true; 3] && Bay::ALL.iter().all(|bay| self.stands(*bay));
        self.fan = (self.fan + if all { 0.17 * dt } else { -0.5 * dt }).clamp(0.0, 1.0);
        self.spin = (self.spin + self.fan() * TAU / 26.0 * dt).rem_euclid(TAU);
        if self.unlocked {
            self.lets_go += dt;
        }

        let away = match self.editor {
            Editor::Looks(_) => None,
            Editor::Leaves(since) => Some(since),
        };
        let open = acts.way == Some(true);
        let turned = self.wheel(Bay::Pool);
        super::cast::direct(&mut self.cutter, away, turned, open, dt);

        self.let_down(dt, self.beside);
        self.comes_down(dt);
        acts.footing = match self.hold {
            Hold::Firm | Hold::Treads | Hold::Flies | Hold::Rides(_) => Footing::default(),
            Hold::LetDown(..) => Footing::air(FLOATS),
        };
        self.give(dt, acts);
        self.lend(facts, acts);
        self.way(dt, facts, acts);

        // What bears them, and where.
        let rides = matches!(self.hold, Hold::Rides(_) | Hold::Treads);
        acts.barrier(SURFACE, !self.stands(Bay::Pool) && !rides);
        for index in 0..PERCHES {
            let there = self.bears(index);
            acts.deck(index as u32, there.is_none());
            if let (Some((top, _)), Some(deck)) = (there, acts.decks.get_mut(index)) {
                *deck = top - Vec3::Y * self.low(index);
            }
        }
    }
}

impl Cutting {
    /// What of the takes one can have, as long as nobody has taken it.
    fn lend(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let stands = Bay::ALL.map(|bay| self.stands(bay));
        let key = Loan {
            item: KEY,
            pose: tower::key(self.t(Bay::Tower)),
            stands: stands[Bay::Tower as usize],
            leaves: None,
        };
        let t = self.t(Bay::Deck);
        let toy = Loan {
            item: TOY,
            pose: gust::ball(t),
            stands: stands[Bay::Deck as usize],
            leaves: Some(gust::BALL_SPEED),
        };
        if !self.unlocked {
            self.loans.key.step(&key, stands, facts, acts);
        }
        self.loans.toy.step(&toy, stands, facts, acts);
    }

    /// Counts how long somebody has been on the airbed where it has come down, and shows the way it took
    /// once it has lain there for a moment.
    fn comes_down(&mut self, dt: f32) {
        let down = self.stands(Bay::Deck) && (self.t(Bay::Deck) - gust::DOWN).abs() < 0.3;
        let on = down && self.feet.is_some_and(|feet| self.aboard(feet));
        self.waits = if on { self.waits + dt } else { 0.0 };
        let shows = self.t(Bay::Deck) > gust::GUST + 0.6 && self.used[Bay::Deck as usize];
        let to = if down || (shows && self.trail > 0.0) {
            1.0
        } else {
            0.0
        };
        self.trail += (to - self.trail).clamp(-1.2 * dt, 0.45 * dt);
    }

    /// How much of the way that the airbed has come shows in the air.
    pub fn trail(&self) -> f32 {
        self.trail
    }

    /// How hard it blows on the deck.
    pub fn wind(&self) -> f32 {
        ease(gust::wind(self.t(Bay::Deck)), 0.0, 1.0)
    }
}
