//! What the game is told every tick: where the balls are, which ways are shut, and what there is to say.

use super::{BRIDGE, IRISES, SHUTTER, Time, Worth, Yous};
use crate::interact::film::{Acts, Drive};
use crate::interact::spec::Pose3;
use crate::zones::yous::bath::{Has, Heard};
use crate::zones::yous::plan::{Side, on_plate};

impl Yous {
    /// Where the balls are for the player: something to take, or nothing but a sight.
    pub(super) fn offer(&self, acts: &mut Acts) {
        let bath = self.shown();
        let runs = matches!(self.time, Time::Runs { .. } | Time::Open { .. } | Time::Waits);
        let part = self.now().1;
        for (index, ball) in bath.balls.iter().enumerate() {
            let at = ball.was.lerp(ball.at, part);
            let pose = Pose3::new(self.side.own(at), self.side.turn() * ball.turn);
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
        let robes = Side::ALL.iter().filter(|side| self.hangs(**side)).count();
        acts.objective = Some(match self.time {
            Time::Open { .. } | Time::Out => "After them.",
            Time::Up => "That was our time. It is somebody else's turn.",
            Time::Waits if robes == 0 => "Three plates, and only one of us.",
            Time::Runs { .. } if self.worth == Worth::Did && self.lit < 3 && robes < 2 => {
                if on_plate(self.side, self.feet) {
                    "We stay here. Now let the next of us have a turn."
                } else {
                    "Whatever we do now, we will have done."
                }
            }
            _ => match robes {
                0 => "Three plates, and only one of us.",
                1 => "Two of us now. The other one does it all again.",
                _ => "All of us, on our plates, at the same time.",
            },
        });
        acts.told = Some(self.lit as u8);
    }
}

/// The sound of something in the room, and how loud it is.
pub(super) fn sound(what: Heard) -> (&'static str, f32) {
    match what {
        Heard::Splash => ("yous-splash", 1.0),
        Heard::Bounce => ("yous-bounce", 0.6),
        Heard::Clank => ("yous-bowl", 1.0),
        Heard::Landed => ("yous-bridge", 1.0),
        Heard::Lamp(_) => ("yous-lamp", 1.0),
    }
}
