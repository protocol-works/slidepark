//! What happens on the Pier. The sea is painted on plywood until something of today's falls into it;
//! then the tank fills and a boat comes, and once the lighthouse is lit the plywood turns to waves. From
//! then on the sea is where the moon is, a hand's breadth under it, and the moon can be had for a
//! beach ball.

mod catch;
mod climb;
mod hits;
mod idle;
mod machine;
mod moon;
mod need;
mod rest;
mod wash;

use relic::prelude::*;

pub use catch::GENTLEMAN;
#[cfg(test)]
pub use catch::HIS_HAND;
pub use idle::GUESTS;
pub use moon::flight;
pub use need::{Colour, Double, HIGH_WATER, Need, SEEKS};

use super::ferry::{self, Ferry, Passenger};
use super::paint::Paint;
use super::plan::{
    BOARD, BOARDS, CLOTH, EDGE, FLOOR, HALL, HIGH, HOOK, JETTY, LAMP, MOON, MOON_RADIUS, POT, REEL,
    REST, ROWS, SEAM, SHEET, SUNK, TOWER, ease, landing,
};
use super::side::{Fish, Hat, Reel, Thunder, Wind};
use super::tide::{Pull, Tide, UNDER, WADES, WASH, height};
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
pub const PAINT: usize = 2;
/// The steps.
pub const STEP_WATER: usize = 0;
pub const STEP_LIGHT: usize = 1;
pub const STEP_MOON: usize = 2;
pub const STEP_TIDE: usize = 3;
pub const STEP_SKY: usize = 4;
/// The barriers after the rows of waves: the wreck of the boat, and what else has fallen down since.
pub const WRECK: u32 = ROWS.len() as u32;
/// The crate of the fish, which is there in 1936 only.
pub const FISH_CRATE: u32 = WRECK + 1 + super::waves::FALLEN as u32;
/// The last of the barriers: the rope across the open end of the top landing.
pub const GATE: u32 = FISH_CRATE + 1;
/// The flag that the sky is open.
pub const OPEN: u32 = 0;

/// How fast the water spreads from the lighthouse, and how far it has to.
const FRONT: f32 = 2.1;
const ALL: f32 = 27.0;
/// Seconds the lamp takes to wake, and to look round before it finds the moon.
const WAKES: f32 = 1.6;
const LOOKS: f32 = 6.5;
/// Seconds the moon flies to the seam.
pub const FLIGHT: f32 = 1.7;
/// Seconds until the water comes up, and until the tank is full.
const RISES: f32 = 1.7;
const FULL: f32 = 6.6;
/// Seconds the shock of it goes through the hall, and seconds and metres the colour runs ahead of the
/// water before it drains away again.
const SHOCK: f32 = 5.5;
const FLUSH: (f32, f32, f32) = (1.9, 5.2, 15.0);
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
    /// How hard something hit the canvas, and how far the seam gapes from that or from a push.
    ripple: f32,
    gape: f32,
    /// How far the seam shows, `0.0..=1.0`: it is nothing to look at until there is a moon for it.
    pub shows: f32,
    /// Where the moon went through the sky, and seconds since then.
    pub fell: Option<(Vec3, f32)>,
    /// How far up each of the boards on the path of the moon has come.
    pub boards: [f32; BOARDS.len()],
    pub wind: Wind,
    /// The lost reel.
    pub reel: Reel,
    pub thunder: Thunder,
    pub fish: [Fish; 3],
    /// Where a fish went into the water last, and seconds since then.
    pub splash: (Vec3, f32),
    pub guests: [Manner; 3],
    /// The paint that is about.
    pub paint: Paint,
    /// How far the rope at the top landing is out of the way, `0.0..=1.0`.
    pub gate: f32,
    /// Whether the moon on the wire is a beach ball now.
    pub swapped: bool,
    /// Where the small moon is, and how much of it there is to be seen.
    pub moon: Vec3,
    pub moon_there: f32,
    /// Who walks about with it or looks at it from somewhere, and the way from them past it.
    pub led: (Vec2, Vec2),
    /// How high the sea has been: what it wetted dries slowly.
    pub wet: f32,
    /// Where the moon was a moment ago, and for how long nobody has held it.
    toss: Option<(Vec3, f32)>,
    /// Seconds something of today's has been lying on the painted sea.
    lying: f32,
    /// The last landing the sea came up to.
    mark: usize,
    /// How far the crank of the wind machine has been turned, in quarters.
    cranked: f32,
    /// What the gentleman on the jetty is about.
    caught: catch::Caught,
    /// Where the player stands, for him to throw it to.
    stands: Vec3,
    /// Whether the boat has been noticed.
    hail: catch::Hail,
    /// How the things of today fly.
    flown: [hits::Flown; 2],
    /// Where something hit the lighthouse and left its colour, and seconds since then.
    hit: Option<(Vec3, f32)>,
    /// How far the water lifts somebody who wants to get out of it.
    lift: f32,
    /// Where the moon has been put down, to stay there.
    rests: Option<rest::Rest>,
    /// How far under the moon the sea stays for the sake of whoever stands down there.
    waits: f32,
    /// How high the sea has stood since it last rose.
    crest: f32,
    /// Seconds the boat has been calling from the top of the lighthouse.
    calls: f32,
    /// Seconds since the sky held against the moon.
    held_out: f32,
    /// What is asked now, and seconds since that was first said.
    asks: (&'static str, f32),
    /// The objective as it was last said, seconds since the moon left a hand, and seconds since the sky
    /// held against it.
    voice: need::Voice,
    /// What the sea has washed off, and what floats in it.
    pub wash: wash::Wash,
    /// What need not be said twice.
    told: rest::Told,
    /// The floors that move: the boat, the boards and the one to wade on.
    floors: [Vec3; 3],
    /// By item: where it has been lying, and for how long.
    perched: [(Vec3, f32); 6],
}

/// How far a film of water has run after `t` seconds.
pub fn ran(t: f32) -> f32 {
    1.3 * t + 1.25 * t * t
}

/// How high the water stands after `t` seconds.
fn risen(t: f32) -> f32 {
    DRY + (REST - DRY) * ease(RISES, FULL, t)
}

/// The two rounds of colour that hold all of the lighthouse: how high they are, and how wide.
const STAYS: (f32, f32, f32) = (1.35, 5.1, 4.7);
/// How fast what the sea has wetted dries, in metres of height a second.
const DRIES: f32 = 0.045;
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
            gape: 0.0,
            shows: 0.0,
            fell: None,
            boards: [0.0; BOARDS.len()],
            wind: Wind::default(),
            reel: Reel::Lying,
            thunder: Thunder::default(),
            fish: [Fish::Flat; 3],
            splash: (POT, 60.0),
            guests: GUESTS.map(|(at, yaw)| Manner::new(at, yaw, Bearing::Standing)),
            paint: Paint::default(),
            gate: 0.0,
            caught: catch::Caught::default(),
            stands: Vec3::ZERO,
            hail: catch::Hail::default(),
            flown: Default::default(),
            hit: None,
            lift: 0.0,
            rests: None,
            waits: 0.0,
            crest: REST,
            calls: 0.0,
            held_out: 60.0,
            asks: ("", 0.0),
            told: rest::Told::default(),
            voice: need::Voice::default(),
            wash: wash::Wash::default(),
            swapped: false,
            moon: MOON,
            moon_there: 0.0,
            led: (Vec2::ZERO, Vec2::NEG_Y),
            wet: DRY,
            toss: None,
            lying: 0.0,
            mark: 0,
            cranked: 0.0,
            floors: [STOWED, STOWED, Vec3::Y * SUNK],
            perched: [(Vec3::ZERO, 0.0); 6],
        }
    }
}

/// Whether something at `at` lies on the jetty, and not on the sea.
fn on_jetty(at: Vec3) -> bool {
    at.x > JETTY.0 && at.x < JETTY.1 && at.z > JETTY.2 && at.y > -0.1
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

    /// How hard the first water knocks against everything, `0.0..=1.0`.
    pub fn knocks(&self) -> f32 {
        match self.sea {
            Sea::Flood(_, t) if t < SHOCK => ease(0.0, 0.25, t) * (1.0 - t / SHOCK).powf(1.3),
            _ => 0.0,
        }
    }

    /// The colour of what fell in runs through the whole sea, before the grey has it back.
    pub fn flush(&self) -> Option<Leak> {
        match self.sea {
            Sea::Flood(at, t) if t < FLUSH.1 => {
                let far = 1.9 + (FLUSH.2 - 1.9) * ease(0.0, FLUSH.0, t);
                Some(Leak::new(at, far).with_strength(1.0 - ease(FLUSH.0, FLUSH.1, t)))
            }
            _ => None,
        }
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

    /// How far the swell lifts what floats at `(x, z)`: the three longest waves of the shader.
    pub fn heave(&self, x: f32, z: f32) -> f32 {
        let wild = 1.0 + 1.5 * self.wind.blows + (self.tide.speed.abs() * 1.4).min(0.9);
        let waves = [
            (0.12, 0.99, 1.4, 0.040),
            (-0.45, 0.89, 2.2, 0.022),
            (0.71, 0.70, 3.6, 0.0105),
        ];
        let sum: f32 = (waves.iter().enumerate())
            .map(
                |(index, (wx, wz, long, high)): (usize, &(f32, f32, f32, f32))| {
                    let phase = (x * wx + z * wz) * long
                        + self.time * (9.8 * long).sqrt() * 0.42
                        + index as f32 * 1.7;
                    phase.sin() * high
                },
            )
            .sum();
        sum * wild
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
                && !on_jetty(at)
        });
        self.lying = if lies.is_some() { self.lying + dt } else { 0.0 };
        if let Some(index) = lies.filter(|_| self.lying > 0.35 && self.sea == Sea::Painted) {
            let at = facts.items[index].pose.position;
            self.sea = Sea::Flood(at, 0.0);
            acts.step(STEP_WATER);
            acts.cue("pier-wet", at, 1.0);
            self.splash = (at.with_y(DRY), 0.0);
        }
        // It is heard wherever one is, and all round.
        if let Sea::Flood(_, t) = self.sea
            && t < 0.4
            && t + dt >= 0.4
            && facts.feet.is_some()
        {
            acts.cue("pier-surge", facts.eye, 1.0);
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
                *up = (*up + dt * 0.5 / (1.0 + 0.4 * index as f32)).min(1.0);
            }
        }
        let to = f32::from(u8::from(self.swapped || self.sky != Sky::Whole));
        self.shows += (to - self.shows) * (1.0 - (-1.4 * dt).exp());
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
                } else if self.on_board(feet) && self.tide.level > ferry::BRIDGE_UNTIL {
                    // Up there the jetty is under water.
                    Passenger::At(ferry::Bank::Tower)
                } else if self.on_board(feet) {
                    // Down here they lead from the one to the other.
                    let on = feet.z < BOARDS[1].y + BOARD.y;
                    Passenger::At(if on {
                        ferry::Bank::Tower
                    } else {
                        ferry::Bank::Jetty
                    })
                } else if feet.y < -0.25 || feet.y < self.tide.level - 0.5 * WADES {
                    Passenger::Wading(Vec2::new(feet.x, feet.z))
                } else {
                    Passenger::At(ferry::bank(feet))
                }
            }
            _ => Passenger::Gone,
        }
    }

    /// Where the room has colour besides what was given some.
    fn glow(&self, facts: &Facts<'_>, acts: &mut Acts) {
        self.tinge(facts, acts);
        if self.ferry.afloat() {
            acts.leaks
                .push(Leak::new(self.ferry.deck(self.tide.level), 2.1));
        }
        acts.leaks.extend(self.left());
        acts.leaks.extend(self.tints());
        if let Some(flush) = self.flush() {
            acts.leaks.push(flush);
        }
        if let Sea::Real(front) = self.sea {
            // The colour runs up the lighthouse, and stays; and out with the first wave.
            let up = ease(0.0, 7.0, front) * STAYS.1;
            for y in [up.min(STAYS.0), up.max(STAYS.0)] {
                acts.leaks.push(Leak::new(TOWER + Vec3::Y * y, STAYS.2));
            }
            let fade = 1.0 - ease(ALL * 0.6, ALL, front);
            let way = Vec3::new(-0.55, 0.0, 0.83);
            let at = (TOWER + way * front).with_y(self.tide.level);
            acts.leaks.push(Leak::new(at, 3.4).with_strength(fade));
        }
        if let Sky::Torn(t) = self.sky {
            let k = ease(0.0, 1.6, t);
            let at = SEAM - Vec3::Z * (1.5 * k);
            acts.leaks.push(Leak::new(at, 1.7 + 3.9 * k));
            // The ball in the moon's place gets its colour back.
            acts.leaks
                .push(Leak::new(MOON, 1.2 + 1.2 * k).with_strength(k));
        } else {
            // Where the corner of the canvas hangs down one sees that there is more behind it.
            let at = SEAM + Vec3::new(0.18, 0.72 - 0.5 * self.gape, 0.05);
            let far = 0.8 * self.shows + 1.5 * self.gape;
            if far > 0.05 {
                acts.leaks.push(Leak::new(at, far));
            }
        }
    }
}
