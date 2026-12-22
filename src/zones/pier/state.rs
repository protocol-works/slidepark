//! What happens on the Pier. The sea is painted on plywood until something of today's falls into it;
//! then the tank fills and a boat comes, and once the lighthouse is lit the plywood turns to waves. From
//! then on the sea is where the moon is, a hand's breadth under it, and the moon can be had for a
//! beach ball.

mod idle;
mod machine;

use relic::prelude::*;

pub use idle::GUESTS;

use super::ferry::{self, Ferry, Passenger};
use super::plan::{
    BOARD, BOARDS, CLOTH, EDGE, FLOOR, HALL, HIGH, HOOK, LAMP, LANTERN, MOON, POT, REEL, REST,
    ROWS, SEAM, SHEET, SUNK, TOWER, ease, landing,
};
use super::side::{Fish, Hat, Reel, Thunder, Wind};
use super::tide::{Pull, Tide, WADES, height};
use crate::interact::film::{Acts, Drive, Facts, Leak, Machine, Year};
use crate::interact::runtime::{Place, ToyState};
use crate::interact::spec::Pose3;
use crate::zones::guests::{Act, Bearing, Manner};

/// The items, by index.
pub const LIFEBUOY: usize = 0;
pub const BEACH_BALL: usize = 1;
pub const PAPER_MOON: usize = 2;
pub const FISH: [usize; 3] = [3, 4, 5];
/// The spots.
pub const LIGHTHOUSE: usize = 0;
/// The toys.
pub const DRUM: usize = 0;
pub const THUNDER: usize = 1;
/// The steps.
pub const STEP_WATER: usize = 0;
pub const STEP_LIGHT: usize = 1;
pub const STEP_MOON: usize = 2;
pub const STEP_TIDE: usize = 3;
pub const STEP_SKY: usize = 4;
/// The barriers after the rows of waves: the wreck of the boat, and what else has fallen down since.
pub const WRECK: u32 = ROWS.len() as u32;
/// The last of the barriers: the crate of the fish, which is there in 1936 only.
pub const FISH_CRATE: u32 = WRECK + 1 + super::waves::FALLEN as u32;
/// The flag that the sky is open.
pub const OPEN: u32 = 0;

/// How fast the water spreads from the lighthouse, and how far it has to.
const FRONT: f32 = 2.1;
const ALL: f32 = 27.0;
/// Seconds the lamp takes to wake, and to look round before it finds the moon.
const WAKES: f32 = 1.6;
const LOOKS: f32 = 6.5;
/// Seconds the moon flies to the horizon.
pub const FLIGHT: f32 = 1.7;
/// Seconds until the water comes up, and until the tank is full.
const RISES: f32 = 3.4;
const FULL: f32 = 8.2;
/// How deep a film of water is.
pub const DRY: f32 = FLOOR + 0.015;
/// Where what is not there is kept.
const NOWHERE: f32 = -60.0;
/// Where the boat and the boards are while they are not there: well under the tank.
const STOWED: Vec3 = Vec3::new(0.0, SUNK - 1.0, 0.0);
/// How fast a floor that is no longer there sets down whoever stands on it, in metres a second.
const LOWERS: f32 = 3.5;

/// What the sea is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Sea {
    /// Plywood, but for a puddle.
    #[default]
    Painted,
    /// Water has been running from there for so many seconds: over the floor first, then up between
    /// the plywood.
    Flood(Vec3, f32),
    /// The plywood has gone, as far as this from the lighthouse.
    Real(f32),
}

/// The lamp of the lighthouse.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Lamp {
    /// A yellow disc of paint.
    #[default]
    Painted,
    /// Catching, for so many seconds.
    Waking(f32),
    /// Its beam goes over the sea, for so many seconds.
    Looking(f32),
    /// Its beam rests on what matters.
    Resting,
}

/// The sky.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Sky {
    /// Canvas.
    #[default]
    Whole,
    /// The moon is on its way there from somewhere, for so many seconds.
    Struck(Vec3, f32),
    /// Torn, for so many seconds.
    Torn(f32),
}

/// Everything that happens here.
#[derive(Clone, Debug)]
pub struct Pier {
    pub year: Year,
    pub time: f32,
    pub sea: Sea,
    pub tide: Tide,
    pub ferry: Ferry,
    pub lamp: Lamp,
    /// Where its beam ends.
    pub aim: Vec3,
    /// How brightly the painted lamp flickers when colour comes near.
    pub flicker: f32,
    pub sky: Sky,
    /// How far the canvas swings from something that hit it.
    pub ripple: f32,
    /// How far up each of the boards on the path of the moon has come.
    pub boards: [f32; 3],
    /// Round pools of water in the painted sea: middle and radius.
    pub pools: [(Vec3, f32); 3],
    pub wind: Wind,
    /// The lost reel.
    pub reel: Reel,
    pub thunder: Thunder,
    pub fish: [Fish; 3],
    pub guests: [Manner; 3],
    /// Whether the moon on the wire is a beach ball now.
    pub swapped: bool,
    /// Where the small moon is, and how much of it there is to be seen.
    pub moon: Vec3,
    pub moon_there: f32,
    /// Where the moon was a moment ago, and for how long nobody has held it.
    toss: Option<(Vec3, f32)>,
    /// Seconds something of today's has been lying on the painted sea.
    lying: f32,
    /// The last landing the sea came up to.
    mark: usize,
    /// How far the crank of the wind machine has been turned, in quarters.
    cranked: f32,
    /// The floors that move: the boat, the boards and the one to wade on.
    floors: [Vec3; 3],
    /// By item: where it has been lying, and for how long.
    perched: [(Vec3, f32); 6],
}

/// How far a film of water has run after `t` seconds.
pub fn ran(t: f32) -> f32 {
    0.5 * t + 0.62 * t * t
}

/// How high the water stands after `t` seconds.
fn risen(t: f32) -> f32 {
    DRY + (REST - DRY) * ease(RISES, FULL, t)
}

/// Lower than this a thing lies on the painted sea, even on the crest of a wave of it.
const CRESTS: f32 = 0.6;
/// The bridge, less a step.
const BRIDGE_TOP: f32 = 4.0;

/// How the lifebuoy hangs.
pub fn hung() -> Pose3 {
    Pose3::new(HOOK, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
}

impl Default for Pier {
    fn default() -> Self {
        Self {
            year: Year::Today,
            time: 0.0,
            sea: Sea::Painted,
            tide: Tide {
                level: DRY,
                speed: 0.0,
            },
            ferry: Ferry::default(),
            lamp: Lamp::Painted,
            aim: MOON,
            flicker: 0.0,
            sky: Sky::Whole,
            ripple: 0.0,
            boards: [0.0; 3],
            pools: [(POT, 0.8), (Vec3::ZERO, 0.0), (Vec3::ZERO, 0.0)],
            wind: Wind::default(),
            reel: Reel::Lying,
            thunder: Thunder::default(),
            fish: [Fish::Flat; 3],
            guests: GUESTS.map(|(at, yaw)| Manner::new(at, yaw, Bearing::Standing)),
            swapped: false,
            moon: MOON,
            moon_there: 0.0,
            toss: None,
            lying: 0.0,
            mark: 0,
            cranked: 0.0,
            floors: [STOWED, STOWED, Vec3::Y * SUNK],
            perched: [(Vec3::ZERO, 0.0); 6],
        }
    }
}

/// How far a point of the sea is from the lighthouse.
pub fn from_tower(x: f32, z: f32) -> f32 {
    Vec2::new(x - TOWER.x, z - TOWER.z).length()
}

impl Pier {
    /// Whether the sky is open.
    pub fn through(&self) -> bool {
        matches!(self.sky, Sky::Torn(_))
    }

    /// How far the water has spread from the lighthouse.
    pub fn front(&self) -> f32 {
        match self.sea {
            Sea::Real(front) => front,
            _ => 0.0,
        }
    }

    /// How far the plywood at `(x, z)` is tipped by the first wave and how far it has gone under,
    /// each `0.0..=1.0`.
    pub fn sunk(&self, x: f32, z: f32) -> (f32, f32) {
        let front = self.front();
        if front <= 0.0 {
            return (0.0, 0.0);
        }
        let far = from_tower(x, z);
        let tips = ease(far - 1.3, far + 0.1, front);
        (tips, ease(far - 0.1, far + 1.5, front))
    }

    /// How brightly the lamp burns.
    pub fn light(&self) -> f32 {
        match self.lamp {
            Lamp::Painted => 0.0,
            // It catches, goes out again and catches.
            Lamp::Waking(t) => {
                let k = t / WAKES;
                (k * k + 0.5 * (k * 23.0).sin() * (1.0 - k)).clamp(0.0, 1.0)
            }
            Lamp::Looking(_) | Lamp::Resting => 1.0,
        }
    }

    /// Where the sea lifts something that stood at `at` and has `draught` of itself under water.
    pub fn lifted(&self, at: Vec3, draught: f32) -> Vec3 {
        let over = self.tide.level - at.y - draught;
        let bob = 0.03 * (self.time * 1.3 + at.x).sin() * ease(0.0, 0.3, over);
        at + Vec3::Y * (over.max(0.0) + bob)
    }

    /// Where the raft of guest `index` is, and how far it is afloat.
    pub fn raft(&self, index: usize) -> (Vec3, f32) {
        let (home, _) = GUESTS[index % GUESTS.len()];
        let at = self.lifted(home, 0.08);
        (at, ease(0.0, 0.3, at.y - home.y))
    }

    /// Where the pot of paint is: it floats.
    pub fn pot(&self) -> Vec3 {
        self.lifted(POT.with_y(FLOOR), 0.12)
    }

    /// Which board somebody at `feet` stands on.
    fn on_board(&self, feet: Vec3) -> bool {
        (0..BOARDS.len()).any(|index| {
            let off = feet - self.board(index);
            self.boards[index] > 0.9
                && off.x.abs() < BOARD.x + 0.1
                && off.z.abs() < BOARD.y + 0.1
                && off.y > -0.3
                && off.y < 1.2
        })
    }

    /// Where the middle of the top of board `index` is.
    pub fn board(&self, index: usize) -> Vec3 {
        let up = self.boards[index];
        let bob = 0.012 * (self.time * 1.1).sin();
        let y = self.tide.level + 0.1 + bob - (1.0 - up) * 1.0;
        Vec3::new(BOARDS[index].x, y, BOARDS[index].y)
    }

    /// The step the player is at.
    fn at(facts: &Facts<'_>) -> usize {
        (0..=STEP_SKY).find(|s| !facts.is_done(*s)).unwrap_or(5)
    }

    fn spread(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        // Something of today's on the painted sea.
        let lies = [LIFEBUOY, BEACH_BALL].into_iter().find(|index| {
            let state = &facts.items[*index];
            let at = state.pose.position;
            film && facts.coloured(*index)
                && matches!(state.place, Place::Loose(_))
                && at.y < CRESTS
                && at.x.abs() < HALL
                && at.z < EDGE
                && at.z > CLOTH
        });
        for (index, item) in [LIFEBUOY, BEACH_BALL].into_iter().enumerate() {
            let state = &facts.items[item];
            let (mid, r) = &mut self.pools[index + 1];
            let there = film
                && facts.coloured(item)
                && state.pose.position.y < REST + 0.45
                && !matches!(state.place, Place::Away);
            if there {
                *mid = state.pose.position;
            }
            let to = if there { 1.75 } else { 0.0 };
            *r += (to - *r) * (1.0 - (-2.0 * dt).exp());
        }
        self.lying = if lies.is_some() { self.lying + dt } else { 0.0 };
        if let Some(index) = lies.filter(|_| self.lying > 0.35 && self.sea == Sea::Painted) {
            let at = facts.items[index].pose.position;
            self.sea = Sea::Flood(at, 0.0);
            acts.step(STEP_WATER);
            acts.cue("pier-wet", at, 1.0);
        }
        if self.sea != Sea::Painted && !self.ferry.afloat() && self.tide.level > REST - 0.3 {
            self.ferry.call();
            acts.cue("pier-boat-bell", self.ferry.deck(REST), 0.8);
        }
        if facts.is_done(STEP_LIGHT) && self.lamp == Lamp::Painted {
            self.lamp = Lamp::Waking(0.0);
            acts.cue("pier-lamp-catches", LAMP, 1.0);
        }
        self.lamp = match self.lamp {
            Lamp::Waking(t) if t >= WAKES => {
                self.aim = Vec3::new(1.5, REST, 0.5);
                acts.cue("pier-sea-turns", TOWER, 1.0);
                Lamp::Looking(0.0)
            }
            Lamp::Waking(t) => Lamp::Waking(t + dt),
            Lamp::Looking(t) if t >= LOOKS => Lamp::Resting,
            Lamp::Looking(t) => Lamp::Looking(t + dt),
            other => other,
        };
        self.sea = match self.sea {
            Sea::Painted => Sea::Painted,
            Sea::Flood(_, t)
                if t > FULL && matches!(self.lamp, Lamp::Looking(_) | Lamp::Resting) =>
            {
                Sea::Real(1.5)
            }
            Sea::Flood(from, t) => Sea::Flood(from, (t + dt).min(2.0 * FULL)),
            Sea::Real(front) => Sea::Real((front + FRONT * dt).min(ALL)),
        };
        let to = match self.lamp {
            Lamp::Looking(t) => {
                // Out over the water, along the jetty and back, and up.
                let turn = 0.55 - 3.6 * ease(0.0, LOOKS * 0.8, t);
                TOWER + Vec3::new(turn.sin() * 7.0, REST, turn.cos() * 9.0)
            }
            _ if self.swapped || self.through() => SEAM,
            _ => MOON,
        };
        self.aim = self.aim.lerp(to, 1.0 - (-2.2 * dt).exp());
        for (index, up) in self.boards.iter_mut().enumerate() {
            let far = from_tower(BOARDS[index].x, BOARDS[index].y);
            if self.sea != Sea::Painted && self.lamp == Lamp::Resting && far > 0.0 {
                *up = (*up + dt * 0.5 / (1.0 + index as f32)).min(1.0);
            }
        }
        let near = facts.warmth.get(LIGHTHOUSE).copied().unwrap_or_default();
        let to = if self.lamp == Lamp::Painted {
            near
        } else {
            0.0
        };
        self.flicker += (to - self.flicker) * (1.0 - (-6.0 * dt).exp());
    }

    /// Where the player is, as far as the boat is concerned.
    fn passenger(&self, facts: &Facts<'_>) -> Passenger {
        match facts.feet {
            Some(feet) if facts.year == Year::Film => {
                if self.ferry.carries(feet, self.tide.level) {
                    Passenger::Aboard
                } else if feet.y < -0.25 || feet.y < self.tide.level - 0.5 * WADES {
                    Passenger::Wading(Vec2::new(feet.x, feet.z))
                } else {
                    Passenger::At(ferry::bank(feet))
                }
            }
            _ => Passenger::Gone,
        }
    }

    /// The moon, and the sea after it.
    fn follow(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        let at = moon.pose.position;
        let grey = facts.tints.get(PAPER_MOON).is_some_and(|t| !t.colour);
        let held = moon.is_held();
        self.moon = at;
        self.moon_there = f32::from(u8::from(!moon.gone()));
        // It is thrown when it leaves a hand with some speed.
        self.toss = match (self.toss, moon.place) {
            (_, Place::Held) => Some((at, 0.0)),
            (Some((was, t)), Place::Loose(_)) if t < 0.6 && self.sky == Sky::Whole => {
                let speed = (at - was) / dt;
                let way = (SEAM - at).normalize_or(Vec3::NEG_Z);
                let straight = speed.normalize_or_zero().with_y(0.0).dot(way.with_y(0.0));
                let near = facts.is_done(STEP_TIDE) && facts.year == Year::Film;
                if near && t > 0.0 && speed.length() > 2.2 && straight > 0.82 {
                    self.sky = Sky::Struck(at, 0.0);
                    acts.cue("pier-moon-flies", at, 1.0);
                }
                Some((at, t + dt))
            }
            _ => None,
        };
        if facts.struck == Some(0) {
            if facts.is_done(STEP_TIDE)
                && self.sky == Sky::Whole
                && matches!(moon.place, Place::Loose(_))
                && at.distance(SEAM) < 2.5
            {
                self.sky = Sky::Struck(at, 0.0);
            } else if self.sky == Sky::Whole {
                self.ripple = 1.0;
                acts.cue("pier-canvas", SEAM, 0.8);
            }
        }
        self.ripple *= (-0.8 * dt).exp();
        self.sky = match self.sky {
            Sky::Whole => Sky::Whole,
            Sky::Struck(from, t) if t < FLIGHT => {
                let pose = Pose3::new(flight(from, t / FLIGHT), moon.pose.rotation);
                acts.drives.push((PAPER_MOON, Drive::To(pose)));
                Sky::Struck(from, t + dt)
            }
            Sky::Struck(..) => {
                acts.drives.push((PAPER_MOON, Drive::Away));
                acts.step(STEP_SKY);
                acts.cue("pier-sky-tears", SEAM, 1.0);
                acts.cue("pier-surge", SEAM, 1.0);
                Sky::Torn(0.0)
            }
            Sky::Torn(t) => Sky::Torn(t + dt),
        };

        let who = self.passenger(facts);
        let feet = facts.feet.unwrap_or(Vec3::Y * 20.0);
        let afloat = who == Passenger::Aboard || (facts.year == Year::Film && self.on_board(feet));
        // Once the boat is off to the bridge the sea sees it there, however the moon is held.
        let along =
            who == Passenger::Aboard && self.ferry.carries(at - Vec3::Y * 0.6, self.tide.level);
        let bound = self.ferry.for_bridge() && self.swapped && along;
        let pull = if self.through() || bound {
            Pull::Through
        } else if !matches!(self.sea, Sea::Real(_)) || matches!(moon.place, Place::Away) {
            Pull::None
        } else if held && afloat {
            Pull::Afloat(feet.y, at.y)
        } else {
            Pull::Moon(height(at, grey || held))
        };
        let floor = (!afloat).then_some(feet.y);
        match self.sea {
            Sea::Painted => self.tide.fill(dt, DRY),
            Sea::Flood(_, t) => self.tide.fill(dt, risen(t)),
            Sea::Real(_) => self.tide.step(dt, pull, floor),
        }
        let level = self.tide.level;
        if held && self.swapped && level > HIGH - 0.35 {
            acts.step(STEP_TIDE);
        }
        // A splash at every landing it comes up to.
        let mark = (1..4).filter(|m| level > landing(*m).y - 0.4).count();
        if mark != self.mark {
            if mark > self.mark {
                acts.cue("pier-tide", landing(mark), 0.8);
            }
            self.mark = mark;
        }
        if let Passenger::Wading(at) = who
            && facts.year != self.year
        {
            self.ferry.clear(at);
        }
        self.ferry.step(dt, level, who, self.through());
        self.ferry
            .strain(dt, self.time, self.tide.speed, who == Passenger::Aboard);
        self.reel = match self.reel {
            Reel::Lying
                if self.through()
                    && facts
                        .feet
                        .is_some_and(|f| f.z < CLOTH - 0.5 && f.y > BRIDGE_TOP) =>
            {
                acts.cue("pier-reel", REEL, 0.9);
                Reel::Rolling(0.0)
            }
            Reel::Rolling(t) => Reel::Rolling(t + dt),
            Reel::Lying => Reel::Lying,
        };
        let wades = matches!(who, Passenger::Wading(_)) && feet.y > FLOOR + 0.15;
        acts.refuses = (afloat || wades).then_some("There is nothing to stand on today");
    }

    /// Where the room has colour besides what was given some.
    fn glow(&self, acts: &mut Acts) {
        // The pot of paint never went grey, nor did what it stands in.
        acts.leaks
            .push(Leak::new(self.pot() + Vec3::Y * 0.16, 1.05));
        if self.ferry.afloat() {
            acts.leaks
                .push(Leak::new(self.ferry.deck(self.tide.level), 2.1));
        }
        match self.sea {
            Sea::Real(front) if front < ALL => {
                // The colour runs up the lighthouse and out with the first wave.
                let up = ease(0.0, 6.0, front) * LAMP.y;
                let fade = 1.0 - ease(ALL * 0.6, ALL, front);
                acts.leaks.push(Leak::new(TOWER + Vec3::Y * up, 3.2));
                let way = Vec3::new(-0.55, 0.0, 0.83);
                let at = (TOWER + way * front).with_y(self.tide.level);
                acts.leaks.push(Leak::new(at, 3.4).with_strength(fade));
            }
            Sea::Real(_) => acts.leaks.push(Leak::new(LAMP, 2.6)),
            _ => {}
        }
        if let Sky::Torn(t) = self.sky {
            let k = ease(0.0, 1.6, t);
            acts.leaks
                .push(Leak::new(SEAM - Vec3::Z * 1.5, 1.0 + 4.6 * k).with_strength(k));
        }
    }
}

/// Where the moon is on its way from `from` to the horizon.
pub fn flight(from: Vec3, k: f32) -> Vec3 {
    let k = k.clamp(0.0, 1.0);
    let on = k * (0.55 + 0.45 * k);
    from.lerp(SEAM + Vec3::Z * 0.2, on) + Vec3::Y * (0.9 * (k * std::f32::consts::PI).sin())
}
