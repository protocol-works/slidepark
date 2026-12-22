//! What goes on at Terminus, visit by visit. Everything that comes along with a visit is one enum, and
//! what a thing does is worked out from it, so that the pictures only have to read it.
//!
//! The rule of the last lap holds for every loose thing: it falls the way things fell where it was last
//! picked up.

use relic::prelude::*;

use super::double::Hangs;
use super::plan::{self, STEPS};
use crate::interact::fall::Fall;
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

/// What can be used.
pub const CORD: usize = 0;

/// What can be hit.
pub const FLAPS: usize = 0;

/// Walls that come and go.
pub const BASKET: u32 = 0;
pub const LID: u32 = 1;
pub const SIDES: u32 = 2;
pub const IRIS: u32 = 5;
pub const DAIS: u32 = 6;
pub const DAIS_PARTS: u32 = 7;
pub const TOWER: u32 = DAIS + DAIS_PARTS;
pub const TOWER_PARTS: u32 = 8;
pub const STAIR: u32 = TOWER + TOWER_PARTS;

/// Flags for what shows itself.
pub const POT_TAKEN: u32 = 0;
pub const VISIT: u32 = 1;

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

    fn step(&mut self, dt: f32, seconds: f32) {
        if let Self::Opens(t) = self {
            *t += dt;
            if *t >= seconds {
                *self = Self::Open;
            }
        }
    }
}

/// A piece of the stair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// Whether it is there at all, and not lying about elsewhere as a loose thing.
    pub here: bool,
    /// Where it comes from.
    pub from: Pose3,
    /// How far it is on its way into its place, `0.0..=1.0`.
    pub way: f32,
}

/// Seconds the pole takes to come down and hang still, the diamond to reach the goggles, the basket to
/// lift, a step to fly, the hatch and a third of the iris to open.
pub const FALLS: f32 = 2.4;
pub const GIVES: f32 = 0.9;
pub const LIFTS: f32 = 3.2;
const FLIES: f32 = 1.15;
pub const SWINGS: f32 = 1.4;
pub const TURNS: f32 = 2.6;

/// Seconds from one knock of the knot against the tram to the next.
const KNOCKS: f32 = 7.39;

/// How slowly things rise and sink in the water.
const AFLOAT: f32 = 0.32;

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
    pub basket: Leaf,
    /// The ring on the hook does not lift it.
    pub dry: bool,
    pub stair: [Piece; STEPS],
    /// The wall of the tower is the floor.
    pub wall: bool,
    pub hatch: Leaf,
    /// How often the bell was rung for the clock, how far it has opened, and when it was last rung.
    pub rung: u8,
    pub iris: f32,
    pub bell: f32,
    /// Seconds since something was thrown at the flap board.
    pub struck: f32,
    held: [bool; THINGS],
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
            basket: Leaf::Shut,
            dry: false,
            stair: std::array::from_fn(|k| Piece {
                here: !LENT.contains(&k),
                from: heap(k),
                way: 0.0,
            }),
            wall: false,
            hatch: Leaf::Shut,
            rung: 0,
            iris: 0.0,
            bell: 99.0,
            struck: 99.0,
            held: [false; THINGS],
        }
    }
}

/// From standing to standing.
pub fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// How piece `k` of the stair lies on the setts.
pub fn heap(k: usize) -> Pose3 {
    // Metres out from the foot of the stair and to its right, the turn, and what it leans at.
    const LIE: [(f32, f32, f32, f32); STEPS] = [
        (1.2, -1.9, 0.5, 0.0),
        (0.3, 2.2, -0.8, 0.0),
        (0.75, 2.5, 0.35, 0.09),
        (0.0, 0.0, 0.0, 0.0),
        (0.0, 0.0, 0.0, 0.0),
        (-1.3, -2.1, 1.3, 0.0),
        (-1.5, 1.9, 0.2, 0.0),
        (-0.4, -2.5, -0.4, 0.0),
        (-3.3, 1.75, 1.45, 0.0),
    ];
    let (out, side, turn, lean) = LIE[k % STEPS];
    let foot = plan::stair(0).0.with_y(0.0);
    let half = plan::SLAB.y * 0.5;
    let up = half + if lean > 0.0 { plan::SLAB.y + 0.02 } else { 0.005 };
    Pose3::new(
        foot + Vec3::new(out, up, side),
        Quat::from_rotation_y(turn) * Quat::from_rotation_z(lean),
    )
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
            (self.pole, self.basket) = (Pole::Bare, Leaf::Open);
        }
        if lit > 1 {
            for piece in &mut self.stair {
                (piece.here, piece.way) = (true, 1.0);
            }
        }
        if lit > 2 {
            self.hatch = Leaf::Open;
        }
    }

    /// Which way the tip of the pole is from its foot, and how far.
    pub fn tip(&self) -> Vec3 {
        let (up, down) = (plan::CAUGHT - plan::POLE, plan::DOWN - plan::POLE);
        let t = match self.pole {
            Pole::Up => return plan::CAUGHT + sway(self.time) * 0.05,
            Pole::Falls(t) => t,
            Pole::Gives(_) | Pole::Bare => FALLS + 9.0,
        };
        // It drops, catches on its spring and dies down.
        let k = if t < 0.9 {
            (t / 0.9) * (t / 0.9)
        } else {
            1.0 - 0.13 * (-(t - 0.9) * 2.6).exp() * ((t - 0.9) * 7.0).sin()
        };
        let turn = Quat::from_rotation_arc(up.normalize(), down.normalize());
        let way = Quat::IDENTITY.slerp(turn, k.min(1.0)) * up.normalize();
        let over = if k > 1.0 { (k - 1.0) * 2.0 } else { 0.0 };
        let long = up.length() + (down.length() - up.length()) * k.min(1.0);
        plan::POLE + way * long - Vec3::Y * over
    }

    /// Where the diamond is, if it is not in the goggles yet.
    pub fn diamond(&self) -> Option<Vec3> {
        let hangs = self.tip() - Vec3::Y * 0.12;
        match self.pole {
            Pole::Up | Pole::Falls(_) => Some(hangs),
            Pole::Gives(t) => Some(hangs.lerp(self.eye, ease(t / GIVES))),
            Pole::Bare => None,
        }
    }

    /// The turn of the basket about its hinge.
    pub fn lifted(&self) -> f32 {
        self.basket.open(LIFTS) * 2.05
    }

    /// The edge of the basket the chain is made fast to, and which way the chain goes from there.
    pub fn chain(&self) -> (Vec3, Vec3) {
        let through = plan::THROUGH[0];
        let across = through.cross(Vec3::Y);
        let hinge = plan::hinge();
        let turn = Quat::from_axis_angle(across, -self.lifted());
        let edge = hinge + turn * (plan::rim() - hinge);
        let k = self.basket.open(LIFTS);
        let swing = 0.05 * (self.time * 0.9).sin() * (1.0 - k);
        let angle = std::f32::consts::PI * ease(k * 1.25) + swing;
        // Down, out over the round, and up.
        let way = Vec3::NEG_Y * angle.cos() - through * angle.sin();
        (edge, way)
    }

    /// Where piece `k` of the stair is now.
    pub fn piece(&self, k: usize) -> Pose3 {
        let piece = &self.stair[k % STEPS];
        let (top, size) = plan::stair(k);
        let to = Pose3::new(top - Vec3::Y * size.y * 0.5, Quat::IDENTITY);
        if piece.way >= 1.0 {
            return to;
        }
        let e = ease(piece.way);
        // Lying there they twitch, one after the other, as if somebody had called them.
        let beat = (self.time * 0.26 + k as f32 * 0.171).fract();
        let twitch = if self.lit == 1 && beat < 0.16 {
            (beat / 0.16 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        let arc = Vec3::Y * (4.0 * e * (1.0 - e) * 0.8 + twitch * 0.10 * (1.0 - e));
        let tilt = Quat::from_rotation_x(twitch * 0.09 * (1.0 - e));
        Pose3::new(
            piece.from.position.lerp(to.position, e) + arc,
            piece.from.rotation.slerp(to.rotation, e) * tilt,
        )
    }

    /// Whether all of the stair is joined.
    pub fn joined(&self) -> bool {
        self.stair.iter().all(|piece| piece.way >= 1.0)
    }

    /// How things fall for whoever picks one up now.
    fn falls(&self) -> Fall {
        if self.wall {
            Fall::new(Vec3::Z, 1.0)
        } else if self.beside && self.lit == 0 {
            Fall::up(AFLOAT)
        } else {
            Fall::down(1.0)
        }
    }

    fn hands(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        for index in 0..THINGS {
            let held = facts.holds(index);
            if held && !self.held[index] {
                acts.fall(index, self.falls());
                if index == RING {
                    self.dry = !(self.beside && self.lit == 0);
                }
            }
            self.held[index] = held;
        }
    }

    /// The first visit: up there something glints, and the way on is as high.
    fn first(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        match &mut self.pole {
            Pole::Up => {
                if facts.is_done(ROPE) {
                    self.pole = Pole::Falls(0.0);
                    acts.cue("terminus-pole", plan::POLE, 0.9);
                } else if self.time % KNOCKS < dt {
                    acts.cue("terminus-knock", plan::KNOT, 0.8);
                }
            }
            Pole::Falls(t) => {
                *t += dt;
                let t = *t;
                if let (true, Some(_)) = (t > FALLS, facts.feet) {
                    let to = self.tip() - facts.eye;
                    let looks = to.normalize_or(facts.look).dot(facts.look);
                    if to.length() < 0.8 || (to.length() < 2.4 && looks > 0.94) {
                        self.pole = Pole::Gives(0.0);
                    }
                }
            }
            Pole::Gives(t) => {
                *t += dt;
                if *t >= GIVES {
                    self.pole = Pole::Bare;
                    acts.cue("terminus-diamond", facts.eye, 0.8);
                    acts.diamond = true;
                }
            }
            Pole::Bare => {}
        }
        if self.basket == Leaf::Shut && facts.cradled.first().is_some_and(Option::is_some) {
            if self.dry {
                acts.objective = Some("The ring just hangs there. It has not been in the water yet");
            } else {
                self.basket = Leaf::Opens(0.0);
                acts.drives.push((RING, Drive::Away));
                acts.cue("terminus-basket", plan::hook(), 0.8);
            }
        }
        self.basket.step(dt, LIFTS);
        if self.basket == Leaf::Open {
            acts.step(LIFTED);
        }
    }

    /// The second: the steps to the next arch are in pieces.
    fn second(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (item, k) in SLABS.into_iter().zip(LENT) {
            let (Some(state), Some(tint)) = (facts.items.get(item), facts.tints.get(item)) else {
                continue;
            };
            let free = !state.is_held() && tint.year == Year::Beside && self.beside;
            if free && !self.stair[k].here {
                // Let go of next door, it goes where it belongs.
                self.stair[k] = Piece {
                    here: true,
                    from: state.pose,
                    way: 0.0,
                };
                acts.drives.push((item, Drive::Away));
                acts.cue("terminus-rises", state.pose.position, 0.6);
            }
        }
        for (k, piece) in self.stair.iter_mut().enumerate() {
            let was = piece.way;
            let lent = LENT.contains(&k);
            let late = if lent { 0.0 } else { 0.35 + 0.22 * k as f32 };
            if self.beside && piece.here && (self.since > late) {
                piece.way = (piece.way + dt / FLIES).min(1.0);
                if piece.way >= 1.0 && was < 1.0 {
                    acts.cue("terminus-step", plan::stair(k).0, 0.7);
                }
            } else if !self.beside {
                piece.way = (piece.way - dt / 0.8).max(0.0);
                if lent && piece.way <= 0.0 {
                    piece.from = heap_of_lent(k);
                }
            }
        }
        if self.joined() {
            acts.step(MENDED);
        }
    }

    /// The third: whoever puts the diamond on at the foot of the tower stands on its wall.
    fn third(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let switched = self.since == 0.0;
        if let (true, Some(feet)) = (switched, facts.feet) {
            let off = feet - plan::TOWER;
            let near = off.x.abs() < plan::TOWER_HALF + 0.3 && off.z < 0.2 && off.z > -4.2;
            if self.beside && near && feet.y < 1.0 {
                self.wall = true;
                let x = off.x.clamp(-1.2, 1.2);
                let on = plan::TOWER + Vec3::new(x, 0.75, 0.0);
                acts.footing = Footing::air(1.0).on(Vec3::NEG_Z);
                // Ahead is up, where the sky was.
                acts.put = Some((on, yaw_up(), 0.0));
            } else if self.wall {
                self.wall = false;
                acts.footing = Footing::default();
                let down = feet.with_z(plan::TOWER.z - 0.75);
                acts.put = Some((down, std::f32::consts::PI, 0.0));
            }
        }
        if !self.beside {
            self.wall = false;
        }
        if self.hatch == Leaf::Shut && facts.holds(POT) {
            self.hatch = Leaf::Opens(0.0);
            acts.cue("terminus-hatch", plan::TOWER + Vec3::Y * plan::HATCH, 0.7);
        }
        self.hatch.step(dt, SWINGS);
        if self.hatch == Leaf::Open {
            acts.step(OPENED);
        }
    }

    /// The last: the bell of the tram opens the clock.
    fn last(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.used == Some(CORD) && self.rung < 3 && self.bell > 1.2 {
            self.rung += 1;
            acts.cue("terminus-iris", plan::CLOCK + Vec3::Y * 2.3, 0.9);
        }
        let to = f32::from(self.rung) / 3.0;
        self.iris += (to - self.iris).clamp(0.0, dt / (3.0 * TURNS));
        if self.iris > 0.995 {
            acts.step(RUNG);
        }
    }
}

/// Where a lent slab falls when the stair comes apart: beside the others.
fn heap_of_lent(k: usize) -> Pose3 {
    let foot = plan::stair(0).0.with_y(plan::SLAB.y * 0.5 + 0.005);
    let side = if k == LENT[0] { -1.45 } else { 1.4 };
    Pose3::new(
        foot + Vec3::new(2.0, 0.0, side),
        Quat::from_rotation_y(side * 0.7),
    )
}

/// A breath of wind.
pub fn sway(time: f32) -> Vec3 {
    Vec3::new((time * 0.71).sin(), 0.0, (time * 0.53 + 1.0).sin())
}

/// The heading that looks up the front of the tower, in the frame of whoever stands on it.
pub fn yaw_up() -> f32 {
    let stance = crate::player::stance(Vec3::NEG_Z);
    crate::zone::yaw_towards(Vec3::ZERO, stance.inverse() * Vec3::Y)
}

impl Machine for Terminus {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, _done: u8, story: Story) {
        self.visit(story.lit);
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.here += dt;
        self.bell += dt;
        self.struck += dt;
        if facts.struck == Some(FLAPS) {
            self.struck = 0.0;
            acts.cue("terminus-flaps", super::shelter::BOARD, 0.9);
        }
        if facts.lit != self.lit {
            self.visit(facts.lit);
        }
        let beside = facts.year == Year::Beside;
        self.since = if beside == self.beside {
            self.since + dt
        } else {
            0.0
        };
        self.beside = beside;
        self.eye = facts.eye;
        self.feet = facts.feet;
        acts.way = Some(true);
        acts.objective = Some(match (self.lit, self.pole, self.basket) {
            (0, Pole::Up, _) => "The tram has caught something",
            (0, Pole::Falls(_) | Pole::Gives(_), _) => "It has come down to have a look at you",
            (0, _, Leaf::Shut) => "That is rather high up for a slide",
            (0, ..) => "It is open",
            (1, ..) if !self.joined() => "These used to be steps",
            (2, ..) if self.hatch == Leaf::Shut => "Somebody up there waters the plants",
            (3, ..) if self.iris < 0.99 => "Everybody is here. The clock is shut",
            _ => "The slide",
        });
        acts.footing = match (self.lit, self.beside, self.wall) {
            (0, true, _) => Footing::water(),
            (2, true, true) => Footing::air(1.0).on(Vec3::NEG_Z),
            _ => Footing::default(),
        };
        for step in [ROPE, LIFTED, MENDED, OPENED].into_iter().take(match self.lit {
            0 => 0,
            1 => 2,
            2 => 3,
            _ => 4,
        }) {
            acts.step(step);
        }
        self.hands(facts, acts);
        match self.lit {
            0 => self.first(dt, facts, acts),
            1 => self.second(dt, facts, acts),
            2 => self.third(dt, facts, acts),
            _ => self.last(dt, facts, acts),
        }
        if facts.used == Some(CORD) {
            self.bell = 0.0;
            acts.cue("tram-bell", plan::CORD, 0.9);
            let over = Hangs::on(self.lit, self.here).over(plan::CORD);
            acts.cue("terminus-answer", over, 0.8);
        }
        for (index, k) in SLABS.into_iter().zip(LENT) {
            // Once the stair is mended for good nothing of it lies about.
            if self.lit > 1 && self.stair[k].here && facts.items.get(index).is_some_and(|i| !i.gone()) {
                acts.drives.push((index, Drive::Away));
            }
        }
        acts.flag(POT_TAKEN, self.hatch != Leaf::Shut);
        for k in 0..4 {
            acts.flag(VISIT + k, u32::from(self.lit) >= k);
        }
        acts.barrier(BASKET, self.basket == Leaf::Open);
        acts.barrier(LID, self.lit < 2 || self.hatch != Leaf::Shut);
        for k in 0..3 {
            acts.barrier(SIDES + k, !self.wall);
        }
        acts.barrier(IRIS, self.lit < 3 || self.iris > 0.995);
        for k in 0..DAIS_PARTS {
            acts.barrier(DAIS + k, self.lit < 3);
        }
        for k in 0..TOWER_PARTS {
            acts.barrier(TOWER + k, self.lit < 2);
        }
        for (k, piece) in self.stair.iter().enumerate() {
            acts.barrier(STAIR + k as u32, piece.way < 1.0);
        }
    }
}
