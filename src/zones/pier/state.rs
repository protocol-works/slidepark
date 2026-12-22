//! What happens on the Pier. The sea is painted on plywood until something of today's falls into it;
//! then there is water, first a lane of it with a boat, and all of it once the lighthouse is lit. From
//! then on the sea is where the moon is, a hand's breadth under it, and the moon can be had for a
//! beach ball.

mod machine;

use relic::prelude::*;

use super::ferry::{self, Ferry, Passenger};
use super::plan::{
    BOARD, BOARDS, CLOTH, EDGE, FLOOR, HALL, HIGH, HOOK, LAMP, LANTERN, MOON, POT, REEL, REST,
    ROWS, SEAM, SHEET, SUNK, TOWER, WIND, ease, landing,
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
/// Half the width of the lane of water.
pub const LANE: f32 = 1.15;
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
    /// There is a lane of water for the boat, open from its far end to so far from the jetty.
    Lane(f32),
    /// It is water as far as this from the lighthouse.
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

/// The bridge, less a step.
const BRIDGE_TOP: f32 = 4.0;

/// How the lifebuoy hangs.
pub fn hung() -> Pose3 {
    Pose3::new(HOOK, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
}

/// How far over water a plywood fish feels it: it has no weight, and has to jump.
const LEAP: f32 = 1.35;

/// Where the guests stand, and which way they look when there is nothing to look at.
pub const GUESTS: [(Vec3, f32); 3] = [
    (Vec3::new(-4.0, 0.0, 13.0), -0.7),
    (Vec3::new(-2.28, 0.0, 1.55), 0.0),
    (Vec3::new(5.4, 0.0, 13.1), 0.5),
];

impl Default for Pier {
    fn default() -> Self {
        Self {
            year: Year::Today,
            time: 0.0,
            sea: Sea::Painted,
            tide: Tide::default(),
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

/// Whether `(x, z)` is in the lane of water that is open to `open` along the boat's way.
fn in_lane(x: f32, z: f32, open: f32) -> bool {
    let from = ferry::point(open);
    (x - 0.9).abs() < LANE && z < from.y + 1.6 && z > CLOTH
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

    /// How far the plywood at `(x, z)` has gone under, `0.0..=1.0`.
    pub fn sunk(&self, x: f32, z: f32) -> f32 {
        let far = from_tower(x, z);
        ease(far - 1.4, far + 1.2, self.front())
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
                && at.y < REST + 0.35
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
            self.sea = Sea::Lane(self.ferry.along);
            self.ferry.call();
            acts.step(STEP_WATER);
            acts.cue("pier-wet", at, 1.0);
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
            Sea::Lane(_) if matches!(self.lamp, Lamp::Looking(_) | Lamp::Resting) => Sea::Real(1.5),
            Sea::Lane(open) => Sea::Lane((self.ferry.along - 1.5).clamp(0.0, open)),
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
        self.tide.step(dt, pull, floor);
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

    /// The things to play with.
    fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let turns = facts.toys.get(DRUM).map_or(self.cranked, ToyState::turns);
        let turned = (turns - self.cranked) * std::f32::consts::FRAC_PI_2;
        self.cranked = turns;
        let hat = self.wind.hat;
        if self.wind.step(dt, turned) {
            acts.cue("pier-wind", WIND, 1.0);
        }
        if hat == Hat::On && self.wind.hat != hat {
            acts.cue("pier-hat-flies", self.guests[2].head(), 0.7);
        }
        let shaken = facts.used == Some(THUNDER);
        self.thunder.step(dt, shaken);
        if shaken {
            acts.cue("pier-thunder", SHEET, 1.0);
        }
        let (sea, pools, level) = (self.sea, self.pools, self.tide.level);
        let wet = |at: Vec3| match sea {
            Sea::Real(front) if front > from_tower(at.x, at.z) => true,
            Sea::Lane(open) if in_lane(at.x, at.z, open) => true,
            _ => pools
                .iter()
                .any(|(mid, r)| Vec2::new(at.x - mid.x, at.z - mid.z).length() < *r + 1.2),
        };
        for (index, fish) in self.fish.iter_mut().enumerate() {
            let item = FISH[index];
            let Some(state) = facts.items.get(item) else {
                continue;
            };
            let at = state.pose.position;
            let loose = matches!(state.place, Place::Loose(_)) && facts.year == Year::Film;
            let over = at.x.abs() < HALL && at.z < EDGE && at.z > CLOTH;
            if *fish == Fish::Flat && loose && over && wet(at) && at.y < level + LEAP {
                *fish = Fish::Diving(at, 0.0);
                acts.cue("pier-fish", at, 0.8);
            }
            fish.step(dt, matches!(sea, Sea::Real(front) if front > 12.0));
            if let Some((at, yaw)) = fish.pose(index, self.tide.level) {
                let wag = 0.16 * (self.time * 7.0 + index as f32).sin();
                let pose = Pose3::new(at, Quat::from_rotation_y(yaw + wag));
                acts.drives.push((item, Drive::To(pose)));
            }
        }
    }

    /// What the guests do about it.
    fn mind(&mut self, dt: f32, facts: &Facts<'_>) {
        let at = Self::at(facts);
        let next = [HOOK, LANTERN, MOON, landing(3) + Vec3::Y * 1.2, SEAM, SEAM][at];
        let moon = if self.swapped { MOON } else { next };
        // The tide lifts them, and they mind their hats.
        let stands = GUESTS.map(|(home, _)| self.lifted(home, 0.3));
        for (index, guest) in self.guests.iter_mut().enumerate() {
            let (_, yaw) = GUESTS[index];
            guest.stand_at(stands[index], yaw);
            let coin = index == 1 && at <= STEP_MOON;
            guest.watch(Some(if coin { MOON } else { moon }));
            let act = if coin {
                // Held up against the moon, moved away, and again.
                let turn = (self.time * 0.16).fract();
                let off = if turn < 0.62 {
                    Vec3::ZERO
                } else {
                    Vec3::new(5.0, -4.0, 0.0)
                };
                Act::Point(MOON + off)
            } else if facts.stuck > 120.0 && index == 0 {
                match at {
                    STEP_WATER => Act::Offer(Vec3::new(0.0, REST, 6.0)),
                    _ => Act::Offer(next),
                }
            } else if facts.stuck > 60.0 {
                Act::Point(next)
            } else {
                Act::Rest
            };
            guest.act(act);
            guest.step(dt);
        }
    }

    /// Where the room has colour besides what was given some.
    fn glow(&self, acts: &mut Acts) {
        // The pot of paint never went grey, nor did what it stands in.
        acts.leaks
            .push(Leak::new(POT, 1.05).with_strength(1.0 - self.sunk(POT.x, POT.z)));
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
