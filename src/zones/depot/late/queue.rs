//! The queue for the late tram: who stands in it, what they came in, and how they get in.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::state::{LIFT, leave};
use crate::links::late::night;
use crate::zones::guests::summer::aboard;
pub use crate::zones::guests::summer::aboard::CAST;
use crate::zones::guests::summer::{Casual, Outfit};
use crate::zones::guests::{Act, Bearing};

/// The conductor, by the gate.
pub const CONDUCTOR: usize = 0;
/// The lifeguard, on a high chair.
pub const LIFEGUARD: usize = 1;
/// The first in the queue.
pub const FIRST: usize = 2;
/// The one with the Walkman, who came late: the last in the queue, next to the shelf with what is lost.
pub const LISTENER: usize = 13;
/// The one who can do more than tap a foot.
pub const DANCER: usize = 8;

/// Somebody small, and whose hand they hold.
pub const CHILD: usize = 10;
pub const FATHER: usize = 11;

/// Where the platform doorway is along the car, and the top of the car's floor.
pub const DOOR_Z: f32 = TRAM_Z + (tram::DOORWAY.0 + tram::DOORWAY.1) * 0.5;
/// Both doorways of the late tram: that one, and the one at the end where it goes.
pub const DOORS: [f32; 2] = [DOOR_Z, 2.0 * TRAM_Z - DOOR_Z];
pub const FLOOR: f32 = tram::FLOOR + 0.012;
/// The place of the conductor beside the queue, where whoever comes in sees all of him, and at the nose of the car.
const BY_THE_QUEUE: (Vec3, f32) = (Vec3::new(0.30, 0.0, -2.6), PI);
/// He stands clear of what he points at, and of the child on its way to the door.
const AT_THE_NOSE: (Vec3, f32) = (Vec3::new(0.25, 0.0, -7.05), -1.65);
/// And once the car hangs in the air, between its two doors, where he is seen from either end of it.
const BETWEEN: (Vec3, f32) = (Vec3::new(0.35, 0.0, TRAM_Z - 0.6), 0.9);
/// How far from there he may have stepped to make room, in metres.
const NEARLY: f32 = 1.2;
/// How the conductor gets from the first to the second: past the queue.
const ROUND: [Vec3; 1] = [Vec3::new(0.30, 0.0, -4.8)];
/// How he gets in himself at the end, to where he stands on the ride: to the foot of the steps at the front, up them,
/// and in, so that he passes nobody in the car. How far off the ground each of these is while that hangs in the air is the lift's to say.
const IN: [Vec3; 4] = [
    Vec3::new(0.36, 0.0, DOORS[1]),
    Vec3::new(1.90, tram::STEP + 0.012, DOORS[1]),
    Vec3::new(2.75, FLOOR, DOORS[1]),
    Vec3::new(TRACKS[1] + night::STAFF.0, FLOOR, TRAM_Z + night::STAFF.1),
];
/// Seconds he lets somebody stand in his way in the car.
const BEARS: f32 = 2.5;
/// What there is to see through the wall with the doors once it is open.
const SIGHT: Vec3 = Vec3::new(-3.4, 6.0, -30.0);
/// The seat of the lifeguard: the floor under feet that hang.
pub const CHAIR: Vec3 = Vec3::new(3.6, 0.0, 6.6);
/// He looks at the shelf and along the queue, and into the sun.
pub const CHAIR_YAW: f32 = 0.62;
const HIGH: f32 = 1.59;
/// How far apart people queue, in metres.
const APART: f32 = 0.88;
/// How high the benches of the car are over its floor, and how far from the middle those kneel who look out.
const BENCH: f32 = 0.462;
const KNEELS: f32 = 0.80;
/// How fast they walk to the door, and seconds from one of them to the next.
const PACE: f32 = 1.35;
const NEXT: f32 = 0.70;
/// Nobody waits longer than this for the last of them, in seconds.
const PATIENCE: f32 = 40.0;
/// How close to somebody who walks the player has to be to be in the way, how far ahead they look for that, and
/// how far to the side they pass.
const IN_THE_WAY: (f32, f32, f32) = (0.50, 1.0, 0.62);

/// How far from the player's feet somebody in the queue keeps theirs, in metres.
const KEEPS: f32 = 0.62;
/// How fast they step round them, in metres a second.
const ROUND_THEM: f32 = 2.4;

/// Who in the car of the ride `who` is.
const fn rides(who: usize) -> usize {
    match who {
        5 => 11,
        CHILD => 12,
        FATHER => 13,
        12 => 10,
        LISTENER => 5,
        _ => who,
    }
}

/// What each of them came in.
pub fn outfits() -> [Outfit; CAST] {
    std::array::from_fn(|who| aboard::OUTFITS[rides(who)])
}

/// `guest` as `who` is.
fn like(guest: Casual, who: usize) -> Casual {
    aboard::like(guest, rides(who))
}

/// Where between the two rows `who` sits, and how far along them.
fn sits_at(who: usize) -> (f32, f32) {
    aboard::seat(rides(who))
}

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

/// The windows of the car when that hangs `lift` high, for whoever waves to somebody in it.
pub fn car(lift: f32) -> Vec3 {
    Vec3::new(TRACKS[1], tram::WAIST + 0.5 + lift, TRAM_Z)
}

/// Everybody, and how far those who queue have got.
#[derive(Clone, Copy, Debug)]
pub struct Queue {
    pub all: [Casual; CAST],
    ways: [Way; CAST],
    /// How much of the way to the nose the conductor has set out on.
    legs: usize,
    /// Whether he is to stand between the doors.
    between: bool,
    /// How much of the way [`IN`] he has set out on, whether he is to, and seconds he has had to wait on it.
    climbs: usize,
    let_in: bool,
    waited: f32,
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
    let k = (nth - usize::from(who >= FATHER)) as f32;
    // Nobody stands quite in line, and the line slants, so that whoever comes in sees all of them side by side.
    let off = 0.08 * (k * 2.4).sin() + 0.075 * k;
    let at = Vec3::new(1.36 + off, 0.0, DOOR_Z + 1.05 + APART * k);
    (at, 0.14 * (k * 1.7 + 0.6).sin())
}

/// Where the hands of those two meet, who are at `child` and at `father`: what `who` of them does.
fn hand_in_hand(who: usize, child: Vec3, father: Vec3) -> Option<Act> {
    if child.distance(father) > 0.68 {
        return None;
    }
    let at = father.lerp(child, 0.62) + Vec3::Y * 0.80;
    match who {
        CHILD => Some(Act::Take { left: false, at }),
        FATHER => Some(Act::Take { left: true, at }),
        _ => None,
    }
}

/// The seat of `who`: the floor under it, and which way they look from there. It is the one they have
/// on the ride, by the same window: this car is a hand's breadth shorter than that one.
fn seat(who: usize) -> (Vec3, f32) {
    let (at, yaw) = berth(who);
    (at.with_z(TRAM_Z + (at.z - TRAM_Z) * tram::BULKHEAD / 3.9), yaw)
}

/// The same to the centimetre as it is there: they have taken it by the time the ride begins.
fn berth(who: usize) -> (Vec3, f32) {
    let (side, z) = sits_at(who);
    let at = Vec3::new(TRACKS[1] + side * aboard::SIDE, FLOOR, TRAM_Z + z);
    (at, side * FRAC_PI_2)
}

/// Where `who` kneels to look out, and which way: those who sat on the left all along the front half of that bench, one
/// beside the other, so that the rest of the windows and the way to them are free; and the others at their own window.
fn window(who: usize) -> (Vec3, f32) {
    let (at, _) = seat(who);
    let (side, own) = sits_at(who);
    let z = if side < 0.0 {
        let left = |other: &usize| sits_at(*other).0 < 0.0;
        let before = |other: &usize| sits_at(*other).1 < own;
        let nth = (FIRST..CAST).filter(left).filter(before).count();
        TRAM_Z - 3.25 + 0.60 * nth as f32
    } else {
        at.z
    };
    (Vec3::new(TRACKS[1] + side * KNEELS, at.y, z), -side * FRAC_PI_2)
}

/// The way of `who` from the queue to their seat: up the step, onto the platform, through the door
/// into the saloon and along the aisle.
fn path(who: usize, leg: usize) -> Option<Vec3> {
    let (at, _) = seat(who);
    let aisle = Vec3::new(TRACKS[1], FLOOR, DOOR_Z);
    Some(match leg {
        // Beside him as far as the step.
        0 if who == CHILD => Vec3::new(1.08, 0.0, DOOR_Z + 0.06),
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
                    let (at, yaw) = BY_THE_QUEUE;
                    Casual::on_foot(at, yaw)
                }
                LIFEGUARD => Casual::new(CHAIR + Vec3::Y * HIGH, CHAIR_YAW, Bearing::Seated),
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
            between: false,
            climbs: 0,
            let_in: false,
            waited: 0.0,
            boards: None,
        }
    }
}

impl Queue {
    /// Lets everybody in, one after the other.
    pub fn board(&mut self) {
        self.boards.get_or_insert(0.0);
        for guest in &mut self.all[FIRST..] {
            guest.watch(None);
            guest.act(Act::Hang);
            guest.tap(false);
            guest.topple(false);
        }
    }

    /// What father and child do, who hold hands as long as they stand and walk side by side.
    pub fn hands(&self, who: usize) -> Option<Act> {
        let together = |who: usize| matches!(self.ways[who], Way::Waits | Way::Walks(0));
        let feet = |who: usize| self.all[who].manner.feet();
        (together(CHILD) && together(FATHER))
            .then(|| hand_in_hand(who, feet(CHILD), feet(FATHER)))
            .flatten()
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
        let arrived = self.legs == 0 || self.conducted();
        let staff = &mut self.all[CONDUCTOR];
        if arrived && staff.there() && self.legs <= ROUND.len() {
            let to = ROUND.get(self.legs).copied().unwrap_or(at);
            staff.go(to, PACE, yaw);
            self.legs += 1;
        }
    }

    /// Has the conductor stand between the doors, once he has been to the nose.
    pub fn stand_between(&mut self) {
        self.between |= self.legs > ROUND.len();
    }

    /// Where the conductor walks to now, and which way he looks there.
    fn conducts(&self) -> (Vec3, f32) {
        let last = if self.between { BETWEEN } else { AT_THE_NOSE };
        let next = self.legs.checked_sub(1).and_then(|leg| ROUND.get(leg));
        next.map_or(last, |at| (*at, last.1))
    }

    /// Whether he has got there.
    fn conducted(&self) -> bool {
        self.all[CONDUCTOR].manner.feet().distance(self.conducts().0) < 0.12
    }

    /// Whether the conductor is to get in as well. Whoever got out again is not left behind: then he does, too.
    pub fn let_in(&mut self, yes: bool) {
        self.let_in = yes;
    }

    /// Whether he is on his way in, or back out.
    pub fn gets_in(&self) -> bool {
        self.let_in || self.climbs > 0
    }

    /// Whether he is in, and the gate can shut behind him.
    pub fn all_in(&self) -> bool {
        self.climbs > 2
    }

    /// Whether he is at his place at the front.
    pub fn at_the_front(&self) -> bool {
        self.climbs == IN.len() && self.all[CONDUCTOR].there()
    }

    /// Lets him walk in along [`IN`], or back.
    fn climb(&mut self, dt: f32, feet: Option<Vec3>, lift: f32) {
        let to = |leg: usize| {
            let at = IN[leg];
            if leg == 0 { at } else { at + Vec3::Y * lift }
        };
        let at = self.all[CONDUCTOR].manner.feet();
        let next = if self.let_in { self.climbs.min(IN.len() - 1) } else { self.climbs.saturating_sub(1) };
        let goal = to(next);
        if at.distance(goal) < if next + 1 == IN.len() { 0.02 } else { 0.16 } {
            self.climbs = if self.let_in { next + 1 } else { next };
        }
        // Past whoever stands in the aisle, and not through them, unless they do not budge.
        let (blocked, round) = (taken(at, goal, feet), round_them(at, goal, feet));
        self.waited = if blocked { self.waited + dt } else { (self.waited - dt).max(0.0) };
        let by = match round {
            _ if self.waited > BEARS => goal,
            _ if blocked => at,
            Some(by) => by,
            None => goal,
        };
        self.all[CONDUCTOR].go(by, PACE, if next == 0 { -FRAC_PI_2 } else { PI });
    }

    /// Lets the conductor walk round whoever is at `feet`, and wait if they stand where he wants to.
    fn conduct(&mut self, dt: f32, feet: Option<Vec3>) {
        if self.legs == 0 {
            // As long as he waits he makes room as everybody does.
            aside(&mut self.all[CONDUCTOR], BY_THE_QUEUE.0, feet, dt);
            return;
        }
        let at = self.all[CONDUCTOR].manner.feet();
        let (to, yaw) = self.conducts();
        if self.legs > ROUND.len() && self.all[CONDUCTOR].there() && at.distance(to) < NEARLY {
            // Nor does anybody walk through him where he has got to.
            aside(&mut self.all[CONDUCTOR], to, feet, dt);
            return;
        }
        if self.legs <= ROUND.len() && taken(at, to, feet) {
            // Whoever stands on his way there does not keep him from showing them the bracket.
            self.legs += 1;
        }
        let (to, _) = self.conducts();
        let staff = &mut self.all[CONDUCTOR];
        let by = if taken(at, to, feet) { at } else { round_them(at, to, feet).unwrap_or(to) };
        staff.go(by, PACE, yaw);
    }

    /// Whether the conductor is at the nose of the car, or between its doors, or as near as whoever stands in his place lets him.
    pub fn at_the_nose(&self) -> bool {
        let staff = &self.all[CONDUCTOR];
        self.legs > ROUND.len() && staff.there() && staff.manner.feet().distance(self.conducts().0) < NEARLY
    }

    /// Moves everybody on by `dt` seconds. `feet` are the player's, whom nobody stands in the way of,
    /// and `lift` is how far the car is off the ground; `drives` seconds ago it set out.
    pub fn step(&mut self, dt: f32, beat: f32, feet: Option<Vec3>, lift: f32, drives: f32) {
        if self.gets_in() {
            self.climb(dt, feet, lift);
        } else {
            self.conduct(dt, feet);
        }
        let mut held_up = false;
        for who in FIRST..CAST {
            let hand = matches!(who, CHILD | FATHER).then(|| self.hands(who)).flatten();
            // He sees to it that the small one is in first.
            let after = who == FATHER && !matches!(self.ways[CHILD], Way::Walks(2..) | Way::Sits);
            // Nor does anybody walk into the one before them who has to wait.
            let before = (who > FIRST && who != FATHER && self.ways[who - 1] == Way::Walks(0))
                .then(|| self.all[who - 1].manner.feet());
            let full = self.ways.contains(&Way::Walks(1));
            let guest = &mut self.all[who];
            match self.ways[who] {
                Way::Waits => {
                    // Those two set out together.
                    let turn = NEXT * (who - usize::from(who >= FATHER) - FIRST) as f32 + 0.6;
                    if self.boards.is_some_and(|t| t > turn) {
                        guest.watch(None);
                        guest.act(Act::Hang);
                        guest.tap(false);
                        guest.topple(false);
                        self.ways[who] = Way::Walks(0);
                        if let Some(to) = path(who, 0) {
                            guest.go(to, PACE, 0.0);
                        }
                    } else if !matches!(guest.manner.doing(), Act::Pat | Act::Offer(_)) {
                        // Whoever holds something out to somebody stays where they are.
                        aside(guest, place(who).0, feet, dt);
                    }
                }
                Way::Walks(leg) => {
                    if self.boards.is_some() && leg == 0 {
                        guest.act(hand.unwrap_or(Act::Hang));
                    }
                    let at = guest.manner.feet();
                    let near = path(who, leg).is_none_or(|to| at.distance(to) < 0.16);
                    // Up the step goes one at a time, and not while somebody stands there.
                    let next = path(who, if near { leg + 1 } else { leg });
                    let climbs = matches!(if near { leg + 1 } else { leg }, 1 | 2);
                    let close = before.is_some_and(|other| leg == 0 && other.distance(at) < 0.55);
                    let blocked = close
                        || (full && near && leg == 0)
                        || next.is_some_and(|to| {
                            taken(at, to, feet) || (climbs && round_them(at, to, feet).is_some())
                        });
                    held_up |= blocked;
                    if blocked || (near && leg == 0 && after) {
                        if !guest.there() {
                            guest.go(at, PACE, guest.facing());
                        }
                    } else if let (false, Some(to)) = (near, next) {
                        let by = round_them(at, to, feet);
                        held_up |= by.is_some();
                        guest.go(by.unwrap_or(to), PACE, 0.0);
                    } else {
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
                    if leave::sits(who, drives) {
                        // They have seen it go: now they sit as one does on a tram.
                        let (at, yaw) = berth(who);
                        guest.look_in(at + Vec3::Y * lift, BENCH, yaw, dt);
                        guest.act(Act::Rest);
                    } else if lift > sees {
                        let (by, yaw) = window(who);
                        guest.look_out(by + Vec3::Y * lift, BENCH, yaw, dt);
                        // Then somebody sees where it goes, and shows the others. The rest hold on to the sill.
                        let open = lift > LIFT * 0.94;
                        let out = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
                        let sill = by + out * 0.27 + Vec3::new(0.0, lift + tram::WAIST + 0.04 - FLOOR, 0.10);
                        guest.act(match who % 4 {
                            1 if !open => Act::Wave,
                            1 => Act::Point(if yaw > 0.0 { SIGHT } else { by + out * 9.0 + Vec3::new(0.0, 6.0, -6.0) }),
                            k => Act::Take { left: k == 2, at: sill },
                        });
                    } else {
                        guest.settle(at + Vec3::Y * lift, yaw, dt);
                    }
                }
            }
        }
        // The clock that sends the car off waits for whoever has to wait.
        if let Some(t) = self.boards.as_mut().filter(|_| !held_up) {
            *t += dt;
        }
        for guest in &mut self.all {
            guest.step(dt, beat);
        }
    }
}

/// Whether the player, at `feet`, stands just where somebody at `at` wants to go, who has come close enough to
/// see that.
fn taken(at: Vec3, to: Vec3, feet: Option<Vec3>) -> bool {
    feet.is_some_and(|feet| {
        let off = |from: Vec3| (from - feet).with_y(0.0).length();
        (feet.y - to.y).abs() < 1.0 && off(to) < 0.62 && off(at) < 0.85
    })
}

/// Where somebody at `at` who wants to get to `to` goes first, if the player, at `feet`, is in the way: half a
/// metre past them, on the side where there is more room.
fn round_them(at: Vec3, to: Vec3, feet: Option<Vec3>) -> Option<Vec3> {
    let (near, ahead, by) = IN_THE_WAY;
    let feet = feet?;
    let way = (to - at).with_y(0.0);
    let on = way.normalize_or(Vec3::NEG_Z);
    let off = (feet - at).with_y(0.0);
    let along = off.dot(on);
    if (feet.y - at.y).abs() > 1.0 || along < -0.1 || along > (way.length() + 0.25).min(ahead) {
        return None;
    }
    let beside = off - on * along;
    if beside.length() > near {
        return None;
    }
    let left = Vec3::new(on.z, 0.0, -on.x);
    let mut side = if beside.dot(left) > 0.0 { -left } else { left };
    // Not into the side of the car, nor through its seats.
    let wide = |at: Vec3| {
        if at.y < 0.3 { at.x < 1.75 } else { (at.x - TRACKS[1]).abs() < 0.85 }
    };
    if !wide(feet + side * by) {
        side = -side;
    }
    Some((feet + side * by + on * 0.25).with_y(at.y + (to.y - at.y) * 0.5 * f32::from(to.y > at.y + 0.1)))
}

/// Lets `guest`, whose place is `home`, make room for whoever is at `feet`: they step back from them, and round them to
/// where they stood, so that nobody walks through them.
fn aside(guest: &mut Casual, home: Vec3, feet: Option<Vec3>, dt: f32) {
    let at = guest.manner.feet();
    let soon = 1.0 - (-5.0 * dt).exp();
    let straight = at + (home - at) * soon;
    let Some(feet) = feet.filter(|feet| (feet.y - at.y).abs() < 1.0) else {
        return guest.slide(straight);
    };
    let (from, goal) = ((at - feet).with_y(0.0), (home - feet).with_y(0.0));
    let wide = KEEPS + 0.12;
    // How close the way home leads past them.
    let way = goal - from;
    let along = (-from.dot(way) / way.length_squared().max(1e-6)).clamp(0.0, 1.0);
    if (from + way * along).length() > wide {
        return guest.slide(straight);
    }
    let side = from.normalize_or(goal.normalize_or(Vec3::NEG_X));
    let turn = if goal.length() < 0.1 { 0.0 } else { side.cross(goal).y.atan2(side.dot(goal)) };
    let most = ROUND_THEM * dt / wide;
    let off = (from.length() + (wide - from.length()) * soon).max(KEEPS);
    let side = Quat::from_rotation_y(turn.clamp(-most, most)) * side;
    guest.slide((feet + side * off).with_y(at.y));
}
