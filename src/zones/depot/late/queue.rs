//! The queue for the late tram: who stands in it, what they came in, and how they get in.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::state::LIFT;
use crate::zones::guests::summer::Casual;
use crate::zones::guests::summer::aboard::{self, like};
pub use crate::zones::guests::summer::aboard::{CAST, OUTFITS};
use crate::zones::guests::{Act, Bearing};

/// The conductor, by the gate.
pub const CONDUCTOR: usize = 0;
/// The lifeguard, on a high chair.
pub const LIFEGUARD: usize = 1;
/// The first in the queue.
pub const FIRST: usize = 2;
/// The one with the Walkman.
pub const LISTENER: usize = 5;
/// The one who can do more than tap a foot.
pub const DANCER: usize = 8;

/// The last two: somebody small, and whose hand they hold.
pub const CHILD: usize = 12;
pub const FATHER: usize = 13;

/// Where the platform doorway is along the car, and the top of the car's floor.
pub const DOOR_Z: f32 = TRAM_Z + (tram::DOORWAY.0 + tram::DOORWAY.1) * 0.5;
pub const FLOOR: f32 = tram::FLOOR + 0.012;
/// The place of the conductor by the gate, and at the nose of the car.
const BY_THE_GATE: (Vec3, f32) = (Vec3::new(1.30, 0.0, DOOR_Z - 0.95), PI);
const AT_THE_NOSE: (Vec3, f32) = (Vec3::new(1.05, 0.0, -6.35), -1.10);
/// How the conductor gets from one to the other: past the queue.
const ROUND: [Vec3; 1] = [Vec3::new(0.45, 0.0, DOOR_Z + 0.2)];
/// The seat of the lifeguard: the floor under feet that hang.
pub const CHAIR: Vec3 = Vec3::new(3.6, 0.0, 6.6);
const HIGH: f32 = 1.59;
/// How far apart people queue, in metres.
const APART: f32 = 0.78;
/// How fast they walk to the door, and seconds from one of them to the next.
const PACE: f32 = 1.35;
const NEXT: f32 = 1.05;
/// Nobody waits longer than this for the last of them, in seconds.
const PATIENCE: f32 = 40.0;

/// Where somebody is between the queue and their seat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// In the queue.
    Waits,
    /// On the way to this point of [`path`].
    Walks(usize),
    /// In their seat.
    Sits,
}

/// Everybody, and how far those who queue have got.
#[derive(Clone, Copy, Debug)]
pub struct Queue {
    pub all: [Casual; CAST],
    ways: [Way; CAST],
    /// How much of the way to the nose the conductor has set out on.
    legs: usize,
    /// Seconds since the gate was opened, if it was.
    boards: Option<f32>,
}

/// The place of `who` in the queue, and which way they face there.
pub fn place(who: usize) -> (Vec3, f32) {
    if who == CHILD {
        // Beside him, on the side of the aisle.
        let (at, yaw) = place(FATHER);
        return (at + Vec3::new(-0.44, 0.0, -0.04), yaw);
    }
    // The child takes up no place of its own.
    let nth = who.saturating_sub(FIRST);
    let k = (nth - usize::from(who == FATHER)) as f32;
    // Nobody stands quite in line.
    let off = 0.10 * (k * 2.4).sin();
    let at = Vec3::new(1.52 + off, 0.0, DOOR_Z + 1.05 + APART * k);
    (at, 0.14 * (k * 1.7 + 0.6).sin())
}

/// Where the hands of the last two meet, while both stand in their place: what `who` of them does.
pub fn hand_in_hand(who: usize) -> Option<Act> {
    let at = place(FATHER).0 + Vec3::new(-0.275, 0.80, -0.05);
    match who {
        CHILD => Some(Act::Take { left: false, at }),
        FATHER => Some(Act::Take { left: true, at }),
        _ => None,
    }
}

/// The seat of `who`: the floor under it, and which way they look from there. It is the one they have
/// on the ride, by the same window: this car is a hand's breadth shorter than that one.
fn seat(who: usize) -> (Vec3, f32) {
    const SHORTER: f32 = tram::BULKHEAD / 3.9;
    let (side, z) = aboard::SEATS[who];
    let at = Vec3::new(TRACKS[1] + side * aboard::SIDE, FLOOR, TRAM_Z + z * SHORTER);
    (at, side * FRAC_PI_2)
}

/// The way of `who` from the queue to their seat: up the step, onto the platform, through the door
/// into the saloon and along the aisle.
fn path(who: usize, leg: usize) -> Option<Vec3> {
    let (at, _) = seat(who);
    let aisle = Vec3::new(TRACKS[1], FLOOR, DOOR_Z);
    Some(match leg {
        0 => Vec3::new(1.42, 0.0, DOOR_Z),
        1 => Vec3::new(1.93, tram::STEP + 0.012, DOOR_Z),
        2 => Vec3::new(2.75, FLOOR, DOOR_Z),
        3 => aisle,
        4 => aisle.with_z(at.z),
        _ => return None,
    })
}

impl Default for Queue {
    fn default() -> Self {
        let all = std::array::from_fn(|who| {
            let guest = match who {
                CONDUCTOR => {
                    let (at, yaw) = BY_THE_GATE;
                    Casual::on_foot(at, yaw)
                }
                LIFEGUARD => Casual::new(CHAIR + Vec3::Y * HIGH, FRAC_PI_2, Bearing::Seated),
                _ => {
                    let (at, yaw) = place(who);
                    Casual::on_foot(at, yaw)
                }
            };
            like(guest, who)
        });
        Self {
            all,
            ways: [Way::Waits; CAST],
            legs: 0,
            boards: None,
        }
    }
}

impl Queue {
    /// Lets everybody in, one after the other.
    pub fn board(&mut self) {
        self.boards.get_or_insert(0.0);
    }

    /// Puts everybody in their seat at once.
    #[cfg(test)]
    pub fn seat_all(&mut self) {
        self.boards = Some(PATIENCE);
        for who in FIRST..CAST {
            let (at, yaw) = seat(who);
            self.all[who] = like(Casual::on_foot(at, yaw), who);
            self.ways[who] = Way::Sits;
        }
        let (at, yaw) = AT_THE_NOSE;
        self.all[CONDUCTOR] = like(Casual::on_foot(at, yaw), CONDUCTOR);
        self.legs = ROUND.len() + 1;
    }

    /// Whether they have been let in.
    pub fn called(&self) -> bool {
        self.boards.is_some()
    }

    /// Whether everybody is in, clear of the door.
    pub fn aboard(&self) -> bool {
        self.boards.is_some_and(|t| t > PATIENCE)
            || (self.ways.iter().skip(FIRST)).all(|way| matches!(way, Way::Sits | Way::Walks(4..)))
    }

    /// Whether `who` still stands in the queue.
    pub fn waits(&self, who: usize) -> bool {
        self.ways.get(who) == Some(&Way::Waits)
    }

    /// Sends the conductor on towards the nose of the car.
    pub fn walk_to_the_nose(&mut self) {
        let (at, yaw) = AT_THE_NOSE;
        let staff = &mut self.all[CONDUCTOR];
        if staff.there() && self.legs <= ROUND.len() {
            let to = ROUND.get(self.legs).copied().unwrap_or(at);
            staff.go(to, PACE, yaw);
            self.legs += 1;
        }
    }

    /// Whether the conductor is at the nose of the car.
    pub fn at_the_nose(&self) -> bool {
        self.legs > ROUND.len() && self.all[CONDUCTOR].there()
    }

    /// Moves everybody on by `dt` seconds. `feet` are the player's, whom nobody stands in the way of,
    /// and `lift` is how far the car is off the ground.
    pub fn step(&mut self, dt: f32, beat: f32, feet: Option<Vec3>, lift: f32) {
        if let Some(t) = &mut self.boards {
            *t += dt;
        }
        for who in FIRST..CAST {
            let guest = &mut self.all[who];
            match self.ways[who] {
                Way::Waits => {
                    let turn = NEXT * (who - FIRST) as f32 + 0.6;
                    if self.boards.is_some_and(|t| t > turn) {
                        guest.watch(None);
                        guest.act(Act::Hang);
                        guest.tap(false);
                        guest.topple(false);
                        self.ways[who] = Way::Walks(0);
                        if let Some(to) = path(who, 0) {
                            guest.go(to, PACE, 0.0);
                        }
                    } else {
                        aside(guest, place(who).0, feet, dt);
                    }
                }
                Way::Walks(leg) => {
                    let near =
                        path(who, leg).is_none_or(|to| guest.manner.feet().distance(to) < 0.16);
                    if near {
                        self.ways[who] = Way::Walks(leg + 1);
                        if let Some(to) = path(who, leg + 1) {
                            guest.go(to, PACE, 0.0);
                        } else {
                            let (at, yaw) = seat(who);
                            guest.stand_and_sit(at, yaw);
                            self.ways[who] = Way::Sits;
                        }
                    }
                }
                Way::Sits => {
                    let (at, yaw) = seat(who);
                    // When the ground is far enough below, they get up one by one to see it.
                    let sees = LIFT * (0.45 + 0.5 * who as f32 / CAST as f32);
                    if lift > sees {
                        let row = if yaw > 0.0 { -0.40 } else { -0.74 };
                        let by = Vec3::new(TRACKS[1] + row, at.y + lift, at.z);
                        guest.look_out(by, FRAC_PI_2, dt);
                        guest.act(if who % 4 == 1 { Act::Wave } else { Act::Hang });
                    } else {
                        guest.settle(at + Vec3::Y * lift, yaw, dt);
                    }
                }
            }
        }
        for guest in &mut self.all {
            guest.step(dt, beat);
        }
    }
}

/// Lets `guest`, whose place is `home`, make room for whoever is at `feet`.
fn aside(guest: &mut Casual, home: Vec3, feet: Option<Vec3>, dt: f32) {
    let away = feet.map_or(Vec3::ZERO, |feet| {
        let off = (home - feet).with_y(0.0);
        let near = 0.95 - off.length();
        if near <= 0.0 {
            return Vec3::ZERO;
        }
        off.normalize_or(Vec3::X) * near.min(0.55)
    });
    let at = guest.manner.feet();
    let to = home + away;
    guest.slide(at + (to - at) * (1.0 - (-5.0 * dt).exp()));
}
