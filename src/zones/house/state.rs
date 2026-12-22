//! What happens in the picture house, as pure state: sandbags that weigh something only while there
//! is colour about, the fire shutter on the other end of their rope, the door that is only painted
//! on, the popcorn, and the guests. What later visits add is in `visits.rs`, and who comes to
//! them in `cast.rs`.

use relic::prelude::*;

use super::cast::{self, GUESTS, NEAREST, READER};
use super::corn::{self, Corn};
use super::drain::Drain;
use super::dress;
use super::premiere::{self, Gala, Night};
use super::props::HOOK;
use super::relay::Hands;
use super::rig::{BAGS, DOOR};
use super::toy::Peep;
use super::visits::{Feed, Hang, Leaflet, Pass, TRAY};
use crate::interact::film::{Acts, Drive, Facts, Leak, Machine, Year};
use crate::zones::guests::{Act, Manner};

/// Indices of the things, the spots and the puzzle's steps.
pub const BALL: usize = 0;
pub const REEL: usize = 1;
pub const PROGRAMME: usize = 2;
pub const DOORLET: usize = 3;
pub const FLOWER: usize = 4;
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
pub const CRADLE_HOIST: usize = 1;
pub const CRADLE_WALL: usize = 2;
/// The programme's door and the one on the screen.
pub const SWAP_DOOR: usize = 0;
/// The way out, and the audience in front of it.
const WAY_OUT: u32 = 0;
const AUDIENCE: u32 = 1;
const MACHINE: u32 = 2;
/// The flag that is up once the way is open, in both years.
pub const FLAG_OPEN: u32 = 0;

/// How far the colour of the slide reaches that brought the player here: it is of another time.
const SLIDE: Leak = Leak::new(Vec3::new(3.4, 2.2, -7.7), 2.3);

/// How far the shutter stands open by the one bag that was never quite grey.
const AJAR: f32 = 0.05;
/// How fast the shutter gains speed on its way up and down, in door heights per second squared.
const PULL: (f32, f32) = (2.6, 5.2);
/// The middle of the screen, and the scenes that stay on it: a door in the desert, and what is left
/// of that once somebody has taken the door.
const SCREEN: Vec3 = Vec3::new(0.0, 3.4, -10.2);
const SCENE_DOOR: u8 = dress::STILLS;
const SCENE_GONE: u8 = dress::STILLS + 1;
/// How far the colour of a reel reaches, for these are the ones in colour: as it is, over the hats
/// of a few, and in a full house.
const REEL_GLOW: (f32, f32, f32) = (1.3, 1.9, 2.7);
/// Seconds without progress until a guest points, and the time between two tips of a hat.
const PATIENCE: f32 = 60.0;
const POLITE: f32 = 7.0;

/// The state of the room.
#[derive(Clone, Debug)]
pub struct House {
    /// How much the bags weigh, `0.0..=1.0`.
    pub weight: f32,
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
    /// Where the reel lies about today.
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
            shutter: AJAR,
            speed: 0.0,
            real: 0.0,
            door: 0.0,
            rattle: 0.0,
            corn: Corn::new(),
            drain: Drain::default(),
            feed: Feed::Empty(9.0),
            runaway: None,
            hang: Hang::Bare,
            peep: Peep::default(),
            leaflet: Leaflet::None,
            pass: Pass::Nobody,
            gala: Gala::default(),
            loaded: 0,
            swapped: false,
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

    /// Where the booth's lamp has found the reel that runs away.
    pub fn followed(&self) -> Option<Vec3> {
        let runs = self.reels == 1 && matches!(self.feed, Feed::Rolls(_) | Feed::Loose);
        self.runaway.filter(|_| runs)
    }

    /// The scene that stays on the screen, if one does.
    pub fn still(&self) -> Option<u8> {
        if self.gala.night.runs() {
            return Some(premiere::LAST_SCENE);
        }
        let waits = self.reels == 1 && self.loaded == 1 && self.hang == Hang::Bare;
        waits.then_some(if self.swapped { SCENE_GONE } else { SCENE_DOOR })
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
        self.pass = match reels {
            2 if is_done(STEP_CROWD) => Pass::Parted(60.0),
            2 => Pass::Waiting,
            _ => Pass::Nobody,
        };
        self.gala.arrive(reels > 2, is_done(STEP_LAST));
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

    /// What everybody looks at: what matters next.
    fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        let place = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        let ball = place(BALL);
        if self.found {
            return DOOR;
        }
        if self.wants_reel() {
            return (place(REEL).filter(|_| !facts.holds(REEL))).unwrap_or(TRAY);
        }
        if self.reels == 1 && self.loaded == 1 {
            return if facts.holds(DOORLET) { HOOK } else { SCREEN };
        }
        if self.reels == 2 {
            let ball = ball.unwrap_or(DOOR);
            return (self.pass.overhead(self.time, ball))
                .map_or(DOOR, |over| if facts.holds(BALL) { ball } else { over });
        }
        if facts.is_done(STEP_SHUTTER) {
            DOOR
        } else if let Some(ball) = ball.filter(|_| facts.warm(SPOT_BAGS)) {
            ball
        } else {
            BAGS
        }
    }

    /// Moves the shutter on the rope of the bags.
    fn haul(&mut self, dt: f32, acts: &mut Acts) {
        let up = self.weight > 0.6;
        self.speed += if up { PULL.0 } else { -PULL.1 } * dt;
        self.shutter += self.speed * dt;
        if self.shutter > 1.0 {
            if self.speed > 0.4 {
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

    fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = self.matter(facts);
        let (reels, time, pass, shown) = (self.reels, self.time, self.pass, self.leaflet);
        self.manners -= dt;
        let ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        // Whoever is nearest to somebody with a grey ball, and in front of them if they can be.
        let drained = facts
            .feet
            .filter(|_| facts.holds(BALL) && !facts.coloured(BALL));
        let asks_for_goggles = drained.and_then(|feet| {
            let far = |guest: &Manner| {
                let way = (guest.head() - facts.eye).with_y(0.0);
                let seen = facts.look.dot(way.normalize_or(Vec3::Z));
                guest.head().distance(feet) + 2.5 * (0.6 - seen).max(0.0)
            };
            (self.guests.iter().enumerate())
                .filter(|(index, _)| cast::since(*index) <= reels)
                .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
                .map(|(index, _)| index)
        });
        let brings = facts.feet.filter(|_| facts.holds(REEL));
        let over = pass.overhead(time, ball.unwrap_or(DOOR));
        for (index, guest) in self.guests.iter_mut().enumerate() {
            if cast::since(index) > reels {
                continue;
            }
            if cast::on_their_feet(index) {
                let (at, yaw) = cast::stands(index, reels, pass.parted());
                guest.stand_at(at, yaw);
            }
            if reels > 2 && self.gala.night.runs() {
                premiere::attend(guest, self.gala.night, matter, facts.eye, self.gala.climbed);
                guest.step(dt);
                continue;
            }
            guest.watch(Some(matter));
            // Whoever is under it has a hand up.
            let reached = over.filter(|over| {
                let apart = (*over - guest.head()).with_y(0.0).length();
                cast::on_their_feet(index) && apart < 0.85
            });
            let near = ball.is_some_and(|at| at.distance(guest.head()) < 1.7);
            let greets = near && facts.coloured(BALL);
            let reaches = (self.feed.handed()).and_then(|relay| relay.reaches(index, guest));
            let asked = premiere::asks(guest, brings, reaches);
            if asks_for_goggles == Some(index) {
                // The ball has lost its colour, and they know where there is more: they show it.
                guest.watch(Some(facts.eye));
                guest.act(Act::Peer);
            } else if self.feed == Feed::Kept(index) {
                guest.watch(Some(facts.eye));
                guest.act(Act::Offer(facts.eye - Vec3::Y * 0.4));
            } else if self.manners <= 0.0 && greets {
                guest.tip();
                self.manners = POLITE;
            } else if index == READER && shown == Leaflet::Shown {
                guest.act(Act::Point(SCREEN));
            } else if asked != Act::Rest {
                guest.act(asked);
            } else if index == NEAREST && pass == Pass::Waiting && !facts.holds(REEL) {
                // Empty gloves, held out to whoever has something to throw.
                guest.act(Act::Offer(facts.feet.unwrap_or(BAGS)));
            } else if let Some(over) = reached {
                guest.act(Act::Point(over));
            } else if facts.stuck > PATIENCE && index == 0 && reels != 2 {
                guest.act(Act::Point(matter));
            } else {
                guest.act(Act::Rest);
            }
            guest.step(dt);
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
        if self.feed.step(dt, facts, acts, &hands, self.reels) {
            self.loaded = self.reels;
            self.gala.start();
            acts.step(self.reel_step());
        }
        self.swapped = facts.swapped.get(SWAP_DOOR) == Some(&true);
        let wanted = self.still().is_some();
        let film = facts.year == Year::Film;
        if self.reels == 1 {
            self.peep.step(dt, facts, acts);
            let palm = self.guests[READER].posture().palm;
            // The guest is only there in the film, and so is what they hold.
            if film {
                self.leaflet.step(dt, wanted, palm, facts, acts);
            }
            if self.hang.step(dt, facts, acts) {
                acts.step(STEP_HANG);
            }
        }
        if self.reels == 2 && self.pass.step(dt, facts, acts) {
            acts.step(STEP_CROWD);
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
        let (low, high) = super::visits::CROWD;
        let among = facts.feet.is_some_and(|feet| {
            feet.x < high.x + 0.35 && feet.x > low.x - 0.35 && feet.z < high.z + 0.35
        });
        acts.refuses = (!film && crowded && among).then_some("Somebody is standing where you are");
        acts.objective = match self.feed {
            _ if self.found => Some("The door is open."),
            Feed::Rolls(_) => Some("It seems to know the way."),
            _ => None,
        };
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
        }
        if is_done(STEP_DOOR) {
            self.real = 1.0;
        }
        self.arrive(reels, done);
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        let there = facts.year == Year::Today && !facts.holds(REEL);
        self.runaway = (facts.items.get(REEL).filter(|_| there)).map(|reel| reel.pose.position);
        self.year = facts.year;
        if facts.reels != self.reels {
            self.arrive(facts.reels, facts.done);
            // What was left lying about has been tidied up.
            for item in [REEL, PROGRAMME, DOORLET, FLOWER, BALL] {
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
            let warm = |spot: usize| f32::from(u8::from(facts.warm(spot)));
            self.weight += (warm(SPOT_BAGS) - self.weight) * ease;
            let warmth = facts.warmth.get(SPOT_DOOR).copied().unwrap_or_default();
            self.real += (warmth - self.real) * ease;
            self.haul(dt, acts);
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
