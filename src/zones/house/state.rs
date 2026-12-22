//! What happens in the picture house, as pure state: sandbags that weigh something only while there
//! is colour about, the fire shutter on the other end of their rope, the door that is only painted
//! on, the popcorn, and the guests. What later visits add is in `visits.rs`, and who comes to
//! them in `cast.rs`.

mod receive;
mod says;

use relic::prelude::*;

use super::cast::{self, GUESTS, NEAREST, READER};
use super::corn::{self, Corn};
use super::drain::Drain;
use super::lost::{Lost, looks_at};
use super::premiere::{self, Gala, Night};
use super::props::HOOK;
use super::reel::{self, Showing};
use super::relay::Hands;
use super::rig::{BAGS, DISH, DOOR};
use super::toy::Peep;
use super::visits::{Feed, Hang, Leaflet, Pass, TRAY};
use crate::interact::film::{Acts, Drive, Facts, Leak, Machine, Remark, Year};
use crate::zones::guests::Manner;
use says::Lesson;
pub use says::SLOW;

/// Indices of the things, the spots and the puzzle's steps.
pub const BALL: usize = 0;
pub const REEL: usize = 1;
pub const PROGRAMME: usize = 2;
pub const DOORLET: usize = 3;
pub const FLOWER: usize = 4;
/// Both programmes: whenever one is spoilt, somebody has the other.
pub const PROGRAMMES: [usize; 2] = [PROGRAMME, 5];
pub const SPOT_BAGS: usize = 0;
pub const SPOT_DOOR: usize = 1;
pub const SPOT_CORN: usize = 2;
pub const STEP_SHUTTER: usize = 0;
pub const STEP_DOOR: usize = 1;
/// The steps of the later visits. The reel of visit `n` is step `2 * n`.
pub const STEP_HANG: usize = 3;
pub const STEP_CROWD: usize = 5;
pub const STEP_LAST: usize = 6;
/// The dish, the tray of the hoist, and the bare wall.
pub const CRADLE_DISH: usize = 0;
pub const CRADLE_HOIST: usize = 1;
pub const CRADLE_WALL: usize = 2;
/// The programme's door and the one on the screen.
pub const SWAP_DOOR: usize = 0;
/// The way out, and the audience in front of it.
const WAY_OUT: u32 = 0;
const AUDIENCE: u32 = 1;
const MACHINE: u32 = 2;
/// The first of what lies in heaps today, and how many of those there are.
pub const HEAPS: u32 = 3;
pub const HEAP_COUNT: u32 = 3;
/// Three rusty cans in front of the stage.
const CANS: Vec3 = Vec3::new(-1.75, 0.08, -5.2);
/// The flag that is up once the way is open, in both years.
pub const FLAG_OPEN: u32 = 0;

/// How far the colour of the slide reaches that brought the player here: it is of another time.
const SLIDE: Leak = Leak::new(Vec3::new(3.4, 2.2, -7.7), 2.3);

/// How far the shutter stands open by the one bag that was never quite grey.
const AJAR: f32 = 0.05;
/// How fast the shutter gains speed on its way up and down, in door heights per second squared, and how
/// fast it goes up at most: the bags are not much heavier than it is.
const PULL: (f32, f32) = (1.1, 5.2);
const CREEPS: f32 = 0.34;
/// Seconds the bags hesitate for somebody who does not look, and how fast they take on their weight
/// and lose it.
const HESITATES: f32 = 6.0;
const SINKS: (f32, f32) = (2.6, 7.0);
/// The middle of the screen, and the scenes that stay on it: a door in the desert, and what is left
/// of that once somebody has taken the door.
const SCREEN: Vec3 = Vec3::new(0.0, 3.4, -10.2);
const SCENE_DOOR: u8 = reel::STILLS;
const SCENE_GONE: u8 = reel::STILLS + 1;
/// How far up the lamps of the house stay while a new reel is on, and the seconds that takes them.
const DIMMED: (f32, f32) = (0.1, 1.6);
/// How far the colour of a reel reaches, for these are the ones in colour: as it is, over the hats
/// of a few, and in a full house.
const REEL_GLOW: (f32, f32, f32) = (1.3, 1.9, 2.7);
/// The same of the ball while it hangs over the pier on the screen.
const BALL_GLOW: f32 = 0.72;
/// Where it lies.
pub const BALL_LIES: Vec3 = Vec3::new(-1.75, 1.3, -6.75);
/// Seconds without progress until a guest points, and the time between two tips of a hat.
const PATIENCE: f32 = 25.0;
const POLITE: f32 = 7.0;

/// What the rope with the bags does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Rope {
    /// Nothing: they weigh nothing.
    #[default]
    Slack,
    /// They have got their colour, so many seconds ago, and wait for somebody to look.
    Waits(f32),
    /// It pulls.
    Pulls,
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct House {
    /// How much the bags weigh, `0.0..=1.0`.
    pub weight: f32,
    rope: Rope,
    /// How far up the shutter is, `0.0..=1.0`, and how fast it moves.
    pub shutter: f32,
    speed: f32,
    /// How much of the painted door is a real one, and how far that is open.
    pub real: f32,
    pub door: f32,
    /// Seconds of the handle's rattling.
    pub rattle: f32,
    /// The popcorn.
    pub corn: Corn,
    /// The colour of the ball.
    pub drain: Drain,
    /// The reel and the hoist.
    pub feed: Feed,
    /// What lies about, and who picks it up.
    pub lost: Lost,
    /// Where the reel lies about, in this year or the other.
    runaway: Option<Vec3>,
    /// The door out of the film.
    pub hang: Hang,
    /// That door while it is a small one.
    pub peep: Peep,
    /// The programme.
    pub leaflet: Leaflet,
    /// The audience in front of the door.
    pub pass: Pass,
    /// Opening night.
    pub gala: Gala,
    /// Reels that are up in the booth, and whether the door is gone from the screen.
    pub loaded: u8,
    swapped: bool,
    /// What lies in the dish.
    laid: Option<usize>,
    /// Seconds since the last of them was put on.
    fed: f32,
    /// How much the player knows by now of where colour comes from.
    lesson: Lesson,
    /// Whether the way out has been found on this visit.
    found: bool,
    /// Everybody who is ever going to come.
    pub guests: [Manner; GUESTS],
    /// Seconds until the next hat is lifted.
    manners: f32,
    /// Seconds.
    pub time: f32,
    /// The year on show.
    pub year: Year,
    /// Reels brought back.
    pub reels: u8,
    /// Where the ball is, and how much colour it brings.
    pub shine: (Vec3, f32),
}

impl Default for House {
    fn default() -> Self {
        Self {
            weight: 0.0,
            rope: Rope::Slack,
            shutter: AJAR,
            speed: 0.0,
            real: 0.0,
            door: 0.0,
            rattle: 0.0,
            corn: Corn::new(),
            drain: Drain::default(),
            feed: Feed::Empty(9.0),
            lost: Lost::default(),
            runaway: None,
            hang: Hang::Bare,
            peep: Peep::default(),
            leaflet: Leaflet::None,
            pass: Pass::Nobody,
            gala: Gala::default(),
            loaded: 0,
            swapped: false,
            laid: None,
            fed: reel::PREMIERE,
            lesson: Lesson::New,
            found: false,
            guests: cast::everybody(),
            manners: 2.0,
            time: 0.0,
            year: Year::Today,
            reels: 0,
            shine: (Vec3::ZERO, 0.0),
        }
    }
}

impl House {
    /// How much a flower at `at` has opened, `0.0..=1.0`.
    pub fn bloom(&self, at: Vec3) -> f32 {
        let (ball, shine) = self.shine;
        let near = shine * (1.6 - at.distance(ball) / 1.6).clamp(0.0, 1.0);
        near.max(self.gala.night.bloom(at))
    }

    /// How far the handle of the door has shaken to one side, `-1.0..=1.0`.
    pub fn shake(&self) -> f32 {
        // In fits and starts.
        if self.rattle > 0.0 && (self.rattle * 0.9).fract() < 0.55 {
            (self.rattle * 46.0).sin()
        } else {
            0.0
        }
    }

    /// Whether a reel is about that belongs on the hoist.
    pub fn wants_reel(&self) -> bool {
        matches!(
            self.feed,
            Feed::Spilled | Feed::Rolls(_) | Feed::Loose | Feed::Handed(_) | Feed::Kept(_)
        )
    }

    /// How bright the lamp over the hoist is: it blinks while there is a reel to be put there, and
    /// today it has been dead for years.
    pub fn hoist_light(&self) -> f32 {
        if self.year == Year::Today || self.reels == 0 {
            0.0
        } else if self.wants_reel() && (self.time * 0.8).fract() > 0.6 {
            3.0
        } else {
            9.0
        }
    }

    /// Whether the player has yet to find out that colour comes from today.
    fn is_teaching(&self) -> bool {
        self.reels == 0 && !matches!(self.lesson, Lesson::Learnt(_))
    }

    /// Where the booth's lamp has found something: the reel that runs away, or, in both years, the
    /// place where the ball lies in one of them.
    pub fn followed(&self) -> Option<Vec3> {
        if self.is_teaching() {
            return Some(BALL_LIES - Vec3::Y * 0.1);
        }
        let runs = matches!(self.feed, Feed::Rolls(_) | Feed::Loose);
        self.runaway.filter(|_| runs)
    }

    /// What is on the screen: whatever is new first, then the scene that stays, if one does.
    pub fn showing(&self) -> Showing {
        if let Some(last) = self.gala.night.picture() {
            return last;
        }
        let waits = self.reels == 1 && self.loaded == 1 && self.hang == Hang::Bare;
        if waits && !self.is_new() {
            return Showing::Still(if self.swapped { SCENE_GONE } else { SCENE_DOOR });
        }
        Showing::premiere(self.fed, self.loaded)
    }

    /// Whether the scenes are on that nobody has seen since 1936.
    fn is_new(&self) -> bool {
        self.loaded > 0 && self.fed < reel::PREMIERE
    }

    /// How far up the lamps of the house are, `0.0..=1.0`: they go down for what is new.
    pub fn lamps(&self) -> f32 {
        let (low, takes) = DIMMED;
        let into = self.fed.min(reel::PREMIERE - self.fed) / takes;
        let down = if self.is_new() {
            into.clamp(0.0, 1.0)
        } else {
            0.0
        };
        (1.0 + (low - 1.0) * down * down * (3.0 - 2.0 * down)).min(self.gala.lamps())
    }

    /// Whether guest `index` has come by now.
    pub fn is_here(&self, index: usize) -> bool {
        self.year == Year::Film && cast::since(index) <= self.reels
    }

    /// The step that puts the reel of this visit up in the booth.
    fn reel_step(&self) -> usize {
        usize::from(self.reels) * 2
    }

    /// Everything as somebody finds it who comes with `reels` for the first time. `done` are the
    /// steps they have done.
    fn arrive(&mut self, reels: u8, done: u8) {
        let is_done = |step: usize| step < 8 && done & (1 << step) != 0;
        self.reels = reels;
        self.loaded = (1..=3).filter(|k| is_done(k * 2)).count() as u8;
        self.feed = if reels == 0 || is_done(self.reel_step()) {
            Feed::Empty(9.0)
        } else {
            Feed::Due
        };
        self.hang = if reels > 1 || is_done(STEP_HANG) {
            Hang::Up
        } else {
            Hang::Bare
        };
        self.leaflet = Leaflet::None;
        self.lost = Lost::default();
        self.pass = match reels {
            2 if is_done(STEP_CROWD) => Pass::Parted(60.0),
            2 => Pass::Waiting,
            _ => Pass::Nobody,
        };
        self.gala.arrive(reels > 2, is_done(STEP_LAST));
        self.fed = reel::PREMIERE;
        self.lesson = if done == 0 {
            Lesson::New
        } else {
            Lesson::Learnt(0.0)
        };
        self.found = self.is_found(done);
        self.door = f32::from(u8::from(self.found));
        self.rattle = 0.0;
    }

    /// Whether the way out of this visit is found with the steps `done`.
    fn is_found(&self, done: u8) -> bool {
        let all = match self.reels {
            0 => 1 << STEP_DOOR,
            1 => 1 << STEP_HANG,
            2 => 1 << STEP_CROWD | 1 << (2 * 2),
            _ => return false,
        };
        done & all == all
    }

    /// Moves the shutter on the rope of the bags. That is worth seeing: it begins when somebody looks.
    fn haul(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let warm = facts.warm(SPOT_BAGS);
        let looks = looks_at(facts, BAGS, 0.8) || looks_at(facts, DOOR, 0.8);
        self.rope = match self.rope {
            _ if !warm => Rope::Slack,
            Rope::Slack => Rope::Waits(0.0),
            Rope::Waits(t) if looks || t > HESITATES || self.shutter > 0.2 => {
                acts.cue("bags-sink", BAGS, 0.9);
                Rope::Pulls
            }
            Rope::Waits(t) => Rope::Waits(t + dt),
            Rope::Pulls => Rope::Pulls,
        };
        let (to, pace) = if self.rope == Rope::Pulls {
            (1.0, SINKS.0)
        } else {
            (0.0, SINKS.1)
        };
        self.weight += (to - self.weight) * (1.0 - (-pace * dt).exp());
        let up = self.weight > 0.6;
        if up && self.speed <= 0.0 && self.shutter <= AJAR {
            acts.cue("shutter-rises", DOOR + Vec3::Y, 1.0);
        }
        self.speed += if up { PULL.0 } else { -PULL.1 } * dt;
        if up {
            self.speed = self.speed.min(CREEPS);
        }
        self.shutter += self.speed * dt;
        if self.shutter > 1.0 {
            if self.speed > 0.25 {
                acts.cue("shutter-top", DOOR + Vec3::Y, 0.7);
            }
            self.shutter = 1.0;
            self.speed *= -0.22;
        }
        if self.shutter < AJAR {
            if self.speed < -0.4 {
                acts.cue("shutter-slam", DOOR, 1.0);
            }
            self.shutter = AJAR;
            self.speed *= -0.18;
        }
        if self.speed.abs() < 0.12 && (self.shutter <= AJAR || self.shutter >= 1.0) {
            self.speed = 0.0;
        }
    }
}

impl House {
    /// `1.0` on the first visit, which has a door of its own.
    fn first(&self) -> f32 {
        f32::from(u8::from(self.reels == 0))
    }

    /// What only happens once there is a reel.
    fn visit(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let hands = Hands {
            guests: &self.guests,
            reels: self.reels,
            house: if self.reels > 2 {
                &self.gala.house
            } else {
                &[]
            },
        };
        let audience = (!self.gala.night.runs() && !self.is_new()).then_some(&hands);
        let door = self.pass == Pass::Waiting;
        (self.lost).step(dt, facts, acts, audience, (door, self.leaflet.item()));
        if (self.feed).step(dt, facts, acts, &hands, (self.reels, self.lost.still(REEL))) {
            self.loaded = self.reels;
            self.fed = 0.0;
            self.gala.start();
            acts.step(self.reel_step());
            acts.cue("lamps-down", SCREEN, 0.7);
            if self.reels < 3 {
                acts.cue("new-scenes", SCREEN, 0.8);
            }
        }
        self.swapped = facts.swapped.get(SWAP_DOOR) == Some(&true);
        let wanted = self.showing() == Showing::Still(SCENE_DOOR);
        let film = facts.year == Year::Film;
        if self.reels == 1 {
            self.peep.step(dt, facts, acts);
            let palm = self.guests[READER].posture().palm;
            // The guest is only there in the film, and so is what they hold.
            if film {
                self.leaflet.step(wanted, palm, facts, acts);
            }
            if self.hang.step(dt, facts, acts) {
                acts.step(STEP_HANG);
            }
        }
        if self.reels == 2 {
            let busy = self.pass.busy();
            if self.pass.step(dt, facts, acts) {
                acts.step(STEP_CROWD);
            }
            if busy && !self.pass.busy() {
                // It is thrown to the player, and to nobody else.
                self.lost.rest();
            }
        }
        // Each time the door has to be found anew.
        let done = facts.done | acts.steps;
        let coloured = match self.reels {
            0 => true,
            1 => self.hang == Hang::Up,
            _ => done & (1 << STEP_CROWD) != 0,
        };
        acts.drained = u32::from(!coloured) << SPOT_DOOR;
        // Nobody walks through an audience, and nobody appears in the middle of one.
        let crowded = self.pass.crowded() || matches!(self.pass, Pass::Parted(t) if t < 1.2);
        acts.barrier(AUDIENCE, !(film && crowded));
        acts.barrier(MACHINE, !film);
        for heap in 0..HEAP_COUNT {
            acts.barrier(HEAPS + heap, film);
        }
        for line in 0..cast::LINES.len() as u32 {
            acts.barrier(HEAPS + HEAP_COUNT + line, !(film && self.reels > 2));
        }
        // After the first visit nobody is asked to paint the door or the bags.
        acts.absent = if self.reels > 0 {
            1 << SPOT_DOOR | 1 << SPOT_BAGS
        } else {
            0
        };
        let laid = facts.cradled.get(CRADLE_DISH).copied().flatten();
        if laid != self.laid {
            if laid.is_some_and(|item| item != BALL || self.reels > 0) {
                acts.toast = Some("It looks good there. That is all it does");
            }
            self.laid = laid;
        }
        let (low, high) = super::visits::CROWD;
        let among = facts.feet.is_some_and(|feet| {
            feet.x < high.x + 0.35 && feet.x > low.x - 0.35 && feet.z < high.z + 0.35
        });
        acts.refuses = (!film && crowded && among).then_some("Somebody is standing where you are");
        acts.objective = self.says(facts);
        acts.shut = Some(self.shut(facts));
        self.remark(facts, acts);
    }
}

impl Machine for House {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, reels: u8) {
        let is_done = |step: usize| done & (1 << step) != 0;
        if is_done(STEP_SHUTTER) {
            (self.weight, self.shutter, self.speed) = (1.0, 1.0, 0.0);
            self.rope = Rope::Pulls;
        }
        if is_done(STEP_DOOR) {
            self.real = 1.0;
        }
        self.arrive(reels, done);
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.fed += dt;
        self.lesson.step(dt, facts);
        let there = !facts.holds(REEL);
        self.runaway = (facts.items.get(REEL).filter(|_| there)).map(|reel| reel.pose.position);
        self.year = facts.year;
        if facts.reels != self.reels {
            self.arrive(facts.reels, facts.done);
            // What was left lying about has been tidied up.
            for item in [REEL, PROGRAMMES[0], PROGRAMMES[1], DOORLET, FLOWER, BALL] {
                acts.drives.push((item, Drive::Away));
            }
            acts.drives.push((BALL, Drive::Home));
        }
        let there = facts.coloured(BALL) && facts.year == Year::Film;
        if let Some(ball) = facts.items.get(BALL) {
            let to = f32::from(u8::from(there));
            let ease = 1.0 - (-2.4 * dt).exp();
            self.shine = (
                ball.pose.position,
                self.shine.1 + (to - self.shine.1) * ease,
            );
        }
        if facts.year == Year::Film {
            acts.leaks.push(SLIDE);
            if let (reel::BALL_SCENE, ..) = self.showing().scene(self.loaded) {
                acts.leaks.push(Leak::new(reel::BALL_OVER_PIER, BALL_GLOW));
            }
            let reel = (facts.items.get(REEL)).filter(|_| self.reels > 0);
            let here = facts.tints.get(REEL).is_some_and(|t| t.year == Year::Film);
            if let Some(reel) = reel.filter(|_| here && !matches!(self.feed, Feed::Empty(_))) {
                // While it goes from hand to hand it is what everybody looks at.
                let glow = match (self.feed.handed(), self.reels) {
                    (None, _) => REEL_GLOW.0,
                    (Some(_), ..=2) => REEL_GLOW.1,
                    _ => REEL_GLOW.2,
                };
                acts.leaks.push(Leak::new(reel.pose.position, glow));
            }
        }
        // Today a rope that long is long gone, and the shutter stands as the film left it.
        if facts.year == Year::Film {
            let ease = 1.0 - (-7.0 * dt).exp();
            let warmth = facts.warmth.get(SPOT_DOOR).copied().unwrap_or_default();
            self.real += (warmth - self.real) * ease;
            self.haul(dt, facts, acts);
            let heavy = facts.warm(SPOT_CORN);
            let landed = self.corn.step(dt, heavy);
            if landed > 0 {
                acts.cue("popcorn", corn::AT, (landed as f32 * 0.08).min(1.0));
            }
            self.receive(dt, facts);
        }
        self.drain.step(dt, facts, acts);
        self.visit(dt, facts, acts);
        if facts.year == Year::Film && self.gala.night != Night::Ahead {
            let matter = self.matter(facts);
            let relay = self.feed.handed();
            self.gala.step(dt, facts, acts, matter, relay);
        }
        self.found = self.is_found(facts.done | acts.steps);
        let open = self.found && self.shutter > 0.9 && self.hang.size() >= 1.0 - self.first();
        let was = self.door;
        self.door = (self.door + if open { dt / 1.6 } else { -dt / 1.6 }).clamp(0.0, 1.0);
        if was == 0.0 && self.door > 0.0 {
            acts.cue("door-opens", DOOR, 0.9);
        }
        // The handle turns real and rattles while there is colour near and nothing opens yet.
        let real = self.real > 0.5 && (self.reels == 0 || self.reels == 2);
        self.rattle = if real && !open { self.rattle + dt } else { 0.0 };
        acts.way = Some(self.door > 0.7);
        acts.barrier(WAY_OUT, self.door > 0.7);
        acts.flag(FLAG_OPEN, self.door > 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_booth_shows_where_the_ball_lies_until_it_has_been_held() {
        let mut house = House::default();
        assert!(house.followed().is_some());
        house.lesson = Lesson::Learnt(0.0);
        assert_eq!(house.followed(), None);
        house.arrive(2, 0);
        assert_eq!(house.followed(), None);
    }
}
