//! Nothing gets lost in the picture house. What lies where no hand gets to it, between the rows or
//! behind what came down from the ceiling, rolls back to where one can walk; and in 1936 there is
//! always somebody next to it who picks it up. A guest who has something that is none of theirs hands
//! it on to whoever it is for, and if it is for nobody they throw it back.

use relic::prelude::*;

use super::cord;
use super::relay::{Goal, Got, Hands, Relay};
use super::state::{BALL, DOORLET, PROGRAMMES};
use super::visits::{Pass, back};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{floor_y, seats};

/// How many things there are.
const ITEMS: usize = 6;
/// Slower than this, in metres per second, something lies still, and faster than that somebody has
/// thrown it.
const STILL: f32 = 0.25;
const THROWN: std::ops::Range<f32> = 0.9..30.0;
/// Seconds it lies where nobody gets to it until somebody picks it up, and until it rolls out by
/// itself.
pub const LEFT: f32 = 1.0;
const ROLLS: f32 = 1.8;
/// How fast it does.
const PACE: f32 = 1.3;
/// Seconds a guest looks at what they have caught, and until anything is caught again.
const LOOKS: f32 = 0.8;
const RESTS: f32 = 2.2;
/// What a guest hands on or back. A reel knows its own way, and so do the flowers.
const THEIRS: [usize; 4] = [BALL, DOORLET, PROGRAMMES[0], PROGRAMMES[1]];
/// Places nobody walks to, and where something there rolls to: the rows on either side of the aisle,
/// and the corner behind the rubble at the front.
const ROWS: (f32, f32, f32) = (0.8, 5.75, -3.62);
const CORNER: (Vec3, Vec3) = (Vec3::new(4.55, -0.5, -6.2), Vec3::new(7.0, 1.4, -3.62));
/// The balcony, and whatever else is over everybody's head.
const TOO_HIGH: f32 = 3.3;

/// Whether the player looks at `at`: `1.0` is straight at it.
pub fn looks_at(facts: &Facts<'_>, at: Vec3, straight: f32) -> bool {
    let to = (at - facts.eye).normalize_or_zero();
    facts.feet.is_some() && facts.look.dot(to) > straight
}

/// Where something at `at` has to go to be within reach again, if it is not.
fn way_out(at: Vec3) -> Option<Vec3> {
    let (near, far, front) = ROWS;
    let low = at.y < floor_y(at.z) + 1.45;
    // Where the seats were cleared out one can walk.
    let open = (seats::cleared().iter()).any(|(middle, half)| {
        let off = (at - *middle).abs();
        off.x < half.x && off.z < half.y
    });
    if low && !open && at.x.abs() > near && at.x.abs() < far && at.z > front {
        // Along the row, to the aisle in the middle.
        return Some(Vec3::new(0.0, at.y, at.z));
    }
    let (a, b) = CORNER;
    let cornered = at.cmpgt(a).all() && at.cmplt(b).all();
    cornered.then(|| Vec3::new(3.6, at.y, -4.7))
}

/// Whether nobody gets to something at `at`.
pub fn out_of_reach(at: Vec3) -> bool {
    way_out(at).is_some()
}

/// What a guest does with something of the player's.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Errand {
    /// Nothing. They have just thrown something, and leave it for so many seconds.
    Rests(f32),
    /// They hand this on.
    Passes(usize, Relay),
    /// This one looks for so many seconds at what they have got: guest, item.
    Looks(usize, usize, f32),
}

/// What lies about.
#[derive(Clone, Copy, Debug)]
pub struct Lost {
    /// By item: where it was, how fast it moves, and seconds it has lain still.
    was: [Vec3; ITEMS],
    speed: [f32; ITEMS],
    still: [f32; ITEMS],
    errand: Errand,
}

impl Default for Lost {
    fn default() -> Self {
        Self {
            was: [Vec3::ZERO; ITEMS],
            speed: [0.0; ITEMS],
            still: [0.0; ITEMS],
            errand: Errand::Rests(0.0),
        }
    }
}

impl Lost {
    /// Seconds item `index` has lain still.
    pub fn still(&self, index: usize) -> f32 {
        self.still.get(index).copied().unwrap_or_default()
    }

    /// Nobody catches anything for a moment: something is on its way back to the player.
    pub fn rest(&mut self) {
        if matches!(self.errand, Errand::Rests(_)) {
            self.errand = Errand::Rests(RESTS);
        }
    }

    /// The way of what is handed on.
    pub fn handed(&self) -> Option<Relay> {
        match self.errand {
            Errand::Passes(_, relay) => Some(relay),
            _ => None,
        }
    }

    /// Whether somebody has item `index`.
    pub fn has(&self, index: usize) -> bool {
        matches!(self.errand, Errand::Passes(one, _) | Errand::Looks(_, one, _) if one == index)
    }

    /// The guest who has something of the player's and looks at it.
    pub fn holder(&self) -> Option<usize> {
        match self.errand {
            Errand::Looks(who, ..) => Some(who),
            _ => None,
        }
    }

    /// Moves on by `dt`. `hands` are those of the audience while they have an eye for such things,
    /// `door` says whether some of them wait by the door for a ball, and `shown` is what one of them
    /// holds up anyway.
    pub fn step(
        &mut self,
        dt: f32,
        facts: &Facts<'_>,
        acts: &mut Acts,
        hands: Option<&Hands<'_>>,
        (door, shown): (bool, Option<usize>),
    ) {
        for (index, item) in facts.items.iter().enumerate().take(ITEMS) {
            let at = item.pose.position;
            let speed = at.distance(self.was[index]) / dt.max(1e-4);
            self.speed[index] = speed;
            let here = item.lies() && facts.tints.get(index).is_some_and(|t| t.year == facts.year);
            self.still[index] = if here && speed < STILL {
                self.still[index] + dt
            } else {
                0.0
            };
            self.was[index] = at;
        }
        if facts.feet.is_none() {
            return;
        }
        self.errand = match (hands, self.errand) {
            _ if facts.year == Year::Today => self.errand,
            (Some(hands), _) => self.run(dt, facts, acts, hands, (door, shown)),
            (None, Errand::Passes(index, _) | Errand::Looks(_, index, _)) => {
                acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                Errand::Rests(0.0)
            }
            (None, rests) => rests,
        };
        for (index, item) in facts.items.iter().enumerate().take(ITEMS) {
            let at = item.pose.position;
            let busy = matches!(self.errand, Errand::Passes(one, _) | Errand::Looks(_, one, _) if one == index);
            if busy || shown == Some(index) || facts.cradled.contains(&Some(index)) {
                continue;
            }
            // Once it rolls it goes on until it is out of there.
            let rolls = self.still[index] > ROLLS;
            if rolls && facts.year == Year::Film && cord::keeps(at) {
                // There is somebody behind the stage as well.
                let to = Vec3::new(at.x.clamp(3.7, 4.3), 1.0, -4.1);
                acts.cue("ball-caught", at, 0.5);
                acts.drives.push((index, back(facts, index, at, to)));
                self.still[index] = 0.0;
                continue;
            }
            if rolls && at.y > floor_y(at.z) + TOO_HIGH {
                acts.drives.push((index, Drive::Home));
            } else if let Some(to) = way_out(at).filter(|_| rolls) {
                let way = (to - at).with_y(0.0).normalize_or_zero() * PACE;
                acts.drives.push((index, Drive::Free(way)));
                // It is meant to, and that does not count as being thrown.
                self.still[index] = ROLLS + dt;
                self.was[index] = at + way * dt;
            }
        }
    }

    fn run(
        &self,
        dt: f32,
        facts: &Facts<'_>,
        acts: &mut Acts,
        hands: &Hands<'_>,
        (door, shown): (bool, Option<usize>),
    ) -> Errand {
        match self.errand {
            Errand::Rests(t) if t > 0.0 => Errand::Rests(t - dt),
            Errand::Rests(_) => {
                let found = THEIRS.into_iter().find_map(|index| {
                    let item = facts.items.get(index)?;
                    let here = facts.tints.get(index)?.year == Year::Film && item.lies();
                    let put = facts.cradled.contains(&Some(index)) || shown == Some(index);
                    let at = item.pose.position;
                    if !here || put || (door && index == BALL && Pass::among(at)) {
                        return None;
                    }
                    let caught = (THROWN.contains(&self.speed[index]))
                        .then(|| hands.under(at))
                        .flatten();
                    // What is worth something to those by the door is picked up wherever it lands.
                    let lost = out_of_reach(at);
                    let finds = lost || (door && index == BALL && facts.coloured(BALL));
                    let finds = finds && self.still[index] > LEFT;
                    let who = caught.or_else(|| finds.then(|| hands.beside(at, lost)).flatten())?;
                    Some((index, at, who))
                });
                found.map_or(Errand::Rests(0.0), |(index, at, who)| {
                    acts.cue("ball-caught", at, 0.6);
                    Errand::Passes(index, Relay::caught(at, who, hands, Goal::Door))
                })
            }
            Errand::Passes(index, relay) => {
                let to_door = door && index == BALL;
                match relay.step(dt, hands, false) {
                    Got::Along(on) => {
                        let to = Pose3::new(on.at(), self.turn(facts, index));
                        acts.drives.push((index, Drive::To(to)));
                        Errand::Passes(index, on)
                    }
                    // Only a ball is for somebody else.
                    Got::Caught(on) if to_door => {
                        acts.cue("ball-caught", on.at(), 0.45);
                        Errand::Passes(index, on)
                    }
                    Got::Caught(_) => (relay.who)
                        .map_or(Errand::Rests(RESTS), |who| Errand::Looks(who, index, 0.0)),
                    Got::Up | Got::Kept(_) => {
                        // Those by the door take it out of the air.
                        acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                        Errand::Rests(0.0)
                    }
                }
            }
            Errand::Looks(who, index, t) if t < LOOKS => {
                if let Some(at) = hands.over(who) {
                    let to = Pose3::new(at, self.turn(facts, index));
                    acts.drives.push((index, Drive::To(to)));
                }
                Errand::Looks(who, index, t + dt)
            }
            Errand::Looks(who, index, _) => {
                let from = hands.over(who).unwrap_or_default();
                let to = facts.feet.unwrap_or(from) + Vec3::Y * 1.2;
                acts.cue("ball-caught", from, 0.4);
                acts.drives.push((index, back(facts, index, from, to)));
                Errand::Rests(RESTS)
            }
        }
    }

    fn turn(&self, facts: &Facts<'_>, index: usize) -> Quat {
        (facts.items.get(index)).map_or(Quat::IDENTITY, |item| item.pose.rotation)
    }
}
