//! Those on the water. Everyone floats on something else and does something of their own, turns to the
//! rider as one passes, and parts in a way of their own when the river goes up into the air.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::course::Way;
use super::floats::Float;
use crate::links::meshkit::smooth;
use crate::zones::guests::summer::Casual;
use crate::zones::guests::summer::aboard::like;
use crate::zones::guests::{Act, Bearing};

/// How somebody parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parting {
    /// Lies back and is asleep.
    Sleeps,
    Dances,
    /// Holds their ice cream out to one: it is for you.
    Gives,
    Salutes,
    /// Points to where one goes.
    Shows,
    /// Stands on their hands.
    Upends,
    /// Lets go of a balloon.
    LetsGo,
    Claps,
    /// Waves, and looks after one for long.
    Waves,
}

/// Somebody on the water.
#[derive(Clone, Copy, Debug)]
pub struct Guest {
    /// Who of the queue at the depot it is.
    pub who: usize,
    pub on: Float,
    pub paint: usize,
    /// Metres ahead of the rider and to the right when one has come up with them.
    pub ahead: f32,
    pub aside: f32,
    /// After how many metres of the climb that is, and how they part.
    pub falls: f32,
    pub parts: Parting,
}

const fn guest(
    (who, on, paint): (usize, Float, usize),
    (ahead, aside): (f32, f32),
    (falls, parts): (f32, Parting),
) -> Guest {
    Guest {
        who,
        on,
        paint,
        ahead,
        aside,
        falls,
        parts,
    }
}

/// How many they are.
pub const MANY: usize = 9;
/// All of them, in the order in which one passes them. The last one is as you were: with the ring, and in
/// your gloves.
pub const GUESTS: [Guest; MANY] = [
    guest((4, Float::Bed, 0), (3.6, -2.9), (-60.0, Parting::Sleeps)),
    guest((11, Float::Bed, 2), (3.4, 2.9), (-22.0, Parting::Dances)),
    guest((12, Float::Ring, 3), (3.2, -2.9), (14.0, Parting::Gives)),
    guest((1, Float::Door, 6), (3.8, 4.5), (48.0, Parting::Salutes)),
    guest((2, Float::Ring, 4), (3.2, -4.5), (82.0, Parting::Shows)),
    guest((3, Float::Bath, 0), (3.8, 3.3), (113.0, Parting::LetsGo)),
    guest((8, Float::Door, 7), (3.8, -3.3), (142.0, Parting::Upends)),
    guest((13, Float::Bed, 1), (3.4, 2.1), (172.0, Parting::Claps)),
    guest((6, Float::Ring, 5), (3.0, -2.1), (206.0, Parting::Waves)),
];

/// Who has the balloon.
pub const HOLDS: usize = 5;

/// Where a guest is.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub ahead: f32,
    pub aside: f32,
    /// Metres since one came up with them, less than nothing before that.
    pub gone: f32,
}

/// How much slower than the rider they are, as a share, and how far ahead the first of them can be.
const SLOWER: f32 = 0.17;
const AFAR: f32 = 18.0;

/// Where guest `k` is for a rider at `s`.
pub fn floats(way: &Way, k: usize, s: f32) -> Place {
    let guest = &GUESTS[k];
    let stops = &way.stops;
    // The rider comes up with them where the river widens.
    let waits = 60.0 * (1.0 - smooth(stops.hall.1 - 10.0, stops.wide - 12.0, s));
    let gone = s - stops.lift - guest.falls;
    // One is a little faster than they are, and passes one after the other; those who are far ahead keep
    // together there.
    let off = SLOWER * gone;
    let ahead = guest.ahead
        + waits
        + if gone < 0.0 {
            AFAR * (1.0 - (off / AFAR).exp())
        } else {
            -off - 0.0015 * gone * gone
        };
    let room = (way.half(s + ahead) - 0.85).max(0.0);
    Place {
        ahead,
        aside: guest.aside.clamp(-room, room),
        gone,
    }
}

/// Where somebody and what they float on are for one picture.
#[derive(Clone, Copy, Debug)]
pub struct Berth {
    pub at: Vec3,
    pub turn: Quat,
    pub there: bool,
}

impl Berth {
    pub const NOWHERE: Self = Self {
        at: Vec3::ZERO,
        turn: Quat::IDENTITY,
        there: false,
    };
}

/// Guest `k` afloat for a rider at `s`.
pub fn berth(way: &Way, k: usize, s: f32, time: f32) -> Berth {
    let stops = &way.stops;
    let place = floats(way, k, s);
    let (at, on) = way.afloat(s, place.ahead, place.aside);
    let beat = k as f32 * 1.7;
    // They have turned round to whoever comes. Where the river climbs all look to the rose, and back once
    // more when they part.
    let to_you = place.aside.atan2(-place.ahead);
    let looks = (0.80 - 0.62 * smooth(stops.lift - 25.0, stops.lift + 20.0, s))
        .max(0.86 * smooth(-90.0, -34.0, place.gone));
    let yaw = (-on.x).atan2(-on.z) + to_you * looks + 0.22 * (time * 0.23 + beat).sin();
    let turn = Quat::from_rotation_y(yaw);
    // Flat on the water, whichever way it goes there.
    let slope = way.rail.tangent(s + place.ahead);
    let up = (Vec3::Y - slope * slope.y).normalize_or(Vec3::Y);
    let rocks = Quat::from_rotation_x(0.030 * (time * 1.1 + beat).sin())
        * Quat::from_rotation_z(0.038 * (time * 0.9 + beat).sin());
    Berth {
        at: at + Vec3::Y * (0.025 * (time * 1.3 + beat).sin()),
        turn: Quat::from_rotation_arc(Vec3::Y, up) * turn * rocks,
        there: s > stops.hall.1 - 12.0 && s < stops.rose,
    }
}

/// Guest `k` as they come.
pub fn made(k: usize) -> Casual {
    let bearing = match GUESTS[k].on {
        Float::Door => Bearing::Standing,
        _ => Bearing::Seated,
    };
    like(Casual::new(Vec3::ZERO, 0.0, bearing), GUESTS[k].who)
}

/// What there is to be seen and done for them.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub you: Vec3,
    pub rose: Vec3,
    /// Where the ball is if they are to catch it.
    pub ball: Option<Vec3>,
    /// Whether they are between the last banks, which stand up on both sides, and go through the rose.
    pub through: bool,
    /// How much they cheer.
    pub cheers: f32,
}

/// Has `guest`, who is the `k`th, sit in their `berth`, and moves them on by `dt`.
pub fn step(guest: &mut Casual, k: usize, berth: &Berth, gone: f32, sight: &Sight, dt: f32) {
    let own = &GUESTS[k];
    let (hips, leans) = own.on.holds();
    let size = guest.manner.size();
    let stands = own.on == Float::Door;
    let mut lean = Quat::from_rotation_x(leans);
    // How far over their feet, or their hips, the middle of them is.
    let mut middle = if stands {
        Vec3::Y * 0.87
    } else {
        lean * Vec3::new(0.0, 0.425, -0.02)
    };
    match own.parts {
        // Slowly, all the way back.
        Parting::Sleeps => {
            let back = 0.42 * smooth(-32.0, -8.0, gone);
            lean = Quat::from_rotation_x(leans + back);
            middle = lean * Vec3::new(0.0, 0.425, -0.02);
        }
        Parting::Upends => {
            let over = smooth(-32.0, -12.0, gone);
            lean = Quat::from_rotation_x(-PI * over);
            middle = Vec3::Y * (0.87 - 0.02 * over + 0.16 * (PI * over).sin());
        }
        _ => {}
    }
    let turn = berth.turn * lean;
    let at = berth.at + berth.turn * (hips + middle * size);
    guest.carried(Some((at, turn)));
    // They themselves are at the origin, and what they reach for has to be told as seen from there.
    let own_way = turn.inverse();
    let here = |p: Vec3| own_way * (p - at) + Vec3::Y * (0.87 * size);
    let near = sight.you.distance(at);
    let parts = (-30.0..30.0).contains(&gone);
    let greets = {
        // Everybody once, as one comes up with them.
        let from = 30.0 - 2.1 * (k as f32);
        (from - 9.0..from).contains(&near) && gone < -40.0
    };
    let act = if sight.through && gone < -2.0 {
        Act::ClapHigh
    } else if parts {
        match own.parts {
            Parting::Sleeps => Act::Rest,
            Parting::Dances => Act::Dance,
            Parting::Gives => Act::Offer(here(sight.you)),
            Parting::Salutes => Act::Shade,
            Parting::Shows => Act::Point(here(sight.rose)),
            Parting::Upends => Act::Hang,
            Parting::LetsGo => Act::Point(here(at + Vec3::Y * 4.0)),
            Parting::Claps => Act::Clap,
            Parting::Waves => Act::Wave,
        }
    } else if let Some(ball) = sight.ball {
        Act::Want(here(ball))
    } else if sight.cheers > 0.4 {
        Act::ClapHigh
    } else if k == HOLDS && gone < -30.0 {
        // The one with the balloon has it by its thread.
        Act::Point(here(at + berth.turn * Vec3::new(0.7, 1.1, -0.6)))
    } else if greets {
        Act::Wave
    } else {
        Act::Rest
    };
    guest.act(act);
    let watches = match (sight.ball, own.parts) {
        (Some(ball), _) => Some(ball),
        (_, Parting::Sleeps) if gone > -30.0 => None,
        (_, Parting::Shows) if gone > -30.0 => Some(sight.rose),
        _ if near < 16.0 || gone > -20.0 => Some(sight.you),
        _ if gone > -60.0 => Some(sight.rose),
        _ => None,
    };
    guest.watch(watches.map(here));
    guest.tap(own.who == 11);
    guest.step(dt, 0.0);
}

/// How many sit on the bank with their feet in the river.
pub const ASHORE: usize = 7;
/// Who they are, how many metres after the river has got as wide as it gets, and on which side.
pub const SITS: [(usize, f32, f32); ASHORE] = [
    (9, -34.0, 1.0),
    (7, -6.0, -1.0),
    (10, 16.0, -1.0),
    (13, 17.6, -1.0),
    (5, 44.0, 1.0),
    (2, 86.0, -1.0),
    (12, 104.0, 1.0),
];

/// The `k`th of them.
pub fn ashore(way: &Way, k: usize) -> (Casual, Vec3) {
    let (who, on, side) = SITS[k];
    let s = way.stops.wide + on;
    let (at, _, right) = way.water(s);
    let at = at + right * (side * (way.half(s) + 0.42));
    let to = right * -side;
    // They sit as on a chair, and here that is the bank.
    let feet = at + Vec3::Y * (0.24 - 0.45);
    let guest = Casual::new(feet, (-to.x).atan2(-to.z), Bearing::Seated);
    (like(guest, who), at)
}

/// Has them watch the rider come and go, and wave when one is near.
pub fn sit((guest, at): &mut (Casual, Vec3), k: usize, you: Vec3, dt: f32) {
    let near = at.distance(you);
    guest.watch((near < 26.0).then_some(you));
    guest.act(match k % 3 {
        _ if !(3.0..15.0).contains(&near) => Act::Rest,
        1 => Act::ClapHigh,
        _ => Act::Wave,
    });
    guest.step(dt, 0.0);
}

/// How many ride in the tram, the conductor first.
pub const ABOARD: usize = 7;
/// Who they are, and how far along the car they stand.
pub const RIDERS: [(usize, f32); ABOARD] = [
    (0, -4.62),
    (5, -3.25),
    (7, -1.95),
    (10, -0.65),
    (9, 0.65),
    (2, 1.95),
    (13, 3.25),
];

/// Passenger `k` of the tram as they come.
pub fn boarded(k: usize) -> Casual {
    let (who, _) = RIDERS[k];
    like(Casual::new(Vec3::ZERO, FRAC_PI_2, Bearing::Standing), who)
}

#[cfg(test)]
mod tests {
    use super::super::super::course::way;
    use super::*;

    /// Everybody stays on the water, nobody comes nearer to anybody than a sunbed is wide, and they fall
    /// back one by one until the rider is alone.
    #[test]
    fn they_keep_their_places_and_leave_one_by_one() {
        let way = way();
        let mut left = [None; MANY];
        let mut s = way.stops.wide - 40.0;
        while s < way.stops.rose {
            for (a, gone) in left.iter_mut().enumerate() {
                let Place { ahead, aside, .. } = floats(way, a, s);
                assert!(aside.abs() <= way.half(s + ahead));
                // They pass the rider by the side of them, not through them.
                assert!(ahead.abs() > 1.6 || aside.abs() > 1.0, "guest {a} at {s}");
                if ahead < -6.0 && gone.is_none() {
                    *gone = Some(way.when(s));
                }
                for b in 0..a {
                    let (on, off) = (floats(way, b, s).ahead, floats(way, b, s).aside);
                    assert!(
                        (on - ahead).abs() > 1.9 || (off - aside).abs() > 0.95 || ahead < -3.0,
                        "{a} and {b} at {s}: {ahead} {aside} and {on} {off}"
                    );
                }
            }
            s += 0.5;
        }
        let mut times: Vec<f32> = left.into_iter().map(|t| t.expect("all go")).collect();
        times.sort_by(f32::total_cmp);
        println!("they are gone at {times:?}");
        assert!(way.when(way.stops.rose) - times[times.len() - 1] > 4.0);
        for pair in times.windows(2) {
            assert!(pair[1] - pair[0] > 0.6, "{times:?}");
        }
    }

    /// Nobody spins: what they float on turns as slowly as such things do.
    #[test]
    fn they_turn_slowly() {
        let way = way();
        for k in 0..MANY {
            let mut last: Option<Vec3> = None;
            let mut s = way.stops.wide - 40.0;
            let mut worst = 0.0_f32;
            while floats(way, k, s).ahead > -12.0 && s < way.stops.rose {
                let on = berth(way, k, s, way.when(s)).turn * Vec3::NEG_Z;
                if let Some(last) = last {
                    worst = worst
                        .max(on.angle_between(last) / (way.when(s) - way.when(s - 6.0)).max(0.1));
                }
                last = Some(on);
                s += 6.0;
            }
            assert!(worst < 1.6, "guest {k}: {worst} rad/s");
        }
    }

    /// No two part in the same way.
    #[test]
    fn each_has_a_way_of_their_own() {
        for (k, a) in GUESTS.iter().enumerate() {
            assert!(
                GUESTS[..k]
                    .iter()
                    .all(|b| b.parts != a.parts && b.who != a.who)
            );
        }
        let last = GUESTS.iter().map(|g| g.falls).fold(0.0, f32::max);
        assert!(
            GUESTS
                .iter()
                .any(|g| g.falls == last && g.parts == Parting::Waves)
        );
    }
}
