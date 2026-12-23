//! What the hands on the three wheels do to the three takes, and what the takes do to whoever climbs
//! about in them: time that stands still bears them, and lets them down gently when it goes on.

mod loans;
mod reel;
mod sounds;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{Bay, HUBS, LEDGE, LEDGE_AT, TOP_AT, WAY_OUT, ease};
use super::take::{self, CLOTS, POOL, RIM, WIDE};
use super::{gust, tower};
use crate::interact::film::{Acts, Drive, Facts, Machine, Remark, Story, Year};
use crate::interact::runtime::ToyState;
use crate::player::{Footing, RADIUS};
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
/// Seconds of a take that go by in one with the diamond on, backwards.
const DIAMOND: f32 = 0.8;
/// How much somebody weighs who was let down, against how much they weigh otherwise.
const FLOATS: f32 = 0.14;
/// How far what bears somebody gives under a foot, and how fast.
const GIVES: f32 = 0.045;
/// What hangs in the wind gives less, so that the next one is still a step.
const GIVES_IN_WIND: f32 = 0.02;
const SOFT: f32 = 13.0;
/// How much water there has to be in the slide.
const ENOUGH: f32 = 0.5;

/// Whoever is in the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hold {
    /// They stand, walk and jump as anywhere.
    #[default]
    Firm,
    /// Time went on under them, and they sink as what bore them does; how low they were last, and for
    /// how many seconds they have not got any lower.
    LetDown(f32, f32),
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

    /// How far time has set in `bay`, `0.0..=1.0`: for the looks of it only.
    pub fn set(&self, bay: Bay) -> f32 {
        self.reels[bay as usize].set()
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

    /// How near the eyes of whoever is in the room are to `at`.
    pub fn near(&self, at: Vec3) -> f32 {
        const EYE: f32 = 1.62;
        let eye = self.feet.map(|feet| feet + Vec3::Y * EYE);
        eye.map_or(f32::INFINITY, |eye| eye.distance(at))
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
        let own = if facts.year == Year::Beside {
            -DIAMOND * dt
        } else {
            0.0
        };
        let mut hands = [0.0; 3];
        for (index, hand) in hands.iter_mut().enumerate() {
            let turns = facts.toys.get(index).map_or(0.0, ToyState::turns);
            *hand = self.reels[index].moved(turns) * ROUND;
            if hand.abs() > 1e-5 {
                self.used[index] = true;
            }
        }
        // Whoever cuts the film goes to and fro until somebody comes.
        self.editor = match self.editor {
            Editor::Looks(since) => {
                let near = facts
                    .feet
                    .is_some_and(|feet| feet.distance(HUBS[0].with_y(0.0)) < 6.5);
                if near || self.used[0] || own != 0.0 {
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
        std::array::from_fn(|index| {
            let bay = Bay::ALL[index];
            self.reels[index].step(dt, hands[index], own, bay.moments())
        })
    }

    /// Whether `feet` are where only what hangs there would bear them.
    fn over_nothing(feet: Vec3) -> Option<Bay> {
        let reach = RADIUS * 0.5;
        let (low, high) = (POOL.0 + reach, POOL.1 - reach);
        let pool = feet.x > low.x && feet.x < high.x && feet.z > low.z && feet.z < high.z;
        if pool && feet.y > 0.05 - take::DEEP {
            return Some(Bay::Pool);
        }
        let (low, high) = LEDGE_AT;
        let deck = feet.x > low.x && feet.x < TOP_AT.0.x && feet.z > low.y && feet.z < high.y;
        (deck && feet.y > LEDGE + 0.05).then_some(Bay::Deck)
    }

    /// Lets down gently whoever stands on what gives way.
    fn let_down(&mut self, dt: f32) {
        self.hold = match (self.hold, self.feet) {
            (_, None) => Hold::Firm,
            (Hold::Firm, Some(feet)) => match Self::over_nothing(feet) {
                Some(bay) if !self.stands(bay) => Hold::LetDown(feet.y, 0.0),
                _ => Hold::Firm,
            },
            (Hold::LetDown(low, rests), Some(feet)) => {
                let sinks = feet.y < low - 0.02 * dt;
                let rests = if sinks { 0.0 } else { rests + dt };
                if Self::over_nothing(feet).is_none() || rests > 0.12 {
                    Hold::Firm
                } else {
                    Hold::LetDown(feet.y, rests)
                }
            }
        };
    }

    /// What somebody at `feet` stands on of all that hangs there.
    fn stood_on(&self, feet: Vec3) -> Option<usize> {
        let over = |index: usize| {
            let bay = bay_of(index);
            if !self.stands(bay) {
                return None;
            }
            let (top, wide) = perch(index, self.t(bay))?;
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
                    1 | 5 => "cutting-note-2",
                    2 | 6 | 9 => "cutting-note-3",
                    3 | BALL | 10 => "cutting-note-4",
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

    /// The way out: its chain, its water, and what is said of them.
    fn way(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if !self.unlocked && facts.cradled.first() == Some(&Some(KEY)) {
            self.unlocked = true;
            acts.cue("cutting-chain", tower::PADLOCK, 0.9);
        }
        if self.unlocked {
            self.dropped = (self.dropped + dt / 0.7).min(1.0);
            // The key stays in the lock, and goes down with it.
            let key = tower::locked(self.chain());
            acts.drives.push((KEY, Drive::To(key)));
        }
        let open = self.chain() > 0.6;
        let wet = tower::water(self.t(Bay::Tower)) > ENOUGH;
        acts.barrier(CHAIN, open);
        acts.way = Some(open && wet);
        acts.shut = Some(match (open, wet) {
            (false, true) => "There is a chain across it",
            (false, false) => "Dry, and there is a chain across it",
            _ => "Dry. It ran earlier",
        });
        let kept = self.loans.key.is_kept();
        acts.objective = Some(match (open, wet, kept) {
            (true, true, _) => "The slide is open.",
            (true, false, _) => "The slide ran earlier.",
            (false, _, true) => "A key, and a chain up by the slide.",
            _ if self.used == [false; 3] => "The way out is up in the picture.",
            _ => "Somebody had a key to that chain.",
        });
        if !open {
            acts.remarks.push(Remark {
                of: "chain",
                says: "Locked. Somebody took it off before they went home",
                at: tower::PADLOCK,
                radius: 0.55,
                reach: 9.0,
            });
        } else if !wet {
            acts.remarks.push(Remark {
                of: "slide",
                says: "Dry. It ran earlier",
                at: WAY_OUT + Vec3::new(0.0, 0.9, -0.2),
                radius: 0.8,
                reach: 9.0,
            });
        }
        acts.remarks.push(Remark {
            of: "steps",
            says: "The rest of them is off the picture",
            at: super::slide::STAIRS,
            radius: 0.7,
            reach: 9.0,
        });
    }
}

impl Machine for Cutting {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, _story: Story) {
        *self = Self::default();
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
            sounds::hear(self, was, speeds, acts);
        }
        // The room wakes up with every wheel, and altogether once somebody is up there.
        let up = self.feet.is_some_and(|feet| feet.y > LEDGE - 0.1);
        let wants = self.used.iter().filter(|used| **used).count() as f32 * 0.26;
        let wants = if up { 1.0 } else { wants }.max(self.awake);
        self.awake += (wants - self.awake).clamp(0.0, 0.22 * dt);

        let away = match self.editor {
            Editor::Looks(_) => None,
            Editor::Leaves(since) => Some(since),
        };
        let open = acts.way == Some(true);
        let turned = self.wheel(Bay::Pool);
        super::cast::direct(&mut self.cutter, away, turned, open, dt);

        self.let_down(dt);
        acts.footing = match self.hold {
            Hold::Firm => Footing::default(),
            Hold::LetDown(..) => Footing::air(FLOATS),
        };
        self.give(dt, acts);
        self.lend(facts, acts);
        self.way(dt, facts, acts);

        // What bears them, and where.
        acts.barrier(SURFACE, !self.stands(Bay::Pool));
        for index in 0..PERCHES {
            let bay = bay_of(index);
            let there = perch(index, self.t(bay)).filter(|_| self.stands(bay));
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

    /// How hard it blows on the deck.
    pub fn wind(&self) -> f32 {
        ease(gust::wind(self.t(Bay::Deck)), 0.0, 1.0)
    }
}
