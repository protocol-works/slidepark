//! What one hears of the bathhouse besides what somebody does with their hands: the shutter, the ball of water one swims
//! in, and the end, when everybody walks.

use relic::prelude::*;

use super::super::plan;
use super::super::ride::Lift;
use super::{Time, Yous};
use crate::interact::film::Acts;

/// When the slippers of all of them begin to be heard after the iris has opened, when all of them are, and how loud.
const ROBES: (f32, f32, f32) = (3.0, 13.0, 0.5);
/// Where they are heard: over the middle of the room, which they go round and round.
const ROUND: Vec3 = Vec3::new(0.0, -2.0, 0.0);
/// The shutter goes no farther than that in a tick. Else everything has been set back.
const JUMPS: f32 = 0.25;

/// What there was a tick ago.
#[derive(Clone, Copy, Debug)]
pub(super) struct Was {
    up: f32,
    lift: Lift,
    open: bool,
}

impl From<&Yous> for Was {
    fn from(yous: &Yous) -> Self {
        Self {
            up: yous.bath.up,
            lift: yous.lift,
            open: yous.open(),
        }
    }
}

impl Yous {
    /// Says what is heard, where everything was as `was` a tick ago.
    pub(super) fn heard(&self, was: Was, acts: &mut Acts) {
        self.shutter(was.up, acts);
        self.water(was.lift, acts);
        let t = match self.time {
            Time::Open { t } => t,
            Time::Out => ROBES.1,
            _ => return,
        };
        let middle = self.side.own(Vec3::ZERO);
        if !was.open && t < 1.0 {
            acts.cue("yous-open", middle, 1.0);
            acts.note("late-iris", self.side.own(Vec3::Y * 4.0), 0.3, 0.6);
            acts.note("late-pours", middle, 0.5, 0.7);
        }
        let all = ease((t - ROBES.0) / (ROBES.1 - ROBES.0));
        if all > 0.0 {
            acts.keep("late-robes", self.side.own(ROUND), ROBES.2 * all, 1.0);
        }
    }

    /// It goes up at a run and comes to rest, and down it goes slowly.
    fn shutter(&self, was: f32, acts: &mut Acts) {
        let up = self.bath.up;
        if (up - was).abs() > JUMPS {
            return;
        }
        let at = self.side.own(plan::shutter().centre());
        if was <= 0.0 && up > 0.0 {
            acts.note("yous-shutter", at, 0.5, 1.5);
        }
        if was < 0.98 && up >= 0.98 {
            acts.note("late-wood", at, 0.25, 1.2);
        }
        if was >= 0.98 && up < 0.98 {
            acts.note("late-chain", at, 0.35, 0.8);
        }
        if was > 0.0 && up <= 0.0 {
            acts.note("late-wood", at, 0.2, 0.9);
        }
    }

    /// Up in a jet, into the ball of water, and out of it.
    fn water(&self, was: Lift, acts: &mut Acts) {
        let wet = |lift: Lift| matches!(lift, Lift::Swims | Lift::Streams);
        let at = self.side.own(self.feet);
        if self.lift == Lift::Rises && was == Lift::Stands {
            acts.note("late-rises", at, 0.3, 1.3);
        }
        match (wet(was), wet(self.lift)) {
            (false, true) => acts.note("late-under", at, 0.3, 1.0),
            (true, false) if self.time != Time::Out => acts.note("late-out", at, 0.3, 1.0),
            _ => {}
        }
    }
}

/// From nothing to all, gently at both ends.
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Once up, once down, and nothing when everything is set back.
    #[test]
    fn the_shutter_is_heard_when_it_sets_off_and_when_it_arrives() {
        let mut yous = Yous::default();
        let mut acts = Acts::default();
        let up = (1..=60).map(|k| k as f32 / 60.0);
        let down = (0..60).rev().map(|k| k as f32 / 60.0);
        for to in up.chain(down).chain([0.0]) {
            let was = std::mem::replace(&mut yous.bath.up, to);
            yous.shutter(was, &mut acts);
        }
        let names: Vec<_> = acts.cues.drain(..).map(|cue| cue.name).collect();
        assert_eq!(
            names,
            ["yous-shutter", "late-wood", "late-chain", "late-wood"]
        );
        yous.bath.up = 0.0;
        yous.shutter(1.0, &mut acts);
        assert!(acts.cues.is_empty());
    }
}
