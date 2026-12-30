//! What the whale does once she has all her stars: she fills with light, sings, comes round and down to the
//! jetty, with whoever stands on her back, and opens her mouth.

use relic::prelude::*;

use super::super::plan::{self, Berth, ROOST};
use crate::interact::film::Acts;
use crate::portal::hole::Shows;
use crate::zones::whale::body;

/// Seconds until her light has run from her eye to her flukes, and that she is under way.
pub const WAKES: f32 = 6.0;
/// For how long she hangs there, awake, before she sets out: at once if somebody stands on her back.
pub const STAYS: f32 = 4.0;
pub const COMES: f32 = 32.0;
/// The last seconds of the way, in which her mouth opens.
const OPENS: f32 = 4.0;

/// Whether the player is on her.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aboard {
    No,
    /// In the air, on the way to her back.
    Flies,
    Stands,
}

/// How far she has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    /// She hangs over the islands and is not all there.
    Hangs,
    /// Light runs through her, for so many seconds.
    Wakes(f32),
    /// She is awake, and about to set out, for so many seconds.
    Stays(f32),
    /// She comes, since so many seconds.
    Comes(f32),
    /// She waits with her mouth open.
    Waits,
}

/// The way of her middle round the islands to the jetty, between [`ROOST`] and [`plan::moored`].
const WAY: [Vec3; 7] = [
    Vec3::new(22.0, 19.0, -17.0),
    Vec3::new(48.0, 24.0, 2.0),
    Vec3::new(45.0, 20.0, 30.0),
    GATE,
    Vec3::new(-28.0, 13.5, 44.0),
    Vec3::new(-66.0, 8.0, 38.0),
    Vec3::new(-70.0, 0.5, 18.0),
];

/// Where she passes the lawn.
const GATE: Vec3 = Vec3::new(14.0, 14.0, 43.0);

impl Show {
    pub fn step(&mut self, dt: f32, whole: bool, who: Aboard, acts: &mut Acts) {
        let throat = self.berth().place(body::skin(0.2, 0.0));
        *self = match *self {
            Self::Hangs if whole => {
                acts.cue("sky-wakes", throat, 1.0);
                Self::Wakes(0.0)
            }
            Self::Wakes(t) if t + dt >= WAKES => {
                acts.cue("sky-song", throat, 1.0);
                if who == Aboard::Stands {
                    Self::Comes(0.0)
                } else {
                    Self::Stays(0.0)
                }
            }
            Self::Wakes(t) => Self::Wakes(t + dt),
            // Not while somebody is in the air on their way to her.
            Self::Stays(t) if who == Aboard::Stands || t >= STAYS && who == Aboard::No => {
                acts.cue("sky-song", throat, 0.8);
                Self::Comes(0.0)
            }
            Self::Stays(t) => Self::Stays(t + dt),
            Self::Comes(t) => {
                for at in [12.0, 24.5] {
                    if t < at && t + dt >= at {
                        acts.cue("sky-song", throat, 0.9);
                    }
                }
                if t + dt >= COMES {
                    acts.cue("sky-moors", plan::MOUTH, 0.8);
                    Self::Waits
                } else {
                    Self::Comes(t + dt)
                }
            }
            same => same,
        };
    }

    /// Whether one can go in.
    pub fn open(self) -> bool {
        self == Self::Waits
    }

    /// Whether whoever is thrown up by a cloud now is thrown up onto her back.
    pub fn calls(self) -> bool {
        matches!(self, Self::Wakes(_) | Self::Stays(_))
    }

    /// Whether she is on her way.
    pub fn under_way(self) -> bool {
        matches!(self, Self::Comes(_))
    }

    /// How far the light has run through her, `0.0..=1.0`.
    pub fn galaxy(self) -> f32 {
        match self {
            Self::Hangs => 0.0,
            Self::Wakes(t) => t / WAKES,
            _ => 1.0,
        }
    }

    /// How far her mouth is open, `0.0..=1.0`.
    pub fn gape(self) -> f32 {
        match self {
            Self::Hangs | Self::Wakes(_) | Self::Stays(_) => 0.0,
            Self::Comes(t) => ease((t - (COMES - OPENS)) / OPENS),
            Self::Waits => 1.0,
        }
    }

    /// What there is to be seen far back in her mouth: the ride through her, as soon as she lies there, and it
    /// is fetched while she comes.
    pub fn gullet(self) -> Shows {
        // The last second of the way she hardly moves.
        const LAST: f32 = 1.0;
        match self {
            Self::Waits => Shows::Ride(1.0),
            Self::Comes(t) if t > COMES - LAST => Shows::Ride(ease((t - COMES + LAST) / LAST)),
            Self::Comes(_) => Shows::Soon,
            _ => Shows::Nothing,
        }
    }

    /// How brightly the end of the jetty shines so that it is found, `0.0..=1.0`: from the moment she wakes until
    /// her mouth opens there.
    pub fn beckons(self) -> f32 {
        ease(self.galaxy() * 2.0) * (1.0 - self.gape())
    }

    /// How hard she turns, to the left if positive, in radians for every metre of the room.
    pub fn bend(self) -> f32 {
        let Self::Comes(t) = self else {
            return 0.0;
        };
        let (a, b) = (along(t - 0.4), along(t + 0.4));
        let far = (b.0 - a.0).length().max(0.5);
        let turn = a.1.cross(b.1).y / far;
        // Straight where she sets out, and where she lies.
        turn.clamp(-0.022, 0.022) * ease(t / 2.5) * ease((COMES - t) / 2.5)
    }

    /// Where she is.
    pub fn berth(self) -> Berth {
        match self {
            Self::Hangs | Self::Wakes(_) | Self::Stays(_) => ROOST,
            Self::Waits => plan::moored(),
            Self::Comes(t) => {
                let (at, way) = along(t);
                let end = plan::moored();
                let level = Vec3::new(way.x, 0.0, way.z).normalize_or(Vec3::X);
                let yaw = Quat::from_rotation_y((-level.x).atan2(-level.z));
                let rises = way.y.clamp(-0.5, 0.5).asin();
                let turn = yaw * Quat::from_rotation_x(rises);
                // At either end she is turned as she is there.
                let turn = ROOST.turn.slerp(turn, ease(t / 3.0));
                let turn = turn.slerp(end.turn, ease((t - (COMES - 5.0)) / 5.0));
                Berth { at, turn }
            }
        }
    }
}

/// `x` from nought to one, slow at both ends.
pub fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Where her middle is `t` seconds after she set out, and the way she goes there.
fn along(t: f32) -> (Vec3, Vec3) {
    let k = ease(t / COMES);
    let at = |k: f32| {
        let spans = (WAY.len() + 1) as f32;
        let u = k.clamp(0.0, 1.0) * spans;
        let i = (u as usize).min(WAY.len());
        let f = u - i as f32;
        let point = |i: isize| match i {
            ..=0 => ROOST.at,
            i if i as usize <= WAY.len() => WAY[i as usize - 1],
            _ => plan::moored().at,
        };
        let i = i as isize;
        let (a, b, c, d) = (point(i - 1), point(i), point(i + 1), point(i + 2));
        0.5 * ((2.0 * b)
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    let way = (at(k + 0.004) - at(k - 0.004)).normalize_or(Vec3::X);
    (at(k), way)
}
