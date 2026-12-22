//! What happens in the loft, as pure state: the table that rocks and what rolls about on it, the
//! tree across the track, the tram that brings the wheel, the can of colour, and the way out that
//! was only painted on.

use relic::prelude::*;

use super::ground;
use super::loose::{BALL, CAN, COUNT, GLOBE, JUG, REEL, SIZES, WHEEL};
use super::park::{self, Track};
use super::roll::{Block, Body};
use super::scale::{ROCK, Rocked, outside};
use super::sides::Sides;
use crate::interact::film::{Acts, Drive, Facts, Leak, Machine, Year};
use crate::interact::spec::Pose3;
use crate::zones::guests::{Act, Bearing, Manner};

/// The puzzle's steps.
pub const STEP_BALL: usize = 0;
pub const STEP_TREE: usize = 1;
pub const STEP_REEL: usize = 2;
pub const STEP_COLOUR: usize = 3;
/// The toys.
pub const TOY_WHEEL: usize = 0;
pub const TOY_CORD: usize = 1;
pub const TOY_ROOF: usize = 2;
/// What stands in the way: the platform of the tram is there once it has come, the painted mouth
/// until it is a real one.
pub const WALL_TRAM: u32 = 0;
pub const WALL_MOUTH: u32 = 1;
/// The cradle over the table.
pub const HOOK: usize = 0;

/// How many states of the handwheel rock the table there and back once.
pub const CYCLE: f32 = 16.0;
/// How fast the tram goes, metres of model track per second.
const TRAM_SPEED: f32 = 0.15;
/// Seconds the can takes to run empty, and the colour to be everywhere after that.
pub const POUR: f32 = 4.5;
const SPREAD: f32 = 5.0;
/// Seconds without progress until a guest points, and until one shows how it goes.
const PATIENCE: f32 = 60.0;
const SHOWS: f32 = 120.0;
/// Clouds of dust there can be at once.
pub const PUFFS: usize = 6;
/// Half the open bay of the tram, and where the wheel and the can ride in it, in its own frame in
/// metres of the set.
pub const RIDES: [Vec3; 2] = [Vec3::new(-0.12, 0.76, -0.22), Vec3::new(-0.30, 0.565, 0.44)];
/// How high its floor is over the rails, in metres of the set.
pub const FLOOR: f32 = 0.45;
/// Middle of the way out.
pub const MOUTH: Vec3 = Vec3::new(3.3, 1.0, -0.3);

/// Seconds it takes to hand in at the window what the tram brought.
const LANDS: f32 = 2.4;

/// The fallen tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tree {
    /// Across the track; shaken by what bumps into it.
    Across(f32),
    /// Rolling out of the way, for so many seconds.
    Rolls(f32),
    /// Off the track.
    Off,
}

/// The tram.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tram {
    /// Against the tree: it tries again every few seconds.
    Stuck(f32),
    /// On its way, this far along the track, at this speed.
    Climbs(f32, f32),
    /// At the window.
    There,
    /// On its way back down with nothing left to bring, this far along, at this speed.
    Leaves(f32, f32),
    /// Down in the valley for good.
    Home,
}

/// A cloud of dust in the model, and the same outside.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Puff {
    /// Where, on the table.
    pub at: Vec3,
    /// Seconds since it was kicked up.
    pub age: f32,
    /// How much there is of it; `0.0` is none.
    pub size: f32,
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct Stage {
    /// Which year is on show.
    pub film: bool,
    /// How the table stands.
    pub rocked: Rocked,
    /// How far the handwheel has been turned, in its states.
    pub wound: f32,
    /// What is loose over the table, by item, and how each is turned from what holds it.
    pub bodies: [Option<Body>; COUNT],
    pub spins: [Quat; COUNT],
    /// Where every item is, and whether it is there to be seen.
    pub items: [(Pose3, bool); COUNT],
    pub(super) was: [Vec3; COUNT],
    /// What stands on the table: the last two are the tree and the tram.
    pub(super) blocks: Vec<Block>,
    /// The track.
    pub track: Track,
    pub tree: Tree,
    pub tram: Tram,
    /// Seconds since the tram came to the window; at [`LANDS`] the wheel and the can are inside.
    lands: f32,
    /// Where every item belongs.
    homes: [Pose3; COUNT],
    /// Whether the reel has been taken out of the cinema.
    pub taken: bool,
    /// Where the reel hangs in the air behind the player, once it was let go.
    follows: Option<Pose3>,
    /// Seconds the can has been pouring, and how far the colour has come, `0.0..=1.0`.
    pub pours: f32,
    pub bloom: f32,
    /// How much of the way out is real.
    pub mouth: f32,
    /// Where the marble is in its groove, `-1.0..=1.0`, and how fast it goes.
    pub marble: (f32, f32),
    /// How far the lamps are shaken, and how fast that changes.
    pub shake: Vec2,
    /// How bright the lamps are.
    pub lamp: f32,
    pub puffs: [Puff; PUFFS],
    next_puff: usize,
    pub(super) rumble: f32,
    pub sides: Sides,
    pub guests: [Manner; 3],
    manners: f32,
    /// Seconds.
    pub time: f32,
    /// Where the player stands, and which way they face.
    pub player: Option<(Vec3, f32)>,
}

impl Default for Stage {
    fn default() -> Self {
        let track = Track::new();
        let mut blocks = park::blocks(&track);
        blocks.extend([super::table::NOTHING; 2]);
        let homes = super::loose::homes();
        Self {
            film: false,
            rocked: Rocked::default(),
            wound: 0.0,
            bodies: [None; COUNT],
            spins: [Quat::IDENTITY; COUNT],
            items: std::array::from_fn(|i| (homes[i], false)),
            was: std::array::from_fn(|i| homes[i].position),
            blocks,
            track,
            tree: Tree::Across(0.0),
            tram: Tram::Stuck(0.0),
            lands: 0.0,
            homes,
            taken: false,
            follows: None,
            pours: 0.0,
            bloom: 0.0,
            mouth: 0.0,
            marble: (0.0, 0.0),
            shake: Vec2::ZERO,
            lamp: 1.0,
            puffs: [Puff::default(); PUFFS],
            next_puff: 0,
            rumble: 0.0,
            sides: Sides::default(),
            guests: [
                Manner::new(Vec3::new(-2.75, 0.0, -2.05), -0.6, Bearing::Standing),
                Manner::new(Vec3::new(-3.55, 0.0, 0.55), -1.3, Bearing::Standing),
                Manner::new(Vec3::new(2.75, 0.0, 1.75), 0.9, Bearing::Standing),
            ],
            manners: 2.0,
            time: 0.0,
            player: None,
        }
    }
}

/// Where the tree lies across the track.
pub const TREE: Vec2 = Vec2::new(1.03, 0.36);

impl Stage {
    /// How the tram stands in the frame of the table: its middle on the rails, and its turn.
    pub fn car(&self) -> (Vec3, Quat) {
        let s = match self.tram {
            // It nudges the tree and falls back.
            Tram::Stuck(t) => park::STUCK + 0.012 * nudge(t),
            Tram::Climbs(s, _) | Tram::Leaves(s, _) => s,
            Tram::There => self.track.stop(),
            Tram::Home => park::STUCK,
        };
        self.track.car(s, 0.21)
    }

    /// How far the tree has rolled out of the way, `0.0..=1.0`.
    pub fn rolled(&self) -> f32 {
        match self.tree {
            Tree::Across(_) => 0.0,
            Tree::Rolls(t) => (t / 0.9).min(1.0),
            Tree::Off => 1.0,
        }
    }

    /// Where on the set what rides in the tram is: place `k` of [`RIDES`].
    pub fn ride(&self, k: usize) -> Pose3 {
        let (at, turn) = self.car();
        let turn = self.rocked.turn() * turn;
        let foot = outside(self.rocked.place(at));
        Pose3::new(foot + turn * RIDES[k.min(1)], turn)
    }

    /// The middle of the floor of the bay of the tram on the set, once it is at the window.
    pub fn landing(&self) -> Vec3 {
        let (at, _) = self.track.car(self.track.stop(), 0.21);
        outside(at) + Vec3::Y * FLOOR
    }

    /// Whether the way out can be taken.
    pub fn open(&self) -> bool {
        self.mouth > 0.75
    }

    /// Whether item `index` has its weight where it is.
    pub(super) fn real(&self, index: usize, facts: &Facts<'_>, acts: &Acts) -> bool {
        if facts.year == Year::Today || facts.coloured(index) {
            return true;
        }
        let at = self.items[index].0.position;
        if Leak::new(POURS_AT, self.flood()).colour_at(at) > 0.5 {
            return true;
        }
        let near = (0..COUNT).any(|other| {
            let (pose, there) = self.items[other];
            there
                && facts.coloured(other)
                && Leak::new(pose.position, SIZES[other].glow).colour_at(at) > 0.5
        });
        near || acts.leaks.iter().any(|leak| leak.colour_at(at) > 0.5)
    }

    /// How far the colour that was poured reaches in the loft.
    fn flood(&self) -> f32 {
        3.1 * (self.bloom / 0.6).min(1.0)
    }

    pub(super) fn kick(&mut self, at: Vec3, size: f32) {
        self.puffs[self.next_puff] = Puff { at, age: 0.0, size };
        self.next_puff = (self.next_puff + 1) % PUFFS;
    }

    /// Moves the lamps after a shake, and the dust.
    fn settle(&mut self, dt: f32, lit: bool) {
        // A lamp on a long flex: slow, and slow to stop.
        let pull = -self.shake.x * 14.0 - self.shake.y * 0.9;
        self.shake.y += pull * dt;
        self.shake.x += self.shake.y * dt;
        let lamp = f32::from(u8::from(lit));
        self.lamp += (lamp - self.lamp) * (1.0 - (-14.0 * dt).exp());
        for puff in &mut self.puffs {
            puff.age += dt;
        }
        let groove = self.rocked.tilt * 9.0 * if self.film { 1.0 } else { 0.6 };
        let (at, speed) = &mut self.marble;
        *speed += (groove - *speed * 0.5) * dt;
        *at += *speed * dt;
        if at.abs() > 1.0 {
            *at = at.clamp(-1.0, 1.0);
            *speed *= -0.35;
        }
    }

    /// The tree rolls away, and the tram climbs to the window.
    fn haul(&mut self, dt: f32, acts: &mut Acts) {
        self.tree = match self.tree {
            Tree::Across(shaken) => Tree::Across((shaken - dt * 0.8).max(0.0)),
            Tree::Rolls(t) if t > 1.0 => Tree::Off,
            Tree::Rolls(t) => Tree::Rolls(t + dt),
            Tree::Off => Tree::Off,
        };
        let bell = |stage: &Self, acts: &mut Acts, gain: f32| {
            let (at, _) = stage.car();
            acts.cue("tram-bell", outside(stage.rocked.place(at)), gain);
            acts.cue("model-bell", stage.rocked.place(at), gain * 0.5);
        };
        self.tram = match self.tram {
            Tram::Stuck(_) if self.tree == Tree::Off => {
                bell(self, acts, 1.0);
                Tram::Climbs(park::STUCK, 0.0)
            }
            Tram::Stuck(t) => {
                let next = t + dt;
                if (t / NUDGES).floor() < (next / NUDGES).floor() && self.film {
                    bell(self, acts, 0.6);
                }
                Tram::Stuck(next)
            }
            Tram::Climbs(s, speed) => {
                let left = self.track.stop() - s;
                let wanted = TRAM_SPEED.min(0.02 + left * 0.8);
                let speed = speed + (wanted - speed).clamp(-0.2 * dt, 0.07 * dt);
                if left < 0.0015 {
                    bell(self, acts, 1.0);
                    self.shake.y += 0.9;
                    Tram::There
                } else {
                    Tram::Climbs(s + speed * dt, speed)
                }
            }
            // Once the colour runs there is nothing left to bring, and it clears the view.
            Tram::There if self.pours > 0.6 && self.empty() => {
                bell(self, acts, 1.0);
                Tram::Leaves(self.track.stop(), 0.0)
            }
            Tram::There => Tram::There,
            Tram::Leaves(s, speed) => {
                let left = s - park::STUCK;
                let wanted = (TRAM_SPEED * 1.2).min(0.02 + left * 0.8);
                let speed = speed + (wanted - speed).clamp(-0.2 * dt, 0.07 * dt);
                if left < 0.002 {
                    bell(self, acts, 0.6);
                    Tram::Home
                } else {
                    Tram::Leaves(s - speed * dt, speed)
                }
            }
            Tram::Home => Tram::Home,
        };
    }

    /// Whether nothing of what the tram brought is still in it.
    fn empty(&self) -> bool {
        let floor = self.landing();
        !([WHEEL, CAN].into_iter()).any(|index| {
            let (pose, there) = self.items[index];
            there
                && (pose.position - floor)
                    .abs()
                    .cmplt(Vec3::new(1.3, 1.4, 0.8))
                    .all()
        })
    }

    /// What the tram brings rides along until it is at the window, and is handed in there.
    fn deliver(&mut self, dt: f32, acts: &mut Acts) {
        if !self.film || self.lands >= LANDS {
            return;
        }
        if self.tram == Tram::There {
            self.lands += dt;
        }
        let k = ((self.lands - 0.5) / (LANDS - 0.6)).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        for (seat, index) in [WHEEL, CAN].into_iter().enumerate() {
            let (from, to) = (self.ride(seat), self.homes[index]);
            let mut at = from.position.lerp(to.position, k);
            // The can is lifted over the edge of the sill.
            at.y += 0.10 * (k * std::f32::consts::PI).sin();
            let pose = Pose3::new(at, from.rotation.slerp(to.rotation, k).normalize());
            acts.drives.push((index, Drive::To(pose)));
            if self.lands >= LANDS {
                acts.drives.push((index, Drive::Free(Vec3::ZERO)));
            }
        }
    }

    /// The reel, once out of the hand, hangs over the player's shoulder and comes along.
    fn trail(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.swapped.first().copied().unwrap_or_default() {
            self.taken = true;
        } else if facts.holds(WHEEL) || facts.holds(REEL) {
            self.taken = false;
        }
        if !self.taken || facts.holds(REEL) || facts.year == Year::Today {
            self.follows = None;
            return;
        }
        let Some(_) = facts.feet else {
            return;
        };
        let ahead = Vec3::new(facts.look.x, 0.0, facts.look.z).normalize_or(Vec3::NEG_Z);
        let right = Vec3::new(-ahead.z, 0.0, ahead.x);
        let bob = (self.time * 1.3).sin() * 0.015;
        let to = facts.eye + right * 1.25 + ahead * 0.55 - Vec3::Y * (0.10 - bob);
        let face =
            Quat::from_rotation_arc(Vec3::Z, (facts.eye - to).with_y(0.0).normalize_or(Vec3::Z));
        let from = (self.follows)
            .or_else(|| facts.items.get(REEL).filter(|i| !i.gone()).map(|i| i.pose))
            .unwrap_or(Pose3::new(to, face));
        let k = 1.0 - (-3.2 * dt).exp();
        let pose = Pose3::new(
            from.position.lerp(to, k),
            from.rotation.slerp(face, k).normalize(),
        );
        self.follows = Some(pose);
        acts.drives.push((REEL, Drive::To(pose)));
    }

    /// The can runs out over the model, and the colour goes everywhere: over the hills, down the
    /// side of the table, along the boards and into the mouth on the wall.
    fn colour(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let hung = facts.cradled.get(HOOK).copied().flatten();
        if hung == Some(CAN) && facts.year == Year::Film && self.pours < POUR {
            if self.pours == 0.0 {
                acts.cue("colour-pours", POURS_AT + Vec3::Y * 0.5, 1.0);
                acts.cue("colour-pours-giant", outside(POURS_AT), 1.0);
            }
            self.pours += dt;
        }
        if hung == Some(CAN) && self.pours >= POUR {
            // Empty, it slips off the hook, and the other one off whatever holds that.
            acts.drives.push((CAN, Drive::Free(Vec3::new(0.25, 0.0, 0.35))));
        }
        if self.pours > 0.7 {
            if self.bloom == 0.0 {
                acts.cue("bloom", outside(POURS_AT), 1.0);
            }
            self.bloom = (self.bloom + dt / SPREAD).min(1.0);
        }
        if self.bloom >= 0.6 {
            acts.step(STEP_COLOUR);
        }
        if self.film && self.bloom > 0.0 {
            let k = self.bloom;
            let grow = |from: f32, to: f32| ((k - from) / (to - from)).clamp(0.0, 1.0);
            acts.leaks
                .push(Leak::new(outside(POURS_AT), 95.0 * grow(0.0, 0.8)));
            acts.leaks.push(Leak::new(POURS_AT, self.flood()));
            acts.leaks
                .push(Leak::new(Vec3::new(2.0, 0.35, -0.3), 1.5 * grow(0.5, 0.8)));
            acts.leaks
                .push(Leak::new(MOUTH + Vec3::X * 0.5, 2.6 * grow(0.65, 1.0)));
        } else if self.film && matches!(self.items[CAN], (_, true)) {
            // What is in the can shines out of it.
            let at = self.items[CAN].0.position;
            acts.leaks.push(Leak::new(at, 0.42));
            if self.tram == Tram::There || matches!(self.tram, Tram::Climbs(..)) {
                acts.leaks.push(Leak::new(at - Vec3::Y * 0.9, 0.7));
            }
        }
        let opens = self.bloom >= 0.9 && facts.is_done(STEP_REEL) && facts.is_done(STEP_COLOUR);
        let was = self.mouth;
        let to = f32::from(u8::from(opens));
        self.mouth += (to - self.mouth).clamp(-dt / 2.2, dt / 2.2);
        if was == 0.0 && self.mouth > 0.0 {
            acts.cue("mouth-opens", MOUTH, 1.0);
        }
    }

    /// What everybody looks at: what matters next.
    fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        let at = |index: usize| self.items[index].0.position;
        if !facts.is_done(STEP_BALL) {
            if facts.holds(BALL) {
                POURS_AT
            } else {
                at(BALL)
            }
        } else if !facts.is_done(STEP_TREE) {
            WHEEL_AT
        } else if matches!(self.tram, Tram::Stuck(_) | Tram::Climbs(..)) {
            self.ride(0).position
        } else if !facts.is_done(STEP_REEL) {
            if facts.holds(WHEEL) {
                self.rocked.place(super::buildings::reel_at())
            } else {
                at(WHEEL)
            }
        } else if !facts.is_done(STEP_COLOUR) {
            if facts.holds(CAN) {
                POURS_AT + Vec3::Y * 0.7
            } else {
                at(CAN)
            }
        } else {
            MOUTH
        }
    }

    fn receive(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let matter = self.matter(facts);
        self.manners -= dt;
        let ball = self.items[BALL].0.position;
        let nearest = (0..self.guests.len())
            .min_by(|a, b| {
                let far = |i: usize| self.guests[i].head().distance(matter);
                far(*a).total_cmp(&far(*b))
            })
            .unwrap_or(0);
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(Some(matter));
            let greets = facts.coloured(BALL) && ball.distance(guest.head()) < 1.7;
            if self.manners <= 0.0 && greets {
                guest.tip();
                self.manners = 7.0;
            } else if facts.stuck > PATIENCE && index == nearest {
                guest.act(Act::Point(matter));
            } else {
                guest.act(Act::Rest);
            }
            guest.step(dt);
        }
        // After two minutes the room shows how it goes, now and then, and stops again.
        let shown = facts.stuck - SHOWS;
        if shown > 0.0 && shown.rem_euclid(9.0) < dt {
            if !facts.is_done(STEP_BALL) {
                self.kick(
                    ground::on(Vec2::new(ground::VALLEY_X, ground::VALLEY_Z)),
                    0.5,
                );
                self.shake.y += 0.8;
                acts.cue("giant-thud", outside(POURS_AT), 0.4);
            } else if !facts.is_done(STEP_TREE) {
                self.marble.1 += 0.8;
                acts.cue("wheel-rattles", WHEEL_AT, 0.6);
            }
        }
    }
}

/// Seconds between two tries of the tram.
const NUDGES: f32 = 4.2;

/// How far the tram is into a try, `0.0..=1.0`: up to the tree, and slowly back.
fn nudge(t: f32) -> f32 {
    let k = t.rem_euclid(NUDGES) / NUDGES;
    if k < 0.08 {
        k / 0.08
    } else {
        (1.0 - (k - 0.08) * 1.6).max(0.0)
    }
}

/// Where the can pours, and where the handwheel is.
pub const POURS_AT: Vec3 = Vec3::new(-0.15, 0.85, -0.15);
pub const WHEEL_AT: Vec3 = Vec3::new(0.98, 1.13, 1.02);

impl Machine for Stage {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _reels: u8) {
        let is_done = |step: usize| done & (1 << step) != 0;
        if is_done(STEP_TREE) {
            (self.tree, self.tram) = (Tree::Off, Tram::There);
        }
        if is_done(STEP_REEL) {
            self.taken = true;
        }
        if is_done(STEP_COLOUR) {
            (self.pours, self.bloom) = (POUR, 1.0);
        }
        if is_done(STEP_COLOUR) && is_done(STEP_REEL) {
            self.mouth = 1.0;
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.film = facts.year == Year::Film;
        if let Some(feet) = facts.feet {
            self.player = Some((feet, (-facts.look.x).atan2(-facts.look.z)));
        }
        if let Some(wheel) = facts.toys.get(TOY_WHEEL) {
            self.wound = wheel.turns();
        }
        let tilt = ROCK * (self.wound / CYCLE * std::f32::consts::TAU).sin();
        // The table is heavy: it comes after the wheel.
        self.rocked.tilt += (tilt - self.rocked.tilt) * (1.0 - (-7.0 * dt).exp());
        let lit = facts.toys.get(TOY_CORD).is_none_or(|cord| cord.state == 0);
        self.roll(dt, facts, acts);
        self.settle(dt, lit);
        if self.film {
            self.haul(dt, acts);
            self.deliver(dt, acts);
            self.receive(dt, facts, acts);
        }
        self.trail(dt, facts, acts);
        self.colour(dt, facts, acts);
        let gone = [JUG, GLOBE].map(|i| self.items[i]);
        let mut sides = std::mem::take(&mut self.sides);
        sides.step(dt, facts, acts, self, gone);
        self.sides = sides;
        self.twins(facts, acts);
        acts.barrier(WALL_TRAM, self.tram != Tram::There);
        acts.barrier(WALL_MOUTH, self.open());
        acts.way = Some(self.open());
    }
}
