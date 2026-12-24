//! What the game is told every tick: where the balls are and which ways are shut. What there is to say about it is in
//! `words.rs`.

use relic::prelude::*;

use super::{BRIDGE, IRISES, SHUTTER, Time, Yous};
use crate::interact::film::{Acts, Drive, Remark};
use crate::interact::spec::Pose3;
use crate::zones::yous::bath::{Has, LIES};
use crate::zones::yous::plan::HALF;

/// How near the middle of a ball in somebody's hand one has to look, and from how far off, to be told that it is taken.
const TAKEN: (f32, f32) = (0.36, 3.0);

/// What the switch of the goggles leads to, by who one is: the name of the next one.
const LEADS_TO: [&str; 3] = ["GREEN", "BLUE", "PINK"];

/// How high the ball that lies by the wall of the green one hops, `t` seconds into a turn: twice, then it rests for a
/// moment. Whoever sees that takes it for something to be had.
fn hops(t: f32) -> f32 {
    let k = t % 2.6;
    let hop = |from: f32, long: f32, high: f32| {
        let k = (k - from) / long;
        if (0.0..1.0).contains(&k) {
            high * 4.0 * k * (1.0 - k)
        } else {
            0.0
        }
    };
    hop(0.0, 0.62, 0.34) + hop(0.62, 0.42, 0.15)
}

impl Yous {
    /// Where the balls are for the player: something to take, or nothing but a sight.
    pub(super) fn offer(&self, acts: &mut Acts) {
        let bath = &self.bath;
        let runs = !matches!(self.time, Time::Up { .. } | Time::Out);
        for (index, ball) in bath.balls.iter().enumerate() {
            let pose = Pose3::new(
                self.side.own(self.ball_at(index)),
                self.side.turn() * ball.turn,
            );
            let drive = match ball.has {
                Has::Hand(side) if side == self.side && runs => {
                    // The player's own, and this tick it is on its way into or out of the hand.
                    Drive::Offer(pose)
                }
                Has::Hand(_) => Drive::To(pose),
                _ if runs => Drive::Offer(pose),
                _ => Drive::To(pose),
            };
            acts.drives.push((index, drive));
        }
    }

    /// Where ball `index` is to be drawn, in the room.
    pub fn ball_at(&self, index: usize) -> Vec3 {
        let part = self.now().1;
        let hops = if index == LIES && self.bath.untouched(LIES) {
            hops(self.since)
        } else {
            0.0
        };
        (self.bath.balls.get(index)).map_or(Vec3::Y * HALF.y, |ball| {
            ball.was.lerp(ball.at, part) + Vec3::Y * hops
        })
    }

    /// An answer for whoever wants a ball that one of the others has in their hand.
    fn taken(&self, acts: &mut Acts) {
        for (index, ball) in self.bath.balls.iter().enumerate() {
            if matches!(ball.has, Has::Hand(side) if side != self.side) {
                acts.remarks.push(Remark {
                    of: "ball",
                    says: "We are holding that one.",
                    at: self.side.own(self.ball_at(index)),
                    radius: TAKEN.0,
                    reach: TAKEN.1,
                });
            }
        }
    }

    /// What there is to be said, and how the solid things stand.
    pub(super) fn tell(&self, acts: &mut Acts) {
        let bath = &self.bath;
        let open = self.open();
        acts.barrier(SHUTTER, bath.up >= 0.8 || open);
        // It is a floor once it is down.
        acts.barrier(BRIDGE, bath.down < 1.0 && !open);
        for copy in 0..3 {
            acts.barrier(IRISES + copy, open);
        }
        acts.way = Some(open);
        for step in 0..self.lit.min(3) {
            if step < 2 || open {
                acts.step(step);
            }
        }
        (acts.objective, acts.hints) = (Some(self.says()), Some(self.hints()));
        acts.leads_to = Some(if open {
            "ALL OF US"
        } else {
            LEADS_TO[self.side as usize]
        });
        if !open {
            self.taken(acts);
        }
        // Nobody has to be told of the key while everybody goes round.
        acts.unoffered = open;
        acts.told = Some(self.lit as u8);
    }
}
