//! The take of the sun deck: a gust goes over it and takes along what lies about, up to the height of
//! the slide's platform, and lets it fall again.
//!
//! Like the splash, all of it is a function of the moment `t` and of nothing else.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::plan::{LEDGE, ease};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

/// The moments worth stopping at: everybody lies in the sun, everything hangs in the air, and one of the
/// airbeds has come down on the pool.
pub const MOMENTS: [f32; 3] = [1.6, GUST, DOWN];
/// When everything the gust took is at its highest.
pub const GUST: f32 = 9.5;
/// How hard things fall in this wind, in metres per second squared.
const PULL: f32 = 1.2;

/// What of it one can climb: airbeds, towels, a swimming ring, a deck chair and a parasol.
pub const FLYERS: usize = 7;
/// Which of them is what; what is not here is an airbed.
pub const TOWEL: usize = 1;
pub const TUBE: usize = 2;
pub const CHAIR: usize = 4;
pub const RUG: usize = 5;
pub const PARASOL: usize = 6;
/// Half the length and half the width of an airbed and of the towel, and the part of the parasol that
/// is flat enough to stand on.
pub const BED: Vec2 = Vec2::new(1.02, 0.54);
pub const CLOTH: Vec2 = Vec2::new(0.95, 0.58);
pub const SHADE: f32 = 0.70;
/// Radius of the ring with its net, and half the length and half the width of the deck chair.
pub const HOOP: f32 = 0.62;
pub const CANVAS: Vec2 = Vec2::new(0.92, 0.50);
/// How far out the canopy of the parasol goes, and how much lower its rim is than its crown.
pub const CANOPY: (f32, f32) = (1.12, 0.36);

/// Half the length and half the width of thing `index`, if it is longer than it is wide.
pub const fn half(index: usize) -> Option<Vec2> {
    match index {
        TOWEL | RUG => Some(CLOTH),
        CHAIR => Some(CANVAS),
        TUBE | PARASOL => None,
        _ => Some(BED),
    }
}

/// How much lower the canopy is a share `v` of the way from its crown to its rim.
pub fn droops(v: f32) -> f32 {
    CANOPY.1 * v.powf(1.9)
}

/// How far over the deck something lies whose upper side is `0.0` high.
const LIES: f32 = 0.13;

/// Where one of them starts, hangs and ends: the middle of its upper side, and which way it is turned.
struct Flight {
    from: Vec3,
    top: Vec3,
    to: Vec3,
    yaw: f32,
}

/// They hang as a stair: each no higher over the last than one steps without a leap, even when that
/// one has given under a foot. It goes out over the pool once, round the back of the deck, and along it to the
/// platform. Only from the parasol to that does it take a leap.
const FLIGHTS: [Flight; FLYERS] = [
    Flight {
        from: Vec3::new(0.6, LEDGE + LIES, -1.5),
        top: HANGS,
        to: AFLOAT,
        yaw: 2.33,
    },
    Flight {
        from: Vec3::new(1.75, LEDGE + 0.03, -1.6),
        top: Vec3::new(0.07, 2.86, -4.27),
        to: Vec3::new(2.4, LEDGE + 0.03, -5.0),
        yaw: 0.76,
    },
    Flight {
        from: Vec3::new(0.2, LEDGE + LIES, -4.0),
        top: Vec3::new(-1.10, 3.12, -4.55),
        to: Vec3::new(0.3, LEDGE + LIES, -4.2),
        yaw: 0.0,
    },
    Flight {
        from: Vec3::new(2.70, LEDGE + LIES, -5.1),
        top: Vec3::new(-1.00, 3.36, -5.68),
        to: Vec3::new(0.7, LEDGE + LIES, -7.4),
        yaw: 0.12,
    },
    Flight {
        from: Vec3::new(1.1, LEDGE + 0.30, -5.9),
        top: Vec3::new(0.55, 3.56, -5.80),
        to: Vec3::new(1.9, LEDGE + 0.06, -7.4),
        yaw: 1.70,
    },
    Flight {
        from: Vec3::new(2.6, LEDGE + 0.03, -7.1),
        top: Vec3::new(1.80, 3.74, -6.15),
        to: Vec3::new(2.9, LEDGE + 0.03, -5.9),
        yaw: 1.72,
    },
    Flight {
        from: Vec3::new(3.0, LEDGE + 2.0, -3.2),
        top: Vec3::new(3.3, 3.90, -6.5),
        to: Vec3::new(2.9, LEDGE + 1.0, -7.4),
        yaw: 0.0,
    },
];

/// The airbed that the gust carries out over the pool and lays down on the water there, a step from its edge and
/// before the wall it has come over. If the crown of the splash stands there, it lies on that ([`bed`]).
pub const CARPET: usize = 0;
pub const AFLOAT: Vec3 = Vec3::new(-1.75, 0.12, -1.95);
/// Where it hangs over the deck. Whoever comes up with it may stand at any place on it: the towel, which is there again
/// when it stops, begins past where they reach from its end.
const HANGS: Vec3 = Vec3::new(1.31, 2.59, -2.96);
/// When it is there. It is turned the same way all the time, as what bears people is.
pub const DOWN: f32 = 15.0;
/// The way it takes, from where it hangs: out through the gap in the rail and once round over the low side of
/// the crown, always level, so that whoever stands on it on the way back does so in peace. Where the water
/// stands high it does not come.
const ROUND: [Vec3; 7] = [
    HANGS,
    Vec3::new(-0.35, 2.74, -2.15),
    Vec3::new(-1.95, 2.95, -1.75),
    Vec3::new(-3.6, 3.0, -1.35),
    Vec3::new(-4.35, 2.65, -0.35),
    Vec3::new(-3.05, 1.95, -0.35),
    AFLOAT,
];

/// Where that airbed is a share `k` of the way down.
fn round(k: f32) -> Vec3 {
    let last = ROUND.len() - 1;
    let at = k.clamp(0.0, 1.0) * last as f32;
    let low = (at as usize).min(last - 1);
    let get = |n: usize| ROUND[n.min(last)];
    let (a, b, c, d) = (
        get(low.saturating_sub(1)),
        get(low),
        get(low + 1),
        get(low + 2),
    );
    let s = at - low as f32;
    b + ((c - a) + ((a * 2.0 - b * 5.0 + c * 4.0 - d) + (b * 3.0 - a - c * 3.0 + d) * s) * s)
        * (0.5 * s)
}

/// The airbed at `t` over a pool that holds up `high` what lies on it ([`super::take::holds`]).
pub fn bed(t: f32, high: f32) -> Pose3 {
    /// How long before it is down it goes by that, in seconds.
    const NEARS: f32 = 2.2;
    let mut pose = flyer(CARPET, t);
    pose.position.y += (high - AFLOAT.y).max(0.0) * ease(t, DOWN - NEARS, DOWN);
    pose
}

/// The way something thrown up goes that is `high` over where it lies, `s` seconds from its highest
/// point: how much lower it is, and how far it has got to where it lies, `0.0..=1.0`.
fn fall(high: f32, s: f32) -> (f32, f32) {
    let long = (2.0 * high.max(0.05) / PULL).sqrt();
    let k = (s.abs() / long).min(1.0);
    (high * k * k, k)
}

/// The middle of the upper side of thing `index` at `t`, and how it is turned.
pub fn flyer(index: usize, t: f32) -> Pose3 {
    let Flight { from, top, to, yaw } = &FLIGHTS[index.min(FLYERS - 1)];
    let s = t - GUST;
    if index == CARPET && s >= 0.0 {
        let k = ease(t, GUST, DOWN);
        let sways = 0.04 * (PI * k).sin() * (s * 1.3).sin();
        let turn = Quat::from_rotation_y(*yaw) * Quat::from_rotation_z(sways);
        return Pose3::new(round(k), turn);
    }
    let end = if s < 0.0 { from } else { to };
    let (lower, k) = if index == PARASOL {
        // It is pulled out of its foot, and is no lower there than it hangs.
        let k = (s.abs() / 1.7).min(1.0);
        ((top.y - end.y) * k * k, k)
    } else {
        fall(top.y - end.y, s)
    };
    let at = top.lerp(*end, k).with_y(top.y - lower);
    let own = index as f32;
    // It tumbles on the way, and comes to hang level.
    let tumbles = (PI * k).sin().powi(2);
    let tilt = match (index, s < 0.0) {
        (PARASOL, false) => 1.9 * ease(k, 0.25, 1.0),
        (PARASOL, true) => 0.5 * tumbles,
        // This one spins, and stays level.
        (TUBE, true) => 0.2 * tumbles,
        (_, true) => 0.62 * tumbles,
        (TUBE | CHAIR, false) => 0.8 * tumbles,
        (_, false) => PI * ease(k, 0.3, 1.0),
    };
    let rolls = if index == TUBE { 0.1 } else { 0.3 };
    let roll = rolls * tumbles * (own * 2.4 + 0.6).sin();
    let turns = Quat::from_rotation_y(*yaw + 0.8 * tumbles * (own * 1.9 + 1.0).cos());
    Pose3::new(
        at,
        turns * Quat::from_rotation_x(tilt) * Quat::from_rotation_z(roll),
    )
}

/// Pictures of the airbed on its way out over the pool, from the last to the first, `k` from 0 to 1.
pub fn trail(k: f32) -> f32 {
    DOWN - 0.75 - (DOWN - GUST - 1.35) * k
}

/// How far thing `index` leans at `t`, in radians.
pub fn leans(index: usize, t: f32) -> f32 {
    (flyer(index, t).rotation * Vec3::Y).angle_between(Vec3::Y)
}

/// Which way thing `index` is turned while it hangs.
pub fn heading(index: usize) -> f32 {
    FLIGHTS[index.min(FLYERS - 1)].yaw
}

/// Pages of newspapers, napkins and paper bags in the air.
pub const PAGES: usize = 44;

/// How far to the side something has to hang that would be at `at` when everything hangs, for whoever goes up
/// from one step to the next to have nothing of it before them.
fn aside(at: Vec3) -> Vec3 {
    const CLEAR: f32 = 0.85;
    // Where one comes up to the first, and where one gets to from the last.
    const START: Vec3 = Vec3::new(0.1, LEDGE, -2.3);
    const END: Vec3 = Vec3::new(4.7, 4.4, -6.6);
    let stop = |k: usize| match k {
        0 => START,
        k => FLIGHTS.get(k - 1).map_or(END, |flight| flight.top),
    };
    let mut to = at;
    for _ in 0..3 {
        for k in 0..=FLYERS {
            let (a, b) = (stop(k), stop(k + 1));
            let way = (b - a).with_y(0.0);
            let along = ((to - a).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            let on = a.lerp(b, along);
            // From under their feet to over their head.
            if !(-0.6..2.2).contains(&(to.y - on.y)) {
                continue;
            }
            let off = (to - on).with_y(0.0);
            let far = off.length();
            if far < CLEAR {
                let side = Vec3::new(-way.z, 0.0, way.x).normalize_or(Vec3::X);
                let out = if far > 0.05 { off / far } else { side };
                to += out * (CLEAR + 0.02 - far);
            }
        }
    }
    to - at
}

/// Page `index` at `t`, while it flies, and how large it is.
pub fn page(index: usize, t: f32) -> Option<(Pose3, f32)> {
    let id = index as u32;
    let top = Vec3::new(
        -0.1 + 4.6 * hash(id, 61),
        LEDGE + 1.2 + 3.4 * hash(id, 62),
        -1.0 - 6.4 * hash(id, 63),
    );
    let late = 0.7 * shash(id, 64);
    let s = t - GUST - late;
    let (lower, k) = fall(top.y - LEDGE - 0.02, s);
    let blow = Vec3::new(0.35, 0.0, -0.75) * (0.5 + 0.5 * hash(id, 65));
    let hangs = top - blow * late - Vec3::Y * fall(top.y - LEDGE - 0.02, -late).0;
    let blows = blow * s + aside(hangs);
    // Before it goes and once it is down it lies somewhere out of sight, small.
    let size = 1.0 - ease(k, 0.93, 1.0);
    let turn = Quat::from_axis_angle(
        Vec3::new(shash(id, 66), 0.4, shash(id, 67)).normalize(),
        s * (1.0 + 1.3 * hash(id, 68)) + TAU * hash(id, 69),
    );
    let at = (top + blows).with_y(top.y - lower);
    (size > 0.0).then_some((Pose3::new(at, turn), size))
}

/// Straw hats, which nobody had a head for.
pub const HATS: usize = 3;

/// Hat `index` at `t`: the middle of its brim. `from` is where it sat.
pub fn hat(index: usize, from: Vec3, t: f32) -> Pose3 {
    const TOPS: [Vec3; HATS] = [
        Vec3::new(0.2, 4.7, -5.2),
        Vec3::new(2.3, 5.6, -3.4),
        Vec3::new(3.4, 5.1, -2.2),
    ];
    let top = TOPS[index.min(HATS - 1)];
    let s = t - GUST - 0.15 * index as f32;
    let to = Vec3::new(top.x + 0.5, LEDGE + 0.02, top.z - 0.9);
    let end = if s < 0.0 { from } else { to };
    let (lower, k) = fall(top.y - end.y, s);
    let spins = (PI * k).sin();
    let turn = Quat::from_rotation_y(5.0 * (1.0 - k) * (1.0 + 0.3 * index as f32))
        * Quat::from_rotation_x(0.7 * spins + 0.35 * (1.0 - k));
    Pose3::new(top.lerp(end, k).with_y(top.y - lower), turn)
}

/// How hard it blows at `t`, `0.0..=1.0`.
pub fn wind(t: f32) -> f32 {
    ease(t, 6.6, 8.2) * (1.0 - ease(t, 10.6, 13.0))
}

/// A beach ball that somebody rolls out from under the deck, and when it comes to the edge of the
/// picture: from there on it is in the room.
pub const ROLLS: (f32, f32) = (2.6, 4.2);
pub const BALL: f32 = 0.24;
const BALL_FROM: Vec3 = Vec3::new(2.9, BALL, -2.3);
pub const BALL_SPEED: Vec3 = Vec3::new(-0.28, 0.0, 1.5);

/// Where that ball is at `t`, until it is out.
pub fn ball(t: f32) -> Option<Pose3> {
    let since = (t - ROLLS.0).max(0.0);
    (t < ROLLS.1).then(|| {
        let turn = Quat::from_rotation_x(since * BALL_SPEED.z / BALL);
        Pose3::new(BALL_FROM + BALL_SPEED * since, turn)
    })
}
