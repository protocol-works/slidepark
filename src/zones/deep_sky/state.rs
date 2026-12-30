//! What goes on in the Deep Sky: pure state, stepped by the game and read by the animation.
//!
//! Two worlds share one place. Without the diamond it is night air, in which one weighs a third and
//! clouds throw one up; with it, it is the sea. Everything that lies about is in both. A star that was in
//! the sea in a hand wants up to her: by night it bears whoever holds it, and goes home when it is let go of.

use relic::prelude::*;

use super::plan::{self, BEACH, Berth, PUFFS, SIZE};
use crate::interact::film::{Acts, Facts, Machine, Story, Year, go_on};
use crate::zones::whale::body;

pub mod air;
mod heard;
pub mod hull;
mod remarks;
pub mod ride;
pub mod scope;
pub mod show;
pub mod thing;
pub mod view;
pub mod way;
pub mod words;

use air::{Flight, Walks};
use hull::{Hull, Stroke};
use ride::Ride;
use scope::Scope;
use show::{Aboard, Show};
pub use thing::SOON;
use thing::{At, Thing};
use words::{Focus, Told};

/// The items, by index. The stars come first.
pub const STARS: usize = 3;
/// The star that falls.
pub const FALLING: usize = 2;
pub const BALL: usize = 3;
pub const BUOY: usize = 4;
pub const PARASOL: usize = 5;
pub const ITEMS: usize = 6;

/// The one thing to turn: the telescope.
pub const TELESCOPE: usize = 0;

/// How far down the one with the parasol is when somebody comes, and seconds they take for the whole way by night
/// and in the sea.
pub const DRIFTS_FROM: f32 = 0.3;
const DRIFTS_FOR: (f32, f32) = (54.0, 62.0);

/// Where each item starts.
pub fn home(item: usize) -> Vec3 {
    let island =
        |index: usize, x: f32, y: f32, z: f32| plan::ISLANDS[index].at + Vec3::new(x, y, z);
    match item {
        0 => plan::PEDALO + Vec3::new(0.0, 1.25, 0.0),
        1 => plan::LAMP + Vec3::Y * plan::LAMP_STAR,
        // In the net, for as long as it holds it.
        FALLING => plan::CAUGHT,
        BALL => island(plan::LAWN, 4.072, 0.180, -3.435),
        BUOY => island(plan::VIEW, 1.9, 0.12, 1.7),
        _ => island(BEACH, -2.5155, 0.1429, -2.0925),
    }
}

/// How each of them lies there: the parasol on its side, with its top up the beach.
pub fn lies(item: usize) -> Quat {
    if item == PARASOL {
        Quat::from_xyzw(0.213_95, -0.218_06, -0.676_48, 0.670_11).normalize()
    } else {
        Quat::IDENTITY
    }
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct Sky {
    /// Seconds since the room was new.
    pub time: f32,
    /// Whether this is the sea.
    pub wet: bool,
    pub things: [Thing; ITEMS],
    pub show: Show,
    pub stroke: Stroke,
    pub ride: Ride,
    pub flight: Flight,
    /// How far each cloud is pressed in under the player, in metres.
    pub sag: [f32; PUFFS.len()],
    /// How far the parasol is open, and its beat in the water.
    pub opens: f32,
    /// How far it leans back over the shoulder of whoever holds it.
    pub leans: f32,
    beat: f32,
    /// Where the player is, for whoever looks at them.
    pub eye: Vec3,
    pub feet: Vec3,
    pub look: Vec3,
    /// How fast they go.
    pub pace: Vec3,
    /// How much more than usual the next bounce throws them.
    lift: f32,
    /// Whether a star bears them, and for how many seconds they have swum without a floor under them.
    borne: bool,
    swam: f32,
    /// By hole: seconds since a star came to it from the wrong side.
    pub refused: [f32; STARS],
    /// What has just happened and is still explained, and the star that the hints are about.
    pub told: Told,
    pub about: Focus,
    pub scope: Scope,
    /// How far down the one with the parasol is, `0.0..1.0`.
    pub drifts: f32,
}

/// From how far away a star is taken in the sea, where nothing tells how far off its glow is, and how far beside it
/// one may look, both in metres.
const ARM: (f32, f32) = (10.5, 0.6);
/// How long somebody has swum who has not merely leapt.
const SWIMS: f32 = 0.5;

/// Longer ago than anybody remembers.
const LONG_AGO: f32 = 1000.0;
/// How long a hole takes over saying no.
pub const REFUSES: f32 = 1.6;

impl Default for Sky {
    fn default() -> Self {
        Self {
            time: 0.0,
            wet: false,
            things: std::array::from_fn(Thing::new),
            show: Show::Hangs,
            stroke: Stroke::default(),
            ride: Ride::default(),
            flight: Flight::Own,
            sag: [0.0; PUFFS.len()],
            opens: 0.0,
            leans: 0.0,
            beat: 0.0,
            eye: plan::ARRIVAL + Vec3::Y * 1.62,
            feet: plan::ARRIVAL,
            look: Vec3::NEG_Z,
            pace: Vec3::ZERO,
            lift: 1.0,
            borne: false,
            swam: 0.0,
            refused: [LONG_AGO; STARS],
            told: Told::Nothing,
            about: Focus::default(),
            scope: Scope::default(),
            drifts: DRIFTS_FROM,
        }
    }
}

impl Sky {
    /// Where she is now.
    pub fn berth(&self) -> Berth {
        self.show.berth()
    }

    /// Whether she is alive in the sea rather than drawn, or a galaxy.
    pub fn alive(&self) -> bool {
        self.wet && self.show.galaxy() == 0.0
    }

    /// Her body as it is now.
    pub fn hull(&self) -> Hull {
        Hull {
            berth: self.berth(),
            stroke: self.stroke,
            bend: self.show.bend() * SIZE,
            from: if self.show.gape() > 0.0 { 0.27 } else { 0.0 },
        }
    }

    /// Her tail: as a drawing she hangs still; alive she breathes; under way it does the work.
    fn beats(&mut self, dt: f32) {
        let galaxy = self.show.galaxy();
        let alive = self.alive();
        let (pace, swing) = match (alive, self.show.under_way()) {
            (true, _) => (0.42, 0.55),
            (false, true) => (0.95, 0.85),
            (false, false) => (0.30, 0.16),
        };
        let stroke = &mut self.stroke;
        stroke.phase = (stroke.phase + dt * pace) % (std::f32::consts::TAU * 100.0);
        if alive && stroke.swing < 0.3 {
            stroke.swing = swing;
        }
        let to = if alive { swing } else { swing * galaxy };
        stroke.swing += (to - stroke.swing) * (1.0 - (-dt * 0.8).exp());
        if !alive && galaxy == 0.0 {
            stroke.swing = 0.0;
        }
    }

    /// How many of her holes have a star.
    pub fn lit(&self) -> usize {
        self.things[..STARS].iter().filter(|t| t.shines()).count()
    }

    /// Which holes have a star that has settled in them.
    pub fn alight(&self) -> [bool; STARS] {
        std::array::from_fn(|hole| {
            (self.things[..STARS].iter()).any(|t| t.shines() && t.hole() == Some(hole))
        })
    }

    /// By hole: whether a star shines in it, put there or not lost yet.
    pub fn bright(&self) -> [bool; STARS] {
        let mut bright = self.alight();
        for (star, thing) in self.things[..STARS].iter().enumerate() {
            if let Some(hole) = thing.still(star) {
                bright[hole] = true;
            }
        }
        bright
    }

    /// Which holes have a star, or one on its way in.
    pub fn filled(&self) -> [bool; STARS] {
        let mut filled = self.bright();
        for hole in self.things[..STARS].iter().filter_map(Thing::hole) {
            filled[hole] = true;
        }
        filled
    }
}

impl Sky {
    /// The thing nearest to somebody with empty hands that they could take: near it they slow down.
    fn within_reach(&self, facts: &Facts<'_>) -> Option<Vec3> {
        if (0..ITEMS).any(|item| facts.holds(item)) {
            return None;
        }
        let far = |at: &Vec3| at.distance(facts.eye);
        (self.things[..=BALL].iter())
            .filter(|thing| thing.waits())
            .map(|thing| thing.pose.position)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Whether the player has just come through a hoop, from `before` to where they are.
    fn leaps(&mut self, before: Vec3, acts: &mut Acts) {
        let up = Vec3::Y * 0.9;
        for (at, way) in plan::hoops() {
            let (from, to) = (before + up - at, self.feet + up - at);
            let through = from.dot(way) * to.dot(way) <= 0.0 && from.distance(to) < 2.0;
            if !self.wet && through && to != from && to.length() < plan::HOOP && self.lift == 1.0 {
                self.lift = air::LIFTS;
                acts.cue("sky-hoop", at, 0.8);
            }
        }
    }
}

impl Machine for Sky {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _story: Story) {
        *self = Self::default();
        for (index, thing) in self.things[..STARS].iter_mut().enumerate() {
            if done != 0 {
                // They fell long ago.
                thing.left(index);
            }
            if done & (1 << index) != 0 {
                thing.shine(index);
            }
        }
        if self.lit() == STARS {
            self.show = Show::Waits;
        }
    }

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        let wet = facts.year == Year::Beside;
        let crossed = std::mem::replace(&mut self.wet, wet) != wet;
        acts.footing = if wet {
            crate::player::Footing::water()
        } else {
            crate::player::Footing::air(air::PULL)
        };

        // The things.
        let was = self.hull();
        let hangs = matches!(self.show, Show::Hangs);
        let mut filled = self.filled();
        for since in &mut self.refused {
            *since += dt;
        }
        for index in 0..ITEMS {
            let around = thing::Around {
                wet,
                crossed,
                hull: was,
                hangs,
                filled,
                time: self.time,
            };
            self.things[index].step(dt, index, facts, acts, &around);
            if let Some(hole) = self.things[index].knocks.take()
                && self.refused[hole] > REFUSES * 2.0
            {
                self.refused[hole] = 0.0;
                acts.cue("sky-not-so", self.things[index].pose.position, 0.8);
            }
            if let Some(hole) = self.things[index].hole() {
                filled[hole] = true;
                // By star, not by hole: which of them is still to be found is what the narrator goes by.
                if self.things[index].shines() {
                    acts.step(index);
                }
            }
        }

        let stars = &self.things[..STARS];
        // Once is enough: then somebody wants to know why.
        acts.puzzled = stars.iter().any(|star| star.losses > 0);
        if let Some(says) = self.told.step(dt, stars) {
            acts.toast = Some(says);
        }
        self.about.step(facts.feet, &self.told, stars);
        (self.scope).step(dt, facts.used == Some(TELESCOPE), stars, acts);
        // Down in the air, up in the water.
        let drifts = if wet {
            -dt / DRIFTS_FOR.1
        } else {
            dt / DRIFTS_FOR.0
        };
        self.drifts = (self.drifts + drifts).rem_euclid(1.0);
        if facts.feet.is_some() {
            self.eye = facts.eye;
        }

        // The whale.
        let who = match (self.ride.stands(), self.flight) {
            (true, _) => Aboard::Stands,
            (false, Flight::Raised { .. }) => Aboard::Flies,
            _ => Aboard::No,
        };
        self.show.step(dt, self.lit() == STARS, who, acts);
        let phase = self.stroke.phase;
        self.beats(dt);
        self.heard(crossed, phase, acts);
        let now = self.hull();
        acts.way = Some(self.show.open());
        self.tell(facts, acts);

        // The player.
        let held = facts.holds(PARASOL);
        let open = held && (wet && self.beat < 0.55 || !wet && facts.velocity.y < -0.6);
        let towards = f32::from(u8::from(open));
        self.opens += (towards - self.opens).clamp(-dt * 3.4, dt * 3.4);
        // A hand of one's own holds it where that hand is: a headset knows.
        let tracked = facts.items.get(PARASOL).is_some_and(|item| item.tracked);
        let leans = f32::from(u8::from(held && !tracked));
        self.leans += (leans - self.leans) * (1.0 - (-dt * 7.0).exp());
        self.beat = if held && wet {
            (self.beat + dt / 1.9).fract()
        } else {
            0.0
        };
        for sag in &mut self.sag {
            *sag -= *sag * (1.0 - (-dt * 5.0).exp());
        }
        let Some(feet) = facts.feet else {
            self.flight = Flight::Own;
            return;
        };
        let before = std::mem::replace(&mut self.feet, feet);
        // Whoever has a star that wants up to her does not fall.
        let borne = !wet
            && hangs
            && self.things[..STARS]
                .iter()
                .any(|t| t.at == At::Held && t.wet);
        let low = feet.y < air::BORNE.0;
        if borne && crossed && (low || view::astray(facts.look)) {
            // Under the cloud there is no night to be seen: they come up out of it while nothing is.
            let feet = if low { air::above(feet) } else { feet };
            acts.put = Some((feet, self.faces(feet), 0.0));
            self.feet = feet;
        }
        // Whoever swam, or was borne, hangs in the middle of the night when that is over: they are let down where
        // there is something to see and nobody in the way.
        let bore = std::mem::replace(&mut self.borne, borne);
        let hangs_free = facts.velocity.y != 0.0 || !view::on_land(feet);
        let floats = wet && hangs_free;
        let swam = self.swam;
        self.swam = if floats { swam + dt } else { 0.0 };
        let hangs_there = !wet && !borne && hangs_free;
        if hangs_there && (bore || crossed && swam > SWIMS) && !self.ride.has() {
            if let Some(lands) = view::lands(feet, facts.velocity, &now).filter(|_| crossed) {
                acts.put = Some((feet, self.faces(lands), 0.0));
                // Being put somewhere takes the speed out of them, and they are not at rest.
                acts.speed = Some(facts.velocity);
            }
            self.flight = air::let_down(feet, facts.velocity, &now).unwrap_or(self.flight);
        }
        let near = self.within_reach(facts);
        // Only the one on the lamp post is to be swum up to: it is no farther than that from the lawn.
        let lamp = &self.things[1];
        let high = lamp.at == At::Home && lamp.pose.position.distance(facts.eye) < ARM.0 + 1.5;
        acts.reach = (wet && !high).then_some(ARM);
        self.look = facts.look;
        self.pace = facts.velocity;
        self.leaps(before, acts);
        let walks = Walks {
            feet,
            velocity: facts.velocity,
            look: facts.look,
            wet,
            whale: (hangs || !wet).then_some(now),
            bounces: hangs,
            lift: self.lift,
            parasol: held.then_some(self.beat),
            borne,
            near,
            calls: (self.show.calls()).then(|| plan::ROOST.place(body::skin(plan::CALLS_TO, 0.0))),
        };
        // On her back, once she is awake.
        let floor = (!wet && !hangs).then_some((was, now));
        self.ride.step(dt, floor, self.show.open(), &walks, acts);
        let was = self.flight;
        if self.ride.has() {
            self.flight = Flight::Own;
        } else {
            acts.speed = self.flight.step(dt, &walks, &mut self.sag).or(acts.speed);
            self.flight.sound(was, &walks, acts);
            if let (Flight::Rolled { .. }, Flight::Thrown { to }) = (was, self.flight)
                && view::astray(facts.look)
            {
                acts.blinks = true;
                acts.put = Some((feet, self.faces_from(to), 0.0));
            }
        }
        // It is good for one bounce, and for none after both feet were on the ground.
        let stands = facts.velocity.y == 0.0 && self.flight == Flight::Own;
        if wet || stands || matches!((was, self.flight), (Flight::Own, Flight::Sunk { .. })) {
            self.lift = 1.0;
        }
    }
}
