//! What the game is told every tick: where the balls are, which ways are shut, and what there is to say.

use relic::prelude::*;

use super::{BRIDGE, IRISES, LASTS, SHUTTER, Time, Yous};
use crate::interact::film::{Acts, Drive};
use crate::interact::spec::Pose3;
use crate::zones::yous::bath::{Has, LIES};
use crate::zones::yous::plan::{BOWL, CAGE, DOOR, HALF, MOAT, Side, on_plate};

/// Seconds it is said that the attempt before was the better one, and who one is now.
const DROPPED: f32 = 6.5;
const WHO: f32 = 3.5;
/// Until when after that it is said how one begins again.
const HINTS: f32 = DROPPED + 6.0;
/// Seconds of their time somebody needs from the cage's opening on, and from the bridge's coming down.
const FROM_CAGE: f32 = 12.0;
const FROM_BRIDGE: f32 = 6.0;
/// Who one is, by [`Side`].
const NOW: [&str; 3] = [
    "Pink now. The others do it all again.",
    "Green now. Pink does it all again.",
    "Blue now. The others do it all again.",
];
const AGAIN: [&str; 3] = ["Pink again.", "Green again.", "Blue again."];
const STAYS: [&str; 3] = [
    "We did more of it the time before. That one stays. Pink again.",
    "We did more of it the time before. That one stays. Green again.",
    "We did more of it the time before. That one stays. Blue again.",
];

const STAYS_NOW: [&str; 3] = [
    "We did more of it the time before. That one stays. Pink now.",
    "We did more of it the time before. That one stays. Green now.",
    "We did more of it the time before. That one stays. Blue now.",
];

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
        let own = self.side as usize;
        if self.open() {
            return "After them.";
        }
        if matches!(self.time, Time::Up { .. }) {
            return "That was our time. It is somebody else's turn.";
        }
        if self.pours() {
            return "Time goes faster for all of us.";
        }
        // Who one is now, always, and at once whether what was done last counts.
        if self.dropped.is_some() && self.since < DROPPED {
            return if self.again { STAYS } else { STAYS_NOW }[own];
        }
        if self.hint && self.since < HINTS {
            return "Back into our cabin, and our turn begins again.";
        }
        if self.again && self.since < WHO {
            return AGAIN[own];
        }
        if robes > 0 && self.since < DROPPED {
            return NOW[own];
        }
        let at = self.side.way(self.feet) + Vec3::Y * HALF.y;
        // How much of their time is left when it comes to that, if it still does.
        let comes = |arc: usize| {
            let from = self.seconds() as usize;
            let then = self.arcs[arc].iter().skip(from).position(|on| *on)?;
            Some(LASTS - (from + then) as f32)
        };
        if self.side == Side::Green && !self.bath.loaded() && self.before_bowl(at) {
            return if self.hand.is_some() {
                "Something round, for something hollow."
            } else {
                "An empty bowl, painted for a ball."
            };
        }
        if self.side == Side::Green
            && self.bath.up < 0.8
            && self.before_cage(at)
            && let Some(left) = comes(0)
        {
            return if left < FROM_CAGE {
                "The cage opens too late for us. Pink could be sooner at the wheel."
            } else {
                "The cage opens later. The tap by our cabin hurries the others."
            };
        }
        // At the water's edge or in it, and there is no way over.
        if self.side == Side::Blue
            && self.bath.down < 1.0
            && at.x.abs().max(at.z.abs()) < MOAT + 1.2
        {
            return match comes(1) {
                Some(left) if left < FROM_BRIDGE => {
                    "The bridge comes too late for us. Green could be sooner with the bowl."
                }
                Some(_) => "The bridge comes down later. The tap by our cabin hurries the others.",
                None => "Whoever has the bowl has the bridge.",
            };
        }
        if matches!(self.time, Time::Runs { .. }) && self.lit < 3 {
            if on_plate(self.side, self.feet) && robes < 2 {
                return "We stay here. The goggles are the next of us.";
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

    /// Whether somebody who is at `own` on the green floor stands before the cage.
    fn before_cage(&self, own: Vec3) -> bool {
        own.y < 1.0
            && own.x > DOOR.0 - 1.0
            && own.x < DOOR.1 + 1.0
            && (0.0..2.6).contains(&(own.z - CAGE.4))
    }

    /// Whether somebody who is at `own` on the green floor has the bowl before them.
    fn before_bowl(&self, own: Vec3) -> bool {
        let [x, _, z] = BOWL;
        Vec2::new(own.x - x, own.z - z).length() < 2.6 && own.y < 1.0
    }
}
