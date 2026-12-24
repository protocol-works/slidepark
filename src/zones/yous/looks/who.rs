//! Who is to be seen, and how they stand: the others, the robes on their hooks, the one in the mirror, and
//! in the end everybody there has been.

use relic::prelude::*;

use super::Looks;
use super::robes::Figure;
use super::shell::way_out::{HOOKS, WIDE};
use crate::echo::Moment;
use crate::zones::guests::robe::{SHOULDER, SLEEVE};
use crate::zones::yous::bath::ROUND;
use crate::zones::yous::finale::{AT_LAST, RETURNS};
use crate::zones::yous::plan::{GUTTER, HALF, IRIS, Side, hook};
use crate::zones::yous::state::{MOST, Time, WAVES, Yous, height};

/// Seconds a robe shakes its collar.
const SHAKES: f32 = 2.6;

impl Looks {
    /// Everybody who is to be seen.
    pub(super) fn everybody(&mut self, yous: &Yous, time: f32) {
        self.figures.clear();
        let ended = match yous.time {
            Time::Open { t } => Some(t),
            Time::Out => {
                // They have hung up what they wore, one beside the other.
                for (side, z) in Side::ALL.into_iter().zip(HOOKS) {
                    self.figures.push(left(yous.side, side, z));
                }
                return;
            }
            _ => None,
        };
        let waves = yous.waved < WAVES;
        for side in Side::ALL {
            if side == yous.side {
                continue;
            }
            if let (Some(moment), None) = (yous.robe(side), ended) {
                let own = &mut self.steps[side as usize];
                let gone = moment.feet.distance(own.0);
                if gone < 0.6 {
                    own.1 += gone;
                    let walks = if gone > 0.004 { 1.0 } else { 0.0 };
                    own.2 += (walks - own.2) * 0.15;
                }
                own.0 = moment.feet;
                let steps = (own.1, own.2);
                self.figures
                    .push(robe(yous, side, &moment, steps, waves, time));
            } else if yous.hangs(side) && ended.is_none() {
                self.figures.push(hung(side));
            }
        }
        if yous.hangs(yous.side) && ended.is_none() {
            self.figures.push(hung(yous.side));
        }
        if let Some(t) = ended {
            self.all(yous, t);
        }
    }

    /// The last round, `t` seconds into it.
    fn all(&mut self, yous: &Yous, t: f32) {
        let been = yous.attempts.min(MOST);
        let mut out = [0_usize; 3];
        for k in 0..AT_LAST {
            // Everybody there was, and then again: the rooms go on for ever, and so do they.
            let faint = if k < been { yous.faint.get(k) } else { None };
            let again = yous.faint.get(k % been.max(1)).filter(|_| been > 2);
            let side = faint
                .or(again)
                .map_or(Side::ALL[k % 3], |f| Side::ALL[usize::from(f.of).min(2)]);
            let place = out[side as usize];
            out[side as usize] += 1;
            if t < RETURNS {
                // All at once, and backwards.
                let Some(faint) = faint else { continue };
                let left = 1.0 - (t / RETURNS);
                let far = faint.seconds() * left * left * (3.0 - 2.0 * left);
                let (Some(at), Some(to)) = (faint.at(far), faint.at(far - 0.25)) else {
                    continue;
                };
                let turn = facing(side, to - at);
                let mut figure = Figure::new(at, turn, side.colour());
                (figure.walked, figure.walks) = (far * 2.8, 1.0);
                self.figures.push(figure);
                continue;
            }
            if let Some(stands) = self.round.at(side, place, t) {
                let right = stands.ahead.cross(stands.up);
                let turn = Quat::from_mat4(&Mat4::from_cols(
                    right.extend(0.0),
                    stands.up.extend(0.0),
                    (-stands.ahead).extend(0.0),
                    Vec3::ZERO.extend(1.0),
                ));
                let mut figure = Figure::new(stands.at, turn, side.colour());
                (figure.walked, figure.walks) = (t * 5.0 + place as f32 * 0.4, 1.0);
                figure.looks = collar(&figure, yous.eye, 1.3);
                figure.shade = treads(stands.at, stands.up);
                self.figures.push(figure);
            }
        }
    }
}

/// How much of a shadow somebody has under them who is at `at` with `up` over them: none in the corners, where they are
/// on their way from one wall to the next, and none over the drain.
fn treads(at: Vec3, up: Vec3) -> f32 {
    let flat = (up.abs().max_element() - 0.95) / 0.05;
    let off = (at.dot(up) + HALF.dot(up.abs())).abs();
    let drain = if up.y < -0.9 {
        (Vec2::new(at.x, at.z).length() - IRIS - 0.2) / 0.3
    } else {
        1.0
    };
    flat.min(1.0 - off / 0.12).min(drain).clamp(0.0, 1.0)
}

/// The frame in the room of somebody of `side` who goes along `way`.
fn facing(side: Side, way: Vec3) -> Quat {
    let own = side.way(way);
    let yaw = if own.with_y(0.0).length() > 1e-3 {
        (-own.x).atan2(-own.z)
    } else {
        0.0
    };
    side.turn().inverse() * Quat::from_rotation_y(yaw)
}

/// How far `figure` has to turn its collar to look at `at`, `most` at most.
fn collar(figure: &Figure, at: Vec3, most: f32) -> f32 {
    let to = figure.own(at);
    (-to.x).atan2(-to.z).clamp(-most, most)
}

/// One of the others, in what they did in `moment`.
fn robe(
    yous: &Yous,
    side: Side,
    moment: &Moment,
    steps: (f32, f32),
    waves: bool,
    time: f32,
) -> Figure {
    let turn = side.turn().inverse() * Quat::from_rotation_y(moment.yaw);
    let mut figure = Figure::new(moment.feet, turn, side.colour());
    (figure.walked, figure.walks) = steps;
    if height(side, moment.feet) > 0.1 {
        // On the way up or down the robe fills with air.
        figure.hands = [Vec3::new(0.62, 1.3, -0.1), Vec3::new(-0.62, 1.3, -0.1)];
    }
    let hand = figure.own(moment.hand);
    if yous.bath.holds(side).is_some() || moment.turns > 0.0 {
        figure.hands[0] = hand + Vec3::Y * (0.4 * ROUND);
        figure.hands[1] = hand * Vec3::new(-0.2, 1.0, 1.0);
    }
    if yous.done(side) {
        figure.looks = collar(&figure, yous.eye, 2.4);
        // Those who only wait turn all the way round.
        if waves {
            let k = (time * 7.0).sin() * 0.16;
            figure.hands[0] = Vec3::new(0.42 + k, 1.86, -0.12);
        }
    }
    if yous.dropped == Some(side) && yous.since < SHAKES {
        // What one has just done was less than what they did before: that is how they take it.
        figure.looks = (yous.since * 13.0).sin() * 0.55 * (1.0 - yous.since / SHAKES);
    }
    let near = figure.at - side.down() * 1.2;
    let mine = yous.feet - yous.side.down() * 1.2;
    let off = near.distance(mine);
    if off < 3.2 {
        // They have seen it coming.
        let k = ((3.2 - off) / 1.4).clamp(0.0, 1.0);
        let to = figure.own((near + mine) * 0.5 - side.down() * 0.25);
        // No farther than an arm is long.
        let shoulder = Quat::from_rotation_y(figure.looks) * SHOULDER;
        let to = shoulder + (to - shoulder).clamp_length_max((SLEEVE.0 + SLEEVE.1) * 0.98);
        figure.hands[0] = figure.hands[0].lerp(to, k);
    }
    figure
}

/// The robe of `side` on its hook in the way out, `z` along it, for a player who is still `me` for the room.
fn left(me: Side, side: Side, z: f32) -> Figure {
    let at = Vec3::new(GUTTER.x - WIDE + 0.17, 0.72, z);
    let turn = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
    Figure {
        at: me.room(at),
        turn: me.turn().inverse() * turn,
        ..hung(side)
    }
}

/// The robe of an attempt, limp on the hook at the back of its cabin.
fn hung(side: Side) -> Figure {
    let at = side.lies(hook(side), 0.36, HALF.z - 0.17);
    let mut figure = Figure::new(at, side.turn().inverse(), side.colour());
    // Two sleeves that hang straight down, with nothing in them.
    figure.hands = [Vec3::new(0.115, 0.70, 0.0), Vec3::new(-0.115, 0.70, 0.0)];
    figure.limp = true;
    figure
}
