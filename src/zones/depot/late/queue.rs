//! The queue for the late tram: who stands in it, what they came in, and how they get in.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use crate::zones::guests::summer::{Bottom, Casual, Outfit, Top};
use crate::zones::guests::{Act, Bearing};

/// Everybody there is: the conductor, the lifeguard, and those who queue, from the gate back.
pub const CAST: usize = 14;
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

/// The denim of most of them.
const DENIM: Bottom = Bottom::Trousers(0x55749a);
const PALE: Bottom = Bottom::Trousers(0x86a3bf);
const WHITE: u32 = 0xf2eee4;

/// What each of them came in.
pub const OUTFITS: [Outfit; CAST] = [
    Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0ead8,
            trim: Some(0xc8402f),
        },
        Bottom::Shorts(0xc8402f),
    )
    .socks()
    .bands(0xc8402f),
    Outfit::new(
        Top::Blouson {
            cloth: 0xeab0bc,
            trim: 0x8fd0bd,
        },
        DENIM,
    ),
    Outfit::new(
        Top::Shirt {
            cloth: 0xe6dcc4,
            trim: Some(0xa8583c),
        },
        Bottom::Trousers(0xb09a72),
    ),
    Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e)).bands(WHITE),
    Outfit::new(
        Top::Blouson {
            cloth: 0x2aa4ac,
            trim: 0xd24a92,
        },
        Bottom::Trousers(0x2aa4ac),
    ),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0dc86,
            trim: None,
        },
        PALE,
    )
    .bands(0xf0a83c)
    .ring(0xf2c62e),
    Outfit::new(
        Top::Blouson {
            cloth: 0xb79ad8,
            trim: 0xf0d060,
        },
        DENIM,
    ),
    Outfit::new(Top::Print(0xffd9b8), Bottom::Shorts(0xe8e23c))
        .socks()
        .bands(0xee5a8c),
    Outfit::new(Top::Dress(0xfff6ee), Bottom::Nothing),
    Outfit::new(
        Top::Shirt {
            cloth: 0x6cbcd6,
            trim: Some(WHITE),
        },
        Bottom::Shorts(0x2f6fb4),
    )
    .socks(),
    Outfit::new(
        Top::Blouson {
            cloth: 0xf0ece2,
            trim: 0xe0683c,
        },
        PALE,
    ),
    Outfit::new(Top::Dress(0xffe08c), Bottom::Nothing),
    Outfit::new(
        Top::Shirt {
            cloth: 0x9ad0a0,
            trim: Some(0x3c7a6a),
        },
        Bottom::Trousers(0x6c7c8c),
    )
    .bands(WHITE),
];

/// How tall each of them is.
const SIZES: [f32; CAST] = [
    1.02, 1.0, 1.0, 1.03, 0.98, 1.0, 0.97, 1.01, 0.99, 0.95, 0.72, 0.98, 0.70, 1.04,
];

/// Where the platform doorway is along the car, and the top of the car's floor.
pub const DOOR_Z: f32 = TRAM_Z + (tram::DOORWAY.0 + tram::DOORWAY.1) * 0.5;
pub const FLOOR: f32 = tram::FLOOR + 0.012;
/// The place of the conductor by the gate, and at the nose of the car.
const BY_THE_GATE: (Vec3, f32) = (Vec3::new(1.30, 0.0, DOOR_Z - 0.95), PI);
const AT_THE_NOSE: (Vec3, f32) = (Vec3::new(4.05, 0.0, -6.15), -0.55);
/// How the conductor gets from one to the other: past the queue, and round the nose.
const ROUND: [Vec3; 3] = [
    Vec3::new(0.55, 0.0, DOOR_Z + 0.4),
    Vec3::new(1.05, 0.0, -5.75),
    Vec3::new(3.6, 0.0, -5.35),
];
/// The seat of the lifeguard: the floor under feet that hang.
pub const CHAIR: Vec3 = Vec3::new(3.6, 0.0, 6.6);
const HIGH: f32 = 1.62;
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
    let k = who.saturating_sub(FIRST) as f32;
    // Nobody stands quite in line.
    let off = 0.10 * (k * 2.4).sin();
    let at = Vec3::new(1.52 + off, 0.0, DOOR_Z + 1.05 + APART * k);
    (at, 0.14 * (k * 1.7 + 0.6).sin())
}

/// The seat of `who`: the floor under it, and which way they look from there.
fn seat(who: usize) -> (Vec3, f32) {
    let k = who.saturating_sub(FIRST);
    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
    let z = TRAM_Z - 2.9 + 1.05 * (k / 2) as f32;
    let at = Vec3::new(TRACKS[1] + side * 0.80, FLOOR + 0.05, z);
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
            guest.sized(SIZES[who])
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
    pub fn to_the_nose(&mut self) {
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
                    guest.settle(at + Vec3::Y * lift, yaw, dt);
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
