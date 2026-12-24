//! Who is to be seen, and how they stand: the others, the robes on their hooks, the one in the mirror, and
//! in the end everybody there has been.

use std::f32::consts::PI;

use relic::prelude::*;

use super::Looks;
use super::robes::{Figure, HANGS};
use crate::echo::Moment;
use crate::zones::yous::bath::ROUND;
use crate::zones::yous::finale::{AT_LAST, RETURNS};
use crate::zones::yous::plan::{HALF, INSIDE, Side, mirror};
use crate::zones::yous::state::{MOST, Time, WAVES, Yous, height};

impl Looks {
    /// Everybody who is to be seen.
    pub(super) fn everybody(&mut self, yous: &Yous, time: f32) {
        self.figures.clear();
        let ended = match yous.time {
            Time::Open { t } => Some(t),
            Time::Out => return,
            _ => None,
        };
        let waves = yous.waved < WAVES;
        for side in Side::ALL {
            // The one in the mirror does what the player does, on the other side of the glass.
            if side == yous.side {
                self.figures.push(mirrored(yous));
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
                self.figures.push(robe(yous, side, &moment, steps, waves, time));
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
            let side = faint.or(again).map_or(Side::ALL[k % 3], |f| Side::ALL[usize::from(f.of).min(2)]);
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
                // One hand for whoever goes before, one for whoever comes after.
                figure.hands = [Vec3::new(0.12, 1.02, -0.58), Vec3::new(-0.12, 1.02, 0.58)];
                figure.looks = collar(&figure, yous.eye, 1.3);
                self.figures.push(figure);
            }
        }
    }
}

/// The frame in the room of somebody of `side` who goes along `way`.
fn facing(side: Side, way: Vec3) -> Quat {
    let own = side.way(way);
    let yaw = if own.with_y(0.0).length() > 1e-3 { (-own.x).atan2(-own.z) } else { 0.0 };
    side.turn().inverse() * Quat::from_rotation_y(yaw)
}

/// How far `figure` has to turn its collar to look at `at`, `most` at most.
fn collar(figure: &Figure, at: Vec3, most: f32) -> f32 {
    let to = figure.own(at);
    (-to.x).atan2(-to.z).clamp(-most, most)
}

/// One of the others, in what they did in `moment`.
fn robe(yous: &Yous, side: Side, moment: &Moment, steps: (f32, f32), waves: bool, time: f32) -> Figure {
    let turn = side.turn().inverse() * Quat::from_rotation_y(moment.yaw);
    let mut figure = Figure::new(moment.feet, turn, side.colour());
    (figure.walked, figure.walks) = steps;
    if height(side, moment.feet) > 0.1 {
        // On the way up or down the robe fills with air.
        figure.hands = [Vec3::new(0.62, 1.3, -0.1), Vec3::new(-0.62, 1.3, -0.1)];
    }
    let hand = figure.own(moment.hand);
    if yous.shown().holds(side).is_some() || moment.turns > 0.0 {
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
    let near = figure.at - side.down() * 1.2;
    let mine = yous.feet - yous.side.down() * 1.2;
    let off = near.distance(mine);
    if off < 2.6 {
        // They have seen it coming.
        let k = ((2.6 - off) / 1.2).clamp(0.0, 1.0);
        let to = figure.own((near + mine) * 0.5 - side.down() * 0.25);
        figure.hands[0] = figure.hands[0].lerp(to.clamp_length_max(1.9), k);
    }
    figure
}

/// The robe of an attempt, on the hook at the back of its cabin.
fn hung(side: Side) -> Figure {
    let at = side.lies(INSIDE - 1.1, 0.32, HALF.z - 0.3);
    let mut figure = Figure::new(at, side.turn().inverse(), side.colour());
    figure.hands = HANGS.map(|hand| hand * Vec3::new(0.85, 0.94, 0.0));
    figure
}

/// Whoever is in the mirror.
fn mirrored(yous: &Yous) -> Figure {
    let side = yous.side;
    let (a, b, front) = mirror(side);
    let own = side.way(yous.feet) + Vec3::Y * HALF.y;
    // As far behind the glass as the player is before it, as far as there is room.
    let x = (own.x + 2.4).clamp(a + 0.4, b - 0.4);
    let z = (2.0 * front - own.z).clamp(front - 0.75, front - 0.45);
    let look = side.way(yous.look);
    let yaw = (-look.x).atan2(-look.z);
    let turn = side.turn().inverse() * Quat::from_rotation_y(PI - yaw);
    let at = side.lies(x, own.y.clamp(0.0, 0.4), z);
    let mut figure = Figure::new(at, turn, side.colour());
    // Their left is the player's right.
    figure.hands[1] = Vec3::new(-0.3, 1.28, -0.4);
    if yous.waved < WAVES {
        figure.hands[1] = Vec3::new(-0.42 - (yous.waved * 7.0).sin() * 0.16, 1.86, -0.12);
    }
    figure
}
