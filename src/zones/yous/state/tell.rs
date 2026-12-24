//! What the game is told every tick: where the balls are, which ways are shut, and what there is to say.

use relic::prelude::*;

use super::{BRIDGE, IRISES, SHUTTER, Time, Yous};
use crate::interact::film::{Acts, Drive};
use crate::interact::spec::Pose3;
use crate::zones::yous::bath::Has;
use crate::zones::yous::plan::{BOWL, HALF, MOAT, Side, on_plate};

/// Seconds it is said that the attempt before was the better one.
const DROPPED: f32 = 6.5;

impl Yous {
    /// Where the balls are for the player: something to take, or nothing but a sight.
    pub(super) fn offer(&self, acts: &mut Acts) {
        let bath = self.shown();
        let runs = matches!(
            self.time,
            Time::Runs { .. } | Time::Open { .. } | Time::Waits
        );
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
        (self.shown().balls.get(index))
            .map_or(Vec3::Y * HALF.y, |ball| ball.was.lerp(ball.at, part))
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
        acts.objective = Some(self.says());
        acts.leads_to = Some(if open { "ALL OF US" } else { "NEXT OF US" });
        acts.told = Some(self.lit as u8);
    }

    /// One sentence for what there is to do now, or why it does not go on.
    fn says(&self) -> &'static str {
        let robes = Side::ALL.iter().filter(|side| self.hangs(**side)).count();
        let begins = self.since < DROPPED;
        if self.open() {
            return "After them.";
        }
        if matches!(self.time, Time::Up { .. }) {
            return "That was our time. It is somebody else's turn.";
        }
        if self.dropped.is_some() && begins {
            return "We did more of it the time before. That one stays.";
        }
        let own = self.side.way(self.feet) + Vec3::Y * HALF.y;
        if self.side == Side::Green && !self.bath.loaded() && self.before_bowl(own) {
            return if self.hand.is_some() {
                "Something round, for something hollow."
            } else {
                "An empty bowl, painted for a ball."
            };
        }
        // At the water's edge or in it, and there is no way over.
        if self.side == Side::Blue
            && self.bath.down < 1.0
            && own.x.abs().max(own.z.abs()) < MOAT + 1.2
        {
            return "Whoever has the bowl has the bridge.";
        }
        if matches!(self.time, Time::Runs { .. }) && self.lit < 3 {
            if on_plate(self.side, self.feet) && robes < 2 {
                return "We stay here. Now let the next of us have a turn.";
            }
            if self.score.did && robes < 2 {
                return "Whatever we do now, we will have done.";
            }
        }
        match robes {
            0 => "Three plates, and only one of us.",
            1 => "Two of us now. The other one does it all again.",
            _ => "All of us, on our plates, at the same time.",
        }
    }

    /// Whether somebody who is at `own` on the green floor has the bowl before them.
    fn before_bowl(&self, own: Vec3) -> bool {
        let [x, _, z] = BOWL;
        Vec2::new(own.x - x, own.z - z).length() < 2.6 && own.y < 1.0
    }
}
